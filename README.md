![RED-HARD-KISS-LOCKER — Offline app controls and an encrypted file vault](docs/badges/masthead.svg)

[![Experimental alpha](docs/badges/alpha.svg)](docs/RELEASE_NOTES.md) [![GPL-3.0-only](docs/badges/license.svg)](LICENSE) ![Build targets Linux, Windows and Android](docs/badges/targets.svg)

[Downloads](#downloads) · [Quick start](#quick-start) · [Screenshots](#screenshots) · [Security](#security) · [Source builds](#source-builds) · [Author](#author)

**Choose which apps ask for a PIN. Keep encrypted copies of files you care about.** KISS runs locally, with no account, hosted service or online key recovery.

On Ubuntu, close a protected app and start it again from the terminal. Even with KISS closed, a supported launch can bring up the password window below. Look for **System locked** beside the app first.

| Select a program | Approve a new launch |
| --- | --- |
| ![Selected Linux applications before service activation](docs/evidence/kiss-app-locks.png) | ![KISS password prompt for a new Firefox process](docs/evidence/kiss-prompt.png) |

**Three controls, three different jobs**

| Control | What it protects | Where it stops |
| --- | --- | --- |
| **System locks** | Fresh executions of watched programs on Linux, including menu and terminal launches | Requires the DEB and an active service. Existing sessions, other copies and unsupported programs remain accessible. |
| **PIN shortcuts** | Launches and shortcut edits inside KISS on Linux, Windows and Android | Other launchers and direct starts bypass a shortcut. |
| **File vault** | Copies you import, encrypted under a separate password with offline recovery | Originals, exports and browser history remain readable outside the vault. |

> [!WARNING]
> **Experimental alpha. Use disposable files.** If you lose both your vault password and recovery key, the maintainers cannot restore access. Reinstalling the app or operating system will not decrypt your files. Save the key separately and test an external encrypted backup before uninstalling or clearing storage.
>
> Read the [data-loss disclaimer](DISCLAIMER.md) and [recovery guide](docs/RECOVERY.md).

## Downloads

**Release candidate.** These links activate when the first alpha is published. Choose a build from [v0.1.0-alpha](https://github.com/JESAN-HR/RED-HARD-KISS-LOCKER/releases/tag/v0.1.0-alpha). Compare its SHA-256 with [SHA256SUMS](https://github.com/JESAN-HR/RED-HARD-KISS-LOCKER/releases/download/v0.1.0-alpha/SHA256SUMS) before running it. All desktop builds are unsigned.

| Platform | Recommended test build | How to start |
| --- | --- | --- |
| Ubuntu x86-64 | **[Debian package](https://github.com/JESAN-HR/RED-HARD-KISS-LOCKER/releases/download/v0.1.0-alpha/RED-HARD-KISS-LOCKER-amd64.deb)** · GUI tested on Ubuntu 26.04.1 | Install the local file with APT and open it from Applications. |
| Windows x64 | **[Portable ZIP](https://github.com/JESAN-HR/RED-HARD-KISS-LOCKER/releases/download/v0.1.0-alpha/RED-HARD-KISS-LOCKER-windows-x86_64.zip)** · native execution untested | Extract into a new folder and open the portable EXE in a test VM. |
| Android 11+ · ARM64, x86-64 | [Build from source](docs/PLATFORMS.md#first-time-android-prefetch-with-connectivity) | Android APK pending release signing and device testing. |

<details>
<summary>Other formats and installation details</summary>

- [Linux AppImage](https://github.com/JESAN-HR/RED-HARD-KISS-LOCKER/releases/download/v0.1.0-alpha/RED-HARD-KISS-LOCKER-x86_64.AppImage) · x86-64. Make it executable and use the tested extraction mode below. FUSE mounting is unverified.
- [Linux portable tar.gz](https://github.com/JESAN-HR/RED-HARD-KISS-LOCKER/releases/download/v0.1.0-alpha/RED-HARD-KISS-LOCKER-linux-x86_64.tar.gz) · x86-64. Extract and run `./red-hard-kiss-locker`. The GUI needs glibc 2.35+, OpenGL and X11 or Wayland.
- [Windows portable EXE](https://github.com/JESAN-HR/RED-HARD-KISS-LOCKER/releases/download/v0.1.0-alpha/RED-HARD-KISS-LOCKER-PORTABLE.exe) · x64. Standalone GUI, unsigned and untested on Windows. Setup is withheld pending native install/removal tests.
- Android debug builds remain development-only. The unsigned app bundle is a store input.
- [Installation and checksums](INSTALLATION.md) · [Release notes](https://github.com/JESAN-HR/RED-HARD-KISS-LOCKER/releases/download/v0.1.0-alpha/RELEASE_NOTES.md) · [Third-party notices](https://github.com/JESAN-HR/RED-HARD-KISS-LOCKER/releases/download/v0.1.0-alpha/THIRD-PARTY-NOTICES.txt)

</details>

[All eligible desktop downloads in one ZIP](https://github.com/JESAN-HR/RED-HARD-KISS-LOCKER/releases/download/v0.1.0-alpha/RED-HARD-KISS-LOCKER-v0.1.0-alpha-PUBLIC.zip) · [Matching source and build inputs](https://github.com/JESAN-HR/RED-HARD-KISS-LOCKER/releases/download/v0.1.0-alpha/RED-HARD-KISS-LOCKER-v0.1.0-alpha-SOURCE.zip) · [Installation guide](https://github.com/JESAN-HR/RED-HARD-KISS-LOCKER/releases/download/v0.1.0-alpha/INSTALLATION.md)

## Quick start

### Test Android App Guard locally

The **0.1.1 test APK** adds optional protection when selected apps come to the foreground. Open **Applications → Enable App Guard**, review the disclosure, enter your KISS PIN and enable **KISS App Guard** in Android Accessibility settings. Unlock KISS again and look for **App Guard on**. Use **Select applications → Protect app** to add a supported app with a fresh PIN. The app starts before the prompt. Read the [setup and limitations](docs/ANDROID-GUARD.md) before testing.

### Test Windows window protection locally

In the **kiss 0.6 test build**, go to **Applications → Add → Enable window guard** and confirm with your KISS PIN. The guard minimizes supported windows after they appear and requests a PIN to restore them. Processes can run before authentication. Close KISS with **X** to keep the guard in the system tray. Double-click the red padlock to reopen it or right-click **Exit KISS…** and enter your KISS PIN to quit. The older public Windows build only guards KISS shortcuts. See the [Windows test and recovery guide](docs/WINDOWS-GUARD.md).

### Ask for a PIN on Ubuntu

After [verifying the download](INSTALLATION.md), run these commands in the folder containing the DEB.

```sh
sudo apt install ./RED-HARD-KISS-LOCKER-amd64.deb
red-hard-kiss-locker
```

1. In **Applications**, search for a nonessential app by name, choose **Select**, and set your KISS PIN. A longer password is safer.
2. Choose **Enable system locks** and approve service setup in Ubuntu. Wait for **System locked**. A row marked **Shortcut only** still allows launches outside KISS.
3. Quit the selected app completely, including background processes. Reopen it from the menu and cancel the prompt. Try again with your **KISS password**. Ubuntu administrator approval is for setting up the service.

[Supported programs, troubleshooting and removal](docs/APP-LOCKS.md)

### Try a vault with disposable files

**Try the offline demo first.** It creates temporary files, checks an authorized launch and recovery, and compares the exported bytes. Run the command for your package in its extracted folder, or from any terminal after Debian installation.

| Package | Command |
| --- | --- |
| Debian package | `rhk demo` |
| Linux portable folder | `./rhk demo` |
| AppImage | `./RED-HARD-KISS-LOCKER-x86_64.AppImage --appimage-extract-and-run --cli demo` |
| Windows ZIP in PowerShell | `.\rhk.exe demo` |

To try the interface, save a few words in `sample.txt` inside a disposable folder.

1. Choose **Vault → Create vault**. Use the suggested location or choose a new file with **Browse**. Confirm a separate, strong vault password. Save the new recovery key separately. Review the warning and check each statement only if it is true.
2. Choose **I understand — Create vault**. Unlock the new vault and import `sample.txt`. Keep the original.
3. Select **Lock now**. Unlock the launcher if prompted. Use **Recovery → Use recovery key** to reopen the same vault. Export the sample as `restored.txt`.
4. Compare the two files with `cmp sample.txt restored.txt` on Linux or `Get-FileHash sample.txt,restored.txt` in PowerShell. They should match. Originals and exports remain readable.
5. Save and verify an [external encrypted backup](docs/RECOVERY.md) before removing a copy.

## Screenshots

**Glass Mode** lets you see your desktop through the window while keeping the controls solid. Use the half-shaded circle beside **Lock now** to adjust the background from 20% to 100%. Reset restores 85%. Passwords and recovery keys get an opaque background.

| 30% | 50% | 85% |
| --- | --- | --- |
| ![KWin X11 at 30 percent](docs/evidence/glass/kwin-x11-30.png) | ![KWin X11 at 50 percent](docs/evidence/glass/kwin-x11-50.png) | ![KWin X11 at 85 percent](docs/evidence/glass/kwin-x11-85.png) |

These are real Linux captures with synthetic data. Android blends colors inside the app without an overlay. [See the full gallery, vault and blur comparison](docs/GALLERY.md).

## What works where

| Capability | Linux | Windows | Android |
| --- | --- | --- | --- |
| Launcher passphrase and rule edits | GUI tested | Built, untested | Host logic tested |
| Encrypted storage, offline recovery and backup | Runtime tested | Built, untested | JNI and host tests |
| Migrate to a fresh vault and data key | Desktop tested | Built, untested | Use a verified backup on desktop |
| Glass and optional blur | X11 and Wayland tested, KWin X11 blur tested | DWM untested | In-app blending only |
| Biometrics | Unsupported | Optional Hello launch check, untested | Strong biometric file listing, device test pending |
| OS enforcement | Optional [per-app execution guard](docs/APP-LOCKS.md) in the DEB | [Optional window guard](docs/WINDOWS-GUARD.md) in the local preview, after execution | Optional [App Guard](docs/ANDROID-GUARD.md) on foreground changes in 0.1.1 |

## Security

No hosted backend is required. The app stores no server-side keys. The optional portfolio button opens your browser after locking KISS. A document provider you select may synchronize files independently. Ordinary shortcuts cover only launches inside KISS. The Linux guard checks selected program files while running. Existing processes and a compromised user session remain outside its scope. There has been no independent security audit.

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

## Author

**[MD. Habibur Rahman Jesan](https://jesan-hr.github.io/PORTFOLIO/)** · Project creator and developer

Computer science undergraduate and aspiring AI/ML researcher.

[View my portfolio](https://jesan-hr.github.io/PORTFOLIO/) · [Contribute](CONTRIBUTING.md) · [Changelog](CHANGELOG.md) · [Validation report](CODEX_REPORT.md)

Released under [GPL-3.0-only](LICENSE). Bundled dependencies retain their own licenses.
