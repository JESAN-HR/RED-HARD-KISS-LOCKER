# Threat model

Assume a trusted OS and trusted binaries, a private local storage directory, strong independent credentials and a separate reliable backup. A borrower may close or remove the UI, open a program directly, replace preferences or copy a locked vault. The user may lose a password or an entire device. The guarantees differ.

| Boundary | What remains protected | What stays exposed |
|---|---|---|
| Launcher | That request through the launcher needs fresh approval | Direct launches, alternate entry points, session data, running apps, modified preferences, notifications, browser profiles |
| [Linux DEB app locks](APP-LOCKS.md) | An active kernel watch asks for the KISS credential before the enrolled account executes a selected file | Existing processes, alternate copies, shared interpreters, service downtime, administrator intervention and compromised sessions |
| Linux sample ACL | The guest shell in the lab cannot directly read or execute the specific constrained file | Different copies, owner, privileged launches, replacements, processes already running |
| Vault | Contents and filenames of imported copies at rest, assuming no usable credential or old data key is exposed | Originals, exports, device and file metadata, count, approximate size, availability |

A borrower with the same unlocked account can inspect other files, change settings, delete the vault, install a replacement application or tamper with future launches. Do not type credentials after untrusted access until system integrity is restored. Lock before lending. Use a separate restricted account for meaningful OS separation. A shared device PIN can authorize other users where the OS permits PIN fallback.

Administrator/root, a compromised kernel or application, screen capture or keylogging malware, input methods, a malicious clipboard, memory inspection, swap, hibernation, backup providers and deliberate destruction are outside the guarantee. No watchdog, process termination, stealth service, accessibility interception or uninstall obstruction is used. Authentication throttling is a UI safeguard. Copied ciphertext permits offline guesses.

Availability requires independent encrypted copies and separate recovery material. Recovery is impossible without a working unlock method. A verified old backup is preferable to a sole copy. Copying a damaged file or encrypting a new vault does not repair a damaged one.
