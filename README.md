# RED-HARD-KISS-LOCKER

An offline, password-protected app launcher and encrypted file vault for Linux, Windows and Android. Rust powers the native desktop interface and the vault used by the Kotlin Android app.

PIN shortcuts check apps opened through KISS. The local Linux DEB also offers optional [system locks for selected Linux apps](docs/APP-LOCKS.md). The vault encrypts copies of files you import.

> [!WARNING]
> **Experimental alpha. Use disposable files.** If you lose both your vault password and recovery key, the maintainers cannot restore access. Reinstalling the app or operating system will not decrypt your files. Save the key separately and test an external encrypted backup before uninstalling or clearing storage.
>
> Read the [data-loss disclaimer](DISCLAIMER.md) and [recovery guide](docs/RECOVERY.md).

[![Experimental alpha](docs/badges/alpha.svg)](https://github.com/JESAN-HR/RED-HARD-KISS-LOCKER/releases/tag/v0.1.0-alpha) [![GPL-3.0-only](docs/badges/license.svg)](LICENSE) ![Build targets Linux, Windows and Android](docs/badges/targets.svg)

[Downloads](#downloads) · [Screenshots](#screenshots) · [Quick start](#quick-start) · [Security](#security) · [Source builds](#source-builds)

![The KISS password window for a Firefox launch in a disposable display](docs/evidence/kiss-prompt.png)

**Local Linux preview · kiss 0.4** — Select apps under **Applications**, choose **Enable system locks** and approve service setup in Ubuntu. Wait for **System locked** on each row. Fresh launches of watched executables ask for your KISS password. Existing windows remain usable. [Install, test and remove the lock](docs/APP-LOCKS.md). The alpha links below refer to an older candidate.

Choose the half-shaded circle beside **Lock now** to adjust Glass Mode from 20% to 100%. Reset restores 85%. Preferences stay on the device. Compatible desktops can blur the background. Password and key screens become opaque. Android blends colors inside the app without an overlay.

## Downloads

Choose a build from [v0.1.0-alpha](https://github.com/JESAN-HR/RED-HARD-KISS-LOCKER/releases/tag/v0.1.0-alpha). Compare its SHA-256 with [SHA256SUMS](https://github.com/JESAN-HR/RED-HARD-KISS-LOCKER/releases/download/v0.1.0-alpha/SHA256SUMS) before running it. All desktop builds are unsigned.

| Platform | Recommended test build | How to start |
| --- | --- | --- |
| Ubuntu x86-64 | **[Debian package](https://github.com/JESAN-HR/RED-HARD-KISS-LOCKER/releases/download/v0.1.0-alpha/RED-HARD-KISS-LOCKER-amd64.deb)** · GUI tested on Ubuntu 26.04.1 | Install the local file with APT and open it from Applications. |
| Windows x64 | **[Portable ZIP](https://github.com/JESAN-HR/RED-HARD-KISS-LOCKER/releases/download/v0.1.0-alpha/RED-HARD-KISS-LOCKER-windows-x86_64.zip)** · native execution untested | Extract into a new folder and open the portable EXE in a test VM. |
| Android 11+ · ARM64, x86-64 | [Build from source](docs/PLATFORMS.md#first-time-android-prefetch-with-connectivity) | Android APK pending release signing and device testing. |

<details>
<summary>Other formats and installation details</summary>

- [Linux AppImage](https://github.com/JESAN-HR/RED-HARD-KISS-LOCKER/releases/download/v0.1.0-alpha/RED-HARD-KISS-LOCKER-x86_64.AppImage) · x86-64. Make it executable and use the tested extraction mode below. FUSE mounting is unverified.
- [Linux portable tar.gz](https://github.com/JESAN-HR/RED-HARD-KISS-LOCKER/releases/download/v0.1.0-alpha/RED-HARD-KISS-LOCKER-linux-x86_64.tar.gz) · x86-64. Extract and run `./red-hard-kiss-locker`. The GUI needs glibc 2.35+, OpenGL and X11 or Wayland.
- [Windows portable EXE](https://github.com/JESAN-HR/RED-HARD-KISS-LOCKER/releases/download/v0.1.0-alpha/RED-HARD-KISS-LOCKER-PORTABLE.exe) · x64. Standalone GUI, unsigned and untested on Windows. Setup is withheld pending installer inspection and native install/removal tests.
- Android debug builds remain development-only. The unsigned app bundle is a store input.
- [Installation and checksums](INSTALLATION.md) · [Release notes](https://github.com/JESAN-HR/RED-HARD-KISS-LOCKER/releases/download/v0.1.0-alpha/RELEASE_NOTES.md) · [Third-party notices](https://github.com/JESAN-HR/RED-HARD-KISS-LOCKER/releases/download/v0.1.0-alpha/THIRD-PARTY-NOTICES.txt)

</details>

[All eligible desktop downloads in one ZIP](https://github.com/JESAN-HR/RED-HARD-KISS-LOCKER/releases/download/v0.1.0-alpha/RED-HARD-KISS-LOCKER-v0.1.0-alpha-PUBLIC.zip) · [Matching source and build inputs](https://github.com/JESAN-HR/RED-HARD-KISS-LOCKER/releases/download/v0.1.0-alpha/RED-HARD-KISS-LOCKER-v0.1.0-alpha-SOURCE.zip) · [Installation guide](https://github.com/JESAN-HR/RED-HARD-KISS-LOCKER/releases/download/v0.1.0-alpha/INSTALLATION.md)

## Quick start

**Try the offline demo first.** It creates temporary files, checks an authorized launch and recovery, and compares the exported bytes. Run the command for your package in its extracted folder, or from any terminal after Debian installation.

| Package | Command |
| --- | --- |
| Debian package | `rhk demo` |
| Linux portable folder | `./rhk demo` |
| AppImage | `./RED-HARD-KISS-LOCKER-x86_64.AppImage --appimage-extract-and-run --cli demo` |
| Windows ZIP in PowerShell | `.\rhk.exe demo` |

To try the interface, save a few words in `sample.txt` inside a disposable folder.

1. Choose **Vault → Create vault**. Use the suggested location in the preview or choose a new file with **Browse**. Confirm a separate, strong vault password. Save the new recovery key separately. Review the warning and check each statement only if it is true.
2. Choose **I understand — Create vault**. Unlock the new vault and import `sample.txt`. Keep the original.
3. Select **Lock now**. Unlock the launcher if prompted. Use **Recovery → Use recovery key** to reopen the same vault. Export the sample as `restored.txt`.
4. Compare the two files with `cmp sample.txt restored.txt` on Linux or `Get-FileHash sample.txt,restored.txt` in PowerShell. They should match. Originals and exports remain readable.
5. Save and verify an [external encrypted backup](docs/RECOVERY.md) before removing a copy.

## Screenshots

These are real Linux sessions with synthetic files. [View the gallery and native blur comparison](docs/GALLERY.md).

![KWin X11 with the live opacity control at 50 percent](docs/evidence/glass/kwin-x11-50.png)

![Locked vault with separate unlock and create controls](docs/evidence/dark.png)

![Verified, open vault showing a disposable example.txt and the Export button](docs/evidence/vault.png)

## What works where

| Capability | Linux | Windows | Android |
| --- | --- | --- | --- |
| Launcher passphrase and rule edits | GUI tested | Built, untested | Host logic tested |
| Encrypted storage, offline recovery and backup | Runtime tested | Built, untested | JNI and host tests |
| Migrate to a fresh vault and data key | Desktop tested | Built, untested | Use a verified backup on desktop |
| Glass and optional blur | X11 and Wayland tested, KWin X11 blur tested | DWM untested | In-app blending only |
| Biometrics | Unsupported | Optional Hello launch check, untested | Strong biometric file listing, device test pending |
| OS enforcement | Optional [per-app execution guard](docs/APP-LOCKS.md) in kiss 0.4 DEB | Read-only AppLocker preview | Unsupported |

## Security

No hosted backend is required. The app does not escrow keys. A document provider you select may synchronize files independently. Ordinary shortcuts cover only launches inside KISS. The Linux guard checks selected program files while running. Existing processes and a compromised user session remain outside its scope. There has been no independent security audit.

[Threat model](docs/THREAT-MODEL.md) · [Private reporting guidance](SECURITY.md) · [Known issues](KNOWN_ISSUES.md) · [Backup and removal](docs/UNINSTALL.md)

## Source builds

The eframe/egui desktop and CLI call the shared Rust vault directly. The Compose app uses a Rust JNI bridge and local document providers. See the [architecture](docs/ARCHITECTURE.md) and [v1 format](docs/VAULT-FORMAT.md).

With a current stable Rust toolchain and the [platform prerequisites](docs/PLATFORMS.md), run the following from the checkout. Initial dependency retrieval needs access to the package registries.

```sh
cargo fetch --locked
cargo build --locked --offline --release --workspace
./target/release/rhk demo
```

On Windows use `.\target\release\rhk.exe demo`. For Android see [SDK preparation and building](docs/PLATFORMS.md#first-time-android-prefetch-with-connectivity). The [alpha packaging guide](docs/RELEASE.md) covers the additional release inputs.

## Next steps

The next validation targets are native Windows installation and removal, signed Android restore and lifecycle tests, and broader Linux driver coverage. See [Contributing](CONTRIBUTING.md), [Changelog](CHANGELOG.md), [validation report](CODEX_REPORT.md) and [License](LICENSE). The project is GPL-3.0-only. Bundled dependencies retain their own licenses.
