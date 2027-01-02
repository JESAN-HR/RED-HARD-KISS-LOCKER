# Windows window guard · kiss 0.6 test build

The Windows guard asks for your KISS launcher PIN when a supported desktop window appears, including when another launcher opens it. **The program starts first.** Its window can briefly appear and its background processes can keep running. Use disposable data. This feature cannot provide the Linux guard's pre-execution check.

## First test

1. Exit any older KISS copy. Install the local x64 Setup EXE as your usual Windows user. To resume monitoring after sign-in, select **Start KISS at sign-in when window guard is enabled** in the installer. The portable EXE needs a manual start after each sign-in.
2. Open KISS and select **Applications**. Find a regular desktop app under **Installed apps** and choose **Add**. If missing, choose **Browse for another app…** and select the actual program EXE. Avoid shortcuts, update helpers and shared launchers.
3. Create or enter your KISS launcher PIN. Choose **Enable window guard**, review the scope and confirm with the same PIN. Neither your Windows password nor the vault passphrase is needed. Only use this feature with applications you control.
4. Check that the row reads **Window guard • after launch**. This identifies an eligible executable. Verify coverage with the next step. A **PIN shortcut only** row has no outside protection.
5. Quit the selected program completely. Close KISS using **X**. Look for the red padlock in the system tray near the clock. Check the **^** overflow menu if it is hidden. Open the selected app from Start or its normal shortcut. The window should minimize and KISS should display the executable path. If KISS flashes on the taskbar, select it. Enter the PIN only into the KISS window.
6. Try Cancel, a wrong PIN, then the correct PIN. After cancellation, click the minimized program again to retry. The correct PIN should restore just that window. Minimize the app, wait a moment and restore it to confirm another prompt. Test the EXE directly and repeat with a different app.

![Packaged KISS PIN prompt for a synthetic sample in Wine](evidence/windows-guard-wine.png)

This capture shows the packaged Windows GUI with a test application in Wine on an isolated virtual display.

## Tray controls

With the guard enabled, **X** or **Alt+F4** locks KISS and hides its window. The sign-in option also sends KISS to the tray after initialization. You may briefly see the window. If the notification icon cannot be registered, KISS minimizes to the taskbar so you can still reach it.

Double-click the padlock to reopen KISS. Right-click for these actions.

- **Open KISS** brings back the launcher.
- **Lock now** locks KISS and revokes existing window approvals and any unused launch approval. The guard checks visible windows again.
- **Settings** requests authentication before opening Settings.
- **Exit KISS…** requires a fresh launcher PIN or password, even after a recent unlock. A wrong PIN leaves KISS running. Cancel or press Escape to return to the tray. Successful exit stops monitoring until KISS starts again.

![Exit confirmation in the installed Windows build under Wine](evidence/windows-tray-exit-wine.png)

## Limits and recovery

- The guard applies to all supported saved entries and future additions. It runs in the current user session. It never elevates, terminates processes, changes executable permissions or writes AppLocker policy.
- KISS polls visible top-level windows roughly every 140 milliseconds. There is a race before minimization. Notifications, previews, audio, automation and network activity can continue. Switching away alone leaves an approved window accessible. Close or minimize the program before sharing your device.
- Existing windows can be reused by a browser. Apps that delegate to another EXE, custom windows without a minimize button, elevated apps, Store apps, system tools, child dialogs and other accounts may be missed. Stopping KISS or modifying its user-owned profile can bypass the guard. If a window stays usable, treat the app as unprotected.
- Select **Applications → Disable window guard** and enter your KISS PIN to keep ordinary shortcuts only. **Exit KISS and stop guarding** also asks for your PIN. The exit prompt only applies to normal app actions. A forced stop or Windows shutdown can end monitoring without a prompt. Windows Task Manager remains available for emergency recovery. Save your work and avoid forced termination during vault operations.
- Before updating or uninstalling, verify an external vault backup and exit KISS fully. Use Windows Settings → Apps → Installed apps to uninstall. The installer removes its own sign-in shortcut. Launcher settings and vaults remain on disk. Reinstallation can pick up a previously enabled guard.

## Validation

On a disposable interactive Windows machine with the Rust toolchain, the targeted test can be run from the project root.

```powershell
cargo test --release --locked -p red-hard-kiss-locker -- --ignored --exact windows_guard::tests::direct_window_requires_pin
```

The test uses a synthetic executable and private test profile. Wine compatibility results are in CODEX_REPORT.md. Native Windows, real browser behavior and reboot remain unverified.
