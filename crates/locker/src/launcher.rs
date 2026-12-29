//! Per-launch authorization only. Files in the user's profile are not an OS policy.
use crate::{
    Error, Result, Retry, derive, random,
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

#[derive(Serialize, Deserialize)]
pub struct Launcher {
    salt: [u8; 16],
    verifier: [u8; 32],
    targets: Vec<PathBuf>,
    history: Option<Vec<(u64, bool)>>,
    #[serde(skip)]
    retry: Retry,
}
impl Launcher {
    pub fn new(pass: &str) -> Result<Self> {
        let salt = random()?;
        Ok(Self {
            salt,
            verifier: *derive(pass.as_bytes(), &salt, 3)?,
            targets: vec![],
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
        Ok(())
    }
    pub fn verify(&mut self, pass: &str) -> Result<()> {
        let result = self.retry.attempt(|| {
            let key = derive(pass.as_bytes(), &self.salt, 3)?;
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
fn target(p: &Path) -> Result<PathBuf> {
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
    Ok(exe)
}
