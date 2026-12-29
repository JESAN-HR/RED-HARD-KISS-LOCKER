package org.rhk.locker

import android.content.Intent
import android.net.Uri
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import android.provider.OpenableColumns
import android.view.WindowManager
import androidx.activity.ComponentActivity
import androidx.core.content.edit
import androidx.activity.compose.setContent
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
import java.io.InputStream
import java.security.MessageDigest
import java.util.UUID
import java.util.concurrent.Executors
import org.json.JSONArray

class MainActivity : ComponentActivity() {
    private val prefs by lazy { getSharedPreferences("local", MODE_PRIVATE) }
    private val bio by lazy { Biometrics(this) { current } }
    private val worker = Executors.newSingleThreadExecutor()
    private val timer = Handler(Looper.getMainLooper())
    private val expiry = Runnable { lock() }
    private var generation = 0
    private var active = false
    private var nextTry = 0L
    private var page by mutableIntStateOf(0)
    private var dark by mutableStateOf(true)
    private var glass by mutableStateOf(Glass())
    private var focusedEntry by mutableStateOf<Any?>(null)
    private var authenticating by mutableStateOf(false)
    private val sensitive get() = focusedEntry != null || busy || authenticating ||
        pass.isNotEmpty() || confirm.isNotEmpty() || newPass.isNotEmpty() || recovery.isNotEmpty()
    private var notice by mutableStateOf("")
    private var busy by mutableStateOf(false)
    private var pass by mutableStateOf("")
    private var confirm by mutableStateOf("")
    private var newPass by mutableStateOf("")
    private var recovery by mutableStateOf("")
    private var saved by mutableStateOf(false)
    private var useKey by mutableStateOf(false)
    private var names by mutableStateOf(listOf<String>())
    private var rules by mutableStateOf(setOf<String>())
    private var current by mutableStateOf("")
    private var selected by mutableStateOf<Uri?>(null)
    private var pending by mutableStateOf("")
    private var index = 0
    private var showApps by mutableStateOf(false)
    private val available by lazy {
        packageManager.queryIntentActivities(Intent(Intent.ACTION_MAIN).addCategory(Intent.CATEGORY_LAUNCHER),0)
            .map { it.activityInfo.packageName }.filter { it != packageName }.distinct().sorted()
    }
    private val source = registerForActivityResult(OpenDocument()) { selected = it }
    private val destination = registerForActivityResult(CreateDocument("application/octet-stream")) { selected = it }
    private val directory get() = File(noBackupFilesDir,current)
    private val enrolled get() = File(directory,"wrapped")

    override fun onCreate(state: Bundle?) {
        super.onCreate(state)
        window.addFlags(WindowManager.LayoutParams.FLAG_SECURE)
        dark = prefs.getBoolean("dark",true)
        glass = Glass(prefs.getBoolean("glass",true), prefs.getInt("opacity",85).coerceIn(20,100))
        current = prefs.getString("current","") ?: ""
        rules = prefs.getStringSet("apps",emptySet())?.toSet().orEmpty()
        noBackupFilesDir.listFiles()?.filter { it.isDirectory }?.forEach {
            File(it,"incoming").delete()
            File(it,"outgoing").delete()
        }
        setContent {
            val colors = if (dark) darkColorScheme(primary=Color(0xffff8097),
                surface=Color(0xff22232a), background=Color(0xff16171d))
                else lightColorScheme(primary=Color(0xffb81a39),background=Color(0xfff9f8f4))
            MaterialTheme(colorScheme=colors) {
                val tones = if (dark) listOf(Color(0xff682039), Color(0xff191a20), Color(0xff39354b))
                    else listOf(Color(0xffffc1ce), Color(0xfff8f7f5), Color(0xffc7c5e4))
                Box(Modifier.fillMaxSize().background(Brush.linearGradient(tones))
                    .background(colors.background.copy(alpha=glass.alpha(sensitive)))) { Screen() }
            }
        }
    }
    override fun onStart() { super.onStart(); active = true; onUserInteraction() }
    override fun onUserInteraction() {
        super.onUserInteraction()
        timer.removeCallbacks(expiry)
        timer.postDelayed(expiry,120_000)
    }
    override fun onStop() { active = false; lock(); super.onStop() }
    override fun onDestroy() { timer.removeCallbacks(expiry); worker.shutdown(); super.onDestroy() }
    private fun lock() {
        generation++
        bio.cancel()
        authenticating=false
        pass=""; confirm=""; newPass=""; recovery=""; saved=false; names=emptyList()
        selected=null; notice="Locked. Authenticate for each action."
    }
    private fun choose(id: String) {
        lock()
        current=id
        prefs.edit { putString("current",id) }
    }
    private fun digest(input: InputStream): ByteArray = input.use {
        val hash = MessageDigest.getInstance("SHA-256")
        val buf=ByteArray(65536)
        while (true) {
            val n=it.read(buf)
            if (n<0) break
            hash.update(buf,0,n)
        }
        buf.fill(0)
        hash.digest()
    }
    private fun transfer(file: File, uri: Uri) {
        checkNotNull(contentResolver.openOutputStream(uri,"wt")).use { out ->
            file.inputStream().use { it.copyTo(out) }
        }
        check(digest(file.inputStream()).contentEquals(digest(checkNotNull(contentResolver.openInputStream(uri)))))
    }

    private fun runAction(cmd: String, arg: String="", supplied: ByteArray?=null) {
        if (!active || busy || android.os.SystemClock.elapsedRealtime()<nextTry) {
            supplied?.fill(0); notice="Please wait before retrying."; return
        }
        if ((cmd=="create" || cmd=="setup") && !validPass(pass,confirm) ||
            cmd=="password" && !validPass(newPass,confirm) ||
            (cmd=="create" || cmd=="rotate") && (!saved || recovery.isEmpty())) {
            notice="Confirm a 12+ byte passphrase and save any new recovery key."; return
        }
        val token=generation
        val uri=selected
        val folder=when(cmd) {
            "create","restore" -> File(noBackupFilesDir,UUID.randomUUID().toString())
            "setup","authorize","issue" -> noBackupFilesDir
            else -> directory
        }
        val op=operation(cmd,useKey && supplied==null)
        val input=supplied ?: pass.toByteArray()
        val other=when(cmd) { "password"->newPass; "create","rotate"->recovery; else->"" }.toByteArray()
        val item=index
        pass=""; confirm=""; newPass=""; busy=true; notice="Working locally…"
        worker.execute {
            val incoming=File(folder,"incoming")
            val outgoing=File(folder,"outgoing")
            val result=runCatching {
                folder.mkdirs()
                var argument=arg
                if(cmd=="import" || cmd=="restore") {
                    checkNotNull(uri)
                    if(cmd=="import") {
                        argument=contentResolver.query(uri,arrayOf(OpenableColumns.DISPLAY_NAME),null,null,null)?.use {
                            check(it.moveToFirst()); it.getString(0)
                        } ?: error("name")
                    }
                    check(incoming.createNewFile())
                    checkNotNull(contentResolver.openInputStream(uri)).use { stream ->
                        incoming.outputStream().use { stream.copyTo(it) }
                    }
                }
                if(cmd=="export") argument=item.toString()
                val response=checkNotNull(Native.call(folder.canonicalPath,op,argument,input,other))
                if(cmd=="backup" || cmd=="export") transfer(outgoing,checkNotNull(uri))
                response
            }
            input.fill(0); other.fill(0)
            incoming.delete(); outgoing.delete()
            runOnUiThread {
                busy=false
                if (!active || token!=generation) return@runOnUiThread
                result.onFailure {
                    nextTry=android.os.SystemClock.elapsedRealtime()+1500
                    notice="Action failed. Check credentials, selection and space. A provider may retain an incomplete copy."
                }.onSuccess { response ->
                    selected=null
                    notice="Complete. Vault locked."
                    when(cmd) {
                        "issue" -> { recovery=response; saved=false; notice="Save this key separately." }
                        "create","restore" -> { choose(folder.name); page=1; notice="Private copy ready. Save an external encrypted backup." }
                        "list" -> { val list=JSONArray(response); names=List(list.length()) { list.getString(it) } }
                        "authorize" -> {
                            if (rules.contains(arg)) runCatching {
                                startActivity(checkNotNull(packageManager.getLaunchIntentForPackage(arg)))
                            }.onFailure { notice="Application unavailable." }
                        }
                        "password" -> { runCatching { bio.forget() }; enrolled.delete() }
                        "rotate" -> { recovery=""; saved=false }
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
        },singleLine=true,
            colors=OutlinedTextFieldDefaults.colors(focusedContainerColor=fill,unfocusedContainerColor=fill),
            label={ Text(title) },visualTransformation=PasswordVisualTransformation())
    }
    @Composable private fun Act(label:String,action:()->Unit) {
        Button(onClick=action,enabled=!busy) { Text(label) }
    }
    @Composable private fun KeyIssue() {
        if (recovery.isEmpty()) Act("Generate offline key") { runAction("issue") }
        else {
            Text("Anyone with this key can read your vault. Store it separately. Leaving this screen clears it.")
            SelectionContainer { Text(recovery) }
            Row { Checkbox(saved,{saved=it}); Text("I saved the key separately.") }
        }
    }
    @Composable private fun Credentials() {
        Row { Checkbox(useKey,{useKey=it;pass=""}); Text("Use offline recovery key") }
        Entry(if(useKey) "Recovery key" else "Vault passphrase",pass){pass=it}
    }
    @Composable private fun Actions() {
        Text("Launcher lock",style=MaterialTheme.typography.titleLarge)
        Text("Direct launch bypasses these rules. Existing sessions, notifications and data stay accessible.")
        Entry("Separate launcher passphrase",pass){pass=it}
        if(!File(noBackupFilesDir,"launcher.json").exists()){
            Entry("Confirm launcher passphrase",confirm){confirm=it}
            Act("Set up launcher"){runAction("setup")}
        } else {
            Act(if(showApps)"Show rules" else "Select applications"){showApps=!showApps}
            for (pkg in if(showApps) available else rules.sorted()) {
                Text(pkg)
                Row {
                    if(pkg in rules) Act("Launch"){runAction("authorize",pkg)}
                    TextButton(onClick={
                        rules=if(pkg in rules) rules-pkg else rules+pkg
                        prefs.edit { putStringSet("apps",rules) }
                    }){Text(if(pkg in rules)"Remove" else "Add launcher lock")}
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
            Act("Create private vault"){runAction("create")}
            Act("Select retained encrypted vault"){pending="restore";source.launch(arrayOf("*/*"))}
        } else {
            Credentials()
            Act("Verify & list files"){runAction("list")}
            Act("Select file to import"){pending="import";source.launch(arrayOf("*/*"))}
            Act("Choose encrypted backup destination"){pending="backup";destination.launch("backup.rhk")}
            names.forEachIndexed { i,name ->
                Text("Encrypted vault • $name")
                Act("Choose plaintext export destination"){index=i;pending="export";destination.launch(name)}
            }
        }
        if(selected!=null) {
            if(pending=="restore") Credentials()
            Text("Destination providers may create an empty file before authentication.")
            Act("Confirm $pending"){runAction(pending)}
        }
    }
    @Composable private fun Recovery() {
        Text("A valid key can replace a forgotten password. Old backups keep old credentials. Without either method the old vault cannot be unlocked.")
        if(current.isNotEmpty()) {
            Credentials()
            Entry("New password",newPass){newPass=it}
            Entry("Confirm new password",confirm){confirm=it}
            Act("Replace password"){runAction("password")}
            KeyIssue()
            Act("Rotate recovery key"){runAction("rotate")}
        }
        Act("Start fresh or restore • preserve old vault"){choose("");page=1}
        noBackupFilesDir.listFiles()?.filter { File(it,"vault.rhk").isFile }?.forEach { file ->
            Act("Select private vault " + file.name.take(8)){choose(file.name);page=1}
        }
    }
    @Composable private fun Settings() {
        Row { Switch(dark,{dark=it; prefs.edit { putBoolean("dark",dark) }});Text("Dark theme") }
        Text("Locks after two minutes or on backgrounding. Only use local document providers. Cloud providers can sync files independently.")
        if(current.isNotEmpty()) {
            Text("Optional biometric access to the file list. Only enroll your own biometrics. No shared PIN fallback. Keep your password.")
            Entry("Current vault password to protect",pass){pass=it}
            Act("Enroll with strong biometrics"){
                val input=pass.toByteArray();pass=""
                val token=generation
                val dir=directory
                busy=true
                worker.execute {
                    val valid=runCatching {
                        Native.call(dir.canonicalPath,"list","",input,byteArrayOf())!=null
                    }.getOrDefault(false)
                    runOnUiThread {
                        busy=false
                        if (!active || token!=generation || !valid) {
                            input.fill(0)
                            notice="Check your vault password."
                            nextTry=android.os.SystemClock.elapsedRealtime()+1500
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
            Column(Modifier.fillMaxWidth().weight(1f).verticalScroll(rememberScrollState()),
                verticalArrangement=Arrangement.spacedBy(10.dp)) {
                Row(verticalAlignment=Alignment.CenterVertically) {
                    Text(tabs[page],Modifier.weight(1f),style=MaterialTheme.typography.headlineSmall)
                    FilledTonalButton(onClick={focus.clearFocus();lock()}){Text("Lock now")}
                }
                if (notice.isNotEmpty()) Text(notice,style=MaterialTheme.typography.bodySmall)
                Surface(shape=RoundedCornerShape(18.dp),
                    color=MaterialTheme.colorScheme.surface.copy(alpha=if (sensitive || !glass.enabled) 1f
                        else 0.82f + 0.18f * glass.alpha(false)),
                    border=BorderStroke(1.dp,MaterialTheme.colorScheme.onSurface.copy(alpha=0.14f))) {
                    Column(Modifier.fillMaxWidth().padding(16.dp),
                        verticalArrangement=Arrangement.spacedBy(12.dp)) {
                        when(page) { 0->Actions();1->Files();2->Recovery();else->Settings() }
                    }
                }
            }
        }
    }
}
