//! Shared, offline security boundary. No shell, network, or UI dependencies.
#[cfg(target_os = "linux")]
pub mod guard;
pub mod launcher;
mod storage;
mod vault;
pub mod work;
use argon2::{Algorithm, Argon2, Params, Version};
use std::time::{Duration, Instant};
pub use storage::save_secret;
use vault::Key;
pub use vault::{Entry, Vault, recovery_key};
use zeroize::Zeroizing;

pub type Result<T> = std::result::Result<T, Error>;
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("Operation cancelled or expired")]
    Cancelled,
    #[error("Authentication failed or vault damaged")]
    Denied,
    #[error("Unsupported or damaged data")]
    Format,
    #[error("Use a passphrase of 12 to 1024 bytes")]
    Password,
    #[error("Choose a launcher PIN or password with at least 4 characters")]
    Pin,
    #[error("The two entries do not match. Please try again.")]
    Mismatch,
    #[error("Choose a different reset code with at least 8 characters")]
    ResetCode,
    #[error("Unsafe path, duplicate name or invalid selection")]
    Selection,
    #[error("Locked or changed on disk. Reopen to continue")]
    Locked,
    #[error("Cannot access file. Check permissions, free space and destination")]
    Io(#[from] std::io::Error),
    #[error("Secure randomness unavailable")]
    Random,
    #[error("Wait before trying again")]
    Delay,
}

pub(crate) fn random<const N: usize>() -> Result<[u8; N]> {
    let mut out = [0; N];
    getrandom::fill(&mut out).map_err(|_| Error::Random)?;
    Ok(out)
}

const MEMORY: u32 = 65536;
pub(crate) fn derive(pass: &[u8], salt: &[u8], rounds: u32) -> Result<Key> {
    if !(12..=1024).contains(&pass.len()) {
        return Err(Error::Password);
    }
    argon_key(pass, salt, rounds)
}

// The launcher has its own input policy. Vault derivation keeps its original floor.
fn argon_key(pass: &[u8], salt: &[u8], rounds: u32) -> Result<Key> {
    if !(3..=6).contains(&rounds) {
        return Err(Error::Format);
    }
    let params = Params::new(MEMORY, rounds, 1, Some(32)).map_err(|_| Error::Format)?;
    let mut out = Zeroizing::new([0; 32]);
    Argon2::new(Algorithm::Argon2id, Version::V0x13, params)
        .hash_password_into(pass, salt, out.as_mut())
        .map_err(|_| Error::Format)?;
    Ok(out)
}

/// Time one full derivation with synthetic input. Enforce the portable cost floor.
fn calibrated_rounds() -> Result<u32> {
    let start = Instant::now();
    derive(&[0; 16], &[0; 16], 3)?;
    Ok((1050 / start.elapsed().as_millis().max(1)).clamp(3, 6) as u32)
}

#[derive(Clone, Default)]
pub struct Retry {
    failures: u32,
    next: Option<Instant>,
}
impl Retry {
    pub fn attempt<T>(&mut self, action: impl FnOnce() -> Result<T>) -> Result<T> {
        if self.next.is_some_and(|at| Instant::now() < at) {
            return Err(Error::Delay);
        }
        let r = action();
        if r.is_ok() {
            *self = Self::default()
        } else {
            self.failures = (self.failures + 1).min(5);
            self.next = Some(Instant::now() + Duration::from_millis(125 << self.failures));
        }
        r
    }
}
