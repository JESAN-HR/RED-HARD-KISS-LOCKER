# Earlier Linux preview · kiss 0.2

For the current DEB and application locks, use [kiss 0.4 instructions](APP-LOCKS.md). The older Protect button described here applied only to PIN shortcuts. The preview build script now writes to the new version's folder.

Use a disposable Linux account and sample files. This is a local, unsigned x86-64 test build. It shares launcher settings with earlier desktop builds in the same account. Close other copies first. Avoid alternating versions on a real profile because older programs can drop the new reset field when saving.

## Open the locker

Open `dist/linux-test/kiss-0.2` in Files. Double-click **RED-HARD-KISS-LOCKER** and choose **Run** if prompted. If the executable bit was lost during transfer, open Properties and allow the file to run as a program. The standalone file opens the GUI without installation.

For a menu entry, open **RED-HARD-KISS-LOCKER-amd64.deb** with your package installer. This preview uses Debian version `0.1.0~alpha2`. The portable archive also contains the CLI. The AppImage was tested using `--appimage-extract-and-run`. Normal FUSE mounting remains unverified.

The GUI needs glibc 2.35 or newer, OpenGL and an X11 or Wayland session. This is a library requirement, not certification of every Ubuntu release. See [installation and removal](../INSTALLATION.md) for dependencies. To verify the complete preview directory, run `sha256sum -c SHA256SUMS` there.

## Test the changes

1. In **Applications**, search for a trusted test app and choose **Protect**. Confirm the selected application. You can also choose **Set up launcher** before picking an app.
2. Set a PIN or password of at least four characters. Longer passwords are harder to guess. For reset testing, check **Set a separate admin reset code** and enter a unique code of at least eight characters twice. Save it separately.
3. Close the locker, reopen it and try an incorrect PIN. Navigation should remain hidden. Unlock with the correct PIN and select **Launch**. This requires the PIN again. A direct launch from your desktop is outside the locker.
4. Returning users can unlock with the previous launcher password. Choose **Settings → Change launcher PIN** to keep the existing app list. Use **Set admin reset code** to enroll or **Change admin reset code** to replace it.
5. On a disposable profile, choose **Lock now → Forgot PIN? Use admin reset code**. Enter the reset code, check the confirmation and choose **Reset launcher**. The launcher should return to first-run setup. This clears its saved apps, PIN and reset settings. It cannot recover vault contents or change an operating system account.
6. For a separate vault test, choose **Vault → Create vault**. Accept the suggested new filename or use **Browse**. Use a strong, separate password and follow the [recovery drill](RECOVERY.md). A four-digit PIN cannot protect an encrypted vault.

The catalog lists supported desktop entries. Custom command lines, terminal apps and some container launchers may be absent. Use **Refresh** after installing an app or **Browse for another app** for a trusted standalone executable. Review the path on the confirmation screen.

## Repeat the build

With the project's offline release dependencies, Ubuntu sysroot and pinned AppImage runtime prepared, run `scripts/linux-preview.sh` at the project root. It builds and verifies all four Linux formats in a separate directory. Run `RHK_GUI="$PWD/dist/linux-test/kiss-0.2/RED-HARD-KISS-LOCKER" scripts/test-ui.sh launcher` for the disposable Xvfb setup, restart, PIN change and reset test. Keep future Linux previews separate from the reviewed public candidate.
