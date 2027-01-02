# Android signing and validation

Gradle emits an unsigned release APK and bundle. The separate local 0.1.1 test APK is signed with the existing release certificate. The debug APK uses a development certificate. Only the maintainer can authorize a production identity. Keep the key and credentials outside the repository, chat, build scripts, shell history and logs. Keep two encrypted offline backups in separate controlled locations and test restoring them. Retain the certificate fingerprint and the signing identity for future updates.

Use a trusted offline terminal with tracing disabled. Supply the path to an existing, approved keystore at the prompt and select the intended alias. Use the interactive prompts from [apksigner](https://developer.android.com/tools/apksigner) for credentials. Never pass them as command arguments. Start from the verified, aligned, unsigned candidate.

~~~bash
set -eu
umask 077
bt="$ANDROID_HOME/build-tools/35.0.0"
infile=android/app/build/outputs/apk/release/app-release-unsigned.apk
outdir=$(mktemp -d)
read -r -p 'Approved keystore path: ' ks
read -r -p 'Approved key alias: ' alias
apk="$outdir/RED-HARD-KISS-LOCKER-release.apk"
"$bt/zipalign" -c -P 16 -v 4 "$infile"
"$bt/apksigner" sign --ks "$ks" --ks-key-alias "$alias" --out "$apk" "$infile"
"$bt/apksigner" verify --verbose --print-certs "$apk"
"$bt/zipalign" -c -P 16 -v 4 "$apk"
"$bt/aapt" dump badging "$apk"
"$bt/aapt" dump permissions "$apk"
sha256sum "$apk"
~~~

Compare the certificate SHA-256 to the independently recorded owner fingerprint. Record only the public fingerprint. Recheck org.rhk.locker, code 2, version 0.1.1, min API 30, no debuggable flag, no network permission, expected biometric and private receiver permissions, both JNI libraries and their hashes against the release inputs. Never modify an APK after signing. A different debug certificate cannot upgrade in place.

Use an explicitly authorized disposable device or a fully booted emulator. Check the device identity before installation. Test launch, unauthorized and authorized rule edits, all acknowledgements including cancellation, font scaling, TalkBack, provider interruption and locking during export. Compare the recovered synthetic file byte for byte. Verify a separate external encrypted backup and its matching recovery key before uninstalling. Reinstall, restore to fresh storage and compare again. Check biometric cancellation and invalidation on supported hardware.

Check [App Guard](ANDROID-GUARD.md) on a real device, including Accessibility consent, launcher and notification entry, cancellation, app switching and emergency access. Only after these gates pass, review notices, update the allowlist, docs and tests together, rebuild the bundle and compute new hashes. Never replace a published asset in place. Retain the AAB for a separate store process.
