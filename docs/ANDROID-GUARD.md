# Android App Guard · local 0.1.1 test build

## Set it up

1. Back up any real vault to a separate location and verify the backup. Install the signed test APK over the previous signed release. If Android refuses the update, keep the old installation and its data intact.
2. Open **Applications**. Set and confirm a KISS PIN, or unlock the existing list. **Select applications** appears immediately on success.
3. Choose **Enable App Guard**, review the Accessibility disclosure and confirm with your KISS PIN. Android opens Accessibility settings. Choose **KISS App Guard**, review Android’s prompt and turn it on. If the option is unavailable, the guard is off. Device or administrator restrictions can prevent activation.
4. Return to KISS, unlock the list and look for **App Guard on**. Existing supported shortcuts are now covered. To add another, choose **Select applications**, search, enter the PIN in the field above the list and tap **Protect app**. Check the status beside the package name.
5. Go Home and open the selected app from its normal icon. In the separate **KISS App Guard** screen check the package name and enter the KISS PIN. Cancel goes Home. A successful PIN grants this foreground visit. Going Home or switching to a different app ends the approval when Android reports the change.

## What it protects

When enabled, the service listens for Android window state changes. It compares package names locally with saved selections, regardless of the opening shortcut. An authenticated launch from KISS can use one matching arrival within five seconds. The guard never receives your vault password. The dedicated PIN activity uses the same Rust launcher verifier and retry limit as KISS.

This feature checks windows after launch. A selected app may appear briefly, process a link, play audio or do background work. It cannot hide another app’s notifications, widgets or task previews. Notification actions that do not foreground a window, multi-window, picture-in-picture, secondary profiles, missed events and manufacturer restrictions can bypass the prompt. Do not rely on this feature for a hostile device or a system-wide execution block.

Settings, system UI, KISS, the active home screen, keyboard, dialer and other essential components are excluded. KISS never changes Android policies, disables uninstall or blocks access to Accessibility settings. To stop protection, choose **Disable App Guard** in KISS and confirm your PIN, or switch off **KISS App Guard** directly in Android Accessibility. Stopping the service, force-stopping KISS or uninstalling it can end protection. Uninstalling can erase private vaults.

## Privacy and distribution

The optional service reads package names from window state events. It does not request window contents, perform gestures, capture typed text, save usage history or send data off the device. KISS stores the consent choice and selected packages locally. The service remains inactive without in-app consent. No overlay, Internet, device administrator or broad package enumeration permission is requested.

This is a local test build. KISS is not an accessibility tool. Before submitting to Play, review the [AccessibilityService requirements](https://support.google.com/googleplay/android-developer/answer/10964491), complete the declaration and demonstration, and update the store description, privacy disclosures and Data safety answers. Play approval has not been established.
