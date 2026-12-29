package org.rhk.locker

internal object Native {
    init { System.loadLibrary("locker_android") }
    external fun call(root: String, command: String, argument: String, secret: ByteArray, other: ByteArray): String?
}

internal fun validPass(value: String, confirmation: String): Boolean =
    value == confirmation && value.toByteArray().let { bytes -> try { bytes.size in 12..1024 } finally { bytes.fill(0) } }

internal fun operation(command: String, recovery: Boolean): String =
    if (recovery && command in setOf("restore","list","import","export","backup","password","rotate")) "recover/$command" else command
