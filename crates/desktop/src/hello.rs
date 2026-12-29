//! Optional additional Windows Hello check for a launcher request only.
//! A consent result never substitutes for a secret.
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use windows::{
    Security::Credentials::UI::{
        UserConsentVerificationResult as Outcome, UserConsentVerifier,
        UserConsentVerifierAvailability as Available,
    },
    Win32::{Foundation::HWND, System::WinRT::IUserConsentVerifierInterop},
    core::{HSTRING, factory},
};
pub fn verify(frame: &eframe::Frame) -> Option<bool> {
    let RawWindowHandle::Win32(window) = frame.window_handle().ok()?.as_raw() else {
        return None;
    };
    if UserConsentVerifier::CheckAvailabilityAsync()
        .ok()?
        .get()
        .ok()?
        != Available::Available
    {
        return None;
    }
    let interop = factory::<UserConsentVerifier, IUserConsentVerifierInterop>().ok()?;
    // SAFETY: borrowed live eframe HWND on the UI thread, used only during this call.
    let op: windows_future::IAsyncOperation<Outcome> = unsafe {
        interop.RequestVerificationForWindowAsync(
            HWND(window.hwnd.get() as *mut _),
            &HSTRING::from("Confirm this launcher request"),
        )
    }
    .ok()?;
    Some(op.get().ok()? == Outcome::Verified)
}
