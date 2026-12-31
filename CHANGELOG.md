# Changelog

## kiss 0.5 — First alpha candidate

- Added a local project author card and portfolio action to desktop and Android Settings. Opening the external link locks KISS.
- Added Android shortcut search by app name or package and an unlock check for the saved list. PIN setup now accepts four or more characters. Vault password requirements are unchanged.
- Rebuilt the per-user Windows installer without the optional Finish page that triggered a 7-Zip inspection warning. Native validation is pending.
- Refreshed the README, release notes and all nine local packages. Public staging excludes Setup and Android binaries.

## kiss 0.4 — Local Linux DEB

- Replaced the Brave-only control with [per-account locks for selected apps](docs/APP-LOCKS.md). The service checks the KISS credential on new executions and reports which entries have a kernel watch.
- Added a separate desktop prompt, administrator repair and rollback, and direct execution tests for unrelated apps.

## kiss 0.3 — Local Linux DEB

- Added an opt-in [Brave execution check](docs/BRAVE.md) per Linux user with a system password prompt, status and administrator rollback.
- Renamed ordinary app rules to PIN shortcuts. Explained which files a vault protects.
- Added kernel, Polkit, packaging and UI checks using disposable accounts.

## kiss 0.2 — Local Linux preview

- Find an installed app by name and select **Protect**. The desktop also suggests a vault filename and keeps a file picker for other locations.
- Set a launcher PIN of four or more characters. The locker now asks on reopening. Existing users can change their password in Settings and keep saved applications.
- Enroll a separate local reset code to clear the launcher and return to setup. Vault credentials and the encrypted file format are unchanged.
- Added [Linux test builds and instructions](docs/LINUX-TEST.md) and [new screenshots](docs/GALLERY.md). The previous alpha package set stays separate.

## v0.1.0-alpha — First public alpha candidate

- Offline launcher authentication and a shared v1 encrypted vault for desktop and Android.
- Local recovery and backup, desktop migration to a fresh data key, and interruption handling.
- Adjustable glass with opaque sensitive screens and Android in-app blending.
- Added a four-part recovery warning before creating a vault, separate key replacement confirmation, local disclaimer readers and CLI guidance.
- Prepared unsigned Linux and Windows portable downloads and a Debian package. Windows Setup and Android packages remain withheld.

See [known limitations](KNOWN_ISSUES.md) before testing. Publication requires owner approval.
