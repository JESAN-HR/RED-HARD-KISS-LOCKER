# RED-HARD-KISS-LOCKER

- [x] Inspect initial tree, license, environment and master brief. Work on disposable fixtures only.
- [x] Implement Rust vault, recovery, session and headless launcher. Exercise Linux round trips.
- [x] Build native desktop and reversible scoped Linux policy. Test via Xvfb and isolated accounts where possible.
- [x] Build Windows and Android adapters, check cross builds and record hardware gaps.
- [x] Run adversarial storage and lifecycle tests, offline checks and packaging.
- [x] Review changes and claims, document results, verify review archive.

Use CODEX_REPORT.md for evidence and continuation. No deployment, enrollment or real account changes.

## Next independent session

- [ ] Reproduce the Linux privileged dispatch discrepancy and check full desktop session locking in a disposable VM.
- [ ] Exercise the APK on a fully booted accelerated emulator, local document provider and biometric test hardware. The emulator-native Rust action passed.
- [ ] Verify Windows native execution, Hello, effective audit preview and rollback in isolation. Keep real enforcement disabled until validated.
- [ ] Review managed Android and 2-of-3 recovery feasibility after baseline platform checks. Seek independent security review before production use.

## Glass interface — 2026-12-29

- [x] Inspect eframe 0.32.3, native window handles and existing sensitive flows. Prepare isolated compositors.
- [x] Add background-only alpha, capability detection, native blur and a private local appearance file.
- [x] Polish desktop and Compose surfaces, keep sensitive states opaque, preserve launcher and vault flows.
- [x] Exercise fallback, live adjustment, restart, focus, input boundaries and five composited screenshots.
- [x] Repeat available build, UI and platform checks. Refresh the report, evidence and packages.

The 85% default, live 20–100% adjustment, reset, local persistence, opaque action frames and fallback are implemented. Native eframe backgrounds and the Compose in-app theme keep controls separate from the transparency setting. The portable builds and Android debug APK have been refreshed.

- Passed 10 Rust tests, native and Windows cross-target Clippy, Linux and Windows release builds, 3 Android JVM tests, Android lint, APK verification, portable reinstall and JNI comparison.
- Passed the existing launcher and vault UI flows with and without compositing. Tested xcompmgr, Weston, KWin X11, KWin Wayland and plain Xvfb. Verified KWin X11 blur, interruption during password setup, compositor loss on X11 and input boundaries. [Compositor log](docs/evidence/glass.txt) · [UI checks](docs/evidence/xvfb.txt)
- The [capture matrix](CODEX_REPORT.md#real-desktop-captures) contains all four 30%, 50%, 70%, 85% and 100% series. Compare [KWin before](docs/evidence/glass/kwin-x11-before.png) and [after native blur](docs/evidence/glass/kwin-x11-blur.png).
- [ ] Verify Wayland blur on KWin with the native blur protocol available. Both software Wayland sessions lacked it.
- [ ] Verify native Windows DWM behavior, fallback and input handling in a Windows VM. Verify Android Compose appearance and sensitive transitions on a fully booted emulator or a test device. Follow [the platform guide](docs/PLATFORMS.md#window-effects-and-compositor-tests).

## Follow-up implementation · December 2026

- [x] Read the follow-up specification and baseline handoff. Confirm the original ZIP omitted the tracked Gradle wrapper. Verify the wrapper and distribution against Gradle's published hashes.
- [x] Pin and package the wrapper, allowlist source inputs and test outside the checkout without networking.
- [x] Isolate Android operations, picker state, credential receipts and external publication. Test cancellation and failure boundaries.
- [x] Authenticate Android launcher edits and test stale and conflicting requests.
- [ ] Exercise the Linux guest policy in a full disposable Ubuntu VM.
- [x] Move desktop vault work off the UI thread. Test late success after lock and full readback of a migrated vault with both credentials.
- [ ] Rerun builds, UI and compositor tests, offline package checks and available native trials. Refresh evidence, both ZIPs and digests.
