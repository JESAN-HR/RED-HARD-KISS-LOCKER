//! Opt-in, per-account Linux execution check for the installed Brave stable browser.
#[cfg(target_os = "linux")]
mod linux;

#[cfg(target_os = "linux")]
fn main() -> std::io::Result<()> {
    linux::run()
}

#[cfg(not(target_os = "linux"))]
fn main() {
    eprintln!("Brave system lock requires Linux");
    std::process::exit(1);
}
