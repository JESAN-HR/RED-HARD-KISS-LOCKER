# Historical Brave system lock · kiss 0.3 Linux test build

This page applies only to kiss 0.3. See [the current Linux guide](APP-LOCKS.md).

**Use a disposable desktop account first.** This experimental feature protects new executions of installed Brave Stable for one Linux account. Keep a separate working administrator login available. It runs offline. The DEB ships the service and its Polkit action. Installing the package does not enroll any accounts.

| Feature | What it covers | What you enter |
| --- | --- | --- |
| Protect Brave | A new execution of a watched Brave program from the desktop, a shortcut, a link or the terminal | Your Linux account's authentication through the system dialog |
| Add a PIN shortcut | Opening an app through KISS and unlocking a configured launcher | The launcher PIN |
| Vault | Encrypted copies of files you explicitly import | The independent vault password or its recovery key |

The vault is a file you create and open in KISS. Importing a document copies it into that encrypted file. Keep the original and test recovery with disposable files. The vault does not encrypt your browsing history or original documents. See the [recovery guide](RECOVERY.md).

## Install and test

From the repository root on Ubuntu x86-64 with systemd, Polkit, a desktop authentication agent and kernel fanotify permission support, run these commands.

```sh
cd dist/linux-test/kiss-0.3
sha256sum -c SHA256SUMS
sudo apt install ./RED-HARD-KISS-LOCKER-amd64.deb
red-hard-kiss-locker
```

1. Quit Brave completely, including any background instance. Unlock KISS with your existing PIN if prompted.
2. In **Applications**, click **Protect Brave** in the Linux system lock card. Approve the administrator request from Ubuntu. An old PIN shortcut alone does not turn this on.
3. Wait for **Watching Brave**. That indicates a matching kernel watch for each detected stable browser installation. If the status stays unconfirmed, check the service and do not assume protection.
4. Close KISS. Start Brave in the desktop menu and cancel the system prompt. No new browser should open. Run `brave` in a terminal and enter your Linux password in the system dialog. Quit the browser fully, then repeat with a desktop shortcut. Every independent execution should prompt. If a dialog is missing, check whether an existing window was simply activated.
5. Use **Disable system lock** to turn it off. Administrator approval controls the service independently of launcher reset. The setting survives logout and reboot. Disable it before deleting or reassigning the account.

### Check or recover from a terminal

Run as the affected desktop user. Never run the GUI with sudo.

```sh
systemctl status "rhk-brave@$(id -u).service"
sudo systemctl disable --now "rhk-brave@$(id -u).service"
```

An administrator in a separate account can substitute the affected numeric UID. If the graphical enrollment dialog is unavailable, an administrator can enable the instance with `sudo systemctl enable --now "rhk-brave@$(id -u).service"` from the target account. A working Polkit agent is still required for authorization.

To uninstall, use the following commands. The first clears the current terminal's cached sudo authorization. The system's sudo policy determines whether another password is required. The KISS PIN cannot veto an administrator.

```sh
sudo -k
sudo apt remove red-hard-kiss-locker
```

The package removal scripts stop the watch services and disable enrolled instances. No system login, browser file, launcher profile or vault is removed by those scripts.

## Boundaries

- Only the stable browser ELF in the standard native package and numeric Brave Snap revisions is supported. The shared Snap dispatcher, other applications, Flatpak, custom copies and other accounts are outside the lock. No shell, login manager, sudo rule or browser file is patched.
- The check covers execution, not switching to a window or sending a message to a running browser. Chromium re-execution from the same running image is exempt to permit browser subprocesses. A separate permission request while a prompt is pending is denied. Cancellation, failure, a missing agent and a 60-second timeout deny the intercepted request.
- A stopped or crashed service cannot enforce a watch. A new installation or update can briefly run before the next scan. The service refreshes its watches about once per second. Verify after updates. A failed service, unsupported kernel, alternate binary or privileged administrator can defeat this control. Keep your desktop locked when unattended.
- A Linux login password, biometric or other system-approved method depends on your authentication configuration. KISS never receives the Linux password. A passwordless account or a local Polkit override can weaken the result.
