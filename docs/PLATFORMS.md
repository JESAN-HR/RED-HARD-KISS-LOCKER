# Platform notes and primary references

## Build environment and offline preparation

The local build ran on Ubuntu 26.04.1 LTS x86-64, Linux 7.0.0-38-generic, eight logical CPUs, about 7 GiB RAM. Local tools were Rust 1.101.0, Cargo 1.101.0, GCC 15.2.0, OpenJDK 17.0.20.1, Gradle 8.11.1, Android Gradle Plugin 8.9.3, Kotlin 2.2.10, Android SDK 35, Build Tools 35.0.0, NDK r27c and MinGW-w64 GCC 13.2. No production signing keys or hosted CI were used. CI files are for optional manual dispatch.

With a normal stable Rust installation, add Clippy and rustfmt and install a C linker. On Ubuntu use the distribution's build-essential, libgl1, X11 or Wayland and xdg-desktop-portal with a matching desktop backend. Use `cargo fetch --locked` once with build-time network access. Then run `scripts/check.sh` entirely from cache. For the local ignored SDK installation, use `. scripts/env.sh` from the repository root before direct Cargo commands. `cargo build --offline --release --locked --workspace` builds the Rust GUI, CLI and host JNI test library. No TypeScript compiler or node runtime is needed. `scripts/build-linux.sh` creates a portable tarball using Python 3.12+. Run `scripts/test-ui.sh` with Xvfb, xauth, xdotool, xmessage, Python Pillow and pexpect. Allow temporary space for a 1 GiB sparse test input. The UI test waits for private staging to appear and cancels immediately with Lock now or a real switch to a separate focus window. For offline syscall observation use `strace -f -e trace=network target/release/rhk demo`. No real app or policy should be changed in any test.

### First-time Android prefetch with connectivity

Use JDK 17, platform 35, Build Tools 35.0.0, platform-tools and NDK 27.2.12479018 on Linux x86-64. Set ANDROID_HOME and ANDROID_NDK_HOME. Use the checked-in wrapper throughout. Verify the wrapper JAR and distribution against the [Gradle 8.11.1 release checksums](https://gradle.org/release-checksums/) before trusting them. The exact published digests are pinned in `scripts/source.py`. The wrapper properties pin the binary distribution digest. The distribution must already exist in the wrapper cache before disconnected use. Gradle's offline flag alone cannot fetch it.

```sh
rustup target add aarch64-linux-android x86_64-linux-android
cargo fetch --locked
python3 scripts/source.py --id
scripts/android-native.sh
(cd android && ./gradlew --no-daemon :app:testDebugUnitTest :app:lintDebug :app:assembleDebug)
```

### Disconnected builds and archive verification

Keep the same prepared Gradle user home, Maven caches, SDK, NDK and Cargo caches. No system Gradle is required. The first command checks both ABIs, JVM tests, lint, debug assembly and packaging. Use an isolated test profile for the automatically generated debug signing material.

```sh
scripts/build-android.sh
python3 scripts/source.py
python3 scripts/source.py --check
scripts/smoke-source.sh
python3 scripts/review.py
python3 scripts/verify-handoff.py
```

The source inventory is reviewed explicitly in `scripts/source-files.txt`. Add new source paths there intentionally. The packer checks paths, types, required inputs, wrapper hashes and executable bits, then compares ZIP contents and modes against the checkout. The smoke script needs unzip, iproute2 and permission to create an isolated user and network namespace. It extracts into a fresh temporary directory and enables only loopback for Gradle. It uses a separate external Cargo target directory. The prepared dependency caches and local build outputs are excluded from both archives. The final check uses Python Pillow to resample all 20 composited captures, compares the two ZIPs and their report IDs, and writes SHA-256 sidecars. Update the reported implementation digest after changing code or the source inventory. See the [Android page-size guide](https://developer.android.com/guide/practices/page-sizes).

## Linux

The kiss 0.5 DEB includes optional [Linux app locks](APP-LOCKS.md). On a prepared build host, run the following checks in a working copy.

```sh
. scripts/env.sh
cargo build --locked --offline --release -p rhk-guard --example guest
scripts/linux-preview.sh
export RHK_GUARD="$PWD/.tools/kiss-05/packages/linux/rhk-guard"
scripts/test-vm.sh guard
RHK_TEST_FIREFOX_ELF=1 RHK_TEST_BRAVE_ELF=1 scripts/test-vm.sh guard
RHK_GUEST_GUARD="$RHK_GUARD" python3 -u scripts/test-ubuntu.py
```

The first VM uses a scripted password responder and the packaged guard. The optional ELF run copies installed program files and dependencies into the disposable guest. The signed Ubuntu guest uses its systemd user socket with a scripted responder instead of a graphical session. Neither test starts a complete graphical Snap session.

The native GUI uses [eframe 0.32.3](https://docs.rs/eframe/0.32.3/eframe/) and [rfd 0.15.4](https://docs.rs/rfd/0.15.4/rfd/). The launcher uses a separate passphrase and a canonical absolute path, with no configurable arguments. It neither modifies the login stack nor relies on PAM. An account password or PAM prompt cannot decrypt a vault. Focus loss, timeout and wall/monotonic clock comparisons are best effort. Desktop-specific screen-lock and suspend signals still need validation.

The lab uses [Linux POSIX ACL selection](https://man7.org/linux/man-pages/man5/acl.5.html) and [setfacl](https://man7.org/linux/man-pages/man1/setfacl.1.html). Preview with `platform/linux/rhk-policy`. Run changes only inside the disposable VM harnesses. The harness prepares a minimal initramfs from Ubuntu BusyBox static, setpriv, getfacl, setfacl, true, libc and their loader, under a temporary directory. It mounts an empty tmpfs inside the guest and provides a guest-only account and fixture. No host disk or network is attached. Host prerequisites include qemu-system-x86, qemu-system-data, seabios, busybox-static, cpio, acl, util-linux, gzip and a readable disposable Ubuntu kernel. Override the local extracted package locations like this on an equipped host.

```sh
QEMU=/usr/bin/qemu-system-x86_64 VM_SHARE=/usr/share KERNEL=/path/to/test-vmlinuz scripts/test-vm.sh
```

Tested with QEMU 10.2.1 TCG, Ubuntu kernel 7.0.0-14-generic and BusyBox 1.37.0. Guest root approves only `/policy apply --owner-approved`. The script requires plain permissions, fixed ownership, one hard link and a known UID. It adds a named deny entry for rhkguest UID 20001 on the disposable sample only. Programs launched elsewhere and before apply remain available. Direct exec from the guest shell must return 126. A root-started invocation succeeded under a stronger privilege set. The full trial below compares the same target after removing the file permission override. Privileged dispatchers are outside the guarantee. No general deployment tooling is enabled. [Independent rollback](UNINSTALL.md) was exercised.

### Full console-login trial

Place the [Ubuntu 24.04 cloud image](https://cloud-images.ubuntu.com/noble/current/), its SHA256SUMS and detached signature in `.tools/noble`. Use the amd64 server cloud image. The test requires the distribution cloud-image keyring, gpgv, OpenSSL, sfdisk, GNU dd, debugfs, Python pexpect and extracted QEMU tools including qemu-img in `.tools/vm`. Run `python3 -u scripts/test-ubuntu.py`. The script verifies the signed image digest before booting an isolated temporary copy with no network or host mounts. It extracts the signed Ubuntu kernel, initrd and root filesystem into a private temporary directory. A test-only systemd target on that copy prepares two disposable accounts and the fixed sample. It skips cloud provisioning, uses the normal serial getty, login and PAM, and discards the guest after the trial. The owner and restricted user sign in through the serial console. No real user credentials are used. Keep this separate from the minimal initramfs test and from graphical desktop session trials.

The full test keeps Ubuntu’s agetty command and PAM stack. Its systemd unit orders login after fixture creation on the existing serial console, avoiding a virtual device discovery timeout. The separate console target omits normal desktop and network services. In the guest, [util-linux 2.39.3 setpriv](https://github.com/util-linux/util-linux/blob/v2.39.3/sys-utils/setpriv.c#L954-L1007) reactivates capabilities after changing user IDs. The [Linux capabilities manual](https://man7.org/linux/man-pages/man7/capabilities.7.html) describes the discretionary access override and the effect of exec on capability sets. The lab records the launcher's permission mask before and after removing only CAP_DAC_OVERRIDE, then checks a shell with no effective capabilities. Do not infer the permissions at dispatch from the UID printed by a later process. See the [sanitized transcript](evidence/ubuntu.txt).

## Windows

On Windows install stable Rust, MSVC build tools and the Windows SDK. Prefetch with `cargo fetch --locked`, then use `scripts/build-windows.ps1`. For the tested cross build, install MinGW-w64, run `rustup target add x86_64-pc-windows-gnu`, prefetch, and use `CARGO_TARGET_DIR=target/cross cargo build --locked --offline --release --target x86_64-pc-windows-gnu -p locker -p red-hard-kiss-locker`. The kiss 0.6 local build was cross-compiled and tested under Wine. Native Windows execution remains unverified. The optional [window guard](WINDOWS-GUARD.md) uses [asynchronous window state changes](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-showwindowasync). Detection happens after execution. No policy edits are applied. The [window-bound consent API](https://learn.microsoft.com/en-us/windows/win32/api/userconsentverifierinterop/nf-userconsentverifierinterop-iuserconsentverifierinterop-requestverificationforwindowasync) is an additional opt-in launcher check and can allow shared PIN fallback. No Hello vault unlock is provided.

[AppLocker requirements](https://learn.microsoft.com/en-us/windows/security/application-security/application-control/app-control-for-business/applocker/requirements-to-use-applocker) vary with servicing level. Use a patched isolated Windows 11 VM, an elevated Windows PowerShell session with AppLocker cmdlets, a snapshot, an existing allow baseline and a standard RHKGuest account. Ensure the [Application Identity service](https://learn.microsoft.com/en-us/windows/security/application-security/application-control/app-control-for-business/applocker/configure-the-application-identity-service) and event logging are ready before any future trial. A first executable rule can deny unmatched programs, and deny rules take precedence under [Microsoft's rule semantics](https://learn.microsoft.com/en-us/windows/security/application-security/application-control/app-control-for-business/applocker/understanding-applocker-rule-behavior).

`platform/windows/Preview-AppLocker.ps1` compares effective and proposed decisions for a harmless C:\RHK-Lab\sample.exe and RHKGuest. It refuses a missing allow baseline. It constructs an AuditOnly candidate, calls [Test-AppLockerPolicy](https://learn.microsoft.com/en-us/powershell/module/applocker/test-applockerpolicy) and removes temporary XML. This simulation does not install an audit policy, establish effective denial or modify services. Administrator rollout remains blocked until unrelated executable coverage, audit events and independent recovery are proven on the target edition.

## Android

The personal app declares launchable intent visibility and no INTERNET permission. Select trusted packages in Applications. A [package visibility query](https://developer.android.com/training/package-visibility/declaring) finds supported launcher activities. Shortcuts alone protect only launches from KISS. The 0.1.1 [App Guard](ANDROID-GUARD.md) adds an optional Accessibility service for foreground app checks. It uses a private PIN activity and does not suspend packages, require overlay access or enroll the device.

For Android 15+ where offered, open Settings → Security & privacy → Private space, authenticate, configure a distinct lock and install sensitive apps inside that space. Move or sign out of any accessible main-profile session separately. Lock the space before handing over the phone. [Android documents](https://developer.android.com/about/versions/15/behavior-changes-all#private-space) separate instances and stopped background activity while locked. This launcher cannot control that space. A managed variant would require explicit test provisioning, [DevicePolicyManager](https://developer.android.com/reference/android/app/admin/DevicePolicyManager) eligibility and an authorized reversal test. It is intentionally absent from the personal build.

[Storage Access Framework](https://developer.android.com/training/data-storage/shared/documents) selection gives an external copy a separate lifecycle. Select a local destination, verify it and reselect when needed. Providers may sync independently. [Android Keystore](https://developer.android.com/privacy-and-security/keystore) and [BiometricPrompt CryptoObject](https://developer.android.com/identity/sign-in/biometric-auth) gate AES-GCM operations with strong biometrics for one protected password per private vault. The hardware security level varies. A successful UI result alone is insufficient. Verify capability, biometric enrollment changes, user cancellation, backgrounding and provider failures on representative hardware before depending on it.

## Crypto and filesystem references

The pinned [RustCrypto Argon2](https://docs.rs/argon2/0.5.3/argon2/) and [XChaCha20-Poly1305](https://docs.rs/chacha20poly1305/0.10.1/chacha20poly1305/) libraries and [aead STREAM implementation](https://docs.rs/crate/aead/0.5.2/source/src/stream.rs) avoid handwritten primitives and native crypto ABI differences. The pinned STREAM source was inspected locally. [RFC 9106 §4](https://www.rfc-editor.org/rfc/rfc9106.html#section-4) informs the 64 MiB baseline. This application uses one lane for portability, unlike the RFC's four-lane example. [tempfile](https://docs.rs/tempfile/latest/tempfile/struct.NamedTempFile.html) provides staging and no-clobber publication. Dependency maintenance still requires advisory monitoring and revalidation of the authenticated format on updates.

### Disposable Android native test

With an isolated running x86-64 emulator, set RHK_TEST_EMULATOR to its serial, set ANDROID_NDK_HOME to the NDK root and run `scripts/android-core-test.sh`. The script checks ro.kernel.qemu and runs only the Rust bridge test executable under a newly created guest temporary directory. It requires neither APK installation nor a physical device. It does not exercise the Android UI, JNI calls from Kotlin or biometric hardware.

## Window effects and compositor tests

The desktop targets eframe/egui 0.32.3 with Glow, glutin 0.32.3 and winit 0.30.13. The [viewport builder](https://github.com/emilk/egui/blob/0.32.3/crates/egui/src/viewport.rs) requests an alpha-capable window. The [app clear color](https://github.com/emilk/egui/blob/0.32.3/crates/eframe/src/epi.rs) is transparent. The renderer paints the full content rectangle, using opaque colors behind sensitive forms. The minimum background alpha is 20%. No click-through region or window-wide opacity is applied.

- On X11, the [compositing manager selection](https://specifications.freedesktop.org/wm/latest/ar01s08.html) and a 32-bit visual are checked before startup. The actual window must have depth 32 and the GL framebuffer must have alpha. The app checks the compositor again about once a second. KWin's [X11 effect API](https://github.com/KDE/kwindowsystem/blob/master/src/platforms/xcb/kwindoweffects.cpp) advertises its blur property on the root window. The locker requests blur on its own window only and removes that request for fully opaque frames.
- On Wayland the app checks the GL framebuffer and binds the optional [KDE blur protocol](https://github.com/KDE/plasma-wayland-protocols/blob/master/src/protocols/blur.xml) only when the compositor advertises it. The borrowed display and surface remain owned by winit. Weston and the software KWin Wayland session used here did not expose blur. Restart after changing desktop sessions.
- Windows uses a transparent HWND via eframe's viewport hook, an RGBA framebuffer and a DWM composition check. Keeping the [WGL transparent color-key filter](https://registry.khronos.org/OpenGL/extensions/ARB/WGL_ARB_pixel_format.txt) out of the pixel format request avoids requiring overlay plane support. The optional [DWM transient backdrop](https://learn.microsoft.com/en-us/windows/win32/api/dwmapi/ne-dwmapi-dwm_systembackdrop_type) is gated on a successful attribute query. Windows and user settings control the actual material. Cross-compilation does not establish the rendered result.
- Android uses a normal opaque window with [FLAG_SECURE](https://developer.android.com/security/fraud-prevention/activities#flag_secure). Only in-app color layers are blended. System overlays, cross-window blur and access to other apps' pixels are unnecessary.

### Reproduce in a disposable display

Build the release workspace first. In addition to the basic UI test tools, use Python 3 with PyGObject, GTK 3, VTE 2.91, Pygments and Pillow, plus xcompmgr, Weston, xwininfo, xprop and optionally KWin. Run the commands individually from the repository root. They use an isolated Xvfb server with TCP disabled, temporary homes, a real GTK terminal showing project files and CLI help, and synthetic locker profiles. Wayland clients have DISPLAY removed to prevent XWayland fallback. The KWin variants start a dedicated session bus without service activation. They do not replace the host window manager.

```sh
scripts/test-glass.sh opaque
scripts/test-glass.sh x11
scripts/test-glass.sh wayland
scripts/test-glass.sh kwin
scripts/test-glass.sh kwin-x11
```

The lab used xcompmgr 1.1.8, Weston 14.0.2 with Pixman, KWin Wayland 6.6.7 and KWin X11 6.6.4. The scripts use the normal PATH or locally extracted packages under the ignored .tools directory. Images are full display captures. Only approved non-secret views belong in docs/evidence. The tests switch the live terminal's color while the recovery form is visible and only sample sensitive frames in memory. They also compare button pixels, check the slider before mouse release, restart the process, test focus loss and verify that an outside click reaches the terminal while an inside click does not.

On a Windows test VM, run the portable GUI over a terminal, verify all five percentages with the terminal changing, turn the system transparency setting off and on, exercise the blur control if available, and repeat password setup, recovery, cancellation and focus loss. On Android run the debug APK in an accelerated disposable emulator. Check both themes, slider persistence, entry focus, empty and populated fields, keys, biometric cancellation, rotation and backgrounding. Keep screen protection enabled. Record outcomes separately from cross-build results.

## Alpha notice assets

Run the native build script before Gradle. It uses Python 3, Cargo metadata and the locked registry sources to generate local attribution alongside the JNI libraries. Gradle packages the disclaimer, GPL text, Android attribution, Apache license and generated Rust notices as assets. See the [release build guide](RELEASE.md) and [signing checklist](ANDROID-SIGNING.md). No production signing material is part of the checkout.
