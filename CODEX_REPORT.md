# RED-HARD-KISS-LOCKER — independent review handoff

**Verdict — testable alpha, 29 December 2026.** Use disposable data. The Linux launcher and vault have end-to-end evidence and a deliberately narrow separate-user enforcement demonstration. Windows is cross-built. Android has a debug build, native libraries and partial runtime evidence. This is a self-review without an independent security audit. No distribution, production signing, real account changes or device enrollment occurred.

## Revision and environment

The glass interface builds on `1a1799a`, following the original Rust implementation in `0752481` and handoff in `125ac3c`. The current working tree includes the validation and review changes. Build outputs and local tool downloads are ignored.

- Ubuntu 26.04.1 x86-64 host, kernel 7.0.0-38-generic, 8 logical CPUs and about 7 GiB RAM. Rust/Cargo 1.101.0, GCC 15.2.0. Native Linux GUI driven under Xvfb. QEMU 10.2.1 TCG booted a network-free Ubuntu 7.0.0-14-generic guest with minimal BusyBox initramfs, no host mounts and a synthetic guest UID.
- Windows GNU x86-64 target with MinGW-w64 GCC 13.2, no Windows runtime. Android Studio SDK, JDK 17.0.20.1, Gradle 8.11.1, AGP 8.9.3, Kotlin 2.2.10, API 35, NDK r27c. Android 35 x86-64 AOSP software emulator, no KVM, no physical devices.
- Native eframe 0.32.3 desktop replaces the proposed webview to keep credentials in process and remove script IPC. Rust is the desktop frontend language. Native release build and Clippy cover its type checking. The Kotlin app uses Compose and a fixed-command JNI bridge. No network service, remote asset or Android INTERNET permission is required.

The project-local ignored tool and build caches are retained for offline work. They occupy several GiB and are excluded from every handoff archive. See [architecture](docs/ARCHITECTURE.md), [format](docs/VAULT-FORMAT.md) and [platforms and references](docs/PLATFORMS.md). Core files are crates/locker/src/{vault,storage,launcher,lib}.rs. The CLI is main.rs in that crate. The native desktop and Android bridge are crates/desktop and crates/bridge. Android UI and Keystore code are under android/app/src/main. Policy previews live in platform. Scripts contain every automated trial.

## Glass interface validation

Desktop builds use the native eframe viewport, an alpha-capable framebuffer and a single adjustable charcoal or warm white background. The toolbar offers Glass Mode, 20–100% opacity, an optional native blur request and reset to 85%. All action forms force full opacity and disable blur. Local display preferences are independent of credentials and launcher policy. Android draws translucent Material surfaces over app-owned colors inside its secure window.

### Real desktop captures

Each link opens an unedited 1280 × 880 capture of a live locker window over a separate VTE terminal in an isolated display. The terminal showed the repository Cargo manifest and CLI help. Both Wayland clients ran without DISPLAY. The slider was operated in the same running process for each series. These images have blur off so the effect of opacity is visible.

| Desktop session | 30% | 50% | 70% | 85% | 100% |
|---|---|---|---|---|---|
| X11 · xcompmgr 1.1.8 | [30%](docs/evidence/glass/x11-30.png) | [50%](docs/evidence/glass/x11-50.png) | [70%](docs/evidence/glass/x11-70.png) | [85%](docs/evidence/glass/x11-85.png) | [100%](docs/evidence/glass/x11-100.png) |
| X11 · KWin 6.6.4 | [30%](docs/evidence/glass/kwin-x11-30.png) | [50%](docs/evidence/glass/kwin-x11-50.png) | [70%](docs/evidence/glass/kwin-x11-70.png) | [85%](docs/evidence/glass/kwin-x11-85.png) | [100%](docs/evidence/glass/kwin-x11-100.png) |
| Wayland · Weston 14.0.2 | [30%](docs/evidence/glass/wayland-30.png) | [50%](docs/evidence/glass/wayland-50.png) | [70%](docs/evidence/glass/wayland-70.png) | [85%](docs/evidence/glass/wayland-85.png) | [100%](docs/evidence/glass/wayland-100.png) |
| Wayland · KWin 6.6.7 | [30%](docs/evidence/glass/kwin-30.png) | [50%](docs/evidence/glass/kwin-50.png) | [70%](docs/evidence/glass/kwin-70.png) | [85%](docs/evidence/glass/kwin-85.png) | [100%](docs/evidence/glass/kwin-100.png) |

[Default view](docs/evidence/glass/x11-idle.png) · [30% before blur](docs/evidence/glass/kwin-x11-before.png) · [30% with KWin blur](docs/evidence/glass/kwin-x11-blur.png) · [Compact opaque fallback](docs/evidence/glass/fallback-compact.png)

### Observed behavior and limits

- **PASS on four Linux sessions.** Sampled background RGB values over terminal color (69, 38, 92) were (55, 34, 73), (45, 31, 61), (36, 27, 47), (29, 26, 39) and (22, 23, 29) in slider order. Each matched alpha blending within three levels per channel. The tests also sampled the 20% endpoint before releasing the pointer, compared navigation and primary button pixels, turned Glass Mode off, reset it, restarted at 30% and verified restoration. [Test transcript](docs/evidence/glass.txt)
- **PASS for opacity and input safety.** Password setup and one-time recovery-key display remained opaque. The terminal changed color behind the key display and became visible again on leaving the form. The stored preference stayed at 30%. Blank-area clicks did not reach the terminal. A positive outside click did reach it and interrupted authentication. Sensitive views were sampled in memory and excluded from the screenshot set. Rust tests check the opening, display and dismissal states of all twelve action variants.
- **PASS for KWin X11 blur.** The correct capability indicator was the root window's KDE property. The native request on the locker was verified using xprop. In a region of visible terminal text, adjacent red-channel steps greater than 15 fell from 1,440 to zero. The text detail returned after disabling blur. The property disappeared during password setup and returned after dismissal. The test excludes small fluctuations from the compositor's grain.
- **PASS for opaque fallback.** With plain Xvfb, every setting rendered (22, 23, 29). Stopping xcompmgr during a run also restored opacity. A process started without compositing needs a restart to obtain a new alpha-capable surface. The lab used software rendering. Mesa and the nested window managers reported missing GPU or unrelated desktop services. The KWin X11 session also logged a compositor cleanup warning after the tests.
- **Unsupported in the tested sessions.** xcompmgr and Weston have no native KDE blur here. Nested KWin Wayland fell back to a software backend and did not offer the blur protocol. The Wayland blur implementation still needs an advertising compositor. No static wallpaper, simulated desktop capture or input passthrough is used by the app.
- **Windows and Android.** Windows GNU x86-64 strict Clippy and release cross-build passed. DWM transparency, transient backdrop, Windows Hello and input behavior require an actual Windows desktop. The Android build, lint, three JVM tests, manifest, signature, native libraries and alignment checks passed. The APK requests neither INTERNET nor SYSTEM_ALERT_WINDOW. The new Compose visuals, keyboard, biometric prompt and lifecycle behavior have no device-level visual verification.
- **Regression checks.** Both `scripts/test-ui.sh` and `scripts/test-ui.sh glass` passed the launcher cancel, wrong and correct password paths, vault list, byte-identical export, theme switching and marker scan. The minimum 415 × 490 view was inspected. [UI output](docs/evidence/xvfb.txt) · [Reproduction commands and platform sources](docs/PLATFORMS.md#window-effects-and-compositor-tests)

This pass reran the application, build, portable reinstall and packaging checks. The privileged VM, Android emulator-native and CLI network trace results below are retained baseline evidence. No new enforcement or cryptographic changes were made.

## Feature status

| Area | Linux | Windows | Android |
|---|---|---|---|
| Glass interface | verified on X11 and Wayland, native blur verified on KWin X11 | cross-built, runtime untested | in-app theme built, UI untested |
| Launcher | verified — GUI cancel, deny, allow and direct bypass | implemented but untested — x64 package | implemented but untested — personal package launcher |
| Vault and offline recovery | verified — CLI, GUI subset and Rust tests | implemented but untested — shared Rust | partial — Rust bridge and Kotlin logic, see evidence |
| Backup, restore and rotation | verified — Rust integration tests | implemented but untested | implemented but untested — private copy and SAF |
| OS-enforced restriction | verified — fixed lab sample and one separate user only | partial — AppLocker preview source, enforcement blocked | unsupported in personal mode, managed build not implemented |
| Platform authentication | not implemented — no PAM integration | implemented but untested — additional Hello check for launch only | implemented but untested — biometric Keystore password release for listing |
| Timeouts and background | partial — session expiry tested, system events untested | implemented but untested | implemented but untested — per-action key lifetime and onStop |
| History and privacy controls | verified — core opt-in and erase | implemented but untested | not implemented — history |
| Two-of-three recovery | not implemented | not implemented | not implemented |
| Packaging | verified — temporary portable install and removal | verified — cross build and archive only | verified — debug APK build, signature, ABI and manifest |

**Boundaries.** Cancel means no launcher request. Each launch asks again. Closing or uninstalling the launcher removes that UI gate. Direct launch is always possible unless a separate OS restriction applies. Running processes, copies, secondary entry points, notifications and signed-in sessions stay available. A borrower on the same unlocked account can change preferences, delete files and bypass this launcher. The sample ACL survives tool removal until rollback or replacement of its inode. No other policy is installed.

A vault is a separate file. Removing preferences or installing another launcher does not decrypt or reset it. Retained ciphertext opens only with matching credentials. Loss of all usable credentials means loss of access. Keep the old file and create a fresh one. Android uninstall can destroy private working copies and device keys. Reselect a surviving external backup. Originals and plaintext exports remain readable. [Recovery drill](docs/RECOVERY.md) and [rollback](docs/UNINSTALL.md) cover these cases.

## Reproduction and outcomes

From the repository root, source `. scripts/env.sh` if using the local tool cache. Run `scripts/check.sh` for formatting, strict Clippy, release workspace tests, production build and demo. Result **PASS**. Ten Rust tests passed, zero failed or ignored. Cases overlap acceptance IDs, so the rows below are not additive. The Android host suite has three JUnit cases. One Rust bridge case also passed as a native executable on the Android 35 x86-64 emulator. The Xvfb script uses actual window events. See [Rust output](docs/evidence/rust.txt).

| ID | Reproduce and expect | Observed outcome |
|---|---|---|
| A1 | Run `cargo test --offline --release -p locker a1_` and `scripts/test-ui.sh`. Cancel and wrong password must not start the marker executable. Correct input must start it once. An expired vault handle must fail. | **PASS**. Three launcher outcomes matched, the expired handle could not list or rotate. Bounded delay also tested. [GUI](docs/evidence/xvfb.txt) |
| A2 | Run `cargo test --offline --release -p locker a2_`, the GUI script, `python3 scripts/test-install.py` and `scripts/test-vm.sh`. Direct launch should bypass the per-account profile, including after restart and removal. A separately restricted guest should be denied. | **PASS** for those scopes. Real GUI marker launch and profile reload, direct true after removal, guest shell returned 126 without a UI. Owner and separate copy worked. Privileged invocation caveat below. [VM](docs/evidence/linux-vm.txt) |
| A3 | Run `cargo test --offline --release -p locker a3_`, the GUI script and install test. Expect identical SHA-256 digests for empty, binary, Bengali-named and 300000-byte data. | **PASS** four hash comparisons and GUI export. Linux JVM JNI also read the same 250000-byte CLI fixture. **SKIP** shared file on a second OS. [Install](docs/evidence/install.txt) |
| A4 | Run `cargo test --offline --release -p locker a4_`. Reject mutations to header, lengths, metadata, content and completion, swapped chunks, truncation, trailing bytes, unsafe names and symlinks. | **PASS**. Reopen and existing-handle export rejected corruption, no destination or staging file left after handled errors. Invalid recovery material also covered by A5. |
| A5 | Run `cargo test --offline --release -p locker a5_`. Recover, replace both credentials, reject stale sessions and old credentials on the current file. Reopen the old backup with old credentials. | **PASS**. Missing credentials rejected and the independent restore verified. Share pairs **SKIP**, no share feature enabled. |
| A6 | Run `python3 scripts/test-install.py` after workspace release build and packaging. Remove installed files and synthetic preferences, unpack fresh, refuse unrelated credentials, recover retained file. | **PASS** real extraction, portable removal and reinstall in a temporary Linux prefix. The A5 Rust case separately simulates preferences deletion only. No package-manager, Android or Windows removal claim. [Lifecycle](docs/evidence/install.txt) |
| A7 | Run `cargo test --offline --release -p locker a7_`. Inject Interrupted and StorageFull after writing a replacement header and partial bytes during credential change. | **PASS** both injected failures retained identical old bytes, a usable old password and no stray staged file. **SKIP** real power loss, exhausted hardware and filesystem fault matrix. |
| A8 | Run `strace -f -qq -e trace=network -e signal=none -o /tmp/rhk-network.trace target/release/rhk demo` in an isolated environment. Run the A3 test, UI script and `scripts/verify-apk.sh`. | **PASS** zero network syscall lines in the CLI trial, no synthetic secrets in sampled profile or vault, private Unix export permissions and expected directory count. APK has no INTERNET. No full GUI, provider or OS memory/log audit. [Trace](docs/evidence/offline.txt) · [APK](docs/evidence/apk.txt) |
| A9 | Run `scripts/test-vm.sh` per [platform setup](docs/PLATFORMS.md). Preview unchanged, deny absent approval and guest changes, allow shell and unaffected copy, restore exact permissions, remove script and roll back independently. | **PASS** within the sample VM. The unprivileged shell, owner and control copy remained usable. Separate real OS login, emergency functions, Windows and managed Android trials **SKIP**. [Transcript](docs/evidence/linux-vm.txt) |

Android build commands are in [platforms](docs/PLATFORMS.md). The last offline Gradle unit test, lint and assemble invocation succeeded. The disposable AOSP emulator ran the native Rust test through ADB using `RHK_TEST_EMULATOR=emulator-5582 scripts/android-core-test.sh`. It did not report a completed boot in the trial window and the package service was unavailable at the probe. **SKIP** APK installation, Compose interaction, real SAF, on-device JNI calls from Kotlin and hardware trials. All three Kotlin tests passed. The lint report had no issues. Gradle warned about SDK metadata schema skew. Rust release libraries were already stripped. [Android evidence](docs/evidence/android.txt) separates host, emulator and hardware results.

## Packages and short demo

In the working tree run `./target/release/rhk demo`. For a fresh build run `./scripts/demo.sh` after prefetch. The temporary demo authenticates a harmless program, imports a binary sample, drops its password and vault handle, recovers and compares bytes. The [README](README.md) provides a five-minute interactive walkthrough.

Run `(cd dist && sha256sum -c SHA256SUMS)`. Both desktop archives contain binaries byte-identical to their final release builds plus the Lato font license and available crate notices. The APK matches the checked Gradle output. The Linux portable install, removal, reinstall and recovery trial passed again. These are local review builds. SHA-256 checks file integrity. It cannot establish publisher identity.

| Output in dist | Signing and use |
|---|---|
| RED-HARD-KISS-LOCKER-linux-x86_64.tar.gz | Unsigned. Extract to a new private directory and run ./red-hard-kiss-locker or ./rhk demo. |
| RED-HARD-KISS-LOCKER-windows-x86_64.zip | Unsigned. Extract in a Windows VM and run rhk.exe demo or red-hard-kiss-locker.exe. |
| RED-HARD-KISS-LOCKER-android-debug.apk | Android debug signature v2 verified, debuggable. Install only on a disposable API 30+ ARM64 or x86-64 emulator using adb with its explicit serial. |


```text
a5174c33a2b412ddc8944eaf5218611ca643f0461258424323747c3643e4dba2  RED-HARD-KISS-LOCKER-android-debug.apk
1249d66f6ce230a833beb28f189b7709d179491ef48c01d3649159252b2c7297  RED-HARD-KISS-LOCKER-linux-x86_64.tar.gz
dc844da0f025bb4dc20409b273d32faaff7023454dfbc1c2863c8b617e333fa6  RED-HARD-KISS-LOCKER-windows-x86_64.zip
```

## Self-review and security findings

Reviewed the source and build inputs, password and recovery data flow, file format and path handling, settings, policy scope, Kotlin lifecycle, artifacts, launcher arguments and user-facing claims. Ran Git whitespace checks and inspected actual Xvfb screenshots. The distinction between a credential gate, executable access and file confidentiality is intentional.

| Priority | Finding and action |
|---|---|
| Medium | Appearance persistence now refuses unrelated, malformed, oversized and symlinked files. The review also caught a text collision with the onboarding seal and incorrect KWin capability detection. A bounded text area and the root-property probe fixed these issues. Only visual preferences are persisted. A user-controlled, trusted config directory is still required. |
| Medium | The transparency setting provides no screen-capture protection. The display code does not authorize operations or weaken focus locking. An unrelated application or desktop notification may still be visible through an idle window. Use opaque mode for shared screens. |
| High | Replacing credentials does not revoke a data key available through an older slot. Documented on screen and in recovery instructions. Migrate to a fresh vault following suspected compromise. No rollback protection. |
| High | The first VM test launched via a root-started setpriv dispatcher and returned success despite the ACL. Direct exec from an already unprivileged guest shell returned permission denied. The harness now starts that shell first and verifies exit 126, owner access, another copy and rollback. The privileged result remains unexplained. Do not extend enforcement beyond the fixture. |
| High | Debuggable Android and unsigned desktop packages are unsuitable for sensitive deployment. AppLocker simulation has no enforcement path. A managed Android controller and direct interception in personal mode are absent. No privileged changes were made to the host. |
| Medium | Review found a stale-file race around Unix writer locks, an initially redirected CLI recovery display, and export staging before full re-verification. Added an after-lock generation check, terminal-only prompt, full preflight and fresh authentication during export. Added Windows namespace/reparse checks. Trusted owner-controlled parent directories remain a requirement. Path checks cannot defeat concurrent hostile directory swaps. |
| Medium | Untrusted sizes, cost and frame reordering are checked. Current code rewrites the entire vault on import and credential change. Large operations can stall or time out. Hard crashes may leave private temporary plaintext. No secure deletion, power-loss guarantee or resistant storage against an administrator. |
| Medium | Focus loss and clock changes are incomplete substitutes for native session and power events. Pending operations can finish after Android backgrounding. Zeroization is best effort. Android and GUI strings, clipboard, rendering buffers and swap may retain data. Key material is never intentionally placed in settings or diagnostic logs. |
| Medium | Android provider output may be incomplete after provider failure. The app first verifies private staging, then compares the provider copy. Added backup exclusions, per-vault Keystore aliases, password verification before enrollment and explicit 16 KiB linker alignment. Use trusted local providers and keep an independent copy. |
| Low | No direct native Windows, physical biometric, screen reader or full suspend testing. SDK and UI dependency upgrades, CI execution, independent dependency advisory review and independent cryptography review are outstanding. |

Two-of-three recovery was deferred. The [vsss-rs documentation](https://docs.rs/vsss-rs/latest/vsss_rs/) describes available schemes, but review provenance and safe set binding for this integration were not established. Only the tested high-entropy recovery-key path is offered. No PAM stack changes were appropriate for an independent offline vault or bypassable user launcher.

## Remaining work, in order

1. Reproduce the privileged Linux launch discrepancy on a complete disposable Ubuntu installation. Validate separate logins, session events and policy rollback before considering any general enforcement.
2. Run full Android install, SAF round trip, actual uninstall, clean restore and BiometricPrompt failure tests with a hardware-accelerated disposable emulator and supported hardware. Test cancellation, device rotation, full storage and invalidated enrollment.
3. Test Windows files, rename behavior, Windows Hello and the preview under a patched Windows VM. Only after baseline and rollback validation should an administrator consider a controlled audit trial. Keep managed Android separate from personal mode.
4. Strengthen directory-handle confinement and interruption testing, move long desktop operations off the UI thread, review accessibility, data-key replacement and threshold recovery, and obtain an independent security review before release.

### Continuation prompt

> Continue RED-HARD-KISS-LOCKER from PLAN.md and CODEX_REPORT.md. Read the master brief and local docs. Preserve the v1 recovery path. Start by reproducing the guest-shell and root-dispatcher ACL results on disposable Ubuntu. Run scripts/check.sh and the isolated UI, VM and portable-install checks. Use a disposable accelerated Android 35+ emulator for the APK, SAF, recovery, background and uninstall trials. Use a Windows VM for native validation. Leave real devices, logins and policy untouched. Do not deploy or enable enforcement without proven rollback and explicit approval. Update sanitized evidence, package hashes, PLAN.md and the review ZIP. Mark every unavailable trial as skipped.
