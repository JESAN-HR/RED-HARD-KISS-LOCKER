package org.rhk.locker

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.setValue

// One issuance, never stored in preferences, saved state, or a data-class string.
internal class PendingKey(val value: String, private val creating: Boolean) {
    private var answers by mutableIntStateOf(0)
    private var consumed = false

    fun checked(index: Int) = answers and (1 shl index) != 0
    fun toggle(index: Int) {
        require(index in labels.indices)
        if (!consumed) answers = answers xor (1 shl index)
    }
    fun ready(command: String) = !consumed && value.isNotBlank() && when (command) {
        "create" -> creating && answers == 15
        "rotate" -> !creating && checked(1)
        else -> false
    }
    fun take(command: String): ByteArray? {
        if (!ready(command)) return null
        consumed = true
        answers = 0
        return value.toByteArray()
    }

    companion object {
        val labels = listOf(
            "I understand this is an experimental alpha and I am using disposable test files.",
            "I saved this vault’s recovery key separately. I understand the developers cannot recover my files if I lose both credentials.",
            "I understand that clearing storage or uninstalling can delete local data. I am responsible for keeping and testing a separate backup.",
            "I understand the software is provided without warranty to the extent allowed by law, and I accept the risks of using it."
        )
    }
}
