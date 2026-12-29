package org.rhk.locker

import android.app.Activity
import android.hardware.biometrics.BiometricManager.Authenticators.BIOMETRIC_STRONG
import android.hardware.biometrics.BiometricPrompt
import android.os.CancellationSignal
import android.security.keystore.KeyGenParameterSpec
import android.security.keystore.KeyProperties
import java.security.KeyStore
import javax.crypto.Cipher
import javax.crypto.KeyGenerator
import javax.crypto.SecretKey
import javax.crypto.spec.GCMParameterSpec

/** One authenticated Keystore operation per use. Never allow device PIN fallback. */
internal class Biometrics(private val activity: Activity, private val vault: () -> String) {
    private val alias get() = "rhk.v1.password." + vault()
    private val store get() = KeyStore.getInstance("AndroidKeyStore").apply { load(null) }
    private var active: CancellationSignal? = null
    private var pendingInput: ByteArray? = null
    fun cancel() {
        val previous = active
        active = null
        pendingInput?.fill(0)
        pendingInput = null
        previous?.cancel()
    }
    fun forget() { cancel(); store.deleteEntry(alias) }

    fun request(enroll: Boolean, bytes: ByteArray, done: (ByteArray?) -> Unit) {
        cancel()
        val signal = CancellationSignal()
        active = signal
        pendingInput = bytes
        var finished = false
        fun finish(result: ByteArray?) {
            if (finished) return
            finished = true
            bytes.fill(0)
            if (active === signal) { active = null; pendingInput = null; done(result) } else result?.fill(0)
        }
        runCatching {
            val cipher = Cipher.getInstance("AES/GCM/NoPadding")
            if (enroll) {
                val gen = KeyGenerator.getInstance(KeyProperties.KEY_ALGORITHM_AES, "AndroidKeyStore")
                gen.init(KeyGenParameterSpec.Builder(alias, KeyProperties.PURPOSE_ENCRYPT or KeyProperties.PURPOSE_DECRYPT)
                    .setKeySize(256).setBlockModes(KeyProperties.BLOCK_MODE_GCM)
                    .setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE)
                    .setUserAuthenticationRequired(true)
                    .setUserAuthenticationParameters(0,KeyProperties.AUTH_BIOMETRIC_STRONG)
                    .setInvalidatedByBiometricEnrollment(true).build())
                cipher.init(Cipher.ENCRYPT_MODE,gen.generateKey())
            } else {
                val key = store.getKey(alias,null) as SecretKey
                cipher.init(Cipher.DECRYPT_MODE,key,GCMParameterSpec(128,bytes,0,12))
            }
            BiometricPrompt.Builder(activity)
                .setTitle(if (enroll) "Protect this password on this device" else "Unlock vault for one action")
                .setAllowedAuthenticators(BIOMETRIC_STRONG)
                .setNegativeButton("Cancel",activity.mainExecutor) { _, _ -> finish(null) }
                .build().authenticate(BiometricPrompt.CryptoObject(cipher),signal,activity.mainExecutor,
                    object: BiometricPrompt.AuthenticationCallback() {
                        override fun onAuthenticationError(code: Int, message: CharSequence) = finish(null)
                        override fun onAuthenticationSucceeded(result: BiometricPrompt.AuthenticationResult) {
                            finish(runCatching {
                                val c = checkNotNull(result.cryptoObject?.cipher)
                                if (enroll) c.iv + c.doFinal(bytes) else c.doFinal(bytes,12,bytes.size-12)
                            }.getOrNull())
                        }
                    })
        }.onFailure { finish(null) }
    }
}
