package org.rhk.locker

internal object Native {
    init { System.loadLibrary("locker_android") }
    external fun call(root: String, command: String, argument: String, secret: ByteArray, other: ByteArray): String?
}

internal fun validPass(value: String, confirmation: String): Boolean =
    value == confirmation && value.toByteArray().let { bytes -> try { bytes.size in 12..1024 } finally { bytes.fill(0) } }

internal fun validLauncherPin(value: String, confirmation: String): Boolean {
    val trimmed = value.trim()
    return value == confirmation && trimmed.codePointCount(0, trimmed.length) >= 4 &&
        value.toByteArray().let { bytes -> try { bytes.size <= 1024 } finally { bytes.fill(0) } }
}

internal fun matchingApps(apps: Map<String,String>, packages: Set<String>, query: String): List<String> {
    val term = query.trim()
    return packages.filter { it.contains(term,true) || apps[it]?.contains(term,true) == true }
        .sortedWith(compareBy({ apps[it]?.lowercase() ?: it }, { it }))
}

internal fun operation(command: String, recovery: Boolean): String =
    if (command == "unlock") "authorize" else if (recovery && command in setOf("restore","list","import","export","backup","password","rotate")) "recover/$command" else command
