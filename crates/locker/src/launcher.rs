//! Per-launch authorization only. Files in the user's profile are not an OS policy.
use crate::{
    Error, Result, Retry, argon_key, random,
    storage::{source, stage},
};
use serde::{Deserialize, Serialize};
use std::{
    io::{Read, Write},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    time::{SystemTime, UNIX_EPOCH},
};
use subtle::ConstantTimeEq;

#[derive(Serialize, Deserialize, PartialEq)]
struct ResetVerifier {
    salt: [u8; 16],
    verifier: [u8; 32],
}

impl ResetVerifier {
    fn new(code: &str, pass: &str) -> Result<Self> {
        if code.trim().chars().count() < 8 || code.len() > 1024 || pass == code {
            return Err(Error::ResetCode);
        }
        let salt = random()?;
        Ok(Self {
            salt,
            verifier: *argon_key(code.as_bytes(), &salt, 3)?,
        })
    }
}

#[derive(Serialize, Deserialize)]
pub struct Launcher {
    salt: [u8; 16],
    verifier: [u8; 32],
    #[serde(default, skip_serializing_if = "Option::is_none")]
    reset: Option<ResetVerifier>,
    targets: Vec<PathBuf>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    window_guard: bool,
    history: Option<Vec<(u64, bool)>>,
    #[serde(skip)]
    retry: Retry,
}
impl Launcher {
    pub fn new(pass: &str) -> Result<Self> {
        Self::with_reset(pass, None)
    }
    pub fn with_reset(pass: &str, reset: Option<&str>) -> Result<Self> {
        if pass.trim().chars().count() < 4 || pass.len() > 1024 {
            return Err(Error::Pin);
        }
        let salt = random()?;
        Ok(Self {
            reset: reset
                .map(|code| ResetVerifier::new(code, pass))
                .transpose()?,
            salt,
            verifier: *argon_key(pass.as_bytes(), &salt, 3)?,
            targets: vec![],
            window_guard: false,
            history: None,
            retry: Retry::default(),
        })
    }
    pub fn load(path: &Path) -> Result<Self> {
        let f = source(path)?;
        if f.metadata()?.len() > 1_048_576 {
            return Err(Error::Format);
        }
        serde_json::from_reader(f.take(1_048_576)).map_err(|_| Error::Format)
    }
    pub fn save(&self, path: &Path, replace: bool) -> Result<()> {
        let data = serde_json::to_vec(self).map_err(|_| Error::Format)?;
        if data.len() > 1_048_576 {
            return Err(Error::Format);
        }
        stage(path, replace, |f| Ok(f.write_all(&data)?))
    }
    pub fn has_reset(&self) -> bool {
        self.reset.is_some()
    }

    // A stale open window must not replace a different or reset launcher.
    pub fn check_current(&self, path: &Path) -> Result<()> {
        let current = Self::load(path)?;
        if current.salt != self.salt
            || current.verifier != self.verifier
            || current.reset != self.reset
            || current.window_guard != self.window_guard
            || current.targets != self.targets
        {
            return Err(Error::Locked);
        }
        Ok(())
    }

    pub fn change_pin(&mut self, path: &Path, current: &str, next: &str) -> Result<()> {
        self.verify(current)?;
        self.check_current(path)?;
        let fresh = Self::new(next)?;
        if let Some(reset) = &self.reset {
            let check = argon_key(next.as_bytes(), &reset.salt, 3)?;
            if bool::from(reset.verifier.ct_eq(check.as_ref())) {
                return Err(Error::ResetCode);
            }
        }
        let old = (self.salt, self.verifier);
        (self.salt, self.verifier) = (fresh.salt, fresh.verifier);
        if let Err(e) = self.save(path, true) {
            (self.salt, self.verifier) = old;
            return Err(e);
        }
        Ok(())
    }

    pub fn change_reset(&mut self, path: &Path, pass: &str, code: &str) -> Result<()> {
        self.verify(pass)?;
        self.check_current(path)?;
        let next = ResetVerifier::new(code, pass)?;
        let old = self.reset.replace(next);
        if let Err(err) = self.save(path, true) {
            self.reset = old;
            return Err(err);
        }
        Ok(())
    }

    /// Remove this profile only. No vault credentials or OS permissions are involved.
    pub fn reset_profile(&mut self, path: &Path, code: &str) -> Result<()> {
        self.retry.attempt(|| {
            let reset = self.reset.as_ref().ok_or(Error::Denied)?;
            if code.is_empty() || code.len() > 1024 {
                return Err(Error::Denied);
            }
            let actual = argon_key(code.as_bytes(), &reset.salt, 3)?;
            if !bool::from(reset.verifier.ct_eq(actual.as_ref())) {
                return Err(Error::Denied);
            }
            Ok(())
        })?;
        self.check_current(path)?;
        std::fs::remove_file(path)?;
        Ok(())
    }

    /// Only the salted launcher verifier and the selected paths go to the Linux guard.
    /// The salt is also the generation identifier for PIN changes.
    #[cfg(target_os = "linux")]
    pub fn system_rules(&self) -> Self {
        Self {
            salt: self.salt,
            verifier: self.verifier,
            targets: self.targets.clone(),
            window_guard: false,
            reset: None,
            history: None,
            retry: Retry::default(),
        }
    }
    #[cfg(target_os = "linux")]
    pub fn generation(&self) -> [u8; 16] {
        self.salt
    }

    pub fn window_guard(&self) -> bool {
        self.window_guard
    }

    pub fn set_window_guard(&mut self, path: &Path, pass: &str, enabled: bool) -> Result<()> {
        self.verify(pass)?;
        self.check_current(path)?;
        if enabled && self.targets.is_empty() {
            return Err(Error::Selection);
        }
        let old = self.window_guard;
        self.window_guard = enabled;
        if let Err(e) = self.save(path, true) {
            self.window_guard = old;
            return Err(e);
        }
        Ok(())
    }

    pub fn targets(&self) -> &[PathBuf] {
        &self.targets
    }
    pub fn history(&self) -> Option<&[(u64, bool)]> {
        self.history.as_deref()
    }
    pub fn track(&mut self, enabled: bool) {
        self.history = enabled.then(Vec::new)
    }
    pub fn add(&mut self, path: &Path) -> Result<()> {
        let path = target(path)?;
        if self.targets.contains(&path) || self.targets.len() >= 256 {
            return Err(Error::Selection);
        }
        self.targets.push(path);
        Ok(())
    }
    pub fn remove(&mut self, index: usize) -> Result<()> {
        if index >= self.targets.len() {
            return Err(Error::Selection);
        }
        self.targets.remove(index);
        if self.targets.is_empty() {
            self.window_guard = false;
        }
        Ok(())
    }
    pub fn verify(&mut self, pass: &str) -> Result<()> {
        let result = self.retry.attempt(|| {
            // Older v1 profiles allowed any 12-byte input, including multibyte strings.
            if pass.is_empty() || pass.len() > 1024 {
                return Err(Error::Denied);
            }
            let key = argon_key(pass.as_bytes(), &self.salt, 3)?;
            if self.verifier.ct_eq(key.as_ref()).into() {
                Ok(())
            } else {
                Err(Error::Denied)
            }
        });
        if let Some(log) = &mut self.history {
            log.push((
                SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_secs(),
                result.is_ok(),
            ));
            if log.len() > 32 {
                log.drain(..log.len() - 32);
            }
        }
        result
    }
    pub fn launch(&mut self, index: usize, pass: Option<&str>) -> Result<Child> {
        self.verify(pass.ok_or(Error::Denied)?)?;
        let exe = self.targets.get(index).ok_or(Error::Selection)?;
        if &target(exe)? != exe {
            return Err(Error::Selection);
        }
        Ok(Command::new(exe)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()?)
    }
}
pub fn target(p: &Path) -> Result<PathBuf> {
    if !p.is_absolute() {
        return Err(Error::Selection);
    }
    #[cfg(windows)]
    crate::storage::checked(p)?;
    let exe = p.canonicalize()?;
    let meta = exe.metadata()?;
    if !meta.is_file() || exe.to_str().is_none() {
        return Err(Error::Selection);
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if meta.permissions().mode() & 0o111 == 0 {
            return Err(Error::Selection);
        }
    }
    #[cfg(windows)]
    if !exe
        .extension()
        .is_some_and(|x| x.eq_ignore_ascii_case("exe"))
    {
        return Err(Error::Selection);
    }
    // Snap selects the installed application using argv[0]. Preserve only that
    // alias, pinned to the system dispatcher, and recheck at every launch.
    #[cfg(target_os = "linux")]
    if p.parent() == Some(Path::new("/snap/bin")) && exe == Path::new("/usr/bin/snap") {
        return Ok(p.to_owned());
    }
    Ok(exe)
}

#[cfg(test)]
mod window_preference_tests {
    use super::*;
    #[test]
    fn guard_is_opt_in_authenticated_and_bound_to_current_profile() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("launcher.json");
        let mut a = Launcher::new("test password").unwrap();
        a.add(&std::env::current_exe().unwrap()).unwrap();
        a.save(&path, false).unwrap();
        assert!(
            !std::fs::read_to_string(&path)
                .unwrap()
                .contains("window_guard")
        );
        let mut stale = Launcher::load(&path).unwrap();
        assert!(stale.set_window_guard(&path, "wrong", true).is_err());
        assert!(!Launcher::load(&path).unwrap().window_guard());
        a.set_window_guard(&path, "test password", true).unwrap();
        assert!(Launcher::load(&path).unwrap().window_guard());
        assert!(stale.check_current(&path).is_err());
        a.remove(0).unwrap();
        assert!(!a.window_guard());
    }
}
