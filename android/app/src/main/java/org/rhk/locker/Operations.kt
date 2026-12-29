package org.rhk.locker

import java.io.File
import java.io.InputStream
import java.io.OutputStream
import java.nio.file.Files
import java.nio.file.StandardCopyOption.ATOMIC_MOVE
import java.nio.file.StandardCopyOption.REPLACE_EXISTING
import java.security.MessageDigest
import java.util.UUID
import java.util.concurrent.CancellationException
import java.util.concurrent.Executors

// There is one serial queue for the application process, including activity replacement.
// No startup sweep can run concurrently with a writer from the previous activity.
internal object LocalWork {
    val queue = Executors.newSingleThreadExecutor()
    val retry = RetryGate()

    fun sweep(root: File) {
        listOf(root).plus(root.listFiles().orEmpty().filter { it.isDirectory && isId(it.name) })
            .forEach { dir ->
                dir.listFiles().orEmpty().filter {
                    it.name.startsWith(".work-") && isId(it.name.removePrefix(".work-"))
                }.forEach { it.deleteRecursively() }
                if (dir != root) {
                    File(dir, "incoming").delete()
                    File(dir, "outgoing").delete()
                }
            }
    }

    private fun isId(value: String) = runCatching { UUID.fromString(value).toString() == value }.getOrDefault(false)
}

internal class RetryGate {
    @Volatile private var retryAt = 0L
    fun ready(now: Long) = now >= retryAt
    fun failed(now: Long) { retryAt = now + 1500 }
}

internal data class Selection<T>(val vault: String, val command: String, val index: Int, val uri: T)
internal data class Pick(val vault: String, val command: String, val index: Int = -1) {
    val id = UUID.randomUUID().toString()
    fun <T: Any> resolve(active: Pick?, current: String, uri: T?): Selection<T>? =
        if (active === this && current == vault && uri != null) Selection(vault, command, index, uri) else null
}

internal enum class Rule { ADD, REMOVE, LAUNCH }
internal data class RuleRequest(val pkg: String, val action: Rule)
internal data class Request<T>(
    val vault: String, val command: String, val selection: Selection<T>? = null,
    val rule: RuleRequest? = null, val recovery: Boolean = false
) {
    init {
        val document = command in setOf("export", "backup", "import", "restore")
        require(document == (selection != null))
        if (selection != null) {
            require(selection.vault == vault && selection.command == command)
            require((command == "export") == (selection.index >= 0))
        }
        require((command == "authorize") == (rule != null))
    }
}

// Short commits and cancellation have one ordering point. Never hold this monitor
// across a provider call. An already admitted provider call may finish after lock.
internal class Ticket(private val expired: () -> Boolean = { false }) {
    @Volatile private var cancelled = false
    @Synchronized fun cancel() { cancelled = true }
    fun checkActive() { if (!live) throw CancellationException() }
    @Synchronized fun <T> commit(action: () -> T): T {
        checkActive()
        return action()
    }
    fun <T> providerCall(call: () -> T): T {
        commit { Unit }
        return call()
    }
    val live get() = !cancelled && !expired()
}

internal class Owner(private val now: () -> Long = { System.nanoTime() / 1_000_000 }) {
    @Volatile private var deadline = 0L
    fun expired() = deadline != 0L && now() >= deadline
    fun touch() {
        if (expired()) invalidate()
        deadline = now() + 120_000
    }
    private var running: Ticket? = null
    fun begin(): Ticket {
        check(running == null)
        touch()
        return Ticket { now() >= deadline }.also { running = it }
    }
    fun invalidate() { running?.cancel(); running = null }
    fun finish(ticket: Ticket): Boolean {
        if (ticket !== running || !ticket.live) return false
        running = null
        return true
    }
}

internal fun applyRule(ticket: Ticket, request: RuleRequest, authorized: Boolean,
                       current: Set<String>, save: (Set<String>) -> Unit, launch: (String) -> Unit) {
    check(authorized)
    ticket.commit {
        val pkg = request.pkg
        when (request.action) {
            Rule.ADD -> { check(pkg !in current); save(current + pkg) }
            Rule.REMOVE -> { check(pkg in current); save(current - pkg) }
            Rule.LAUNCH -> { check(pkg in current); launch(pkg) }
        }
    }
}

internal fun copyChecked(ticket: Ticket, source: InputStream, target: OutputStream? = null): ByteArray {
    val buffer = ByteArray(64 * 1024)
    val hash = MessageDigest.getInstance("SHA-256")
    try {
        while (true) {
            val n = ticket.providerCall { source.read(buffer) }
            if (n < 0) break
            check(n > 0)
            if (target != null) ticket.providerCall { target.write(buffer, 0, n) }
            hash.update(buffer, 0, n)
        }
        ticket.checkActive()
        return hash.digest()
    } finally { buffer.fill(0) }
}

internal fun publish(ticket: Ticket, file: File, open: () -> OutputStream, read: () -> InputStream) {
    val expected = file.inputStream().use { input ->
        ticket.providerCall(open).use { output -> copyChecked(ticket, input, output) }
    }
    val actual = ticket.providerCall(read).use { copyChecked(ticket, it) }
    check(expected.contentEquals(actual))
    ticket.checkActive()
}

// No URI, filename or credential is persisted. A failed or abandoned transfer
// must be reviewed before a new provider destination can be used.
internal fun publishNew(ticket: Ticket, warning: File, file: File,
                        open: () -> OutputStream, read: () -> InputStream) {
    ticket.commit { check(warning.createNewFile()) }
    publish(ticket, file, open, read)
    ticket.commit { check(warning.delete()) }
}

internal fun <T> staged(dir: File, ticket: Ticket, secret: ByteArray, other: ByteArray, work: (File) -> T): T {
    val stage = File(dir, ".work-" + UUID.randomUUID())
    var created = false
    try {
        ticket.checkActive()
        check(dir.isDirectory || dir.mkdirs())
        created = stage.mkdir()
        check(created)
        ticket.checkActive()
        return work(stage)
    } finally {
        secret.fill(0)
        other.fill(0)
        if (created) stage.deleteRecursively()
    }
}

// A receipt contains only the kind of credential edit and the encrypted v1
// header's digest. A crash between writing the receipt and the atomic rename
// can be resolved by checking which generation is present after authentication.
internal class VaultCommit(private val folder: File, private val sync: (File) -> Unit = {}) {
    private val vault = File(folder, "vault.rhk")
    private val receipt = File(folder, "credential-result")
    private fun generation(file: File): String {
        val header = ByteArray(215)
        file.inputStream().use { java.io.DataInputStream(it).readFully(header) }
        return MessageDigest.getInstance("SHA-256").digest(header).joinToString("") { "%02x".format(it) }
    }
    fun commit(ticket: Ticket, stage: File, command: String) {
        val setup = command == "setup"
        val name = if (setup) "launcher.json" else "vault.rhk"
        val candidate = File(stage, name)
        val target = File(folder, name)
        val replacement = command in setOf("password", "rotate", "import")
        check(replacement || setup || command in setOf("create", "restore"))
        check(candidate.isFile && target.exists() == replacement)
        val change = command == "password" || command == "rotate"
        val pending = File(stage, "receipt")
        if (change) pending.outputStream().use {
            it.write(("$command " + generation(candidate)).toByteArray())
            it.fd.sync()
        }
        if (change) {
            ticket.commit { Files.move(pending.toPath(), receipt.toPath(), ATOMIC_MOVE, REPLACE_EXISTING) }
            sync(folder)
        }
        ticket.commit {
            if (replacement) Files.move(candidate.toPath(), target.toPath(), ATOMIC_MOVE, REPLACE_EXISTING)
            else Files.move(candidate.toPath(), target.toPath())
            if (command == "password") File(folder, "wrapped").delete()
        }
        sync(folder)
    }

    fun result(): String? {
        if (!receipt.isFile || !vault.isFile) return null
        val record = receipt.readText().split(' ')
        val label = if (record.first() == "rotate") "Recovery key" else "Password"
        return if (record.getOrNull(1) == generation(vault)) "$label change committed."
               else "$label change was interrupted. Verify your credentials."
    }
    fun acknowledge() { receipt.delete() }
}
