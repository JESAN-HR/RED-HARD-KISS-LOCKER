# Uninstall and rollback

> [!WARNING]
> **Experimental alpha. Use disposable files.** If you lose both your vault password and recovery key, the maintainers cannot restore access. Reinstalling the app or operating system will not decrypt your files. Save the key separately and test an external encrypted backup before uninstalling or clearing storage.
>
> Read the [data-loss disclaimer](../DISCLAIMER.md) and [recovery guide](RECOVERY.md).

## Linux DEB with application locks

Choose **Disable system locks** before removal to clear your service snapshot. Run `sudo -k` to clear cached authorization and then `sudo apt remove red-hard-kiss-locker`. Removal stops the package services. Ubuntu controls administrative authorization and may have cached it. KISS cannot veto removal. See [scope and recovery](APP-LOCKS.md).

## Windows local test installer

Verify a separate backup. If [window guard](WINDOWS-GUARD.md) is enabled, right-click the red padlock near the clock, choose **Exit KISS…** and enter your launcher PIN. In older guard builds use **Applications → Exit KISS and stop guarding**. Clicking X leaves the guard running. Remove KISS under Windows Settings → Apps → Installed apps. The uninstaller removes its own optional sign-in shortcut and leaves vaults and user settings in place.

## Portable desktop

1. Finish any in-progress writes. Make an independent encrypted backup, reopen it and compare a disposable export before removal. Keep the saved recovery sheet elsewhere.
2. Lock and close the application. Remove the extracted **program folder only**. No background service or updater was installed. Removing a launcher never closes running applications. Direct invocation remains possible.
3. Move launcher preferences and the separate appearance.json aside for a clean reinstall. On Linux see the XDG location in [architecture](ARCHITECTURE.md). On Windows use the user's roaming AppData directory under rhk and RED-HARD-KISS-LOCKER, in the config folder. CLI profile paths were supplied explicitly. Keep vaults and backups outside these locations.
4. Extract a fresh package. Open a retained file with its original password or choose Recovery and use its matching key. Setting up another launcher or creating a new vault cannot unlock the retained file.

## Separate-user lab policy

Only use the disposable lab described in [platforms](PLATFORMS.md). The Linux ACL is on the sample inode. Removing the launcher or administrator script leaves it in place. As the owner in the lab, inspect `getfacl -n /opt/rhk-demo/sample` and run `/policy rollback --owner-approved` before removing the restricted account. For independent rollback **only** if the fixture started as plain 0755, still has exactly the single added named-user entry and there were no other changes, run `setfacl -b /opt/rhk-demo/sample`. Compare the complete ACL with its baseline and relaunch from the guest shell. Do not remove an unrelated ACL. A replaced inode may lose this policy. UID reuse can affect a future account. The test VM discards its filesystem at poweroff.

The Windows preview installs nothing. Removing a client would not remove an independently configured AppLocker policy. Administrators must manage any pre-existing policy in its original local or domain authority. No enforcement or rollback script is supplied for Windows.

## Android

In the app, select **Choose encrypted backup destination**, use a trusted local provider and authenticate. Verify restore to a fresh private copy and keep a second copy offline. Uninstall normally through Settings. Android may remove all app-private vaults, preferences and Keystore keys. Reselect a surviving external document after reinstall and authenticate again. Android Private Space and other managed profiles have separate lifecycle rules. Removing a profile can delete everything inside it. No administrator enrollment, package suspension or uninstall block is part of this APK.

## Public alpha packages

On Ubuntu use `sudo apt remove red-hard-kiss-locker` after closing the app and testing an external backup. For a portable ZIP or tar archive, keep the verified vault outside the installation folder and delete only the extracted program files. For an AppImage, remove the file and any manually created menu entry. The Windows installer is not part of this alpha download. There is no acknowledgement requirement for removal.
