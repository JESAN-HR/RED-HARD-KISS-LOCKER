//! State shared by the Win32 observer and deterministic host tests.
//! A grant is bound to one window of one process, never to an executable name.
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct Window {
    pub hwnd: isize,
    pub pid: u32,
    pub created: u64,
    pub path: String,
}

pub fn key(path: &str) -> String {
    path.strip_prefix(r"\\?\").unwrap_or(path).to_lowercase()
}

pub fn eligible(path: &str, system: &str, own: &str) -> bool {
    let bytes = path.as_bytes();
    if system.is_empty()
        || own.is_empty()
        || bytes.len() < 4
        || !bytes[0].is_ascii_alphabetic()
        || &bytes[1..3] != b":\\"
        || !path.ends_with(".exe")
        || path == own
        || path.starts_with(&format!("{}\\", system.trim_end_matches('\\')))
        || path.contains(r"\windowsapps\")
        || path.contains(r"\windows defender\")
        || path.split('\\').any(|s| matches!(s, "." | ".." | ""))
    {
        return false;
    }
    !matches!(
        path.rsplit('\\').next(),
        Some(
            "explorer.exe"
                | "taskmgr.exe"
                | "cmd.exe"
                | "powershell.exe"
                | "pwsh.exe"
                | "windowsterminal.exe"
                | "conhost.exe"
                | "mmc.exe"
                | "regedit.exe"
                | "logonui.exe"
                | "credentialuibroker.exe"
                | "consent.exe"
                | "winlogon.exe"
                | "msiexec.exe"
                | "uninstall.exe"
                | "securityhealthsystray.exe"
                | "red-hard-kiss-locker-portable.exe"
                | "red-hard-kiss-locker.exe"
        )
    )
}

#[derive(Default)]
pub struct Rules {
    pub targets: Vec<String>,
    pub pending: Option<(Window, Instant)>,
    // Discard a grant as soon as its window disappears or is minimized.
    grants: Vec<Window>,
    launched: Option<(u32, u64, String, Instant)>,
}
impl Rules {
    pub fn relock(&mut self) {
        self.grants.clear();
        self.launched = None;
    }
    pub fn set(&mut self, targets: Vec<String>) {
        if targets != self.targets {
            *self = Self {
                targets,
                ..Self::default()
            };
        }
    }
    pub fn launched(&mut self, pid: u32, created: u64, path: String, now: Instant) {
        if self.targets.contains(&path) {
            self.launched = Some((pid, created, path, now));
        }
    }
    pub fn retain_visible(&mut self, visible: &[Window]) {
        self.grants.retain(|w| visible.contains(w));
    }
    pub fn needs_pin(&mut self, w: &Window, now: Instant) -> bool {
        if !self.targets.contains(&w.path) || self.grants.contains(w) {
            return false;
        }
        if self
            .launched
            .as_ref()
            .is_some_and(|(pid, created, path, t)| {
                w.pid == *pid
                    && w.created == *created
                    && w.path == *path
                    && now.duration_since(*t) < Duration::from_secs(10)
            })
        {
            self.launched = None;
            self.grants.push(w.clone());
            if self.pending.as_ref().is_some_and(|(p, _)| p == w) {
                self.pending = None;
            }
            return false;
        }
        true
    }
    pub fn request(&mut self, w: Window, now: Instant) -> bool {
        if self.pending.is_some() || !self.targets.contains(&w.path) {
            return false;
        }
        self.pending = Some((w, now));
        true
    }
    pub fn approve(&mut self, w: &Window, now: Instant) -> bool {
        if self
            .pending
            .as_ref()
            .is_none_or(|(p, t)| p != w || now.duration_since(*t) >= Duration::from_secs(60))
        {
            return false;
        }
        self.pending = None;
        self.grants.push(w.clone());
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn window() -> Window {
        Window {
            hwnd: 10,
            pid: 20,
            created: 30,
            path: key(r"\\?\C:\Apps\Example.exe"),
        }
    }
    #[test]
    fn excludes_system_tools_self_and_paths_outside_local_drives() {
        let ok = |s| eligible(&key(s), r"c:\windows", r"c:\kiss\me.exe");
        assert!(ok(r"\\?\C:\Program Files\Test\Sample.exe"));
        for f in [
            r"\\host\share\a.exe",
            r"C:\WINDOWS\foo.exe",
            r"c:\Apps\Taskmgr.EXE",
            r"C:\KISS\me.exe",
            r"C:\A\..\b.exe",
            r"C:\Program Files\WindowsApps\a.exe",
            r"C:\a.bat",
        ] {
            assert!(!ok(f), "{f}");
        }
    }
    #[test]
    fn denial_timeout_and_stale_challenges_cannot_grant_access() {
        let w = window();
        let now = Instant::now();
        let mut r = Rules::default();
        r.set(vec![w.path.clone()]);
        assert!(r.request(w.clone(), now));
        let mut other = w.clone();
        other.created += 1;
        assert!(!r.request(other.clone(), now));
        assert!(!r.approve(&other, now));
        assert!(!r.approve(&w, now + Duration::from_secs(60)));
        r.pending = None;
        assert!(!r.approve(&w, now));
        assert!(r.needs_pin(&w, now));
        r.request(w.clone(), now);
        r.set(vec![]);
        assert!(!r.approve(&w, now));
        assert!(!r.needs_pin(&w, now));
    }
    #[test]
    fn same_image_new_window_minimize_and_reused_pid_relock() {
        let w = window();
        let now = Instant::now();
        let mut r = Rules::default();
        r.set(vec![w.path.clone()]);
        r.request(w.clone(), now);
        assert!(r.approve(&w, now));
        r.retain_visible(std::slice::from_ref(&w));
        assert!(!r.needs_pin(&w, now));
        let mut next = w.clone();
        next.hwnd += 1;
        assert!(r.needs_pin(&next, now));
        next = w.clone();
        next.created += 1;
        assert!(r.needs_pin(&next, now));
        r.retain_visible(&[]);
        assert!(r.needs_pin(&w, now));
    }
    #[test]
    fn lock_now_revokes_restores_and_unused_launch_grants() {
        let w = window();
        let now = Instant::now();
        let mut r = Rules::default();
        r.set(vec![w.path.clone()]);
        r.request(w.clone(), now);
        assert!(r.approve(&w, now));
        r.launched(w.pid, w.created, w.path.clone(), now);
        r.relock();
        assert!(r.needs_pin(&w, now));
    }
    #[test]
    fn authenticated_spawn_is_single_use_and_expires() {
        let w = window();
        let now = Instant::now();
        let mut r = Rules::default();
        r.set(vec![w.path.clone()]);
        r.launched(w.pid, w.created, w.path.clone(), now);
        let mut other = w.clone();
        other.pid += 1;
        assert!(r.needs_pin(&other, now));
        assert!(!r.needs_pin(&w, now));
        r.retain_visible(&[]);
        assert!(r.needs_pin(&w, now));
        r.launched(w.pid, w.created, w.path.clone(), now);
        assert!(r.needs_pin(&w, now + Duration::from_secs(10)));
    }
}
