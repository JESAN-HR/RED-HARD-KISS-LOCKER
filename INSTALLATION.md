# Try RED-HARD-KISS-LOCKER v0.1.0-alpha

> [!WARNING]
> **Experimental alpha. Use disposable files.** Losing both a vault password and its matching recovery key can make access permanently impossible. The maintainers cannot reset them. Reinstalling will not decrypt the files. Store the key separately and verify an external encrypted backup before clearing storage or uninstalling.
>
> Read the [disclaimer](DISCLAIMER.md) and [recovery drill](docs/RECOVERY.md) in the desktop bundle.

## Ubuntu DEB · kiss 0.5

Use the [Linux installation and rollback guide](docs/APP-LOCKS.md) for system locks. The service requires explicit activation and uses the KISS launcher password for new executions.

## Verify your download

Use a fresh directory. From this release, save the SHA256SUMS file alongside your chosen download. The outer manifest covers individual assets including the complete public ZIP. A second manifest inside the ZIP covers the extracted files. Compare against a trusted copy. Checksums alone cannot verify publisher identity.

On Linux, check only the downloaded package, then install the verified local file.

```sh
grep '  RED-HARD-KISS-LOCKER-amd64.deb$' SHA256SUMS | sha256sum -c -
sudo apt install ./RED-HARD-KISS-LOCKER-amd64.deb
rhk demo
red-hard-kiss-locker
```

To check every file after extracting the public ZIP, run `sha256sum -c SHA256SUMS` inside its top-level folder. In PowerShell, use this example for the individual portable ZIP.

```powershell
$file = 'RED-HARD-KISS-LOCKER-windows-x86_64.zip'
$expected = @(Get-Content .\SHA256SUMS | Where-Object { $_.EndsWith("  $file") })
if ($expected.Count -ne 1) { throw 'Missing or duplicate checksum' }
if ((Get-FileHash -Algorithm SHA256 -LiteralPath $file).Hash -ne $expected[0].Substring(0,64)) { throw 'Checksum mismatch' }
Expand-Archive -LiteralPath $file -DestinationPath .\alpha-test
Set-Location .\alpha-test\RED-HARD-KISS-LOCKER
.\rhk.exe demo
```

## Linux x86-64

The GUI requires glibc 2.35 or later, libgcc_s, X11 or Wayland, xkbcommon and usable OpenGL/EGL drivers. A matching XDG portal backend enables file pickers. Full paths also work. Check `uname -m` and `getconf GNU_LIBC_VERSION`. Only the Ubuntu 26.04.1 desktop was exercised. APT can need a local cache or network to install missing system libraries. The app needs no server.

- **Debian package** — Use the commands above. It adds the launcher, CLI, desktop entry and icons. For offline use, prepare the dependencies listed by `dpkg-deb -f RED-HARD-KISS-LOCKER-amd64.deb Depends` in advance. Remove with `sudo apt remove red-hard-kiss-locker`.
- **Portable tar** — Run `tar -xzf RED-HARD-KISS-LOCKER-linux-x86_64.tar.gz`, then `cd RED-HARD-KISS-LOCKER`. Run `./rhk demo` and `./red-hard-kiss-locker`. For optional menu registration, copy the included desktop entry to your local applications directory, using absolute Exec and Icon paths.
- **AppImage** — Use the following tested extraction mode on a system with executable temporary storage. You can also try normal launch on systems with FUSE. Direct mounting was unavailable during validation.

```sh
chmod +x RED-HARD-KISS-LOCKER-x86_64.AppImage
./RED-HARD-KISS-LOCKER-x86_64.AppImage --appimage-extract-and-run --cli demo
./RED-HARD-KISS-LOCKER-x86_64.AppImage --appimage-extract-and-run
```

## Windows x64

These unsigned GNU cross-builds are experimental. No native Windows test was available. Use a disposable Windows 10/11 x64 VM with OpenGL drivers. Keep operating-system protections enabled. Open `RED-HARD-KISS-LOCKER-PORTABLE.exe` directly or extract the ZIP and run the same file inside. Only the ZIP includes the separate CLI. The GUI saves preferences in your profile. The local kiss 0.6 installer includes optional sign-in startup. Enable the [Windows window guard](docs/WINDOWS-GUARD.md) with your KISS PIN. Direct execution remains possible. The guard asks to restore supported windows after launch. Before upgrading from the previous preview, choose **Applications → Exit KISS and stop guarding**. In the tray build, close with **X** to keep monitoring. To quit, right-click the red padlock near the clock and select **Exit KISS…**, then enter your KISS launcher PIN. Native testing remains pending.

## Android

The local 0.1.1 test APK targets Android 11+ ARM64 and x86-64. Back up real vaults before upgrading. Keep the existing installation intact if Android rejects a signature mismatch. See the matching source archive for build instructions. A debug APK is for development. In Applications, set a KISS PIN, unlock your shortcuts, then search by app name or package. Re-enter the PIN for each change or launch. For launches outside KISS, follow the [App Guard guide](docs/ANDROID-GUARD.md). It requires separate consent and user activation in Accessibility settings. The AAB cannot be installed directly.

## Safe removal

Run the app in a private test profile. Create a disposable vault, store its key separately and import a small file. Reopen with the recovery key. Compare a new export with the original. Verify a second encrypted copy outside the program folder. PIN shortcuts do not protect direct launches or plaintext originals. If you enabled Linux system locks, follow the [rollback steps](docs/APP-LOCKS.md) before removing the DEB.

Before removal, verify the independent backup, lock the vault and close the app. For portable builds remove only program files and shortcuts you created. Keep your vault and recovery material. Android uninstall, profile removal or clearing storage may destroy private data and device-bound keys. See [uninstall guidance](docs/UNINSTALL.md).
