# Security, recovery and data loss

**RED-HARD-KISS-LOCKER is experimental alpha software. Use it at your own risk and test it with disposable files. Do not entrust it with the only copy of anything important.**

## If you forget your credentials

The launcher passphrase and vault password serve different purposes. Forgetting the launcher passphrase does not lock your operating system. You do not need to reinstall the operating system to remove this application. Resetting the launcher profile does not unlock an encrypted vault.

If you forget your vault password, use the matching recovery key to open the vault and set a new password. If you lose the recovery key but still know the password, generate a replacement and save it separately.

**If you lose both the vault password and its matching recovery key, you may permanently lose access to the encrypted files.** An encrypted backup alone still requires a credential that matches that copy. Reinstalling the app or operating system cannot decrypt the vault. Keep the old file in case you recover a credential later.

## What the project can recover

The app operates locally. It does not send your vault contents, passwords or recovery keys to the maintainers. We do not hold a copy or share of your recovery key. There is no developer override, master password or online recovery service. We cannot recover lost credentials or decrypt your files for you.

A storage provider you choose may synchronize files independently. Use a trusted local destination for offline backups. Never share passwords, recovery keys, recovery sheets or private vaults in an issue, support request or screenshot.

## Before you import, update or uninstall

- Save the recovery key separately from the vault. Anyone with the key and a copy of the vault can read its contents.
- Keep a separate encrypted backup outside the app's private storage and installation folder. Verify that you can restore it and export a disposable test file.
- Keep the original files until you have tested recovery. Imports protect the copies inside the vault. Originals and exported files remain readable.
- Before clearing app storage, uninstalling, resetting a device or reinstalling an operating system, verify your external backup. These actions can delete local files. Android may remove app-private vaults and device-bound keys during uninstall.
- Older backups can require older credentials. Biometric access is not a replacement for a verified recovery key.

## Warranty and liability

This software is provided “as is” without warranty to the extent permitted by applicable law. You are responsible for protecting your credentials, keeping backups and verifying recovery. To the extent permitted by applicable law and subject to any applicable written agreement, the copyright holders and contributors disclaim liability for loss of data, loss of access, interrupted operations and other damages arising from use of the software.

See [LICENSE](LICENSE), especially sections 15–17. Nothing in this notice limits rights that applicable law does not allow you to waive.
