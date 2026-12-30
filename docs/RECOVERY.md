# Recovery drill

> [!WARNING]
> **Experimental alpha. Use disposable files.** If you lose both your vault password and recovery key, the maintainers cannot restore access. Reinstalling the app or operating system will not decrypt your files. Save the key separately and test an external encrypted backup before uninstalling or clearing storage.
>
> Read the [data-loss disclaimer](../DISCLAIMER.md) and [recovery guide](RECOVERY.md).

1. Use a new local path. Store the displayed 64-character key separately before confirming. The desktop can save a printable plaintext sheet to a chosen removable destination. The CLI asks for the key again. Anyone holding it and a vault copy can read the files. Do not photograph, log or paste it into an online service.
2. Import a disposable sample. Lock and use **Recovery** or `rhk --recovery verify VAULT`. Export and compare the bytes. Keep the original until you have tested recovery and an independent backup.
3. If the password is lost, unlock with the key and choose **Change password** or run `rhk --recovery password VAULT`. Verify the new password. Rotate the recovery key only after storing the replacement safely. The CLI command is `rhk rotate VAULT`.
4. Use `rhk backup VAULT NEW_BACKUP` and `rhk restore BACKUP NEW_VAULT`. Both verify the copied ciphertext. Keep copies on separate media. Older copies retain older credentials. Rotation rewraps the same underlying data key. If compromise is suspected, use a fresh vault and migrate explicitly.
5. A lost launcher password affects the launcher alone. See the desktop reset steps below. If all vault credentials are lost, keep the old file and create a new one at a different path. No vault override exists.

On Android, use a local Storage Access Framework provider. Choose a destination, then reauthenticate after returning from the picker. The app verifies the bytes read back. A provider may leave an empty or incomplete document on cancellation or failure. Keep the previous copy. Use Recovery → Start fresh or restore → Select retained encrypted vault, then enter the password or recovery key. This creates a separate app-private working copy. Re-select a document after reinstall. Private vaults, rules and device-bound keys can disappear at uninstall. Unlocking the list with biometrics does not replace the password for export or recovery. Enrollment changes, key invalidation or missing hardware require the original credentials.

Two-of-three recovery is deferred. No share format is accepted. A split recovery key was considered but a reviewed library and complete mixed-set rejection and pairwise interoperability tests were not validated.

## Reset the desktop launcher

In the kiss 0.2 preview, choose **Set a separate admin reset code** during setup or **Settings → Set admin reset code** after unlocking. Enter a unique code of at least eight characters and store it separately. Use **Settings → Change launcher PIN** when you know the current password and want to keep your apps.

If you forget the PIN, choose **Forgot PIN? Use admin reset code** on the lock screen. Enter your code, confirm **Clear my launcher settings and start over**, then choose **Reset launcher**. This removes the launcher credential, reset verifier, app list and local history and returns appearance to defaults. The next setup needs a new code. Vault files, running programs and computer login settings are unaffected.

There is no shared administrator password. If neither credential is available, close the app and keep a backup of your [launcher profile](ARCHITECTURE.md). As its owner you can move only `launcher.json` aside and start a fresh launcher. Preserve your vaults and their independent recovery material.

## If a credential or data key may have leaked

On a trusted desktop, open the original with a working credential. Choose **Recovery → Migrate to new vault**. Set a fresh path in a private local directory, choose a different passphrase and save the new recovery material separately. The new v1 file has a fresh identity, random data key and two new slots. Migration streams authenticated records through memory into encrypted staging. It unwraps both slots and compares the full authenticated record stream and file list on readback. No intermediate plaintext export is required. A successful migration leaves the original in place and closes the desktop session. Reopen the new file with each credential and test a disposable export before relying on it.

Existing independent copies remain readable with their old credentials. Decide separately how to safeguard them. Ordinary password replacement and recovery rotation retain the original data key. On Android, use a verified encrypted backup for desktop migration. Restore the verified new vault to a fresh private copy.

## Interrupted operations

If a desktop lock coincides with publication, verify the destination and try the matching credentials before repeating an operation. On Android use **Vault → Verify & list files** with a valid credential to review a pending password or recovery change. Keep both sets until verified. If a change was interrupted, try the old credential or the other slot. Acknowledge the outcome before another rewrite.

Selecting a provider can create an empty document before authentication. After an unverified export or backup, inspect only the new document in Files. It may contain plaintext or partial ciphertext. Keep the original and any previous backup. Remove only that new document if appropriate, acknowledge the warning and retry with a fresh destination. Provider caches and previously accepted bytes are outside the app's control.
