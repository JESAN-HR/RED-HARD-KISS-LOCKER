# Contributing

Use the stable Rust toolchain with rustfmt and Clippy. Keep source names lowercase and the display name RED-HARD-KISS-LOCKER. Contributions are GPL-3.0-only. Do not check in personal paths, signing keys, emulator state, vaults, recovery material, generated binaries or dependency caches.

1. Read [platform prerequisites](docs/PLATFORMS.md). Prefetch dependencies and retain Cargo.lock. Keep builds and tests runnable without a hosted service.
2. Run `scripts/check.sh`, then `scripts/test-ui.sh` on a disposable X display. For the archive and JNI round trip, run `scripts/build-linux.sh` and `python3 scripts/test-install.py` after the workspace build. The latter needs Java 17 and Python 3.12+ with pexpect.
3. For policy changes run `scripts/test-vm.sh`. Keep the lab entirely disposable. Verify rollback independently before allowing any wider scope. Never point a test at an existing user, production policy or physical phone.
4. For Android run `scripts/build-android.sh` and `scripts/verify-apk.sh`. Include manual trial details for any biometric or document-provider changes. Windows builds use `scripts/build-windows.ps1` on a disposable Windows VM.
5. Record exact commands, counts, environment and skipped cases in CODEX_REPORT.md. Update PLAN.md and release notes. Describe the specific security promise for every feature.

The manually dispatched CI workflow is optional and has not been run. It does not enroll a device, change policies, publish artifacts or use production secrets.

## First alpha checks

Run `scripts/test-ui.sh warning` for the new acknowledgement flow. Include all 16 checkbox combinations and a fresh attempt after cancellation when changing that flow. Preserve access to existing files without acceptance. For a packaging change, follow [release preparation](docs/RELEASE.md), review the explicit source and release lists, and attach only sanitized results. Do not attach a vault or recovery sheet to a pull request. Use [security reporting guidance](SECURITY.md) for sensitive reports.
