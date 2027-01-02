package org.rhk.locker

import android.content.Context
import android.content.Intent
import android.os.Bundle
import android.os.SystemClock
import android.view.WindowManager
import androidx.activity.ComponentActivity
import androidx.activity.compose.BackHandler
import androidx.activity.compose.setContent
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.input.PasswordVisualTransformation
import androidx.compose.ui.unit.dp
import androidx.lifecycle.Lifecycle

// Use the same launcher profile, retry limit and serialized JNI path as shortcuts.
internal fun verifyGuardPin(context: Context, pin: String, owner: Owner, done: (Boolean) -> Unit) {
    val ticket = owner.begin()
    val secret = pin.toByteArray()
    val root = context.noBackupFilesDir
    LocalWork.queue.execute {
        val ok = runCatching {
            staged(root,ticket,secret,byteArrayOf()) { stage ->
                val now = SystemClock.elapsedRealtime()
                if (!LocalWork.retry.ready(now)) false
                else (Native.call(stage.canonicalPath,"authorize","",secret,byteArrayOf()) == "OK")
                    .also { if (!it) LocalWork.retry.failed(SystemClock.elapsedRealtime()) }
            }
        }.getOrDefault(false)
        context.mainExecutor.execute { if (owner.finish(ticket)) done(ok) }
    }
}

// The gate owns a separate task so finishing after approval returns to the exact
// window the user opened, including an activity reached from a link.
class GuardActivity : ComponentActivity() {
    private val owner = Owner(SystemClock::elapsedRealtime)
    private var request by mutableStateOf<GuardState.Challenge?>(null)
    private var pin by mutableStateOf("")
    private var working by mutableStateOf(false)
    private var error by mutableStateOf(false)

    override fun onCreate(state: Bundle?) {
        super.onCreate(state)
        window.addFlags(WindowManager.LayoutParams.FLAG_SECURE)
        bindRequest()
        setContent {
            BackHandler { leave() }
            MaterialTheme(colorScheme=darkColorScheme(primary=Color(0xffff8097),
                background=Color(0xff16171d),surface=Color(0xff22232a))) {
                Surface(Modifier.fillMaxSize(),color=MaterialTheme.colorScheme.background) {
                    Box(Modifier.safeDrawingPadding().imePadding().padding(20.dp),
                        contentAlignment=Alignment.Center) {
                        Column(Modifier.widthIn(max=420.dp).verticalScroll(rememberScrollState()),
                            verticalArrangement=Arrangement.spacedBy(14.dp)) {
                            Icon(painterResource(R.drawable.lock),null,Modifier.size(48.dp),
                                tint=MaterialTheme.colorScheme.primary)
                            Text("KISS App Guard",style=MaterialTheme.typography.titleLarge)
                            Text(request?.pkg.orEmpty())
                            Text("Enter your KISS PIN to continue.")
                            OutlinedTextField(pin,{pin=it},Modifier.fillMaxWidth(),singleLine=true,
                                enabled=!working,label={Text("KISS PIN")},
                                keyboardOptions=KeyboardOptions(keyboardType=KeyboardType.Password),
                                visualTransformation=PasswordVisualTransformation())
                            if (error) Text("Could not unlock. Wait a moment and check your KISS PIN.",
                                color=MaterialTheme.colorScheme.error)
                            Button(onClick={unlock()},enabled=!working && pin.isNotEmpty(),
                                modifier=Modifier.fillMaxWidth(),
                                colors=ButtonDefaults.buttonColors(containerColor=Color(0xffca1d3e),
                                    contentColor=Color.White)) { Text(if (working) "Checking…" else "Unlock app") }
                            TextButton(onClick={leave()}) { Text("Cancel and go home") }
                        }
                    }
                }
            }
        }
    }
    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        bindRequest()
    }

    private fun bindRequest() {
        clear()
        request = AppGuard.state.pending
        AppGuard.state.present(request)
        if (request == null) finishAndRemoveTask()
    }

    private fun clear() {
        owner.invalidate()
        pin = ""
        working = false
        error = false
    }

    private fun unlock() {
        val target = request ?: return
        if (working || pin.isEmpty() || !hasWindowFocus()) return
        working = true
        verifyGuardPin(this,pin,owner) { ok ->
            working = false
            if (!lifecycle.currentState.isAtLeast(Lifecycle.State.RESUMED) || !hasWindowFocus()) {
                return@verifyGuardPin
            }
            if (AppGuard.state.approve(target,ok,AppGuard.selected(this,target.pkg))) {
                request = null
                finishAndRemoveTask()
            } else if (target !== AppGuard.state.pending) leave()
            else error = true
        }
        pin = ""
    }

    private fun leave() {
        clear()
        request?.let(AppGuard.state::cancel)
        request = null
        startActivity(Intent(Intent.ACTION_MAIN).addCategory(Intent.CATEGORY_HOME)
            .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK))
        finishAndRemoveTask()
    }
    override fun onPause() {
        clear()
        super.onPause()
    }
    override fun onStop() {
        super.onStop()
        if (!isChangingConfigurations && !isFinishing) {
            request?.let(AppGuard.state::cancel)
            finishAndRemoveTask()
        }
    }
}
