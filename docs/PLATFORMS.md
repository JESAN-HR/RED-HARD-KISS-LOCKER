# Platform notes and primary references

## Build environment and offline preparation

The local build ran on Ubuntu 26.04.1 LTS x86-64, Linux 7.0.0-38-generic, eight logical CPUs, about 7 GiB RAM. Local tools were Rust 1.101.0, Cargo 1.101.0, GCC 15.2.0, OpenJDK 17.0.20.1, Gradle 8.11.1, Android Gradle Plugin 8.9.3, Kotlin 2.2.10, Android SDK 35, Build Tools 35.0.0, NDK r27c and MinGW-w64 GCC 13.2. No production signing keys or hosted CI were used. CI files are for optional manual dispatch.

With a normal stable Rust installation, add Clippy and rustfmt and install a C linker. On Ubuntu use the distribution's build-essential, libgl1, X11 or Wayland and xdg-desktop-portal with a matching desktop backend. Use `cargo fetch --locked` once with build-time network access. Then run `scripts/check.sh` entirely from cache. For the local ignored SDK installation, use `. scripts/env.sh` from the repository root before direct Cargo commands. `cargo build --offline --release --locked --workspace` builds the Rust GUI, CLI and host JNI test library. No TypeScript compiler or node runtime is needed. `scripts/build-linux.sh` creates a portable tarball using Python 3.12+. Run `scripts/test-ui.sh` with Xvfb, xauth, xdotool, Python Pillow and pexpect. For offline syscall observation use `strace -f -e trace=network target/release/rhk demo`. No real app or policy should be changed in any test.

For Android install JDK 17, the SDK packages above and platform-tools. Set ANDROID_HOME and ANDROID_NDK_HOME, then run the following on a Linux x86-64 build host. The first Gradle run populates plugin, distribution, test and lint caches. Keep those caches, SDKs and rustup targets for disconnected builds.

```sh
rustup target add aarch64-linux-android x86_64-linux-android
cargo fetch --locked
scripts/android-native.sh
(cd android && ./gradlew --no-daemon :app:testDebugUnitTest :app:lintDebug :app:assembleDebug)
scripts/build-android.sh
scripts/verify-apk.sh
```

The local evidence used an installed Gradle 8.11.1 with an existing read-only cache plus a writable project cache. Only Gradle loopback worker sockets were required for the final --offline run. The wrapper targets the same version. The Android build refuses to package missing JNI libraries. See Google's [16 KB page size guide](https://developer.android.com/guide/practices/page-sizes) and [SDK manager](https://developer.android.com/tools/sdkmanager).

## Linux

The native GUI uses [eframe 0.32.3](https://docs.rs/eframe/0.32.3/eframe/) and [rfd 0.15.4](https://docs.rs/rfd/0.15.4/rfd/). The launcher uses a separate passphrase and a canonical absolute path, with no configurable arguments. It neither modifies the login stack nor relies on PAM. An account password or PAM prompt cannot decrypt a vault. Focus loss, timeout and wall/monotonic clock comparisons are best effort. Desktop-specific screen-lock and suspend signals still need validation.

The lab uses [Linux POSIX ACL selection](https://man7.org/linux/man-pages/man5/acl.5.html) and [setfacl](https://man7.org/linux/man-pages/man1/setfacl.1.html). Preview with `platform/linux/rhk-policy`. Execute only via `scripts/test-vm.sh` in a disposable VM. The harness prepares a minimal initramfs from Ubuntu BusyBox static, setpriv, getfacl, setfacl, true, libc and their loader, under a temporary directory. It mounts an empty tmpfs inside the guest and provides a guest-only account and fixture. No host disk or network is attached. Host prerequisites include qemu-system-x86, qemu-system-data, seabios, busybox-static, cpio, acl, util-linux, gzip and a readable disposable Ubuntu kernel. Override the local extracted package locations like this on an equipped host.

```sh
QEMU=/usr/bin/qemu-system-x86_64 VM_SHARE=/usr/share KERNEL=/path/to/test-vmlinuz scripts/test-vm.sh
```

Tested with QEMU 10.2.1 TCG, Ubuntu kernel 7.0.0-14-generic and BusyBox 1.37.0. Guest root approves only `/policy apply --owner-approved`. The script requires plain permissions, fixed ownership, one hard link and a known UID. It adds a named deny entry for rhkguest UID 20001 on the disposable sample only. Programs launched elsewhere and before apply remain available. Direct exec from the guest shell must return 126. A preliminary root-started invocation gave a different result. No promise covers privileged dispatchers. No general deployment tooling is enabled. [Independent rollback](UNINSTALL.md) was exercised.

## Windows

On Windows install stable Rust, MSVC build tools and the Windows SDK. Prefetch with `cargo fetch --locked`, then use `scripts/build-windows.ps1`. For the tested cross build, install MinGW-w64, run `rustup target add x86_64-pc-windows-gnu`, prefetch, and use `CARGO_TARGET_DIR=target/cross cargo build --locked --offline --release --target x86_64-pc-windows-gnu -p locker -p red-hard-kiss-locker`. The executable was cross-compiled only. No Windows edition was booted. The [window-bound consent API](https://learn.microsoft.com/en-us/windows/win32/api/userconsentverifierinterop/nf-userconsentverifierinterop-iuserconsentverifierinterop-requestverificationforwindowasync) is an additional opt-in launcher check and can allow shared PIN fallback. No Hello vault unlock is provided.

[AppLocker requirements](https://learn.microsoft.com/en-us/windows/security/application-security/application-control/app-control-for-business/applocker/requirements-to-use-applocker) vary with servicing level. Use a patched isolated Windows 11 VM, an elevated Windows PowerShell session with AppLocker cmdlets, a snapshot, an existing allow baseline and a standard RHKGuest account. Ensure the [Application Identity service](https://learn.microsoft.com/en-us/windows/security/application-security/application-control/app-control-for-business/applocker/configure-the-application-identity-service) and event logging are ready before any future trial. A first executable rule can deny unmatched programs, and deny rules take precedence under [Microsoft's rule semantics](https://learn.microsoft.com/en-us/windows/security/application-security/application-control/app-control-for-business/applocker/understanding-applocker-rule-behavior).

`platform/windows/Preview-AppLocker.ps1` compares effective and proposed decisions for a harmless C:\RHK-Lab\sample.exe and RHKGuest. It refuses a missing allow baseline. It constructs an AuditOnly candidate, calls [Test-AppLockerPolicy](https://learn.microsoft.com/en-us/powershell/module/applocker/test-applockerpolicy) and removes temporary XML. This simulation does not install an audit policy, establish effective denial or modify services. Administrator rollout remains blocked until unrelated executable coverage, audit events and independent recovery are proven on the target edition.

## Android

The personal app declares launchable intent visibility and no INTERNET permission. Select trusted packages in Applications. A [package visibility query](https://developer.android.com/training/package-visibility/declaring) finds supported launcher activities. Opening another instance or launching directly bypasses the gate. There is no overlay, accessibility interception, package suspension, VPN or enrollment.

For Android 15+ where offered, open Settings → Security & privacy → Private space, authenticate, configure a distinct lock and install sensitive apps inside that space. Move or sign out of any accessible main-profile session separately. Lock the space before handing over the phone. [Android documents](https://developer.android.com/about/versions/15/behavior-changes-all#private-space) separate instances and stopped background activity while locked. This launcher cannot control that space. A managed variant would require explicit test provisioning, [DevicePolicyManager](https://developer.android.com/reference/android/app/admin/DevicePolicyManager) eligibility and an authorized reversal test. It is intentionally absent from the personal build.

[Storage Access Framework](https://developer.android.com/training/data-storage/shared/documents) selection gives an external copy a separate lifecycle. Select a local destination, verify it and reselect when needed. Providers may sync independently. [Android Keystore](https://developer.android.com/privacy-and-security/keystore) and [BiometricPrompt CryptoObject](https://developer.android.com/identity/sign-in/biometric-auth) gate AES-GCM operations with strong biometrics for one protected password per private vault. The hardware security level varies. A successful UI result alone is insufficient. Verify capability, biometric enrollment changes, user cancellation, backgrounding and provider failures on representative hardware before depending on it.

## Crypto and filesystem references

The pinned [RustCrypto Argon2](https://docs.rs/argon2/0.5.3/argon2/) and [XChaCha20-Poly1305](https://docs.rs/chacha20poly1305/0.10.1/chacha20poly1305/) libraries and [aead STREAM implementation](https://docs.rs/crate/aead/0.5.2/source/src/stream.rs) avoid handwritten primitives and native crypto ABI differences. The pinned STREAM source was inspected locally. [RFC 9106 §4](https://www.rfc-editor.org/rfc/rfc9106.html#section-4) informs the 64 MiB baseline. This application uses one lane for portability, unlike the RFC's four-lane example. [tempfile](https://docs.rs/tempfile/latest/tempfile/struct.NamedTempFile.html) provides staging and no-clobber publication. Dependency maintenance still requires advisory monitoring and revalidation of the authenticated format on updates.

### Disposable Android native test

With an isolated running x86-64 emulator, set RHK_TEST_EMULATOR to its serial, set ANDROID_NDK_HOME to the NDK root and run `scripts/android-core-test.sh`. The script checks ro.kernel.qemu and runs only the Rust bridge test executable under a newly created guest temporary directory. It requires neither APK installation nor a physical device. It does not exercise the Android UI, JNI calls from Kotlin or biometric hardware.
