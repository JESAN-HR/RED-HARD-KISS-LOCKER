# RED-HARD-KISS-LOCKER continuation plan

**30 December 2026 · Offline alpha.** Continue from the existing Rust workspace and Kotlin app. Preserve GPL-3.0-only licensing, the v1 file format, recovery compatibility, launcher separation and the live glass interface. Use synthetic data and disposable guests. Do not apply OS policies on the host.

## Android App Guard · 2 January 2027

- [x] Fix the first-run PIN form and verify immediate app selection, lock and cold restart on a clean install.
- [x] Add explicit consent, PIN-controlled settings, essential app exclusions and a private foreground PIN screen. Preserve the existing Rust launcher and separate vault credentials.
- [x] Test the signed 0.1.1 APK on Android 15 x86-64. Verify the launcher, Recents, a notification, the alarms intent, Contacts, reboot, wrong PIN, cancellation and retry.
- [x] Run 23 tests per variant, lint, package and native library checks. Match the previous signing certificate and the installed APK bytes.
- [ ] Verify physical ARM64 devices, vendor background restrictions and additional Android versions. Complete the [Accessibility declaration](docs/ANDROID-GUARD.md) before Play submission. Keep publication under owner control.

## Local test handoff · kiss 0.6 · 1 January 2027

- [x] Preserve the Linux service and v1 vault format. Add a PIN-confirmed [Windows window guard](docs/WINDOWS-GUARD.md), a system tray icon, PIN-confirmed exit, optional installer sign-in shortcut and uninstall cleanup.
- [x] Test independent Win32 window detection, refusal, cancellation, approval, re-locking and the packaged PIN UI in Wine. Fix and retest Windows vault replacement and writer exclusion.
- [x] Verify Windows and Linux packaging and check the separate source inventory. Keep all uploads, commits and publication under owner control.
- [x] Rebuild the tray installer. Verify hidden startup, protected-window prompts, double-click, close to tray, Settings, Lock now, wrong PIN, cancelled exit, authenticated exit and uninstall with a synthetic profile in Wine. See [exit prompt](docs/evidence/windows-tray-exit-wine.png).
- [ ] Check native Windows 10/11 browsers, sign-in, Explorer restart, tray restore, update and removal. Windows pre-execution denial and system-wide Android access control remain outside this implementation.

## First public alpha candidate · kiss 0.5 · 31 December 2026

- [x] Preserve the v1 vault, desktop glass and Linux guard. Add a local Settings author card, external portfolio action and a matching README masthead. Test the browser handoff with an isolated recorder.
- [x] Require Android shortcut list unlock and fresh per-action authorization. Add label and package search. Separate launcher and vault credential validation.
- [x] Inspect NSIS variants and remove the optional Finish page associated with the 7-Zip diagnostic. Validate Windows resource identity, portable ZIP and installer payload parity.
- [x] Rebuild and exercise Linux packages in disposable environments, including v1 interoperability with kiss 0.4 and the host JVM bridge.
- [x] Check 17 tests and lint per Android build, both ABIs, 16 KiB alignment, signatures and permissions. Verify the isolated Linux kernel test, release links, source and review ZIPs.
- [x] Rebuild the Android debug APK offline from extracted source. Reject missing or substituted Gradle wrappers. Use `dist/kiss-0.5/private/reviewed-inputs.json` and the public SHA256SUMS to check the sealed local commit before any release.
- [ ] Before including Setup, exercise Windows 10/11 install, PIN launch, uninstall and sentinel retention. Before including an Android APK, verify approved signing and installed device behavior. No credentials in source.
- [ ] Require explicit owner approval before any remote change. No tag, upload, draft or publication as part of local preparation.

## Local Linux preview · kiss 0.4 · 31 December 2026

- [x] Replace the browser-specific service with [selection-based execution controls](docs/APP-LOCKS.md). Show the per-app kernel watch state. Preserve authenticated shortcuts and vault compatibility.
- [x] Use the launcher verifier on new execution requests. Add a separate opaque KISS password window and keep administrative service configuration separate.
- [x] Exercise prompt cancellation and wrong input, direct Firefox launch, multiple apps, account isolation, rule authentication and rollback in disposable displays and kernel guests.
- [x] Rebuild and verify the DEB, tarball, AppImage, GUI and checksums under `dist/linux-test/kiss-0.4`. Check isolated dpkg upgrade, removal, reinstall, virtual displays, Windows cross-target Clippy, extracted-source Android build, and both ZIP inventories.
- [x] Confirm the revised session socket on Ubuntu 24.04.5 with the restricted service capability set. Deny a wrong password, allow a correct one, challenge a symlink again and verify service removal restores both executables.
- [ ] Test complete graphical Snap sessions, running-instance activation, desktop login, reboot and package upgrades in a disposable graphical Ubuntu installation. Keep external publication on hold.

## Local Linux preview · kiss 0.3 · 31 December 2026

- [x] Distinguish PIN shortcuts from a kernel-level check for the installed Brave Stable binary. Show detected status and require explicit system administrator approval for activation and removal.
- [x] Package the optional service and Polkit action in the DEB only. Preserve launcher settings and vaults on removal. Never make test changes to the host security policy.
- [x] Test the packaged service under a disposable Linux kernel, including denial, approval, cancellation, file replacement, other users, missing authorization program, rollback and the real Snap browser ELF with `--version`. The minimal VM uses simulated authorization responses.
- [x] Verify 24 Rust tests, package manifests, isolated dpkg install/remove/reinstall, desktop regression tests, button cancellation and launcher reset. See [instructions](docs/BRAVE.md).
- [x] Confirm Ubuntu 24.04.5 login-session Polkit approval, bad password denial, repeat shortcut challenge and rollback using a synthetic executable. The first process-only agent failed to cover child launches. The revised harness uses the session listener tested interactively.
- [ ] Verify a full graphical Snap launch and agent dialog on a disposable Ubuntu desktop. Cover reboot, Snap updates and existing-window behavior. Keep the alpha release and external publishing on hold.

## Local Linux preview · kiss 0.2

- [x] Search installed desktop apps, offer one-click selection and preserve a file picker for standalone executables. Suggest a fresh vault location.
- [x] Require the launcher credential on reopen, manual lock, focus loss and inactivity. Accept four-character launcher PINs. Keep vault password requirements and file compatibility intact.
- [x] Let existing users change their launcher PIN without losing rules. Add an optional owner-enrolled reset code, explicit confirmation and a first-run reset that preserves vaults. Never ship a shared override.
- [x] Deliver the Linux GUI, Debian installer, portable archive, AppImage and checksums under `dist/linux-test/kiss-0.2`. Build a separate Linux test set for each future round of desktop changes. Keep previous release files unchanged.
- [x] Run 21 Rust tests, Windows cross-target Clippy, Linux profile and package tests, v1 interoperability and virtual display checks. See [test instructions](docs/LINUX-TEST.md), [captures](docs/GALLERY.md) and [results](CODEX_REPORT.md).
- [ ] Collect Linux user feedback on app coverage and first-run setup. Verify the Windows catalog on a native test VM. Keep the installer hold and obtain owner approval before updating any public release.

## Baseline and glass work

- [x] Implement the shared vault, launcher, offline recovery, backup, desktop UI, Android bridge, platform previews and portable packaging.
- [x] Preserve the top-right control, 20–100% live range, 85% reset, local preferences, foreground contrast, opaque sensitive transitions and compositing fallback. Keep Android in-app only.
- [x] Test original launch, recovery, failure, storage, install and UI flows. The earlier handoff contained 10 Rust tests and three JVM tests. The current totals below supersede those counts.

## Follow-up by priority

1. [x] Confirm the 109-file source export dropped a tracked wrapper. Verify the JAR and distribution with Gradle's published checksums. Pin the distribution. Package an explicit inventory and test intact, missing and substituted inputs. Honor an external Cargo target directory.
2. [x] Bind Android work to a request and live owner. Serialize recreation cleanup. Cancel between provider chunks. Stage privately, retain a warning for unverified output and journal password or recovery changes through acknowledgement.
3. [x] Authenticate each Android rule edit and launch with the separate launcher passphrase. Test denied, stale, timed-out and conflicting requests, the retry gate and host persistence across reload.
4. [x] Isolate expensive desktop operations, hide private state on lock, discard late results and serialize publication. Test a deliberately delayed operation and staged rollback.
5. [x] Offer explicit desktop migration to a new data key, separate recovery material and a fresh path. Compare complete readback and both credentials. Keep the original usable. Verify old and new Linux package interoperability.
6. [x] Keep Applications scope visible. Repeat the [minimal Linux VM checks](docs/evidence/linux-vm.txt). Keep Linux restricted to a sample and UID 20001. Keep Windows preview-only.
7. [x] Complete the [Ubuntu console-login comparison](docs/evidence/ubuntu.txt). Removing only CAP_DAC_OVERRIDE reproduced the unprivileged denial. Confirm owner access, denial after tool removal and independent rollback.
8. [x] Repeat release formatting, strict Clippy, 13 Rust tests, 12 JVM tests, lint, debug assembly, APK verification, Windows GNU cross-build and portable reinstall. Repeat Xvfb and all five display modes. Verify 20 opacity captures, separate default and compact views and KWin X11 blur.
9. [x] Record [native and emulator limits](docs/evidence/emulator.txt). The Android guest ran the Rust test. Its system watchdog stopped the process before a usable APK session. Verify both ZIPs, report, evidence, disconnected extraction and adjacent SHA-256 files.

## Verification and next work

- [Build and platform guide](docs/PLATFORMS.md) · [Code review and evidence](CODEX_REPORT.md) · [Recovery drill](docs/RECOVERY.md)
- [ ] Test the complete installed Android app on an accelerated, disposable emulator. Exercise navigation, denied and successful rule edits across restart, slow and rejected provider writes, stop, rotation, process death, local backup, uninstall and clean recovery. Use a separate test device for strong biometric enrollment, cancellation and invalidation.
- [ ] Run Windows binaries, file recovery, Hello cancellation, native DWM and fallback and read-only AppLocker evaluation on a disposable Windows VM. Keep enforcement disabled.
- [ ] Validate session locking and real suspend, screen-reader use and Wayland blur on a compositor advertising the native protocol. Assess actual disk exhaustion and abrupt power loss in disposable environments.
- [ ] Arrange independent security review before production use. Managed-device features and threshold recovery remain outside the current personal build.

Recompute the implementation identifier after source or allowlist changes. Refresh the affected evidence and use `scripts/source.py`, `scripts/smoke-source.sh`, `scripts/review.py` and `scripts/verify-handoff.py` in that order. Preserve any local edits when continuing.

## First public alpha preparation

- [x] Freeze the original nine-file distribution, verify the archive and examine nested formats. Keep the public candidate and private test files separate.
- [x] Add the offline disclaimer, desktop and Android creation acknowledgements and CLI recovery guidance. Preserve the v1 format and existing access paths.
- [x] Complete acknowledgement, compatibility, cancellation, device-independent Android and packaged desktop validation.
- [x] Rebuild all formats with path remapping and notices. Inspect the installer and hold it pending native Windows tests.
- [x] Review dependency rights and repository privacy. Check the curated release, corresponding source, GitHub preview and offline release gates. See [the review report](CODEX_REPORT.md) and [release procedure](docs/RELEASE.md).
- [x] Keep the five eligible packages in an eleven-asset allowlist. Keep NSIS setup and all three Android builds private. Use the final local commit and private inventory for the dry run.
- [ ] Obtain separate owner approval before any external action. Android release signing and installed testing require a later trusted environment.
