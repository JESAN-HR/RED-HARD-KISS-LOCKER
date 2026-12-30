use std::{
    collections::BTreeSet,
    fs::{self, File, Metadata, OpenOptions},
    io::{self, Read, Write},
    os::{
        fd::{AsRawFd, FromRawFd},
        unix::fs::{MetadataExt, OpenOptionsExt},
    },
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    time::{Duration, Instant},
};

const ACTION: &str = "org.rhk.locker.open-brave";
const TIMEOUT: Duration = Duration::from_secs(60);
type Id = (u64, u64);
fn id(meta: &Metadata) -> Id {
    (meta.dev(), meta.ino())
}

fn targets() -> Vec<PathBuf> {
    let mut paths = vec![PathBuf::from("/opt/brave.com/brave/brave")];
    if let Ok(entries) = fs::read_dir("/snap/brave") {
        for e in entries.flatten() {
            let name = e.file_name();
            if name.as_encoded_bytes().iter().all(u8::is_ascii_digit)
                && e.file_type().is_ok_and(|t| t.is_dir())
            {
                paths.push(e.path().join("opt/brave.com/brave/brave"));
            }
        }
    }
    paths
}

// Nothing from the launcher's user-writable configuration is accepted as a root target.
fn candidate(path: &Path) -> io::Result<File> {
    for ancestor in path.ancestors().skip(1) {
        let m = ancestor.symlink_metadata()?;
        if !m.is_dir() || m.uid() != 0 || m.mode() & 0o022 != 0 {
            return Err(io::ErrorKind::PermissionDenied.into());
        }
    }
    let mut file = OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(path)?;
    let m = file.metadata()?;
    let mut magic = [0; 4];
    if !m.is_file()
        || m.uid() != 0
        || m.mode() & 0o6022 != 0
        || m.mode() & 0o111 == 0
        || file.read_exact(&mut magic).is_err()
        || &magic != b"\x7fELF"
    {
        return Err(io::ErrorKind::InvalidData.into());
    }
    Ok(file)
}

fn group() -> io::Result<File> {
    // SAFETY: a successful call returns a fresh owned descriptor.
    let fd = unsafe {
        libc::fanotify_init(
            libc::FAN_CLOEXEC | libc::FAN_NONBLOCK | libc::FAN_CLASS_CONTENT,
            (libc::O_RDONLY | libc::O_CLOEXEC | libc::O_LARGEFILE) as u32,
        )
    };
    if fd < 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(unsafe { File::from_raw_fd(fd) })
}

fn mark(group: &File, file: &File) -> io::Result<()> {
    // SAFETY: NULL selects the existing file descriptor, pinning the validated inode.
    let rc = unsafe {
        libc::fanotify_mark(
            group.as_raw_fd(),
            libc::FAN_MARK_ADD,
            libc::FAN_OPEN_EXEC_PERM,
            file.as_raw_fd(),
            std::ptr::null(),
        )
    };
    if rc < 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

fn refresh(group: &File, dir: &Path) -> io::Result<()> {
    let mut marked = BTreeSet::new();
    for path in targets() {
        match candidate(&path) {
            Ok(file) => {
                if mark(group, &file).is_ok() {
                    marked.insert(id(&file.metadata()?));
                } else {
                    eprintln!("Cannot monitor installed Brave executable");
                }
            }
            Err(e) if e.kind() == io::ErrorKind::NotFound => (),
            Err(_) => eprintln!("Ignoring unsupported Brave installation"),
        }
    }
    let mut status = String::new();
    for (dev, ino) in marked {
        status.push_str(&format!("{dev} {ino}\n"));
    }
    let dest = dir.join("marked");
    if fs::read_to_string(&dest).ok().as_ref() != Some(&status) {
        fs::write(dir.join("new"), status)?;
        fs::rename(dir.join("new"), dest)?;
    }
    Ok(())
}

struct Event {
    file: File,
    pid: i32,
}

impl Event {
    fn read(group: &mut File) -> io::Result<Option<Self>> {
        let mut data = [0u8; size_of::<libc::fanotify_event_metadata>()];
        match group.read(&mut data) {
            Err(e)
                if matches!(
                    e.kind(),
                    io::ErrorKind::WouldBlock | io::ErrorKind::Interrupted
                ) =>
            {
                return Ok(None);
            }
            Ok(n) if n == data.len() => (),
            Err(e) => return Err(e),
            _ => return Err(io::ErrorKind::InvalidData.into()),
        }
        // SAFETY: the fixed-size kernel ABI contains only integers. The buffer may be unaligned.
        let event = unsafe {
            data.as_ptr()
                .cast::<libc::fanotify_event_metadata>()
                .read_unaligned()
        };
        if event.fd < 0 {
            return Ok(None);
        }
        // SAFETY: a nonnegative event fd is transferred to our process by fanotify.
        let file = unsafe { File::from_raw_fd(event.fd) };
        if event.vers != libc::FANOTIFY_METADATA_VERSION
            || event.event_len as usize != data.len()
            || event.mask & libc::FAN_OPEN_EXEC_PERM == 0
        {
            return Err(io::ErrorKind::InvalidData.into());
        }
        Ok(Some(Self {
            file,
            pid: event.pid,
        }))
    }
    fn respond(self, group: &mut File, allow: bool) -> io::Result<()> {
        let mut buf = [0; 8];
        buf[..4].copy_from_slice(&self.file.as_raw_fd().to_ne_bytes());
        buf[4..].copy_from_slice(
            &(if allow {
                libc::FAN_ALLOW
            } else {
                libc::FAN_DENY
            })
            .to_ne_bytes(),
        );
        match group.write(&buf) {
            Ok(8) => Ok(()),
            // A killed requester can withdraw its event.
            Err(e) if e.raw_os_error() == Some(libc::ENOENT) => Ok(()),
            Err(e) => Err(e),
            _ => Err(io::ErrorKind::WriteZero.into()),
        }
    }
}

#[derive(Debug, PartialEq)]
enum Decision {
    Allow,
    Deny,
    Ask(String),
}

fn start_time(stat: &[u8]) -> Option<u64> {
    let end = stat.iter().rposition(|&c| c == b')')?;
    std::str::from_utf8(&stat[end + 1..])
        .ok()?
        .split_ascii_whitespace()
        .nth(19)?
        .parse()
        .ok()
}

fn decide(event: &Event, account: u32) -> Option<Decision> {
    if event.pid <= 0 {
        return None;
    }
    let proc = PathBuf::from(format!("/proc/{}", event.pid));
    let start = start_time(&fs::read(proc.join("stat")).ok()?)?;
    let status = fs::read(proc.join("status")).ok()?;
    let uid = std::str::from_utf8(
        status
            .split(|&c| c == b'\n')
            .find_map(|l| l.strip_prefix(b"Uid:"))?,
    )
    .ok()?
    .split_ascii_whitespace()
    .next()?
    .parse::<u32>()
    .ok()?;
    if uid != account {
        return Some(Decision::Allow);
    }
    // Chromium forks and re-execs the already approved browser image for its internal
    // processes. Never trust command-line flags, process names or parent-supplied paths.
    if fs::metadata(proc.join("exe"))
        .is_ok_and(|m| event.file.metadata().is_ok_and(|f| id(&m) == id(&f)))
    {
        return Some(Decision::Allow);
    }
    Some(Decision::Ask(format!("{},{start},{uid}", event.pid)))
}

struct Challenge {
    child: Child,
    time: Instant,
    event: Event,
    subject: String,
}
impl Challenge {
    fn begin(subject: String, event: Event, group: &mut File) -> io::Result<Option<Self>> {
        match Command::new("/usr/bin/pkcheck")
            .env_clear()
            .env("PATH", "/usr/bin:/bin")
            .args([
                "--action-id",
                ACTION,
                "--process",
                &subject,
                "--allow-user-interaction",
            ])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .spawn()
        {
            Ok(child) => Ok(Some(Self {
                child,
                time: Instant::now(),
                event,
                subject,
            })),
            Err(_) => {
                event.respond(group, false)?;
                Ok(None)
            }
        }
    }
    fn poll(&mut self) -> Option<bool> {
        match self.child.try_wait() {
            Ok(Some(s)) => Some(s.success() && self.time.elapsed() < TIMEOUT),
            Ok(None) if self.time.elapsed() < TIMEOUT => None,
            _ => {
                let _ = self.child.kill();
                let _ = self.child.wait();
                Some(false)
            }
        }
    }
}

pub fn run() -> io::Result<()> {
    let account = std::env::args()
        .nth(1)
        .and_then(|s| s.parse::<u32>().ok())
        .filter(|v| *v >= 1000 && *v != 65534 && *v < u32::MAX)
        .ok_or(io::ErrorKind::InvalidInput)?;
    let dir = PathBuf::from(format!("/run/rhk-brave-{account}"));
    let m = dir.symlink_metadata()?;
    if !m.is_dir() || m.uid() != 0 || m.mode() & 0o022 != 0 {
        return Err(io::ErrorKind::PermissionDenied.into());
    }
    let mut group = group()?;
    let mut next = Instant::now();
    let mut pending: Option<Challenge> = None;
    loop {
        if Instant::now() >= next {
            refresh(&group, &dir)?;
            next = Instant::now() + Duration::from_secs(1);
        }
        if let Some(mut challenge) = pending.take() {
            if let Some(success) = challenge.poll() {
                let allow = success
                    && decide(&challenge.event, account) == Some(Decision::Ask(challenge.subject));
                challenge.event.respond(&mut group, allow)?;
            } else {
                pending = Some(challenge);
            }
        }
        let mut poll = libc::pollfd {
            fd: group.as_raw_fd(),
            events: libc::POLLIN,
            revents: 0,
        };
        // SAFETY: poll references one initialized descriptor for the duration of the call.
        let n = unsafe { libc::poll(&mut poll, 1, if pending.is_some() { 75 } else { 500 }) };
        if n < 0 {
            let err = io::Error::last_os_error();
            if err.kind() == io::ErrorKind::Interrupted {
                continue;
            }
            return Err(err);
        }
        if n == 0 {
            continue;
        }
        if let Some(event) = Event::read(&mut group)? {
            match decide(&event, account).unwrap_or(Decision::Deny) {
                Decision::Allow => event.respond(&mut group, true)?,
                Decision::Ask(subject) if pending.is_none() => {
                    pending = Challenge::begin(subject, event, &mut group)?
                }
                _ => event.respond(&mut group, false)?,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn process_identity_handles_weird_names() {
        assert_eq!(
            start_time(b"3 (a ) \xff b) S 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 789 3"),
            Some(789)
        );
        assert_eq!(start_time(b"broken"), None);
    }
    #[test]
    fn self_reexec_is_not_a_fresh_launch() {
        let mut e = Event {
            file: File::open("/proc/self/exe").unwrap(),
            pid: std::process::id() as i32,
        };
        let user = fs::metadata("/proc/self").unwrap().uid();
        assert_eq!(decide(&e, user), Some(Decision::Allow));
        e.file = File::open("/dev/null").unwrap();
        assert!(matches!(decide(&e, user), Some(Decision::Ask(_))));
        assert_eq!(decide(&e, user.wrapping_add(1)), Some(Decision::Allow));
        e.pid = -1;
        assert_eq!(decide(&e, user), None);
    }
}
