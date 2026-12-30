# RED-HARD-KISS-LOCKER v0.1.0-alpha — First public alpha

Try an offline launcher and a v1 encrypted file vault with password or recovery-key access. This experimental pre-release includes adjustable desktop glass, cancellation during long operations, encrypted backups and migration to a fresh vault.

> [!WARNING]
> **Experimental alpha. Use disposable files.** If you lose both your vault password and recovery key, the maintainers cannot restore access. Reinstalling the app or operating system will not decrypt your files. Save the key separately and test an external encrypted backup before uninstalling or clearing storage.
>
> Read the [data-loss disclaimer](https://github.com/JESAN-HR/RED-HARD-KISS-LOCKER/blob/v0.1.0-alpha/DISCLAIMER.md) and [recovery guide](https://github.com/JESAN-HR/RED-HARD-KISS-LOCKER/blob/v0.1.0-alpha/docs/RECOVERY.md).

## Downloads

- **Linux x86-64** — [Debian package](https://github.com/JESAN-HR/RED-HARD-KISS-LOCKER/releases/download/v0.1.0-alpha/RED-HARD-KISS-LOCKER-amd64.deb) recommended on the tested Ubuntu desktop. [AppImage](https://github.com/JESAN-HR/RED-HARD-KISS-LOCKER/releases/download/v0.1.0-alpha/RED-HARD-KISS-LOCKER-x86_64.AppImage) and [portable archive](https://github.com/JESAN-HR/RED-HARD-KISS-LOCKER/releases/download/v0.1.0-alpha/RED-HARD-KISS-LOCKER-linux-x86_64.tar.gz) are also available.
- **Windows x64** — [Portable ZIP with GUI and CLI](https://github.com/JESAN-HR/RED-HARD-KISS-LOCKER/releases/download/v0.1.0-alpha/RED-HARD-KISS-LOCKER-windows-x86_64.zip) or [standalone GUI](https://github.com/JESAN-HR/RED-HARD-KISS-LOCKER/releases/download/v0.1.0-alpha/RED-HARD-KISS-LOCKER-PORTABLE.exe). Both are unsigned. Native execution is untested. The installer is withheld pending native validation and investigation of an inspection warning.
- **Android** — APK pending release signing and device testing. [Android source build](https://github.com/JESAN-HR/RED-HARD-KISS-LOCKER/blob/v0.1.0-alpha/docs/PLATFORMS.md#first-time-android-prefetch-with-connectivity).
- [Curated desktop bundle](https://github.com/JESAN-HR/RED-HARD-KISS-LOCKER/releases/download/v0.1.0-alpha/RED-HARD-KISS-LOCKER-v0.1.0-alpha-PUBLIC.zip) · [Matching source](https://github.com/JESAN-HR/RED-HARD-KISS-LOCKER/releases/download/v0.1.0-alpha/RED-HARD-KISS-LOCKER-v0.1.0-alpha-SOURCE.zip) · [Notices](https://github.com/JESAN-HR/RED-HARD-KISS-LOCKER/releases/download/v0.1.0-alpha/THIRD-PARTY-NOTICES.txt) · [GPL-3.0-only](https://github.com/JESAN-HR/RED-HARD-KISS-LOCKER/blob/v0.1.0-alpha/LICENSE)

## Verify and run

Download [SHA256SUMS](https://github.com/JESAN-HR/RED-HARD-KISS-LOCKER/releases/download/v0.1.0-alpha/SHA256SUMS) and the chosen file into a new folder. On Linux run `sha256sum RED-HARD-KISS-LOCKER-amd64.deb`. On Windows run `Get-FileHash -Algorithm SHA256 .\RED-HARD-KISS-LOCKER-windows-x86_64.zip`. Compare with the matching manifest line. Read the [installation guide](https://github.com/JESAN-HR/RED-HARD-KISS-LOCKER/releases/download/v0.1.0-alpha/INSTALLATION.md) before opening.

On Ubuntu, install the local package with `sudo apt install ./RED-HARD-KISS-LOCKER-amd64.deb` and run `rhk demo`. On Windows, extract the ZIP and run `.\rhk.exe demo` in a test VM. The demo creates synthetic data. The launcher checks requests made through it. Other launch paths remain available.

## Testing limits and feedback

Linux GUI testing used Ubuntu 26.04.1 virtual X11 and Wayland sessions. The Ubuntu Server guest has no desktop. The AppImage was exercised in extraction mode. No Windows desktop or fully booted Android test device was available. See [known issues](https://github.com/JESAN-HR/RED-HARD-KISS-LOCKER/blob/v0.1.0-alpha/KNOWN_ISSUES.md).

Use the [bug template](https://github.com/JESAN-HR/RED-HARD-KISS-LOCKER/blob/v0.1.0-alpha/.github/ISSUE_TEMPLATE/bug_report.md) for non-sensitive feedback. Follow [security guidance](https://github.com/JESAN-HR/RED-HARD-KISS-LOCKER/blob/v0.1.0-alpha/SECURITY.md) for private reports. Never include credentials, private paths, real vaults or recovery material. A selected provider can sync independently. Keep a separate verified backup.
