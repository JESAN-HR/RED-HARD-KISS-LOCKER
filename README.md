# RED-HARD-KISS-LOCKER

Offline application launcher and encrypted file vault. **Testable alpha for disposable data.** Native Rust desktop, Kotlin/Compose mobile and a shared Rust file format. No server or online recovery. GPL-3.0-only.

## Try it on Linux

With the local build in this workspace, run `./target/release/rhk demo`. With a populated Cargo cache, run `./scripts/demo.sh`. A new checkout needs stable Rust, a linker and `cargo fetch --locked` first. The demo uses a temporary directory and the installed `/usr/bin/true`. It checks a cancelled launch, an allowed launch and recovery of a byte-identical file. It never changes OS policies.

### Adjust the glass background

Launch `./target/release/red-hard-kiss-locker` from this workspace. Open the half-shaded circle beside **Lock now** and drag **Background opacity** from 20% to 100%. **Glass Mode** switches the effect off without losing the slider value. **Reset to default** restores 85% and turns blur off. Appearance stays on this device. Settings still offers a light theme.

![Desktop glass mode over a running terminal at 85%](docs/evidence/glass/x11-idle.png)

The desktop shows other windows through the background when compositing is available. The blur switch requires compositor support. Sensitive forms automatically become opaque, and the display control is unavailable until you leave them. Android blends colors inside the app only. See the [real opacity captures and native blur comparison](CODEX_REPORT.md#glass-interface-validation) and the [verified vault view](docs/evidence/vault.png).

### What the modes protect

| Mode | Linux | Windows | Android |
|---|---|---|---|
| Launcher lock | GUI and CLI tested | Cross-built, untested | Personal launcher, see report for test scope |
| OS-enforced restriction | One fixed sample and separate guest in QEMU | Read-only AppLocker preview, untested | No enforcement in personal mode |
| Encrypted vault | Import, restart, export, recovery and rotation tested | Same core, no Windows runtime test | Same Rust core via JNI, Storage Access Framework copies |
| Platform authentication | Separate launcher passphrase | Optional additional Windows Hello launch check | Opt-in Keystore protection for password-assisted listing |

**Sharing an unlocked account is risky.** Anyone can bypass a launcher by opening an app directly, reuse a running session, see notifications, or change their own launcher settings. Only the separate-user Linux lab denies direct execution in its tested scope. Imported copies are encrypted. Other app data, originals and exported plaintext stay readable. Lock the vault before lending the device. A borrower can delete the file. Keep a separate verified backup.

## Installation and removal

Use `cd dist && sha256sum -c SHA256SUMS` on Linux. Compare with [the handoff](CODEX_REPORT.md). Packages are for local review only. There are no automatic updates.

- **Linux x86-64** — Extract `RED-HARD-KISS-LOCKER-linux-x86_64.tar.gz` to a new private folder and run `./red-hard-kiss-locker` or `./rhk demo` inside it. Built on Ubuntu 26.04 with glibc. The GUI needs X11 or Wayland and OpenGL. File dialogs need a desktop portal. You can also type a full path. Keep vaults outside the installation directory.
- **Windows x86-64** — Verify the ZIP with `Get-FileHash -Algorithm SHA256`, extract it, then run `.\red-hard-kiss-locker.exe` or `.\rhk.exe demo` in a disposable VM. The portable files are unsigned. No policy is installed.
- **Android 11+ ARM64 or x86-64** — Use an isolated emulator. From the repository, run `adb -s emulator-5554 install dist/RED-HARD-KISS-LOCKER-android-debug.apk` after checking the test serial. This is a debug build. Use only local document providers. Back up the private vault externally and test restore before uninstalling.
- To remove the portable desktop package, close the app and remove only its extracted folder. Read [uninstall and rollback](docs/UNINSTALL.md) before removing any test profile or Android app.

## Five-minute desktop walkthrough

1. In a private disposable folder create a harmless sample text file. Open **Applications**, set a launcher passphrase, and add a trusted executable such as `/usr/bin/true`. Cancel a launch, then authenticate. A direct launch remains possible.
2. In **Vault**, create a new file, use a different passphrase, and write down the one-time recovery key separately. The printable sheet is plaintext. Confirm you saved the key.
3. In **Recovery**, unlock with the saved key. In **Vault**, import the sample. Confirm the original remains. Choose **Encrypted backup** and save to a new name.
4. Lock, exit, restart, and select the retained file in **Recovery**. Change the password, lock again and reopen with the new password. Export to a fresh filename. Compare with `cmp original.txt exported.txt`.
5. Test the older backup with its original credentials. To restore it, open it and save an encrypted copy to a different filename. Never overwrite the only good copy.

For suspected exposure, unlock the original, choose **Recovery → Migrate to new vault**, choose a new filename and a different password, and store the new recovery key separately. The desktop reads every entry back before publishing the new vault. Test both unlock methods before moving on. Existing copies remain usable with their original credentials.

Android requires the separate launcher passphrase for each Add, Remove and Launch. Choose a local document first, then authenticate. If a transfer is interrupted, keep the original and inspect only the new destination in Files. Choose a fresh destination for the retry. After changing credentials, use **Verify & list files** and acknowledge the outcome.

The CLI supports the core file and launcher operations. Migration is available in the desktop Recovery view. Run `rhk --help` for argument order. Passwords and keys are read from the terminal. Do not record the terminal during recovery setup.

## Source handoff

The source ZIP contains the verified Gradle wrapper and the original project tree. It excludes SDKs, caches, credentials, app packages and private vaults. Prepare build dependencies once using the [platform guide](docs/PLATFORMS.md#build-environment-and-offline-preparation). On a prepared Linux host, `python3 scripts/source.py` recreates the ZIP and `scripts/smoke-source.sh` tests it outside the checkout with networking isolated. See the [review report](CODEX_REPORT.md) for what ran on each platform.

## Build, review and continue

- [Platform requirements, sources and offline builds](docs/PLATFORMS.md)
- [Architecture](docs/ARCHITECTURE.md) · [File format](docs/VAULT-FORMAT.md) · [Credential recovery](docs/RECOVERY.md)
- [Threat model](docs/THREAT-MODEL.md) · [Security](SECURITY.md) · [Contributing](CONTRIBUTING.md) · [Dependency inventory](docs/DEPENDENCIES.md)
- [Evidence and limitations](CODEX_REPORT.md) · [Milestones](PLAN.md)
