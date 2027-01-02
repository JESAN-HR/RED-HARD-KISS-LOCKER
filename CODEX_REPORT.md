# RED-HARD-KISS-LOCKER · kiss 0.6 local test builds

## Android App Guard · 2 January 2027

The signed Android 0.1.1 APK (version code 2) fixes the first-run setup form and adds an optional [foreground app guard](docs/ANDROID-GUARD.md). The service uses window-state package names and a private KISS PIN activity. It requests no view-tree access, gesture control, overlays or Internet permission. The existing launcher and vault credentials remain separate. No release was published.

A new PIN immediately showed the app selector. Lock now and a cold restart required the PIN. The first test build sometimes cancelled a valid PIN during input-window changes. The final build preserves the pending request through transient events and rejects stale results. Direct launch, app drawer, Android Recents, an alarms intent and a local notification all brought up the Clock challenge. A second selected package, Contacts, also prompted. Settings remained available. Wrong PIN, correct retry, cancellation, return after Home, disable authentication and emulator reboot were exercised. Android's UI dump utility can temporarily disconnect Accessibility services, so foreground activity and PIN outcomes were checked separately.

Tests used disposable data, Android 15 AOSP x86-64 and airplane mode. All 23 tests in each variant and debug and release lint passed. The unsigned bundle, debug and release packages passed validation. The delivered APK matched its installed bytes and the previous release certificate. Both native ABIs passed alignment and JNI checks. No KISS crash or ANR was observed. Actual ARM64 hardware, biometric sensors, other OS versions and manufacturer-specific behavior remain unverified. Apps run before the prompt. Previews, background work, multi-window, missed events and disabled services remain outside guaranteed coverage.

```text
6eed16706c4f7affad1878e95e2f9929e5d0e9a89f64e880af76e9c57f2be437  RED-HARD-KISS-LOCKER-kiss-0.6-android-implementation
d3a5fd6666a6e354c9e68c5637c3c8465af747cbf21d6c99da7bee18d9bc5b1f  RED-HARD-KISS-LOCKER-0.1.1-guard.apk
```

## Earlier Windows preview · kiss 0.6

**1 January 2027 · Test builds only.** The embedded application version is still 0.1.0-alpha. No tag, publication, policy change or signing action was performed for distribution. Previous reports below describe older builds.

## System tray update · 1 January 2027

The local x64 Setup build now puts the active guard in the notification area on close. Double-click reopens KISS. The right-click menu offers Open KISS, Lock now, Settings and Exit KISS. The [exit prompt](docs/evidence/windows-tray-exit-wine.png) checks the current launcher profile and requires a fresh KISS PIN. Cancellation and wrong PIN keep the guard active. A failed tray registration falls back to the taskbar. Task Manager and OS shutdown can still end the process.

- All 14 host desktop tests and 14 Windows desktop tests passed, including fresh exit verification, stale profile rejection and revocation of window approvals. The separate Win32 integration test and its child fixture passed under Wine. Windows Clippy passed with warnings denied.
- On a disposable Wine desktop, the sign-in flag hid the GUI. A synthetic direct launch triggered the prompt and the correct PIN restored the window and hid KISS. Silent Setup installed the same GUI bytes. Mouse testing confirmed tray reopening, Settings, Lock now and the Exit prompt. Alt+F4 returned to the tray. Wrong PIN kept the process alive, Escape cancelled exit and correct PIN exited. Silent uninstall retained an unrelated test file.
- The tray menu keyboard accelerator did not open the prompt in the Wine harness. The mouse path passed. Native Windows 10/11, Explorer restart, overflow behavior and an actual sign-in remain untested. The sign-in window may briefly appear during startup. The installer is unsigned. Earlier checks below describe the preceding preview.

```text
ac0b0263824ee86febfe379526c8c94991c81e109a1831ed6cc2ae5538cb6107  RED-HARD-KISS-LOCKER-kiss-0.6-tray-implementation
4b58d74a7bfa3a734362978e960b859aae400577509588a5017a5de99bf63f82  RED-HARD-KISS-LOCKER-SETUP.exe
```

## What to test

Read the [Windows walkthrough](docs/WINDOWS-GUARD.md) and check the [actual prompt under Wine](docs/evidence/windows-guard-wine.png). Select an application, then enable the window guard using the launcher PIN. The previous Windows build only protected launches from KISS. The new opt-in guard also challenges supported independent windows on the same desktop after launch. The Windows installation is per user. Sign-in startup is an optional setup component. A second KISS launch requests focus on the active instance.

**This is a window privacy feature.** Programs execute before the challenge and may briefly display content. A successful PIN grants one window until observed minimization or disappearance. Switching focus by itself leaves access intact. Unsupported windows, background work, already running browser sessions, other accounts and stopping KISS are outside its protection. This build does not implement Windows kernel execution blocking. The Android version tested at that point was shortcut-only. Linux DEB execution controls are unchanged.

## Review and fixes

- Guard selection uses local executable paths and excludes the OS directory, system tools, KISS itself and packaged WindowsApps paths. The observer matches logon identity, executable path, process creation time, PID and window handle. The PIN stays in the opaque KISS gate. Approving a challenge leaves the launcher locked. An authenticated child launch has one matching ten-second window allowance. Cancellation and the 60-second deadline grant no access.
- KISS never injects code, terminates the selected program or changes AppLocker or NTFS permissions. The signed-in user can disable monitoring or exit. A per-user installer shortcut can restart the guard if it is still enabled. The uninstaller removes that shortcut. A running instance should be exited before replacing files.
- The first Wine CLI run failed replacing an open vault during import. The Windows writer now creates a temporary exclusive directory marker and closes the input after authenticating and staging its replacement. The marker covers the close-to-rename interval and deletes on close. A collision fails without overwriting the existing file. Writes in one directory are serialized. Vault version, key derivation, recovery credentials and old launcher profiles remain compatible. Guard enrollment defaults to off.
- The UI and guide distinguish app execution from window access. Direct launches cannot be guaranteed confidential. Store no sensitive test material in these alpha builds.

## Checks completed

- Rust formatting, strict host and Windows cross-target Clippy, 33 normal host tests, one additional read-only Linux inventory test and the CLI demo passed. The sandboxed socket peer test failed on the virtualized identity, then passed unchanged with the real local socket credentials. Two offline release gate tests passed.
- Five Windows core tests and four window rule tests passed under Wine 10. A separate Win32 test opened a disposable application directly, checked minimization, wrong PIN, cancellation, correct restore and re-lock on minimizing. A packaged GUI test under Wine, Xvfb and KWin confirmed a synthetic window was minimized before PIN entry and visible afterwards. Bare Xvfb without a window manager did not visually minimize it. A native Windows session was unavailable.
- Silent NSIS installation under Wine produced a byte-identical GUI. The CLI demo recovered and compared the export byte for byte. Startup without an enabled profile exited. Silent removal left the unrelated sentinel intact. 7-Zip reported no BadCmd, payload comparisons, CRC, icons, version resource and import checks passed. Windows binaries are unsigned. The optional sign-in shortcut was checked in source only. Real browser launches, reboot, Hello and DWM behavior need native testing.
- Linux DEB, AppImage and tarball checks passed, including desktop metadata, extracted bytes, imports, glibc requirements and APT simulation. DEB and extracted AppImage CLI demos passed. No live service enrollment was performed.
- Android debug and release each passed 17 JVM tests and lint. A debug APK built with both Rust ABIs passed v2 signature, JNI, byte comparisons and 16 KiB alignment checks. This was regression coverage only. No new Android permissions, production APK or device test are claimed.

Implementation identifier

```text
adb162238d92b09fc3e0690bc50767fce46ba8a6f7f7c17cd5c3d76e7d125faf  RED-HARD-KISS-LOCKER-kiss-0.6-implementation
```

---

# RED-HARD-KISS-LOCKER · kiss 0.5

**31 December 2026 · Local candidate for v0.1.0-alpha** · [First run](INSTALLATION.md) · [Coverage](docs/APP-LOCKS.md) · [Screenshots](docs/GALLERY.md)

This candidate is for testing with disposable data. Publication requires owner approval. The intended public downloads are the Linux DEB, AppImage, portable tarball, unsigned Windows portable GUI and ZIP, plus the curated desktop bundle, source, notices, guides and checksums. The Windows installer and all Android binaries are private test or signing inputs. The release links are targets for a future GitHub release. No remote availability was tested.

## What changed

- A local [Settings card](docs/evidence/author.png) identifies [MD. Habibur Rahman Jesan](https://jesan-hr.github.io/PORTFOLIO/). KISS locks before requesting the external portfolio. The same name appears in the README, release notes, PE metadata and per-user uninstall entry. The README uses an original SVG banner based on the app icon and local screenshots.
- Android searches launchable apps by name or package ID, keeps equal labels distinct, and checks the PIN before displaying saved shortcuts. Every launch and edit still needs separate confirmation. The Android launcher now matches the shared four-character minimum. Short PINs are easier to guess. Vault creation and password changes retain the 12-byte minimum. No vault format, JNI credential operation or recovery key has changed.
- Linux DEB system locks require explicit enrollment. On Windows, Android and portable Linux, only KISS shortcuts ask for a PIN. Existing processes, direct launches outside the shortcut and files outside a vault are separate risks. See the [threat model](docs/THREAT-MODEL.md).
- Isolated builds preserve prior candidates. The current release directory is `dist/kiss-0.5`, with an additional Ubuntu test copy in `dist/linux-test/kiss-0.5`. The [packaging guide](docs/RELEASE.md) lists the environment variables. The following sections record the current run. Earlier evidence below remains historical.

## Validation

| Area | Local evidence |
| --- | --- |
| Rust | Formatting and strict Clippy passed on the host, along with Windows desktop cross-target Clippy. All 28 default tests passed. The separate read-only Ubuntu inventory test and offline CLI demo passed. |
| Desktop UI | Xvfb exercised all three Linux formats with synthetic data. Checked authentication, byte-identical exports, cancellation and appearance. The launcher test covered restart, PIN changes, reset consent and a browser stand-in inside a network namespace. Only the exact portfolio URL reached the recorder, and KISS relocked. |
| Linux packaging | APT simulation, isolated dpkg install, removal, reinstall and vault sentinel checks passed. The packaged system-lock UI handled cancelled administration. The opaque prompt handled cancellation, retry and single-use authorization. The GUI requires glibc 2.35 or later. AppImage extraction was tested. FUSE mounting remains unverified. |
| Linux service | A disposable QEMU guest tested the packaged guard with synthetic programs and a scripted prompt. Denial, separate approvals, replacement detection, rule changes, account isolation, missing prompts and service shutdown passed. No host policy changed. |
| Compatibility | The packaged guard matches the kiss 0.4 guard byte for byte. Portable builds from 0.4 and 0.5 read one another’s v1 vaults. Recovery exports matched. The Linux JVM used the JNI bridge to read a CLI-created vault. |
| Windows | Removing the optional MUI Finish page cleared the 7-Zip 26.00 BadCmd=13 diagnostic in a reduced fixture and the complete installer. The build now rejects the warning. Native NSIS CRC, 7-Zip extraction, common payload comparisons, x64 PE imports, icons, versions and publisher metadata passed. Both installer and portable builds are unsigned. |
| Android | Gradle debug and release builds each passed 17 JVM tests and lint. Both APKs passed CRC, manifest, exact permissions, ABI, JNI and 16 KiB ELF and ZIP alignment checks. The debug APK has a v2 development signature. The release APK and validated AAB are unsigned. Android requires no Internet or overlay permission. See [package evidence](docs/evidence/android.txt). |
| Archives | The project ZIP contains 194 reviewed inputs. The review ZIP contains 79 documentation and evidence files. CRC, byte, mode and link checks passed. Saved screenshots passed the existing four-session opacity matrix. Only the author capture is new. A fresh extraction with the same implementation digest rejected missing and substituted wrappers, passed five Rust library tests and rebuilt the debug APK in a loopback-only namespace. Final documentation edits were made after this rebuild. |
| Release | Both offline release-gate tests passed. The local link audit checked all 11 asset names, repository paths, images and anchors. The portfolio is the only new permitted external destination. |

## Candidate identity

[All nine package checksums](docs/evidence/checksums.txt) are relative to the private candidate directory. The separate public manifest covers only the curated downloads. The implementation digest excludes report text to avoid self-reference.

~~~text
6c549969de8be1c2866cf85541af77be5fe6ff4c9fabf51e7ffd0674c41f3957  RED-HARD-KISS-LOCKER-kiss-0.5-implementation
~~~

## Remaining validation

Use a disposable Windows VM for native installation, launch, Hello, DWM, removal and vault preservation. Test Android installation, biometrics, document providers, lock and restore on a device before releasing an APK. No approved Windows image or Android test device is available here. No production key was created. Keep security settings enabled and back up externally before removal.

---

## Historical report · kiss 0.4 Linux DEB

**31 December 2026 · Local unsigned test build** · [Install and test](docs/APP-LOCKS.md) · [Screenshots](docs/GALLERY.md) · [Rollback](docs/UNINSTALL.md)

The previous service watched only Brave. A Firefox selection created a shortcut and left external launches unrestricted. This version replaces the separate browser control with a per-account service that takes the saved selections and checks fresh executions of the program files it can verify. Use the DEB in `dist/linux-test/kiss-0.4`. The portable formats do not install a system service.

~~~text
7bff25ebe99e3162d3786d74f7fb01c6a9700c6705a87bbe608847324e2b3a94  RED-HARD-KISS-LOCKER-kiss-0.4-implementation
3c0ba62c805e2e3045526d02ee1c9398d5282876097fab68dfc7e4c709780edd  RED-HARD-KISS-LOCKER-amd64.deb
~~~

### What changed

- Select multiple installed applications by name and choose **Enable system locks**. Administrator approval is required to configure the service. Subsequent rule changes authenticate against the KISS launcher credential. Check each row for **System locked**. Unsupported selections remain shortcuts.
- The daemon resolves eligible, system-installed desktop entries to dedicated executable files. It checks native files, common wrappers, Snap revisions and the current Snap target. It refreshes watches, tracks file identity and checks the requester again before authorizing a single execution.
- A socket activates an opaque password window in the user's desktop session, including when the main KISS window is closed. The daemon verifies the KISS password locally. It never asks for a login password during the launch. A separate verifier snapshot lets the service continue after deletion of user preferences. An administrator can repair or remove the snapshot.
- No vault format, vault credential or recovery procedure changed. A vault encrypts only imported copies. Browser data and files outside a vault remain readable.

### Review and validation

- Formatting, strict release Clippy, all 28 default Rust tests, the release build and the offline demo passed. The separately invoked read-only discovery test found eligible executable files for 40 of 41 filtered system entries on the test desktop. The user-writable Android Studio installation was excluded. This check measured file discovery only.
- In a disposable kernel VM the actual Firefox executable from the local Snap was blocked on cancellation and printed its version after the scripted responder supplied the correct KISS credential. A separate test rejected a different password. The VM also exercised direct execution, PATH lookup, a wrapper, a second Firefox image, Brave, unrelated native fixtures, other UIDs, file replacement, a new revision, authenticated rule removal and missing-prompt denial. The VM had no host home or network.
- The Ubuntu systemd test initially rejected valid launches as well as invalid ones. A 0600 user socket prevented the restricted service from connecting. The revised socket is writable inside a 0700 user runtime directory. The service retains its limited capabilities. Both endpoints verify kernel peer credentials.
- A repeat run in an isolated Ubuntu 24.04.5 guest verified the session socket with the restricted service and a scripted user-side password responder. The wrong KISS credential denied a synthetic calculator (exit 126), a correct credential allowed a second executable (exit 0), and a wrong credential denied a symlink to it (exit 126). Disabling the service restored both programs. This test used the revised socket and the development guard before the last discovery and diagnostics edits. The final packaged guard was separately tested in the kernel VM with Firefox.
- The DEB passed archive and dependency checks, CLI demos, an isolated install, removal, reinstall and an upgrade from kiss 0.3. A service recorder verified retirement of the old unit without automatic enrollment. A synthetic vault marker survived. The launcher and standalone prompt were tested on disposable displays. The prompt test exercised cancellation, retry and a successful response using a private socket pair.
- Packaged UI checks passed on Xvfb, composited X11, Weston, KWin X11, KWin Wayland and the opaque fallback. They covered the warning, profile setup, PIN change, reset, vault operations, cancellation, live opacity, opaque credential screens, click handling and KWin X11 blur. Windows GNU cross-target Clippy passed. No native Windows execution is implied.
- An extracted offline source build passed the wrapper rejection checks, five shared library tests, Android unit tests, lint, debug assembly, APK verification and both native alignment checks. The final archive also includes the corrected isolated dpkg harness and updated documentation. No installed Android session was tested.
- The source and review ZIPs contain 192 and 77 entries respectively. They were checked against working-tree bytes, file modes where applicable, CRCs, internal links, the implementation identifier, the saved glass capture matrix and adjacent SHA-256 files.
- The packaged GUI requires glibc 2.35. The AppImage extraction and portable archive were checked locally. Previous packages and the public release candidate were left untouched. No live host policy was applied and nothing was published.

### Limits

A fully installed graphical Snap session, real graphical administrator approval, graphical login after reboot and live package refresh remain unverified. The service covers selected files while active. It cannot reliably block existing processes, D-Bus activation of an existing instance, copies, alternate interpreters, arbitrary wrappers, Flatpak dispatch, administrators or a compromised desktop. A running application can re-execute the same file internally. There is a refresh interval after replacements. The independent shortcut check can cause a second prompt when launching inside KISS. The [Linux guide](docs/APP-LOCKS.md) covers recovery and test steps.

## Historical kiss 0.3 Linux DEB

**31 December 2026 · Local unsigned test build.** [Test instructions](docs/BRAVE.md) · [Screenshot](docs/GALLERY.md) · [Uninstall](docs/UNINSTALL.md). Use the DEB in `dist/linux-test/kiss-0.3`, version `0.1.0~alpha3`. The previously staged alpha and kiss 0.2 downloads do not include this service.

~~~text
49417e23f1b8db9aba7d14fc9c5486bdbec2bdd2735ba4e475a7c72ac4a3c8e0  RED-HARD-KISS-LOCKER-kiss-0.3-implementation
~~~

### What the lock protects

**Protect Brave** asks Ubuntu for administrator approval to run a dedicated systemd instance for the current user. It remains active when KISS closes. The service asks Polkit for fresh Linux account authentication when a watched native or Snap Brave Stable browser image starts. It uses a kernel permission request before execution. The service never sees a password and never launches a browser as root. It grants no authority over the shell, login stack or arbitrary programs selected through a user profile.

The ordinary app list now says **PIN shortcuts**. These shortcuts check the KISS PIN only when used through KISS. Existing launcher shortcuts do not opt the user into a system service. The separate encrypted vault holds imported copies of files. Neither the service nor a PIN shortcut encrypts browser data or closes an existing session.

### Tests and review

- All 24 release tests, workspace Clippy with warnings denied, formatting, build and offline demo passed. Previous and current Linux packages opened each other's v1 vaults. JNI and recovery exports matched. No vault format change was made.
- The packaged guard ran under an isolated Ubuntu Linux kernel. Cancellation blocked direct execution, PATH lookup, a wrapper and a simulated Snap path. The installed Snap's actual Brave executable was copied into the temporary guest. Its `--version` command was denied on cancellation and printed its version on approval. This test used a controlled authorization responder and did not run snapd or open a browser window. Other accounts, unrelated programs, replacement binaries, new revisions, repeated checks, missing authorization helper and service shutdown were exercised.
- In a signed, network-isolated Ubuntu 24.04.5 VM the systemd instance watched a harmless browser fixture. The initial agent registered for the shell process alone, so execution was denied without a prompt. The VM was then tested interactively with Polkit's text listener registered for the login session. The terminal command prompted and succeeded with the correct synthetic login password. An incorrect password on the absolute path returned exit 126. A symlink prompted again and returned 0 after authentication. Disabling the service restored an unprompted exit 0 and reported inactive. The harness now uses that session listener. It was syntax-checked after integration. The successful session sequence was exercised interactively, with no claim of an uninterrupted automated run.
- The DEB passed content, permission, dependency simulation, checksum and desktop entry checks. Offline systemd verification and enable/disable in a temporary root passed. Isolated dpkg install, removal and reinstall preserved a separate vault marker. A systemctl recorder confirmed the package requested no initial enrollment and requested stop and disable at removal. The AppImage and tarball retain launcher-only behavior.
- The DEB GUI passed Xvfb launcher, wrong password, allowed launch, vault export and slow cancellation checks. The Brave control requested the current user's fixed service in an isolated mount namespace with a rejecting pkexec stand-in. The new reset text changed the button positions. The adjusted regression test passed wrong and correct reset, relaunch and PIN change. X11, KWin X11, Weston, KWin Wayland, opaque fallback, native X11 blur, warning and glass tests passed.
- No external publication, system installation or live host policy change was made. The privileged service accepts a numeric account rather than executable paths and ignores user-controlled launcher data. The kernel watches are tied to file identity. The service refreshes them periodically. A stopped service or the interval before a new image is watched leaves a gap. Same-image browser subprocesses, already-running windows, other installations and administrators are outside the guarantee. A complete graphical Brave Snap session, reboot and update on a disposable desktop remain outstanding.

## Historical kiss 0.2 Linux preview

**30 December 2026 · Local test build on main.** Start with the [Linux test guide](docs/LINUX-TEST.md) and [live UI captures](docs/GALLERY.md). Use disposable data. The preview is independent of the previously staged first alpha. No remote publication, tag, credential enrollment or host security policy change was performed.

~~~text
f01807c36a26462bc88475aaff87426c72e183962df9442df7f1fcc0d669d281  RED-HARD-KISS-LOCKER-kiss-0.2-implementation
~~~

### Changes and security review

The desktop lists installed apps by name, filters them as you type and offers **Protect** beside each result. The first selection can create the launcher profile and save the rule together. Direct executables can still be picked with Browse. Vault creation and migration suggest a free filename in Documents or the home folder. Open and recovery suggest the default vault if present.

Configured profiles start on an opaque locked screen with no navigation. Reopening, manual lock, inactivity and focus loss require the launcher PIN. Launch and rule changes still require their own authentication. Existing launcher passwords continue to work. Changing to a four-character PIN preserves selected apps. A short PIN is easy to guess, especially against a copied profile. The encrypted vault retains its original password bounds, key slots and offline recovery.

The optional admin reset code is chosen by the profile owner. Only a separately salted Argon2id verifier is saved. Code verification and consent are required to clear the profile and return to setup. This action cannot reset OS credentials or open vaults. There is no universal master code. An unreadable profile blocks the normal interface. Checks reject stale saved rules and verifier changes, but the profile remains under the local account's control. Direct launches bypass the launcher and already-running apps remain open.

### Verification for this preview

| Area | Observed result |
| --- | --- |
| Rust | Formatting, strict workspace Clippy, all 21 release tests, build and offline demo passed. Windows GNU desktop Clippy and the x86-64 GUI cross-build passed. Native Windows execution remains untested. |
| Discovery and upgrade | A second disposable profile displayed multiple system menu entries without launching them or retaining a screenshot. A launcher profile created by the previous alpha CLI started locked in the new GUI. Its original password worked and the profile bytes were unchanged. |
| Linux GUI | A disposable Xvfb profile found a synthetic app, enrolled a four-digit PIN and separate code, rejected a wrong PIN on restart and blocked navigation. Settings changed the PIN. A new process rejected the previous PIN, accepted the new one and retained the rule and reset verifier. Wrong or unconfirmed reset attempts left the profile intact. Confirmed reset restored first-run behavior and preserved a separate file marker. |
| Linux packages | The standalone GUI, Debian package `0.1.0~alpha2`, portable tarball and AppImage are in `dist/linux-test/kiss-0.2`. Archive extraction, executable comparisons, dynamic imports, desktop entries, notices and SHA-256 checks passed. The highest imported glibc versions are 2.35 for the GUI and 2.34 for the CLI. Debian installation, removal and reinstall passed in an isolated package root. All three packaged GUIs passed launch, export, slow cancellation and theme tests. AppImage used extraction mode. |
| Glass | X11, KWin X11, nested Weston and KWin Wayland passed live opacity, controls, preference restoration, sensitive views and input checks. Uncomposited fallback and X11 compositor loss passed. KWin X11 native blur was verified with a live terminal. The blur sample was moved below the new search caption to measure background text only. |
| Compatibility | Previous and current portable CLIs opened each other's v1 vaults. Recovery returned the original 250,000 bytes. The Linux JVM JNI check passed. The previous staged alpha checksums were rechecked. |
| Warning and packaging | Blank, incomplete and complete recovery confirmations, Escape, scrolling and preference restoration passed. Both release gate tests and the offline repository audit passed. The source and review exports contain 170 and 72 files respectively, with CRC, inventory, byte comparisons and local links checked. |
| Offline source build | A temporary extraction of this implementation passed the missing and substituted wrapper checks, Rust library tests, both JNI builds, Gradle debug unit tests, lint and debug assembly with network isolation. The debug signature, permission checks, 16 KiB ZIP and native alignment, exported JNI symbol and byte comparisons passed for ARM64 and x86-64. Gradle warned about unavailable metrics and retained the original JNI bytes. No device test was performed. |

The Linux scan is limited to supported desktop entries. The Windows path reads registered App Paths and has no native execution result. Applications requiring custom arguments, shell wrappers or container commands may be absent. No new Windows or Android distribution is included in this preview. The earlier Windows installer inspection and device-test holds still apply. Review and stage new assets separately before considering publication.

## Historical v0.1.0-alpha release review

**Local candidate · 30 December 2026 · Use disposable files.** [Read the warning](DISCLAIMER.md) and [test recovery](docs/RECOVERY.md) before importing anything. Only the owner can authorize external publication. No production signing, remote tag, upload, visibility change or host policy operation was performed.

## Reviewed changes

The starting point was local main at `b949d05d6e92d52546380d16fee97c414165bfbf`. The new candidate includes the desktop, CLI and Compose changes, regression tests, local license assets, packaging, download verification, repository templates and documentation. The final commit and tree are recorded outside Git in the candidate's private reviewed-inputs.json and in the matching source ZIP. This avoids a self-referential commit ID. The code and packaging fingerprint includes the source allowlist, executable bits and bundled notice texts. Run `python3 scripts/source.py --id` to compare it with [alpha evidence](docs/evidence/alpha.txt).

~~~text
649d4e910ec273c124e497fb2669bc6042381dc803386fe74c70332e17fd4d8e  RED-HARD-KISS-LOCKER-public-alpha-implementation
~~~

- Desktop creation and fresh migration require the current key, matching inputs and all four answers. The form and submit handler enforce them independently. Back retains the current issuance. Cancel, focus loss, lock, leaving the action or a new key clears the answers. Replacement has its own save confirmation. Security & Disclaimer in Settings reads the full local notice. Existing vault operations remain independent.
- Android binds answers to one pending key and consumes it once. The checkbox row has an accessible role. Settings and creation both read the bundled notice. Provider interruptions retain the existing unverified-output marker. Backup and export warn that external bytes may remain. Android private storage and keystore material can disappear on uninstall.
- CLI creation and replacement warn before private key re-entry. The offline `rhk disclaimer` command prints the bundled text. Existing v1 data, launcher separation, worker cancellation, biometrics and the glass rendering path were preserved. The CLI and desktop share the unchanged vault implementation.

## Checks performed

All vault fixtures and user profiles used for these checks were disposable. Prior reports and screenshots below are historical evidence. They do not establish the status of the current binaries.

| Area | Commands and observed results |
| --- | --- |
| Rust | `scripts/check.sh` passed formatting, strict workspace Clippy, 16 release tests, build and the offline demo. Windows GNU desktop Clippy also passed with warnings denied. Testing the packaged CLI found a stray path requirement for the disclaimer. It was corrected, covered by an exact-output test and both desktop targets were rebuilt. |
| Recovery | Desktop and Android JVM tests exercise all 16 checkbox masks and one-use submission. The desktop tests cover reset, replacement, lock and duplicate rejection. The migration test verifies independent new material and the original. Storage tests exercise interrupted writes. The CLI integration test cancelled a replacement and checked the original bytes and old recovery credential. |
| Live controls | `scripts/release/display.sh warning` exercised blank and partial click, Enter and modified Enter, all four answers, local notice and return, compact scrolling, Escape, fresh attempt, one creation and clean preferences. A timing failure during concurrent builds was reproduced and the input driver was changed to wait for the review screen and hold mouse presses. The isolated rerun passed. Extra Xvfb checks exercised two zoom increments, scroll and cancellation. A private AT-SPI registry reported four named checkboxes and one create button. Tab and Space toggled all four. The initial bus could not auto-start its registry, so the successful run started one in the disposable session. No speech or Android TalkBack result is claimed. Opaque body and default primary label contrast ratios from the palette are 16.7 to 1 and 5.59 to 1. |
| Linux GUI | `scripts/release/display.sh plain glass x11 wayland opaque kwin kwin-x11` and `scripts/release/package-ui.sh image deb tar` passed on Ubuntu 26.04.1 virtual displays. The checks cover launcher authentication, exports, lock and focus cancellation, themes, the real desktop under glass, protected password and key views, no click-through, X11 compositor loss and KWin X11 blur. The 20% trial restored its setting. Native Wayland blur was unavailable. |
| Linux packages | `scripts/release/verify-linux.sh` compared extracted payloads, dependency resolution, hashes, desktop entries and CLI demos. APT simulation and `unshare --user --map-root-user --net bash scripts/release/dpkg-test.sh` passed install, removal, reinstall and synthetic vault retention. The fixture used an isolated dpkg database. The AppImage passed extract-and-run. Direct FUSE mounting is untested. |
| Compatibility | `python3 scripts/test-install.py --package CURRENT --previous-package PRIOR` passed with both the original distribution tar and the earlier v1 tar. Bidirectional reads and 250,000-byte recovery export comparisons passed. A Linux JVM exercised the Rust JNI bridge. A network-syscall trace of the CLI demo was empty. This observation applies only to that run. |
| Linux guests | `scripts/test-vm.sh` and `RHK_GUEST_PACKAGE=.tools/public-alpha/linux python3 -u scripts/test-ubuntu.py` passed the isolated sample-account and rollback checks. The signed Ubuntu 24.04.5 console guest verified binary hashes, CLI demo and GUI loader. Ubuntu 22.04 sysroot loader checks and CLI demo passed. Maximum referenced glibc versions were 2.34 for CLI and 2.35 for GUI. Neither older environment was a desktop trial. |
| Windows | `scripts/release/windows.sh` and `python3 scripts/release/verify-win.py` rebuilt and inspected x64 PE headers, system imports, seven icon sizes, versions, notices, ZIP and setup payloads. All are unsigned. Windows execution, DWM, Hello and installation remain untested. |
| Android | `scripts/build-android.sh`, Gradle release unit tests, lint, APK and bundle assembly, `scripts/verify-apk.sh` and `python3 scripts/release/verify-android.py` passed. Fifteen JVM tests ran for each variant. Both lint reports were clean. Checked org.rhk.locker, code 1, version 0.1.0, minimum API 30 and target API 35, biometric and private receiver permissions, no INTERNET, both ABI libraries, JNI, ELF alignment, uncompressed 16 KiB APK offsets, DEX, licenses, CRC and bundletool validation. The debuggable APK uses v2 debug signing. Only its public fingerprint is recorded privately. The non-debuggable APK and store bundle are unsigned. |
| Source and repository | `scripts/source.py`, `scripts/review.py`, `scripts/verify-handoff.py`, `scripts/release/audit.py` and `scripts/release/test_release.py` cover paths, bytes, wrapper pinning, permissions, notice fingerprint, evidence, link case, images, approval guards and tracked history. The checksum-pinned URL parser fixtures include example userinfo syntax. They were distinguished from personal credentials. This marker scan and manual review has not been independently audited. |

### Extracted source and release checks

A clean source extraction built with only loopback in a disposable user and network namespace. The original wrapper ran and both a missing wrapper and a substituted one were rejected. Rust library tests, both Android native targets, debug JVM tests, lint and APK assembly, signing verification, alignment and JNI checks passed. Gradle reported non-fatal SDK XML tooling skew and a metrics directory permission warning inside the isolated account. No host permissions were changed.

The project-only source handoff contains 163 files and the documentation review ZIP contains 69. The public source ZIP adds checked external inputs for 286 desktop dependencies plus the runtime and FUSE sources. The registry package checks use Cargo.lock. Source comparisons preserve executable flags, and the Windows wrapper text uses Git’s LF representation. The public ZIP is built from five desktop files, notices, guides and its own manifest. The outer manifest covers the other ten assets. The offline rejection tests exercised changes, unlisted files, symlinks, non-drafts and digest mismatches.

## Installer investigation

7-Zip 26.00 reported `NSIS-3 Unicode 64-bit BadCmd=13` on both the original and rebuilt installer. Test and extraction returned success. The native NSIS CRC32, asInvoker manifest, per-user registration, shortcuts and seven shared payload files were checked against the portable inputs. The script has no recursive delete or vault removal. The uninstall page now reminds the user to verify a backup.

A reduced wizard with file payloads removed still produced the warning in both x86 and amd64 Unicode builds. Minimal empty and SetRegView-only samples did not. The [7-Zip NSIS reader](https://github.com/ip7z/7zip/blob/main/CPP/7zip/Archive/Nsis/NsisIn.cpp) uses FindBadCmd to compare the highest populated parameter with its command table. Index 13 maps to EW_SETFLAG in that interpretation, with four expected parameters at most. This points to script interpretation and does not establish the cause or prove harmlessness. Keep setup out until the warning is resolved and a disposable Windows VM proves install, launch, shortcut handling, uninstall and vault retention.

## Release disposition

See [installation](INSTALLATION.md), [release notes](docs/RELEASE_NOTES.md), [gallery](docs/GALLERY.md), [licensing and rebuild details](docs/RELEASE.md) and [Android owner checklist](docs/ANDROID-SIGNING.md). The nine previous artifacts are superseded and preserved. All nine replacements were built. Five unsigned desktop formats qualify for the local preview. The installer is held. The Android development APK is internal. The mobile release APK needs authorized signing and installed validation. The unsigned AAB is a store input. The earlier software emulator failed to complete boot. No accelerated guest or authorized phone was available. Biometric, provider, device rotation, external restore, uninstall and reinstall tests remain open.

The GFM preview was rendered locally with cmark-gfm and inspected in light and dark Chrome at desktop and narrow widths including a 390-pixel frame. The gallery uses genuine earlier Linux captures. No Windows or Android screenshot is implied. The proposed 11 asset links are checked against the allowlist and verified origin. No authenticated GitHub CLI was configured. Remote draft and tag state and public URL checks are pending. The default local release workflow never contacts GitHub.

## Historical implementation handoff

The remainder preserves earlier results, versions, identifiers and limitations for comparison. Current release decisions and test counts above take precedence.


**30 December 2026 · Testable alpha for synthetic data.** The desktop launcher, restricted-account experiment and encrypted vault have separate boundaries. Opening an app directly bypasses launcher rules. Removing the launcher removes that gate. A vault protects only its encrypted contents. Keep a verified independent backup and separate recovery material.

## Revision and environment

The checkout resumed at `ba7998b06aa026b3876acbad3d9e48af11c8dd95`. This includes the earlier glass changes and the application fixes made before the interruption. The worktree also contains uncommitted handoff validation, the Ubuntu and live desktop cancellation tests, packaging and ignore-list changes, documentation and refreshed evidence. No push, deployment, device enrollment, production signing or host policy change was performed during this review.

The implementation identifier covers paths, modes and bytes of non-document inputs, including the reviewed source inventory. It excludes Markdown and evidence so the report can name its own build. Recompute with `python3 scripts/source.py --id`. The separate ZIP checksums cover all delivered bytes.

```text
4e66b8f9f04f04483dd5164e35d4d0e9ba4cfeff345ac32e131cb52d7f62ac2c  RED-HARD-KISS-LOCKER-implementation
e55ead9831ff314cc644c31210f8b7e79ed485b0415ecdd4c98b74bb4654a0e9  RED-HARD-KISS-LOCKER-SOURCE.zip (reviewed input only, 109 files)
```

- **Host** — Ubuntu 26.04.1 x86-64, Linux 7.0.0-38-generic, Rust and Cargo 1.101.0, GCC 15.2.0, eframe 0.32.3. Windows GNU cross-target with MinGW-w64 GCC 13.2.
- **Android** — OpenJDK 17.0.20.1, Gradle 8.11.1, Android Gradle Plugin 8.9.3, Kotlin 2.2.10, SDK 35, Build Tools 35.0.0, NDK r27c. Debug APK only.
- **Virtualization** — QEMU 10.2.1 software emulation. AOSP API 35 x86-64 emulator. No KVM, physical biometric device or Windows desktop available. [Reproduction guide](docs/PLATFORMS.md)

## Findings, fixes and regression evidence

### 1. Source packaging and disconnected builds

The previous source export omitted the repository's tracked `android/gradle/wrapper/gradle-wrapper.jar`. Without it, the shell wrapper could not load GradleWrapperMain. The JAR and downloaded binary ZIP matched the [official Gradle 8.11.1 checksums](https://gradle.org/release-checksums/). Both expected hashes are in `scripts/source.py`. The distribution hash is also pinned in `android/gradle/wrapper/gradle-wrapper.properties`.

The new packer uses `scripts/source-files.txt`, rejects unsafe or missing inputs, preserves executable modes, and checks every byte and CRC. The only included build-tool binary is the verified wrapper. Local SDKs, build caches, packaged apps, real vaults, keys and credentials stay out. An extraction trial also found that `scripts/android-native.sh` copied from a fixed target directory. It now honors CARGO_TARGET_DIR. The build script runs APK verification after assembly.

Run `python3 scripts/source.py` and `scripts/smoke-source.sh` after [first-time prefetch](docs/PLATFORMS.md#first-time-android-prefetch-with-connectivity). The expected outcome is a rejected missing or substituted wrapper, followed by a successful build from the intact extraction with only loopback available. The omission and substitution checks both failed closed. The restored wrapper reported 8.11.1. Cargo metadata, three extracted library tests, both Android native builds, JVM tests, lint, debug assembly and APK checks completed with only loopback available. The caches were prepared in advance. This does not establish a cold-cache build without connectivity. [Extraction evidence](docs/evidence/source.txt) · [APK inspection](docs/evidence/apk.txt)

### 2. Android operation ownership and recovery

Previously a late generation check could discard a message after a provider had already received plaintext. The activity also reused mutable picker fields and fixed staging filenames. `MainActivity.kt`, `Operations.kt`, `Biometrics.kt`, `Native.kt` and `crates/bridge/src/lib.rs` now bind work to a single owner, immutable selection and per-request private directory. The process queue serializes old and replacement activities. Manual lock, inactivity, stop and destruction invalidate the ticket. Recreated activities abandon picker requests and require a fresh selection. Mutable credential and transfer buffers are cleared on exit. The native call can finish privately after lock.

External publication is admitted only with a live ticket. Transfers recheck at 64 KiB boundaries and validate a full readback. Already admitted calls may finish. A provider can create an empty document before authentication or retain partial plaintext. The warning survives interruption. Inspect only the newly created document in Files, preserve the previous good copy and retry to a fresh destination. The app never deletes a provider URI.

Password and recovery edits prepare a separate encrypted candidate. A synced receipt records the action and an encrypted header digest. Cancellation is ordered against final rename. **Verify & list files** reports which generation is present after authentication, and explicit acknowledgement is required before further rewrites. This needs extra free space. A process crash, uncooperative provider or power loss on actual hardware still needs testing.

Run `scripts/build-android.sh` and `scripts/check.sh`. The host tests in `OperationsTest.kt` pause before publication and during a write. Expected and observed outcomes were zero opens before admission after lock, one 65,536-byte admitted chunk during cancellation, no stale success, a retained review warning, cleanup of private staging and a successful fresh retry. Rejected output, simulated no-space failures, mismatched readback, stale picker results, restart cleanup, deadline expiry and both sides of a receipt interruption passed. Rust bridge tests compared import, export, encrypted backup and restore bytes and verified changed credentials. These are controlled host tests. See [JVM results](docs/evidence/android.txt), [Rust results](docs/evidence/rust.txt) and [emulator coverage](docs/evidence/emulator.txt).

### 3. Authenticated Android launcher rules

Add and Remove previously saved preferences directly. Each edit and launch now requires a separate launcher credential, a fixed package and action, a live owner and a matching rule state. Conflicting controls are disabled. The shared 1.5-second retry gate uses elapsed time. The activity checks the synchronous preference commit result and restores the previous in-memory set on failure. KTX does not expose that result, so the style suggestion is suppressed only at this call.

The `authenticatedRulesAndStaleResults` and `timeoutAndRetryUseMonotonicDeadlines` JVM cases reject denied, expired, overlapping and invalidated requests with no persisted change. Authorized additions and removals survived a reload of the host test store. The Rust bridge rejects a vault credential for a distinct launcher profile. This does not establish device SharedPreferences durability or Android lifecycle delivery. Direct launch remains possible on the same account.

### 4. Ubuntu account scope, desktop responsiveness and migration

The Applications page in `crates/desktop/src/main.rs` names the launcher, file vault and separate-account lab scope. Linux uses exactly one sample for UID 20001. Windows provides a read-only AppLocker preview. The launcher runs without a privileged service.

**Linux policy.** Earlier evidence disagreed about root-started dispatch and an already unprivileged shell. `scripts/test-vm.sh` again demonstrated a read-only preview, refusal without consent, denial with exit 126, unaffected owner and separate copy, permission rollback and independent reversal after removal. [Minimal guest](docs/evidence/linux-vm.txt)

**Full Ubuntu trial passed.** `python3 -u scripts/test-ubuntu.py` booted the signed Ubuntu 24.04.5 Server image with kernel 6.8.0-155-generic, a test systemd target, Ubuntu agetty, login and PAM. A device-unit timeout in an earlier attempt was resolved by ordering getty on the existing virtual console after fixture setup. The lab kept the same root-owned sample, device and inode 64768:85124, mode 0755 and named ACL entry for UID 20001 throughout the denial comparison.

| Caller and condition | Observed result |
|---|---|
| Owner console login, UID 20000 | Sample exited 0 |
| Root-started dispatcher switching to UID/GID 20001, with cleared groups and then the matching group | Sample exited 0 both times |
| Same dispatch after removing only CAP_DAC_OVERRIDE before starting the dispatcher | Permission denied, exit 126 |
| Already unprivileged shell and normal restricted console login, UID/GID 20001, group 20001, effective capabilities zero | Both denied, exit 126. The unrelated copy exited 0. The restricted user could not roll back policy. |
| Policy tool removed, launcher absent | Reduced-capability and shell launches still denied. Independent ACL rollback matched the original ACL exactly. A fresh guest login then succeeded. |

The comparison isolates the privilege difference. The dispatcher's starting mask changed from `000001ffffffffff` to `000001fffffffffd`. [util-linux 2.39.3](https://github.com/util-linux/util-linux/blob/v2.39.3/sys-utils/setpriv.c#L954-L1007) reactivates capabilities after switching UID. The [Linux capability definition](https://man7.org/linux/man-pages/man7/capabilities.7.html) explains the permission override. An ID printed after a successful exec cannot establish which privileges applied at the earlier permission check. The experiment covers the fixed sample and separate account only. [Full guest evidence](docs/evidence/ubuntu.txt)

**Desktop work.** Vault submissions previously blocked the UI. `crates/desktop/src/worker.rs` now takes ownership of one request and returns a result through a single slot. `crates/locker/src/work.rs`, `storage.rs` and `vault.rs` track bytes across passes, check cancellation and time at frame boundaries, and reserve publication before rename. Lock hides private state and invalidates the return path. A job that has reserved publication can finish, so the UI asks the user to verify the result. The worker must drain before another request. Argon2 and an ongoing system call cannot be stopped midway. Native pickers and launcher verification remain synchronous. Focus and clock transitions are best effort. Actual suspend and OS session-lock delivery have no hardware validation.

Run `scripts/check.sh`. The gated slow-job test resumed a late success after lock. As expected the handle was discarded, the original vault still opened and no new file remained. The storage test cancelled with a replacement already staged, verified unchanged bytes and cleanup, rejected an expired job and distinguished completed publication. Injected interruption and storage exhaustion also preserved the old vault. Both Xvfb flows then used a 1 GiB sparse input and waited for staging to begin. A real click on **Lock now** and a separate focus-window switch each left the file unchanged, removed staging and kept the badge locked.

**Exposure response.** Ordinary password changes and recovery rotation retain the data key. The desktop now offers **Recovery → Migrate to new vault** after unlocking. It creates fresh data and recovery keys and a new v1 identity. Only ciphertext is staged. Before publication it unwraps both new slots, authenticates every record and compares the full plaintext stream digest and entry list. The original stays unchanged. Old independent backups remain accessible. No erasure or retroactive revocation is promised.

The migration test verified the old file remained byte-identical, refused overwrite, rejected the old credentials on the new file, compared both data keys for independence and restored empty and multi-frame entries byte for byte. `python3 scripts/test-install.py --previous-package PATH_TO_PRIOR_TARBALL` also checked Linux portable removal, clean recovery, Linux JVM JNI and old-to-new plus new-to-old v1 recovery exports. All 250,000 sample bytes matched. [Portable evidence](docs/evidence/install.txt) · [Recovery drill](docs/RECOVERY.md)

## Glass interface validation

Desktop builds use the native eframe viewport, an alpha-capable framebuffer and a single adjustable charcoal or warm white background. The toolbar offers Glass Mode, 20–100% opacity, an optional native blur request and reset to 85%. All action forms force full opacity and disable blur. Local display preferences are independent of credentials and launcher policy. Android draws translucent Material surfaces over app-owned colors inside its secure window.

### Real desktop captures

Each link opens an unedited 1280 × 880 capture of a live locker window over a separate VTE terminal in an isolated display. The terminal showed the repository Cargo manifest and CLI help. Both Wayland clients ran without DISPLAY. The slider was operated in the same running process for each series. These images have blur off so the effect of opacity is visible.

| Desktop session | 30% | 50% | 70% | 85% | 100% |
|---|---|---|---|---|---|
| X11 · xcompmgr 1.1.8 | [30%](docs/evidence/glass/x11-30.png) | [50%](docs/evidence/glass/x11-50.png) | [70%](docs/evidence/glass/x11-70.png) | [85%](docs/evidence/glass/x11-85.png) | [100%](docs/evidence/glass/x11-100.png) |
| X11 · KWin 6.6.4 | [30%](docs/evidence/glass/kwin-x11-30.png) | [50%](docs/evidence/glass/kwin-x11-50.png) | [70%](docs/evidence/glass/kwin-x11-70.png) | [85%](docs/evidence/glass/kwin-x11-85.png) | [100%](docs/evidence/glass/kwin-x11-100.png) |
| Wayland · Weston 14.0.2 | [30%](docs/evidence/glass/wayland-30.png) | [50%](docs/evidence/glass/wayland-50.png) | [70%](docs/evidence/glass/wayland-70.png) | [85%](docs/evidence/glass/wayland-85.png) | [100%](docs/evidence/glass/wayland-100.png) |
| Wayland · KWin 6.6.7 | [30%](docs/evidence/glass/kwin-30.png) | [50%](docs/evidence/glass/kwin-50.png) | [70%](docs/evidence/glass/kwin-70.png) | [85%](docs/evidence/glass/kwin-85.png) | [100%](docs/evidence/glass/kwin-100.png) |

[Default view](docs/evidence/glass/x11-idle.png) · [30% before blur](docs/evidence/glass/kwin-x11-before.png) · [30% with KWin blur](docs/evidence/glass/kwin-x11-blur.png) · [Compact opaque fallback](docs/evidence/glass/fallback-compact.png)

### Observed behavior and limits

- **PASS on four Linux sessions.** Sampled background RGB values over terminal color (69, 38, 92) were (55, 34, 73), (45, 31, 61), (36, 27, 47), (29, 26, 39) and (22, 23, 29) in slider order. Each matched alpha blending within three levels per channel. The tests also sampled the 20% endpoint before releasing the pointer, compared navigation and primary button pixels, turned Glass Mode off, reset it, restarted at 30% and verified restoration. [Test transcript](docs/evidence/glass.txt)
- **PASS for opacity and input safety.** Password setup and one-time recovery-key display remained opaque. The terminal changed color behind the key display and became visible again on leaving the form. The stored preference stayed at 30%. Blank-area clicks did not reach the terminal. A positive outside click did reach it and interrupted authentication. Sensitive views were sampled in memory and excluded from the screenshot set. Rust tests check the opening, display and dismissal states of all thirteen action variants.
- **PASS for KWin X11 blur.** The correct capability indicator was the root window's KDE property. The native request on the locker was verified using xprop. In a region of visible terminal text, adjacent red-channel steps greater than 15 fell from 1,440 to zero. The text detail returned after disabling blur. The property disappeared during password setup and returned after dismissal. The test excludes small fluctuations from the compositor's grain.
- **PASS for opaque fallback.** With plain Xvfb, every setting rendered (22, 23, 29). Stopping xcompmgr during a run also restored opacity. A process started without compositing needs a restart to obtain a new alpha-capable surface. The lab used software rendering. Mesa and the nested window managers reported missing GPU or unrelated desktop services. The KWin X11 session also logged a compositor cleanup warning after the tests.
- **Unsupported in the tested sessions.** xcompmgr and Weston have no native KDE blur here. Nested KWin Wayland fell back to a software backend and did not offer the blur protocol. The Wayland blur implementation still needs an advertising compositor. No static wallpaper, simulated desktop capture or input passthrough is used by the app.

## Live platform checks and code review

| Scope | Expected and observed | Remaining boundary |
|---|---|---|
| Linux host | `scripts/check.sh` passed formatting, strict release Clippy, 13 Rust tests, the release build and demo. `scripts/test-ui.sh` and its `glass` mode verified refusal, one authorized launch, vault listing, matching plaintext export and a theme round trip. [Rust](docs/evidence/rust.txt) · [Xvfb](docs/evidence/xvfb.txt) | Synthetic Xvfb sessions. No hardware suspend or screen-reader validation. |
| Linux compositors | Run `scripts/test-glass.sh` once for each of `x11`, `wayland`, `kwin-x11`, `kwin` and `opaque`. Observed the pixels and focus behavior above. [Display transcript](docs/evidence/glass.txt) | Software-rendered sessions. Blur was verified only on KWin X11. |
| Network | `strace -f -qq -e trace=network -e signal=none target/release/rhk demo` observed zero network system calls. The Android manifest requests neither INTERNET nor SYSTEM_ALERT_WINDOW. [Trace scope](docs/evidence/offline.txt) | External document providers can sync independently. The trace covers the CLI demo and child. |
| Android host | Both Rust targets built. All 12 JVM tests passed, lint found no issues, and debug assembly succeeded. APK v2 signature, zip alignment, 16 KiB native segments, JNI export and native byte comparison all passed. [Build](docs/evidence/android.txt) · [APK](docs/evidence/apk.txt) | Build tools warned about metrics, SDK metadata and retaining unstripped libraries. No production signing. |
| Android guest and hardware | One Rust target test passed in the API 35 guest in 584 seconds. Boot never completed. Android’s watchdog reported killing the system process after a 98-second main-thread stall. Two debug APK installation attempts failed, first in the guest storage service and then with the package service missing. Installed Compose navigation, Android preferences, document transfers, cancellation, uninstall and clean recovery remain unverified. [Runtime evidence](docs/evidence/emulator.txt) | Physical biometric enrollment, cancellation, invalidation and hardware security level remain untested. |
| Windows | Strict desktop Clippy and both GNU x86-64 release binaries cross-built. [Build log](docs/evidence/rust.txt) | No Windows VM. Native launch, vault round trips, DWM effects and fallback, Hello cancellation and AppLocker preview skipped. |

Review covered the Rust vault and publication paths, launcher gate, desktop job lifetime, Android worker, picker, rules, JNI, UI effects, lab scripts and archive contents. The following limits still matter.

- A provider can finish an admitted write after lock. Handled failures clean private staging. A hard crash or failed deletion can leave private plaintext. Managed strings, graphics buffers, keyboard history, clipboard and swap cannot be guaranteed erased.
- The v1 format authenticates records and completion. It cannot stop deletion or replay of an entire earlier valid vault. Private local directories and trusted file providers are required. Malicious directory replacement races remain outside the model. See [format](docs/VAULT-FORMAT.md), [architecture](docs/ARCHITECTURE.md) and [threat model](docs/THREAT-MODEL.md).
- The Linux ACL experiment is restricted to one test path and account. There is no general application interception or uninstall prevention. No managed Android enforcement, multi-share recovery, independent security audit or production-readiness claim is included.

## Reproduce the handoff

From the project root use `python3 scripts/source.py`, `scripts/smoke-source.sh`, `python3 scripts/review.py` and `python3 scripts/verify-handoff.py`. The final checker reads each archive again, checks CRCs, names, source modes, report revision, relative document links, shared bytes and all 20 opacity samples. It writes two adjacent SHA-256 files. Run `sha256sum -c RED-HARD-KISS-LOCKER-*.zip.sha256` with the ZIPs beside them. The review ZIP contains documentation and sanitized evidence only. The [separate package hashes](docs/evidence/checksums.txt) refer to local application builds, excluded from both ZIPs. [Continuation plan](PLAN.md)

## Most important unresolved issue

The highest-priority gap is end-to-end Android recovery after interruption or uninstall. Host tests exercise the cancellation protocol and the file format. Only a fully booted device with a real document provider can establish the complete lifecycle. Use disposable data and keep the last verified encrypted backup outside the app.

## Short offline demo

With a prepared Cargo cache, run `./scripts/demo.sh` on Linux. The temporary demo checks a cancelled launch, an authorized harmless executable and a byte-identical recovery export. To inspect the UI, run `./target/release/red-hard-kiss-locker`, open the half-shaded circle beside **Lock now**, drag the slider and reset to 85%. Open a credential form to see the background become opaque. Use only disposable data for the [migration drill](docs/RECOVERY.md).
