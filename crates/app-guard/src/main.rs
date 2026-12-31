//! Opt-in, per-account Linux execution check for selected installed applications.
#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
mod targets;

#[cfg(target_os = "linux")]
fn main() -> std::io::Result<()> {
    linux::run()
}

#[cfg(not(target_os = "linux"))]
fn main() {
    eprintln!("Application locks require Linux");
    std::process::exit(1);
}
