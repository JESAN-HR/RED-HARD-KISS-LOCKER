package org.rhk.locker

import android.content.Intent
import android.net.Uri
import android.os.Bundle
import android.os.SystemClock
import android.system.Os
import android.system.OsConstants
import android.os.Handler
import android.os.Looper
import android.provider.OpenableColumns
import android.view.WindowManager
import androidx.activity.ComponentActivity
import androidx.core.content.edit
import androidx.core.net.toUri
import androidx.activity.compose.setContent
import androidx.activity.compose.BackHandler
import androidx.compose.foundation.selection.toggleable
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.activity.result.contract.ActivityResultContracts.*
import androidx.compose.foundation.*
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.text.selection.SelectionContainer
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.focus.onFocusChanged
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.platform.LocalFocusManager
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.text.input.PasswordVisualTransformation
import androidx.compose.ui.unit.dp
import java.io.File
import java.util.UUID
import androidx.activity.result.ActivityResultLauncher
import org.json.JSONArray

class MainActivity : ComponentActivity() {
    private val prefs by lazy { getSharedPreferences("local", MODE_PRIVATE) }
    private val bio by lazy { Biometrics(this) { current } }
    private val owner = Owner(SystemClock::elapsedRealtime)
    private var reviewedChange by mutableStateOf<String?>(null)
    private val timer = Handler(Looper.getMainLooper())
    private val expiry = Runnable { lock() }
    private var active = false
    private var page by mutableIntStateOf(0)
    private var dark by mutableStateOf(true)
    private var glass by mutableStateOf(Glass())
    private var focusedEntry by mutableStateOf<Any?>(null)
    private var authenticating by mutableStateOf(false)
    private val sensitive get() = focusedEntry != null || busy || authenticating ||
        pass.isNotEmpty() || confirm.isNotEmpty() || newPass.isNotEmpty() || issued != null
    private var notice by mutableStateOf("")
    private var busy by mutableStateOf(false)
    private var pass by mutableStateOf("")
    private var confirm by mutableStateOf("")
    private var newPass by mutableStateOf("")
    private var issued by mutableStateOf<PendingKey?>(null)
    private var reading by mutableStateOf(false)
    private var useKey by mutableStateOf(false)
    private var names by mutableStateOf(listOf<String>())
    private var rules by mutableStateOf(setOf<String>())
    private var current by mutableStateOf("")
    private var selection by mutableStateOf<Selection<Uri>?>(null)
    private var pendingPick by mutableStateOf<Pick?>(null)
    private var picker: ActivityResultLauncher<*>? = null
    private val warning get() = File(noBackupFilesDir, "unverified-output")
    private var incomplete by mutableStateOf(false)
    private var showApps by mutableStateOf(false)
    private var launcherOpen by mutableStateOf(false)
    private var guardEnabled by mutableStateOf(false)
    private var guardChange by mutableStateOf(false)
    private fun installedApps(): Map<String,String> =
        packageManager.queryIntentActivities(Intent(Intent.ACTION_MAIN).addCategory(Intent.CATEGORY_LAUNCHER),0)
            .filter { it.activityInfo.packageName != packageName }
            .associate { item ->
                val pkg = item.activityInfo.packageName
                val label = runCatching { item.loadLabel(packageManager).toString() }.getOrDefault(pkg)
                pkg to label.filterNot { it.isISOControl() || it.category == CharCategory.FORMAT }
                    .trim().take(80).ifBlank { pkg }
            }
    private val directory get() = File(noBackupFilesDir,current)
    private val enrolled get() = File(directory,"wrapped")

    override fun onCreate(state: Bundle?) {
        super.onCreate(state)
        window.addFlags(WindowManager.LayoutParams.FLAG_SECURE)
        dark = prefs.getBoolean("dark",true)
        glass = Glass(prefs.getBoolean("glass",true), prefs.getInt("opacity",85).coerceIn(20,100))
        current = prefs.getString("current","") ?: ""
        rules = prefs.getStringSet("apps",emptySet())?.toSet().orEmpty()
        val privateRoot = noBackupFilesDir
        LocalWork.queue.execute { LocalWork.sweep(privateRoot) }
        setContent {
            val colors = if (dark) darkColorScheme(primary=Color(0xffff8097),
                surface=Color(0xff22232a), background=Color(0xff16171d))
                else lightColorScheme(primary=Color(0xffb81a39),background=Color(0xfff9f8f4))
            MaterialTheme(colorScheme=colors) {
                val tones = if (dark) listOf(Color(0xff682039), Color(0xff191a20), Color(0xff39354b))
                    else listOf(Color(0xffffc1ce), Color(0xfff8f7f5), Color(0xffc7c5e4))
                Box(Modifier.fillMaxSize().background(Brush.linearGradient(tones))
                    .background(colors.background.copy(alpha=glass.alpha(sensitive)))) {
                    CompositionLocalProvider(LocalContentColor provides colors.onBackground) { Screen() }
                }
            }
        }
    }
    override fun onStart() {
        super.onStart()
        active = true
        guardEnabled = prefs.getBoolean(AppGuard.CONSENT,false)
        incomplete = warning.exists()
        rules = prefs.getStringSet("apps", emptySet())?.toSet().orEmpty()
        onUserInteraction()
    }
    override fun onUserInteraction() {
        super.onUserInteraction()
        if (owner.expired()) lock()
        owner.touch()
        timer.removeCallbacks(expiry)
        timer.postDelayed(expiry,120_000)
    }
    override fun onStop() {
        active = false
        timer.removeCallbacks(expiry)
        lock(keepPicker = true)
        super.onStop()
    }
    override fun onDestroy() {
        active = false
        lock()
        timer.removeCallbacks(expiry)
        super.onDestroy()
    }
    private fun lock(keepPicker: Boolean = false) {
        owner.invalidate()
        launcherOpen = false
        guardChange = false
        showApps = false
        reviewedChange=null
        busy = false
        bio.cancel()
        authenticating = false
        pass=""; confirm=""; newPass=""; issued=null; reading=false; names=emptyList()
        selection = null
        if (!keepPicker) {
            pendingPick = null
            picker?.unregister()
            picker = null
        }
        incomplete = warning.exists()
        notice="Locked. Authenticate for each action."
    }
    private fun choose(id: String) {
        lock()
        current=id
        prefs.edit { putString("current",id) }
    }

    private fun pick(command: String, item: Int = -1, suggested: String? = null) {
        if (!active || busy || pendingPick != null) return
        if (suggested != null && warning.exists()) {
            incomplete=true
            notice="Review the previous destination first."
            return
        }
        lock()
        val request = Pick(current, command, item)
        pendingPick = request
        fun returned(uri: Uri?) {
            if (pendingPick !== request) return
            selection = request.resolve(pendingPick, current, uri)
            pendingPick = null
            picker?.unregister()
            picker = null
            notice = if (selection == null) "Selection cancelled." else "Enter your credential to confirm this selection."
        }
        runCatching {
            if (suggested == null) {
                val launcher = activityResultRegistry.register(request.id, OpenDocument(), ::returned)
                picker = launcher
                launcher.launch(arrayOf("*/*"))
            } else {
                val launcher = activityResultRegistry.register(request.id, CreateDocument("application/octet-stream"), ::returned)
                picker = launcher
                launcher.launch(suggested)
            }
        }.onFailure { returned(null) }
    }

    // KTX edit(commit = true) discards the result. Only report success after a
    // durable write, and restore the in-memory set if the disk write fails.
    @android.annotation.SuppressLint("UseKtx")
    private fun saveRules(previous: Set<String>, updated: Set<String>) {
        if (!prefs.edit().putStringSet("apps", updated).commit()) {
            prefs.edit { putStringSet("apps", previous) }
            error("Rule storage unavailable")
        }
        rules=updated
        AppGuard.state.reset()
    }

    private fun runAction(cmd: String, rule: RuleRequest? = null, supplied: ByteArray? = null,
                          document: Selection<Uri>? = null) {
        if (!active || busy || authenticating || pendingPick != null ||
            !LocalWork.retry.ready(SystemClock.elapsedRealtime()) ||
            (document != null && (selection !== document || document.vault != current))) {
            supplied?.fill(0)
            notice="Please wait or select the document again."
            return
        }
        if (cmd=="setup" && !validLauncherPin(pass,confirm)) {
            supplied?.fill(0)
            notice="Use at least 4 characters for your KISS PIN and confirm it."
            return
        }
        if (cmd=="create" && !validPass(pass,confirm) ||
            cmd=="password" && !validPass(newPass,confirm) ||
            (cmd=="create" || cmd=="rotate") && (reading || issued?.ready(cmd) != true)) {
            supplied?.fill(0)
            notice="Confirm a 12+ byte passphrase and save any new recovery key."
            return
        }
        val request = Request(current, cmd, document, rule, useKey && supplied == null)
        val folder = when(cmd) {
            "create","restore" -> File(noBackupFilesDir,UUID.randomUUID().toString())
            "setup","unlock","authorize","issue" -> noBackupFilesDir
            else -> directory
        }
        val input=supplied ?: pass.toByteArray()
        val other=when(cmd) {
            "password" -> newPass.toByteArray()
            "create","rotate" -> issued?.take(cmd) ?: run { input.fill(0); return }
            else -> byteArrayOf()
        }
        val ticket = owner.begin()
        val output = cmd == "backup" || cmd == "export"
        pass=""; confirm=""; newPass=""; names=emptyList(); busy=true; notice="Working locally…"
        selection=null
        issued=null; reading=false
        LocalWork.queue.execute {
            val commit = VaultCommit(folder) { dir ->
                check(dir.isDirectory)
                val fd=Os.open(dir.path, OsConstants.O_RDONLY, 0)
                try { Os.fsync(fd) } finally { Os.close(fd) }
            }
            val result = runCatching {
                staged(folder, ticket, input, other) { stage ->
                    check(LocalWork.retry.ready(SystemClock.elapsedRealtime()))
                    val uri = request.selection?.uri
                    var argument = ""
                    if (cmd=="import" || cmd=="restore") {
                        checkNotNull(uri)
                        if(cmd=="import") {
                            argument=ticket.providerCall {
                                contentResolver.query(uri,arrayOf(OpenableColumns.DISPLAY_NAME),null,null,null)?.use {
                                    check(it.moveToFirst()); it.getString(0)
                                } ?: error("Missing display name")
                            }
                        }
                        ticket.providerCall { checkNotNull(contentResolver.openInputStream(uri)) }.use { source ->
                            File(stage,"incoming").outputStream().use { copyChecked(ticket,source,it) }
                        }
                    }
                    if(cmd=="export") argument=checkNotNull(request.selection).index.toString()
                    val mutating = cmd in setOf("password","rotate","import")
                    if (mutating && commit.result() != null) error("Review previous change first")
                    ticket.checkActive()
                    val response = checkNotNull(Native.call(stage.canonicalPath,
                        operation(cmd,request.recovery),argument,input,other))
                    ticket.checkActive()
                    if (mutating || cmd in setOf("create","restore","setup")) {
                        commit.commit(ticket, stage, cmd)
                    }
                    if (output) {
                        checkNotNull(uri)
                        // CreateDocument returns a new file. Never reuse a failed destination.
                        publishNew(ticket, warning, File(stage,"outgoing"),
                            { checkNotNull(contentResolver.openOutputStream(uri,"wt")) },
                            { checkNotNull(contentResolver.openInputStream(uri)) })
                    }
                    ticket.checkActive()
                    response to if (cmd == "list") commit.result() else null
                }
            }
            if (result.isFailure && ticket.live) {
                LocalWork.retry.failed(SystemClock.elapsedRealtime())
            }
            runOnUiThread {
                if (!active || !owner.finish(ticket) || request.vault != current) return@runOnUiThread
                busy=false
                incomplete=warning.exists()
                result.onFailure {
                    notice = when {
                        output -> "Output unverified. Check only the new document. Retry with a new destination."
                        cmd in setOf("password","rotate","import") -> "Action failed. Verify & list to review any previous change. Check credentials and space."
                        else -> "Action failed. Check credentials, selection and space."
                    }
                }.onSuccess { (response,receipt) ->
                    notice="Complete. Vault locked."
                    when(cmd) {
                        "issue" -> { issued=PendingKey(response, current.isEmpty()); notice="Save this new key separately." }
                        "create","restore" -> { choose(folder.name); page=1; notice="Private copy ready. Save an external encrypted backup." }
                        "list" -> {
                            val list=JSONArray(response)
                            names=List(list.length()) { list.getString(it) }
                            if (receipt != null) {
                                reviewedChange = receipt
                            }
                        }
                        "authorize" -> runCatching {
                            val latest = prefs.getStringSet("apps",emptySet())?.toSet().orEmpty()
                            applyRule(ticket,checkNotNull(request.rule),response=="OK",latest,
                                { updated ->
                                    saveRules(latest,updated)
                                    notice="Launcher rule updated."
                                },
                                { pkg ->
                                    val launch = checkNotNull(packageManager.getLaunchIntentForPackage(pkg))
                                    if (AppGuard.selected(this,pkg))
                                        AppGuard.state.launching(pkg,SystemClock.elapsedRealtime())
                                    try { startActivity(launch) } catch (ex: Exception) {
                                        AppGuard.state.reset()
                                        throw ex
                                    }
                                    notice="Launch requested."
                                })
                        }.onFailure { notice="Application unavailable or rule changed. Authenticate again." }
                        "setup","unlock" -> {
                            launcherOpen=response=="OK"
                            notice=if (launcherOpen) "Shortcuts unlocked." else "Check your KISS PIN."
                        }
                        "password","rotate" -> {
                            if (cmd=="password") runCatching { bio.forget() }
                            notice="Credential changed. Verify & list before the next change. Old backups keep old credentials."
                        }
                    }
                }
            }
        }
    }
    @Composable private fun Entry(title:String,value:String,change:(String)->Unit) {
        val id = remember { Any() }
        DisposableEffect(id) { onDispose { if (focusedEntry === id) focusedEntry = null } }
        val fill = MaterialTheme.colorScheme.surface
        OutlinedTextField(value,change,Modifier.fillMaxWidth().onFocusChanged {
            if (it.isFocused) focusedEntry = id else if (focusedEntry === id) focusedEntry = null
        },enabled=!busy && !authenticating,singleLine=true,
            colors=OutlinedTextFieldDefaults.colors(focusedContainerColor=fill,unfocusedContainerColor=fill),
            label={ Text(title) },visualTransformation=PasswordVisualTransformation())
    }
    @Composable private fun Act(label:String,allowed:Boolean=true,action:()->Unit) {
        Button(onClick=action, enabled=allowed && !busy && !authenticating && pendingPick==null,
            colors=ButtonDefaults.buttonColors(containerColor=Color(0xffca1d3e), contentColor=Color.White)
        ) { Text(label) }
    }
    @Composable private fun Check(key: PendingKey, index: Int, label: String) {
        Row(Modifier.fillMaxWidth().heightIn(min=48.dp).toggleable(
            value=key.checked(index), role=Role.Checkbox, enabled=!busy,
            onValueChange={ if (issued === key) key.toggle(index) }
        ), verticalAlignment=Alignment.CenterVertically) {
            Checkbox(checked=key.checked(index),onCheckedChange=null)
            Text(label, Modifier.weight(1f).padding(start=12.dp))
        }
    }
    @Composable private fun KeyIssue() {
        val key = issued
        if (key == null) {
            Act(if (current.isEmpty()) "Generate offline key" else "Generate replacement key") { runAction("issue") }
            return
        }
        Text(if (current.isEmpty()) "New vault recovery key" else "New replacement key • old backups keep their old credentials",
            style=MaterialTheme.typography.titleMedium)
        Text("Anyone with this key can read your vault. Store it separately. Leaving setup clears it.")
        SelectionContainer { Text(key.value) }
        if (current.isNotEmpty()) Check(key,1,"I saved the new replacement key separately.")
    }
    @Composable private fun Disclaimer() {
        BackHandler { reading=false }
        TextButton(onClick={reading=false}) { Text("Back") }
        if (issued != null) TextButton(onClick={lock()}) { Text("Cancel") }
        val lines = remember { assets.open("DISCLAIMER.md").bufferedReader().use { it.readLines() } }
        for (line in lines.filter { it.isNotBlank() }) {
            if (line.startsWith("#")) Text(line.trimStart('#',' '),Modifier.semantics { heading() },
                style=MaterialTheme.typography.titleMedium)
            else Text(line.replace("**","").replace("[LICENSE](LICENSE)","LICENSE"))
        }
        TextButton(onClick={reading=false}) { Text("Return") }
    }
    @Composable private fun Credentials() {
        Row { Checkbox(useKey,{useKey=it;pass=""}); Text("Use offline recovery key") }
        Entry(if(useKey) "Recovery key" else "Vault passphrase",pass){pass=it}
    }
    private fun openGuardSettings() {
        runCatching { startActivity(Intent(android.provider.Settings.ACTION_ACCESSIBILITY_SETTINGS)) }
            .onFailure { notice="Open Android Settings → Accessibility → KISS App Guard." }
    }
    @android.annotation.SuppressLint("UseKtx")
    private fun changeGuard() {
        if (!guardChange || !launcherOpen || pass.isEmpty() || busy) return
        val enable = !guardEnabled
        busy = true
        verifyGuardPin(this,pass,owner) { ok ->
            busy = false
            if (!active || !launcherOpen || !guardChange) return@verifyGuardPin
            if (!ok) { notice="Check your KISS PIN and try again."; return@verifyGuardPin }
            if (!prefs.edit().putBoolean(AppGuard.CONSENT,enable).commit()) {
                prefs.edit { putBoolean(AppGuard.CONSENT,!enable) }
                notice="Could not save App Guard preferences."
                return@verifyGuardPin
            }
            AppGuard.state.reset()
            AppGuard.failed = false
            guardEnabled = enable
            guardChange = false
            notice=if (enable) "App Guard enabled in KISS." else "App Guard off. Shortcuts still require a PIN."
            if (enable && !AppGuard.connected) openGuardSettings()
        }
        pass = ""
    }
    @Composable private fun GuardConsent() {
        BackHandler { lock() }
        Text(if (guardEnabled) "Turn off App Guard?" else "Use Android Accessibility?",
            style=MaterialTheme.typography.titleLarge)
        if (guardEnabled) {
            Text("Outside launches will no longer ask for a PIN. You can also turn off KISS App Guard in Android Accessibility settings at any time.")
        } else {
            Text("KISS App Guard receives window changes and checks app package names to show a PIN screen when a selected app comes to the foreground. This includes your existing shortcuts and future additions.")
            Text("Checks stay on this device. KISS saves your selections, never stores an app usage history and does not read screen contents, typed text or share this data.")
            Text("Apps start first and may appear briefly. Background activity, previews and split screen can remain visible. You can stop the service in Settings at any time.")
            Text("After agreeing, choose KISS App Guard in Android Accessibility settings and turn it on.")
        }
        Entry("Confirm KISS PIN",pass){pass=it}
        Act(if (guardEnabled) "Turn off App Guard" else "Agree and enable",pass.isNotEmpty()){changeGuard()}
        TextButton(onClick={lock()}) { Text("Cancel") }
    }
    @Composable private fun Actions() {
        if (guardChange && launcherOpen) { GuardConsent();return }
        val guarding = guardEnabled && AppGuard.connected && !AppGuard.failed
        Text(when {
            guarding -> "App Guard on"
            guardEnabled -> "App Guard needs attention"
            else -> "KISS shortcuts"
        },style=MaterialTheme.typography.titleLarge)
        Text(when {
            guarding -> "KISS checks supported apps when they appear. A brief preview is possible."
            guardEnabled -> "Outside launches may be unprotected. Enable KISS App Guard in Android Accessibility settings."
            else -> "Only KISS shortcuts ask for a PIN. Enable App Guard after setup to cover outside launches."
        })
        Entry("KISS PIN",pass){pass=it}
        if (!launcherOpen && !File(noBackupFilesDir, "launcher.json").exists()) {
            Text("Use at least 4 characters. A longer, unique PIN is safer.")
            Entry("Confirm KISS PIN",confirm){confirm=it}
            Act("Set up shortcuts"){runAction("setup")}
        } else if (!launcherOpen) {
            Act("Unlock shortcuts",pass.isNotEmpty()){runAction("unlock")}
        } else {
            if (guardEnabled && !guarding) Act("Open Accessibility settings"){openGuardSettings()}
            TextButton(enabled=!busy,onClick={pass="";notice="";guardChange=true}) {
                Text(if (guardEnabled) "Disable App Guard" else "Enable App Guard")
            }
            Text("Enter your PIN again for each launch or change.")
            val apps = remember(showApps) { installedApps() }
            var query by remember(showApps) { mutableStateOf("") }
            Act(if(showApps)"My shortcuts" else "Select applications"){showApps=!showApps}
            if(showApps) OutlinedTextField(query,{query=it.take(100)},Modifier.fillMaxWidth(),
                enabled=!busy, singleLine=true,label={Text("Search by app name or package")})
            val matches = matchingApps(apps,if(showApps) apps.keys else rules,query)
            if(matches.isEmpty()) Text(if(showApps)"No matching applications." else "Select an application to add your first shortcut.")
            for (pkg in matches) {
                HorizontalDivider()
                Text(apps[pkg] ?: "Unavailable",style=MaterialTheme.typography.titleMedium)
                Text(pkg,style=MaterialTheme.typography.bodySmall)
                val supported = remember(pkg,guarding) { AppGuard.eligible(this@MainActivity,pkg) }
                if (!supported) Text("Shortcut only • essential system app")
                else if (pkg in rules) Text(if (guarding) "App Guard on" else "Shortcut only")
                Row {
                    if(pkg in rules) Act("Launch"){runAction("authorize",RuleRequest(pkg,Rule.LAUNCH))}
                    val edit = if (pkg in rules) Rule.REMOVE else Rule.ADD
                    TextButton(enabled=!busy && !authenticating,onClick={
                        runAction("authorize",RuleRequest(pkg,edit))
                    }){Text(if(edit==Rule.REMOVE)"Remove" else if (guarding && supported) "Protect app" else "Add shortcut")}
                }
            }
        }
    }
    @Composable private fun Files() {
        Text("Encrypted vault",style=MaterialTheme.typography.titleLarge)
        Text("Uninstall removes private copies. Back up to a local document provider. Originals and exports remain readable.")
        if (current.isEmpty()) {
            KeyIssue()
            Entry("New passphrase",pass){pass=it}
            Entry("Confirm",confirm){confirm=it}
            issued?.let { key ->
                Text("Important recovery warning",Modifier.semantics { heading() },
                    style=MaterialTheme.typography.titleLarge)
                Text("Developers cannot reset vault credentials. Losing both may permanently lock you out.")
                TextButton(onClick={reading=true}) { Text("Read full disclaimer") }
                PendingKey.labels.forEachIndexed { i,label -> Check(key,i,label) }
                Act("I understand — Create vault", key.ready("create") && validPass(pass,confirm)) {
                    if (issued === key) runAction("create")
                }
                TextButton(onClick={lock()}) { Text("Cancel") }
            }
            Act("Select retained encrypted vault"){pick("restore")}
        } else {
            Credentials()
            Act("Verify & list files"){runAction("list")}
            Act("Select file to import"){pick("import")}
            Text("Test a separate backup before uninstalling. Exports are readable. A provider may retain partial output even if you cancel.")
            Act("Choose encrypted backup destination"){pick("backup", suggested="backup.rhk")}
            names.forEachIndexed { i,name ->
                Text("Encrypted vault • $name")
                Act("Choose plaintext export destination"){pick("export",i,name)}
            }
        }
        selection?.let { selected ->
            if(selected.command=="restore") Credentials()
            Text("Destination providers may create an empty file before authentication.")
            Act("Confirm ${selected.command}"){runAction(selected.command,document=selected)}
            TextButton(onClick={lock()}) { Text("Cancel selection") }
        }
    }
    @Composable private fun Recovery() {
        Text("Changing credentials keeps the data key. Old backups keep old credentials. For a suspected leak, migrate a verified backup to a new vault on desktop. If both credentials are lost, developers cannot reset them. Keep the old file and test an external backup.")
        if(current.isNotEmpty()) {
            Credentials()
            Entry("New password",newPass){newPass=it}
            Entry("Confirm new password",confirm){confirm=it}
            Act("Replace password"){runAction("password")}
            KeyIssue()
            Act("Rotate recovery key", issued?.ready("rotate") == true){runAction("rotate")}
            if (issued != null) TextButton(onClick={lock()}) { Text("Cancel") }
        }
        Act("Start fresh or restore • preserve old vault"){choose("");page=1}
        noBackupFilesDir.listFiles()?.filter { File(it,"vault.rhk").isFile }?.forEach { file ->
            Act("Select private vault " + file.name.take(8)){choose(file.name);page=1}
        }
    }
    @Composable private fun Settings() {
        TextButton(onClick={reading=true},enabled=!busy) { Text("Security & Disclaimer") }
        Row { Switch(dark,{dark=it; prefs.edit { putBoolean("dark",dark) }});Text("Dark theme") }
        Text("Locks after two minutes or on backgrounding. Only use local document providers. Cloud providers can sync files independently.")
        OutlinedCard(Modifier.fillMaxWidth()) {
            Column(Modifier.padding(16.dp),verticalArrangement=Arrangement.spacedBy(4.dp)) {
                Text("PROJECT AUTHOR",style=MaterialTheme.typography.labelMedium,color=MaterialTheme.colorScheme.primary)
                Text("MD. Habibur Rahman Jesan",style=MaterialTheme.typography.titleMedium)
                Text("Computer science undergraduate · Aspiring AI/ML researcher",style=MaterialTheme.typography.bodyMedium)
                TextButton(enabled=!sensitive,onClick={
                    lock()
                    runCatching { startActivity(Intent(Intent.ACTION_VIEW,"https://jesan-hr.github.io/PORTFOLIO/".toUri())) }
                        .onFailure { notice="No browser available. Visit jesan-hr.github.io/PORTFOLIO/" }
                }) { Text("Open portfolio in browser") }
            }
        }
        if(current.isNotEmpty()) {
            Text("Optional biometric access to the file list. Only enroll your own biometrics. No shared PIN fallback. Keep your password.")
            Entry("Current vault password to protect",pass){pass=it}
            Act("Enroll with strong biometrics"){
                if (!LocalWork.retry.ready(SystemClock.elapsedRealtime())) return@Act
                val input=pass.toByteArray();pass=""
                val token=owner.begin()
                val dir=directory
                busy=true
                LocalWork.queue.execute {
                    val valid=runCatching {
                        staged(dir,token,byteArrayOf(),byteArrayOf()) { stage ->
                            Native.call(stage.canonicalPath,"list","",input,byteArrayOf())!=null
                        }
                    }.getOrDefault(false)
                    if (!valid || !token.live) input.fill(0)
                    runOnUiThread {
                        if (!active || !owner.finish(token)) { input.fill(0); return@runOnUiThread }
                        busy=false
                        if (!valid) {
                            input.fill(0)
                            notice="Check your vault password."
                            LocalWork.retry.failed(SystemClock.elapsedRealtime())
                        } else requestBiometrics(true,input){wrapped->
                            notice=if(wrapped!=null && runCatching{enrolled.writeBytes(wrapped)}.isSuccess)
                                "Protected. Test access now." else "Enrollment unavailable. Use your password."
                        }
                    }
                }
            }
            Act("Verify & list with biometrics"){
                val wrapped=runCatching{enrolled.readBytes()}.getOrNull()
                if(wrapped==null) notice="Enroll a password first."
                else requestBiometrics(false,wrapped){bytes->
                    if(bytes!=null){page=1;runAction("list",supplied=bytes)} else notice="Use your password or enroll again."
                }
            }
            Act("Remove biometric enrollment"){
                runCatching { bio.forget() };enrolled.delete();notice="Use your password to unlock."
            }
        }
    }
    private fun requestBiometrics(enroll: Boolean, input: ByteArray, done: (ByteArray?) -> Unit) {
        authenticating = true
        bio.request(enroll, input) { result ->
            authenticating = false
            done(result)
        }
    }
    @Composable private fun Screen() {
        val tabs=listOf("Applications","Vault","Recovery","Settings")
        val focus = LocalFocusManager.current
        Column(Modifier.safeDrawingPadding().imePadding().padding(16.dp),
            verticalArrangement = Arrangement.spacedBy(8.dp)) {
            Row(verticalAlignment=Alignment.CenterVertically) {
                Image(painterResource(R.drawable.lock), null, Modifier.size(36.dp))
                Text("RED-HARD-KISS-LOCKER", Modifier.weight(1f).padding(start=8.dp),
                    style=MaterialTheme.typography.titleSmall)
                GlassMenu(glass, sensitive) { value ->
                    if (value != glass) {
                        glass = value
                        prefs.edit { putBoolean("glass",value.enabled); putInt("opacity",value.opacity) }
                    }
                }
            }
            Surface(shape=RoundedCornerShape(16.dp),shadowElevation=4.dp) {
                Row(Modifier.fillMaxWidth().horizontalScroll(rememberScrollState())) {
                    tabs.forEachIndexed { i,label ->
                        TextButton(enabled=!busy,onClick={focus.clearFocus();lock();page=i}) {
                            Text(label, color=if (i==page) MaterialTheme.colorScheme.primary
                                else MaterialTheme.colorScheme.onSurface)
                        }
                    }
                }
            }
            val scroll = key(page,reading,guardChange) { rememberScrollState() }
            Column(Modifier.fillMaxWidth().weight(1f).verticalScroll(scroll),
                verticalArrangement=Arrangement.spacedBy(10.dp)) {
                Row(verticalAlignment=Alignment.CenterVertically) {
                    Text(tabs[page],Modifier.weight(1f),style=MaterialTheme.typography.headlineSmall)
                    FilledTonalButton(onClick={focus.clearFocus();lock()}){Text("Lock now")}
                }
                if (notice.isNotEmpty()) Text(notice,style=MaterialTheme.typography.bodySmall)
                reviewedChange?.let { message ->
                    Text(message)
                    TextButton(enabled=!busy,onClick={
                        VaultCommit(directory).acknowledge()
                        reviewedChange=null
                    }) { Text("I reviewed this change") }
                }
                if (incomplete) {
                    Text("A provider may retain partial output. In Files, inspect and remove only the new document you just created. Keep the original. Retry with a fresh destination.")
                    TextButton(enabled=!busy, onClick={if(warning.delete() || !warning.exists()) incomplete=false}) {
                        Text("I reviewed the new document")
                    }
                }
                Surface(shape=RoundedCornerShape(18.dp),
                    color=MaterialTheme.colorScheme.surface.copy(alpha=if (sensitive || !glass.enabled) 1f
                        else 0.82f + 0.18f * glass.alpha(false)),
                    border=BorderStroke(1.dp,MaterialTheme.colorScheme.onSurface.copy(alpha=0.14f))) {
                    Column(Modifier.fillMaxWidth().padding(16.dp),
                        verticalArrangement=Arrangement.spacedBy(12.dp)) {
                        if (reading) Disclaimer() else when(page) { 0->Actions();1->Files();2->Recovery();else->Settings() }
                    }
                }
            }
        }
    }
}
