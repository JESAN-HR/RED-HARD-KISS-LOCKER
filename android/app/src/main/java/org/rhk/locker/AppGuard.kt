package org.rhk.locker

import android.accessibilityservice.AccessibilityService
import android.app.KeyguardManager
import android.content.BroadcastReceiver
import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.content.IntentFilter
import android.os.PowerManager
import android.os.SystemClock
import android.provider.Settings
import android.telecom.TelecomManager
import android.view.accessibility.AccessibilityEvent
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.core.content.ContextCompat

internal object AppGuard {
    val state = GuardState()
    var connected by mutableStateOf(false)
    var failed by mutableStateOf(false)
    const val CONSENT = "app_guard_consent_v1"

    fun eligible(context: Context, pkg: String): Boolean {
        val home = Intent(Intent.ACTION_MAIN).addCategory(Intent.CATEGORY_HOME)
            .resolveActivity(context.packageManager)?.packageName
        val dialer = context.getSystemService(TelecomManager::class.java)?.defaultDialerPackage
        val ime = Settings.Secure.getString(context.contentResolver, Settings.Secure.DEFAULT_INPUT_METHOD)
            ?.let(ComponentName::unflattenFromString)?.packageName
        return safeTarget(pkg,context.packageName,home,dialer,ime)
    }

    fun selected(context: Context, pkg: String): Boolean {
        val prefs = context.getSharedPreferences("local",Context.MODE_PRIVATE)
        return connected && prefs.getBoolean(CONSENT,false) &&
            prefs.getStringSet("apps",null)?.contains(pkg) == true && eligible(context,pkg)
    }
}

class GuardService : AccessibilityService() {
    private var listening = false
    private val screenOff = object : BroadcastReceiver() {
        override fun onReceive(context: Context, intent: Intent) {
            if (intent.action == Intent.ACTION_SCREEN_OFF) AppGuard.state.reset()
        }
    }

    override fun onServiceConnected() {
        super.onServiceConnected()
        AppGuard.state.reset()
        if (!listening) {
            ContextCompat.registerReceiver(this,screenOff,IntentFilter(Intent.ACTION_SCREEN_OFF),
                ContextCompat.RECEIVER_NOT_EXPORTED)
            listening = true
        }
        AppGuard.failed = false
        AppGuard.connected = true
    }

    override fun onAccessibilityEvent(event: AccessibilityEvent) {
        if (event.eventType != AccessibilityEvent.TYPE_WINDOW_STATE_CHANGED) return
        if (!getSharedPreferences("local",MODE_PRIVATE).getBoolean(AppGuard.CONSENT,false)) return
        // Do not request window contents, view trees, typed text or gesture access.
        val pkg = event.packageName?.toString() ?: return
        val state = AppGuard.state
        if (pkg == packageName && state.pending != null) return
        if (!getSystemService(PowerManager::class.java).isInteractive ||
            getSystemService(KeyguardManager::class.java).isKeyguardLocked) {
            state.reset()
            return
        }
        val request = state.foreground(pkg,AppGuard.selected(this,pkg),SystemClock.elapsedRealtime()) ?: return
        runCatching {
            startActivity(Intent(this,GuardActivity::class.java).apply {
                addFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_NO_ANIMATION or
                    Intent.FLAG_ACTIVITY_EXCLUDE_FROM_RECENTS)
            })
        }.onFailure {
            state.cancel(request)
            AppGuard.failed = true
        }
    }

    // Android interrupts spoken/haptic feedback on user input. We emit neither.
    override fun onInterrupt() = Unit

    private fun disconnect() {
        AppGuard.connected = false
        AppGuard.state.reset()
        if (listening) unregisterReceiver(screenOff)
        listening = false
    }
    override fun onUnbind(intent: Intent): Boolean {
        disconnect()
        return super.onUnbind(intent)
    }
    override fun onDestroy() {
        disconnect()
        super.onDestroy()
    }
}
