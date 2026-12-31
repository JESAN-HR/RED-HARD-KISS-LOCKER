# Linux app locks · kiss 0.5

Use the **amd64 DEB** on a graphical Ubuntu system with systemd, a user session manager, an administrator authorization agent and kernel fanotify execution permission support. Start with disposable data and a nonessential application. Installation leaves the service off. The portable files do not install the service.

## Install and test

Run these commands from the folder where you saved the verified download.

```sh
sudo apt install ./RED-HARD-KISS-LOCKER-amd64.deb
red-hard-kiss-locker
```

1. Quit the selected applications completely. A browser can stay running after its last window closes.
2. Open **Applications**, search for an installed app and choose **Select**. Save your KISS launcher PIN or password, or confirm the existing one. A longer password is harder to guess.
3. Choose **Enable system locks**. Ubuntu requests administrator approval for the per-account service. If KISS locks on focus loss, reopen it with your KISS password.
4. Check each saved row. **System locked** means the service reported a successful kernel watch and KISS found the session socket. **Shortcut only** means you cannot rely on protection outside KISS. An unsupported entry stays available as a launcher shortcut.
5. Close KISS. Open the app from the menu or terminal. For Firefox, try `firefox`. Cancel the KISS dialog and confirm the new launch fails. Repeat with your KISS password. Test a second app independently. Existing windows can be activated without starting a process.
6. Add or remove more apps using the same KISS password. Changes to the list and PIN are sent to the service after local authentication. Wait for the saved rows to update. If the list or PIN differs, choose **Repair system locks** to replace the service snapshot with your current KISS settings.

The standalone password window is opaque and requires a fresh response. There are three attempts and a 60-second deadline. Closing, cancelling, a missing prompt or an invalid response denies the pending execution while the service is active. A second simultaneous request is denied. Launching through KISS also performs its independent shortcut check and can ask twice. The encrypted file vault is separate. It stores copies you import, leaving other files, browser history and app data unchanged.

## Coverage and recovery

- The guard watches the selected user's fresh executions of verified program files. A desktop menu, terminal, wrapper or symbolic link that reaches one of those files hits the same check. A same-image internal re-execution is allowed so browser helpers can start.
- Coverage depends on visible system desktop entries and dedicated executable files. The resolver checks conventional native layouts, known vendor wrappers and numeric Snap revisions. Shared interpreters, system recovery tools, the Snap dispatcher, user-writable installs and arbitrary paths are excluded. Flatpak, stand-alone AppImages, unusual launchers and alternate copies have no general coverage. Explicitly passing a script to an interpreter can bypass a direct script watch.
- A running service can still miss a replacement before its next scan, a new or different executable, remote activation of an existing process or execution in another account. The service is a local deterrent. It cannot defend against an administrator or a compromised desktop. A stopped or crashed service cannot enforce a watch.
- Only the DEB installs the service. Upgrading from kiss 0.3 retires its Brave-only service and requires explicit enrollment. Select Brave in the list if you want to continue protecting it.
- A launcher reset preserves vaults and existing system rules. Enroll a fresh launcher and choose **Repair system locks**, or use **Disable system locks**. An administrator can always stop the service. System administration and package removal remain under Ubuntu's control.

Inspect or disable the service from the enrolled account.

```sh
systemctl status "rhk-guard@$(id -u).service"
systemctl --user status rhk-prompt.socket
sudo systemctl disable --now "rhk-guard@$(id -u).service"
```

The last command leaves the root-only rule snapshot on disk. **Disable system locks** in KISS also removes that snapshot. See [uninstallation](UNINSTALL.md) and [test evidence](../CODEX_REPORT.md).
