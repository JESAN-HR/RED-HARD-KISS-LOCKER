//! One in-flight request, one completion slot. Never replace a draining job.
use super::*;
use locker::work::Work;
use std::sync::mpsc::{self, Receiver, TryRecvError};

pub(super) struct Request {
    pub action: Action,
    pub path: Zeroizing<String>,
    pub pass: Zeroizing<String>,
    pub key: Zeroizing<String>,
    pub timeout: Duration,
}

impl Request {
    fn execute(self, vault: &mut Option<Vault>, retry: &mut Retry) -> Result<&'static str> {
        let path = Path::new(self.path.as_str());
        match self.action {
            Create => {
                Vault::create(path, &self.pass, &self.key)?;
                Ok("Vault created and locked. Test your saved key in Recovery.")
            }
            Open | Recover => {
                let mut v =
                    retry.attempt(|| Vault::open(path, &self.pass, self.action == Recover))?;
                v.timeout(self.timeout);
                *vault = Some(v);
                Ok("Verified every encrypted record.")
            }
            action => {
                let v = vault.as_mut().ok_or(Error::Locked)?;
                match action {
                    Import => {
                        v.import(path)?;
                        Ok("Copy encrypted. The original remains readable.")
                    }
                    Export(i) => {
                        v.export(i, path)?;
                        Ok("Verified and exported a readable copy.")
                    }
                    Backup => {
                        v.backup(path)?;
                        Ok("Encrypted copy saved and verified.")
                    }
                    Change => {
                        v.change_password(&self.pass)?;
                        Ok("Password changed. Earlier copies retain their credentials.")
                    }
                    Rotate => {
                        v.rotate_recovery(&self.key)?;
                        Ok("New key saved. Test it before relying on it.")
                    }
                    Migrate => {
                        v.migrate(path, &self.pass, &self.key)?;
                        *vault = None;
                        Ok(
                            "New vault verified with both credentials. Original preserved. Open the new vault to continue.",
                        )
                    }
                    _ => Err(Error::Selection),
                }
            }
        }
    }
}

pub(super) struct Completion {
    pub result: Result<&'static str>,
    pub vault: Option<Vault>,
    pub retry: Retry,
}

pub(super) struct Job {
    ctrl: Work,
    rx: Receiver<Completion>,
    pub invalid: bool,
}
impl Job {
    pub fn start(req: Request, vault: Option<Vault>, retry: Retry) -> Result<Self> {
        Self::spawn(req.timeout, vault, retry, move |v, r| req.execute(v, r))
    }
    fn spawn(
        timeout: Duration,
        mut vault: Option<Vault>,
        mut retry: Retry,
        operation: impl FnOnce(&mut Option<Vault>, &mut Retry) -> Result<&'static str> + Send + 'static,
    ) -> Result<Self> {
        let (tx, rx) = mpsc::sync_channel(1);
        let ctrl = Work::new(timeout);
        let work = ctrl.clone();
        std::thread::Builder::new()
            .name("vault".into())
            .spawn(move || {
                let result = work.run(|| operation(&mut vault, &mut retry));
                let _ = tx.send(Completion {
                    result,
                    vault,
                    retry,
                });
            })?;
        Ok(Self {
            ctrl,
            rx,
            invalid: false,
        })
    }
    pub fn cancel(&mut self) -> bool {
        self.invalid = true;
        self.ctrl.cancel()
    }
    pub fn bytes(&self) -> u64 {
        self.ctrl.bytes()
    }
    pub fn poll(&self) -> std::result::Result<Completion, TryRecvError> {
        let mut done = self.rx.try_recv()?;
        if self.invalid
            || matches!(done.result, Err(Error::Cancelled | Error::Locked))
            || done.vault.as_mut().is_some_and(Vault::expire)
        {
            done.vault = None;
            done.result = Err(Error::Cancelled);
        }
        Ok(done)
    }
    pub fn shutdown(mut self) {
        self.cancel();
        // Let temporary files unwind before the process exits.
        let _ = self.rx.recv();
    }
}
impl Drop for Job {
    fn drop(&mut self) {
        self.cancel();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn slow_job_cannot_unlock_or_replace_after_lock() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("vault");
        let key = recovery_key().unwrap();
        Vault::create(&path, "synthetic original", &key).unwrap();
        let prior = std::fs::read(&path).unwrap();
        let v = Vault::open(&path, &key, true).unwrap();
        let (entered, wait) = mpsc::sync_channel(0);
        let (resume, gate) = mpsc::sync_channel(0);
        let mut job = Job::spawn(
            Duration::from_secs(60),
            Some(v),
            Retry::default(),
            move |vault, _| {
                entered.send(()).unwrap();
                gate.recv().unwrap();
                let _ = vault.as_mut().unwrap().rotate_recovery(&recovery_key()?);
                // Model a late success even from an operation that ignored cancellation.
                Ok("stale success")
            },
        )
        .unwrap();
        wait.recv_timeout(Duration::from_secs(10)).unwrap();
        assert!(matches!(job.poll(), Err(TryRecvError::Empty)));
        assert!(job.cancel());
        resume.send(()).unwrap();
        let start = Instant::now();
        let result = loop {
            if let Ok(done) = job.poll() {
                break done;
            }
            assert!(start.elapsed() < Duration::from_secs(10));
            std::thread::yield_now();
        };
        assert!(result.vault.is_none() && matches!(result.result, Err(Error::Cancelled)));
        assert_eq!(prior, std::fs::read(&path).unwrap());
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 1);
        Vault::open(&path, &key, true).unwrap();
    }
}
