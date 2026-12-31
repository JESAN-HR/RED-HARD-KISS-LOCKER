# Alpha limitations

- **Test with disposable files.** There is no independent security audit, key escrow or remote reset. Keep a separate verified backup. See the [disclaimer](DISCLAIMER.md).
- The [Linux DEB](docs/APP-LOCKS.md) checks fresh executions of selected, supported program files only while the service is running. Unwatched copies, existing sessions, some wrappers, explicit script interpreters and administrators can bypass it. Unsupported selections stay shortcut-only. Opening a guarded app through KISS can ask twice. Use the desktop or terminal for a single launch check.

- The [Linux preview](docs/LINUX-TEST.md) accepts short launcher PINs. These are easier to guess, particularly from a copied profile. Use a longer password for stronger protection. The optional admin code resets only the launcher. Older builds can drop its verifier when saving a newer profile.
- Discovery is limited to supported desktop entries or registered Windows executables. Programs requiring custom launch arguments may be absent. Use Browse for a trusted standalone executable.
- Lock and cancellation can race with the final write. A provider may retain empty or partial output. Inspect only the new destination, retain the last good backup and retry to a new file. The recovery guide covers [interrupted operations](docs/RECOVERY.md#interrupted-operations).
- Linux x86-64 requires glibc 2.35+ for the GUI. Ubuntu 26.04.1 was tested using virtual displays. Loading with older system libraries does not verify the desktop stack. FUSE mounting was unavailable. Use the documented extraction mode. The Wayland compositors tested did not advertise native blur. KWin X11 blur worked.
- Windows builds are unsigned. Native execution, DWM, Hello and installation/removal remain unverified. Setup is withheld because 7-Zip reports `BadCmd=13` and no disposable Windows VM is available.
- Android APK pending release signing and device testing. The API 35 software emulator failed to complete boot in an earlier test. There is no KVM acceleration or approved test phone. No installed UI, strong biometric enrollment, rotation, provider or clean restore result is claimed.
- Full opacity cannot prevent screen recording or someone reading your display. Use a private screen. Screen-reader speech and device-specific text scaling still need testing on real systems.
