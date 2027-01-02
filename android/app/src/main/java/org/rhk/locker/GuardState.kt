package org.rhk.locker

// Main-thread only. Every approval is bound to one foreground visit. No history
// or secrets are retained, and the challenge identity never comes from an intent.
internal class GuardState {
    class Challenge(val pkg: String)
    private var presented: Challenge? = null
    fun present(request: Challenge?) {
        presented = request?.takeIf { it === pending }
    }
    private var approved: String? = null
    private var arriving: String? = null
    private var until = 0L
    var pending: Challenge? = null
        private set

    fun reset() {
        presented = null
        pending = null
        approved = null
        arriving = null
    }

    fun launching(pkg: String, now: Long) {
        reset()
        arriving = pkg
        until = now + 5000
    }

    fun foreground(pkg: String, selected: Boolean, now: Long): Challenge? {
        // Input methods and other transient windows emit state events while the
        // private gate is still in front. Its own stop handler cancels on exit.
        if (!selected && presented != null && presented === pending) return null
        if (selected && (approved == pkg || (arriving == pkg && now < until))) {
            arriving = null
            approved = pkg
            return null
        }
        if (selected && pending?.pkg == pkg) return null
        reset()
        return if (selected) Challenge(pkg).also { pending = it } else null
    }

    fun approve(request: Challenge, authenticated: Boolean, stillSelected: Boolean): Boolean {
        if (!authenticated || !stillSelected || pending !== request) {
            return false
        }
        reset()
        approved = request.pkg
        return true
    }

    fun cancel(request: Challenge) {
        if (request === pending) reset()
    }
}

internal fun safeTarget(pkg: String, self: String, home: String?, dialer: String?, keyboard: String?): Boolean =
    pkg.isNotBlank() && pkg != self && pkg != home && pkg != dialer && pkg != keyboard &&
        pkg !in setOf("android", "com.android.systemui", "com.android.settings",
            "com.android.phone", "com.android.server.telecom", "com.android.dialer",
            "com.google.android.dialer", "com.android.emergency", "com.android.incallui",
            "com.android.permissioncontroller", "com.google.android.permissioncontroller",
            "com.android.packageinstaller", "com.google.android.packageinstaller",
            "com.android.documentsui", "com.google.android.documentsui",
            "com.android.intentresolver", "com.android.settings.intelligence")
