# Security status

> [!WARNING]
> **Experimental alpha. Use disposable files.** If you lose both your vault password and recovery key, the maintainers cannot restore access. Reinstalling the app or operating system will not decrypt your files. Save the key separately and test an external encrypted backup before uninstalling or clearing storage.
>
> Read the [data-loss disclaimer](DISCLAIMER.md) and [recovery guide](docs/RECOVERY.md).

**Testable alpha. No independent security audit. Use disposable data.** This project does not protect an unlocked desktop, other applications' databases or file availability. Read [the threat model](docs/THREAT-MODEL.md) before use. The desktop programs are unsigned. The Android APK is withheld pending release signing and device testing. Do not rely on a debug APK for real secrets.

Report problems privately to the repository maintainer through a private channel. Include the revision, OS, affected mode, minimal synthetic reproduction, expected behavior and sanitized results. Never attach real passwords, keys, vaults, raw memory, device logs or unredacted paths. A public issue should contain no exploit details or sensitive artifacts. There is no in-app reporting or telemetry service.

Security-sensitive code lives in the Rust core, file staging, JNI bridge, Android picker and Keystore integration, Windows Hello adapter and fixed-scope policy scripts. Before changing them, extend adversarial and failure-path tests. Changes to an authenticated format require a version decision and retained fixtures generated from disposable data. Never weaken error handling to silently accept damage.

Known limits include best-effort zeroization, lack of tamper-proof preferences, authenticated but replayable snapshots, same-key rewrapping, temporary plaintext exposure after crashes, and reliance on trusted directories and providers. Lock and verify backups before upgrades. See [recovery](docs/RECOVERY.md) and [the self-review](CODEX_REPORT.md).
