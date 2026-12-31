use std::{
    collections::BTreeMap,
    fs::{self, File, Metadata, OpenOptions},
    io::{self, Read, Write},
    os::{
        fd::{AsRawFd, FromRawFd},
        unix::{
            fs::{DirBuilderExt, MetadataExt, OpenOptionsExt, PermissionsExt},
            net::{UnixListener, UnixStream},
        },
    },
    path::{Path, PathBuf},
    process::{Command, Stdio},
    time::{Duration, Instant},
};

use locker::{
    guard::{self, Report},
    launcher::Launcher,
};
use std::sync::{Arc, Mutex};
const TIMEOUT: Duration = Duration::from_secs(60);
type Id = (u64, u64);
fn id(meta: &Metadata) -> Id {
    (meta.dev(), meta.ino())
}

// SquashFS is intrinsically read-only. Some Snap revisions ship a root
// directory with group/world write bits despite the immutable filesystem.
fn immutable_snap(path: &Path) -> bool {
    if !path.starts_with("/snap") {
        return false;
    }
    let Ok(dir) = File::open(path) else {
        return false;
    };
    let mut stat = std::mem::MaybeUninit::<libc::statfs>::uninit();
    // SAFETY: fstatfs initializes the buffer on success. The descriptor stays live.
    unsafe {
        libc::fstatfs(dir.as_raw_fd(), stat.as_mut_ptr()) == 0
            && stat.assume_init().f_type == 0x73717368
    }
}

fn candidate(path: &Path, script: bool) -> io::Result<File> {
    for ancestor in path.ancestors().skip(1) {
        let m = ancestor.symlink_metadata()?;
        if !m.is_dir() || m.uid() != 0 || (m.mode() & 0o022 != 0 && !immutable_snap(ancestor)) {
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
        || (&magic != b"\x7fELF" && !(script && magic.starts_with(b"#!")))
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

type Images = BTreeMap<Id, (PathBuf, PathBuf)>;
struct State {
    rules: Launcher,
    revision: u64,
    report: Report,
}

fn validate(input: &[u8]) -> io::Result<Launcher> {
    let data: Launcher = serde_json::from_slice(input)?;
    if data.targets().len() > 256
        || data.targets().iter().any(|p| {
            !p.is_absolute()
                || p.as_os_str().len() > 4096
                || p.components()
                    .any(|c| matches!(c, std::path::Component::ParentDir))
        })
    {
        return Err(io::ErrorKind::InvalidData.into());
    }
    Ok(data.system_rules())
}

fn state_path(uid: u32) -> PathBuf {
    PathBuf::from(format!("/var/lib/rhk-guard-{uid}/rules"))
}
fn account(s: &str) -> io::Result<u32> {
    s.parse::<u32>()
        .ok()
        .filter(|v| *v >= 1000 && *v != 65534 && *v < u32::MAX)
        .ok_or(io::ErrorKind::InvalidInput.into())
}

// pkexec sets PKEXEC_UID from the invoking process. No caller-selected command,
// unit, pathname, user, or desktop environment is executed with privileges.
fn configure(enable: bool) -> io::Result<()> {
    let uid = account(&std::env::var("PKEXEC_UID").unwrap_or_default())?;
    let path = state_path(uid);
    let unit = format!("rhk-guard@{uid}.service");
    let systemctl = |args: &[&str]| -> io::Result<()> {
        let status = Command::new("/usr/bin/systemctl")
            .env_clear()
            .env("PATH", "/usr/bin:/bin")
            .args(args)
            .arg(&unit)
            .stdin(Stdio::null())
            .status()?;
        if status.success() {
            Ok(())
        } else {
            Err(io::Error::other("systemd operation failed"))
        }
    };
    if enable {
        let mut data = Vec::new();
        io::stdin().take(1_048_577).read_to_end(&mut data)?;
        if data.len() > 1_048_576 {
            return Err(io::ErrorKind::InvalidData.into());
        }
        let rules = validate(&data)?;
        let dir = path.parent().unwrap();
        if !dir.try_exists()? {
            fs::DirBuilder::new().mode(0o700).create(dir)?;
        }
        let m = dir.symlink_metadata()?;
        if !m.is_dir() || m.uid() != 0 || m.mode() & 0o077 != 0 {
            return Err(io::ErrorKind::PermissionDenied.into());
        }
        rules.save(&path, true).map_err(io::Error::other)?;
        systemctl(&["enable"])?;
        systemctl(&["restart"])
    } else {
        systemctl(&["disable", "--now"])?;
        if path.try_exists()? {
            fs::remove_file(path)?;
        }
        Ok(())
    }
}

type Shared = Arc<Mutex<State>>;
fn control(mut peer: UnixStream, uid: u32, state: &Shared) -> io::Result<()> {
    guard::peer(&peer, uid)?;
    let mut action = [0; 1];
    peer.read_exact(&mut action)?;
    match action[0] {
        b'?' => {
            let report = state.lock().unwrap().report.clone();
            guard::send(&peer, &serde_json::to_vec(&report)?)
        }
        b'!' => {
            let secret = guard::receive(&peer, 1024)?;
            let pass = std::str::from_utf8(&secret).map_err(|_| io::ErrorKind::InvalidData)?;
            let new = validate(&guard::receive(&peer, 1_048_576)?)?;
            let mut s = state.lock().unwrap();
            s.rules
                .verify(pass)
                .map_err(|_| io::ErrorKind::PermissionDenied)?;
            new.save(&state_path(uid), true).map_err(io::Error::other)?;
            s.rules = new;
            s.revision += 1;
            s.report = Report::default();
            drop(s);
            peer.write_all(b"1")
        }
        _ => Err(io::ErrorKind::InvalidData.into()),
    }
}

fn refresh(
    group: &File,
    state: &Shared,
    old: &Images,
    catalog: &std::collections::BTreeSet<PathBuf>,
) -> io::Result<(Images, u64)> {
    let (selected, generation, rev) = {
        let s = state.lock().unwrap();
        (s.rules.targets().to_vec(), s.rules.generation(), s.revision)
    };
    let mut images = Images::new();
    let mut watched = Vec::new();
    for (alias, paths) in crate::targets::resolve(&selected, catalog) {
        // A retired Snap revision alone is insufficient evidence of coverage.
        let current = alias.file_name().and_then(|n| {
            let base = Path::new("/snap").join(n);
            let snap_alias = alias.parent() == Some(Path::new("/snap/bin"))
                || (alias.parent() == Some(Path::new("/usr/bin"))
                    && catalog.contains(&Path::new("/snap/bin").join(n)));
            if snap_alias {
                Some(base.join("current").canonicalize())
            } else {
                None
            }
        });
        let mut found = false;
        let mut failed = false;
        // A dedicated script can be checked on direct exec. When it is a wrapper
        // for a known ELF, monitor the ELF alone to avoid prompting twice.
        let single = paths.len() == 1;
        for path in paths {
            if let Ok(file) = candidate(&path, single && path == alias) {
                let key = id(&file.metadata()?);
                if mark(group, &file).is_ok() {
                    found |= current
                        .as_ref()
                        .is_none_or(|dir| dir.as_ref().is_ok_and(|d| path.starts_with(d)));
                    images.insert(key, (alias.clone(), path));
                } else {
                    failed = true;
                }
            }
        }
        if found && !failed {
            watched.push(alias);
        }
    }
    // Unmark removed executable inodes. Stale events are also checked against the live map.
    for (key, (_, path)) in old {
        if !images.contains_key(key)
            && let Ok(file) = candidate(path, true)
            && file.metadata().is_ok_and(|m| id(&m) == *key)
        {
            // SAFETY: descriptor points at the old validated executable.
            unsafe {
                libc::fanotify_mark(
                    group.as_raw_fd(),
                    libc::FAN_MARK_REMOVE,
                    libc::FAN_OPEN_EXEC_PERM,
                    file.as_raw_fd(),
                    std::ptr::null(),
                );
            }
        }
    }
    let mut s = state.lock().unwrap();
    if s.revision == rev {
        s.report = Report {
            generation,
            selected,
            watched,
        };
    }
    Ok((images, rev))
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
    result: std::sync::mpsc::Receiver<bool>,
    time: Instant,
    event: Event,
    subject: String,
    rev: u64,
}

// The user's systemd socket activates an unprivileged, opaque KISS prompt.
// Only this service decides whether the KISS credential matches.
fn authenticate(uid: u32, label: &str, state: &Shared, rev: u64) -> io::Result<bool> {
    let path = format!("/run/user/{uid}/rhk-prompt.sock");
    let mut stream = UnixStream::connect(path)?;
    guard::peer(&stream, uid)?;
    stream.set_read_timeout(Some(TIMEOUT))?;
    guard::send(&stream, label.as_bytes())?;
    let start = Instant::now();
    for _ in 0..3 {
        let raw = guard::receive(&stream, 1024)?;
        if raw.is_empty() || start.elapsed() >= TIMEOUT {
            return Ok(false);
        }
        let pass = std::str::from_utf8(&raw).map_err(|_| io::ErrorKind::InvalidData)?;
        let ok = {
            let mut s = state.lock().unwrap();
            s.revision == rev && s.rules.verify(pass).is_ok()
        };
        stream.write_all(if ok { b"1" } else { b"0" })?;
        if ok {
            return Ok(true);
        }
    }
    Ok(false)
}

pub fn run() -> io::Result<()> {
    // SAFETY: geteuid takes no arguments and cannot fail.
    if unsafe { libc::geteuid() } != 0 {
        return Err(io::ErrorKind::PermissionDenied.into());
    }
    let arg = std::env::args().nth(1).unwrap_or_default();
    if matches!(arg.as_str(), "apply" | "off") {
        return configure(arg == "apply");
    }
    let account = account(&arg)?;
    let dir = PathBuf::from(format!("/run/rhk-guard-{account}"));
    let m = dir.symlink_metadata()?;
    if !m.is_dir() || m.uid() != 0 || m.mode() & 0o022 != 0 {
        return Err(io::ErrorKind::PermissionDenied.into());
    }
    let mut group = group()?;
    let rules = Launcher::load(&state_path(account)).map_err(io::Error::other)?;
    let state = Arc::new(Mutex::new(State {
        rules,
        revision: 1,
        report: Report::default(),
    }));
    let path = dir.join("control");
    if path.try_exists()? {
        fs::remove_file(&path)?;
    }
    let listener = UnixListener::bind(&path)?;
    fs::set_permissions(path, fs::Permissions::from_mode(0o666))?;
    let shared = state.clone();
    std::thread::spawn(move || {
        for peer in listener.incoming().flatten() {
            let _ = control(peer, account, &shared);
        }
    });
    let mut next = Instant::now();
    let mut pending: Option<Challenge> = None;
    let mut images = Images::new();
    let mut revision = 0;
    let mut catalog = std::collections::BTreeSet::new();
    let mut rescan = Instant::now();
    loop {
        if Instant::now() >= next || state.lock().unwrap().revision != revision {
            if Instant::now() >= rescan || state.lock().unwrap().revision != revision {
                catalog = crate::targets::catalog();
                rescan = Instant::now() + Duration::from_secs(30);
            }
            (images, revision) = refresh(&group, &state, &images, &catalog)?;
            next = Instant::now() + Duration::from_secs(1);
        }
        if let Some(challenge) = pending.take() {
            let success = match challenge.result.try_recv() {
                Ok(ok) => Some(ok),
                Err(std::sync::mpsc::TryRecvError::Empty) if challenge.time.elapsed() < TIMEOUT => {
                    None
                }
                _ => Some(false),
            };
            if let Some(ok) = success {
                let allow = ok
                    && challenge.time.elapsed() < TIMEOUT
                    && challenge.rev == state.lock().unwrap().revision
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
        let n = unsafe { libc::poll(&mut poll, 1, if pending.is_some() { 50 } else { 200 }) };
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
            let key = id(&event.file.metadata()?);
            let Some((app, _)) = images.get(&key) else {
                event.respond(&mut group, true)?;
                continue;
            };
            match decide(&event, account).unwrap_or(Decision::Deny) {
                Decision::Allow => event.respond(&mut group, true)?,
                Decision::Ask(subject) if pending.is_none() => {
                    let (tx, result) = std::sync::mpsc::sync_channel(1);
                    let label = app.file_name().unwrap().to_string_lossy().into_owned();
                    let shared = state.clone();
                    std::thread::spawn(move || {
                        let approved = authenticate(account, &label, &shared, revision)
                            .unwrap_or_else(|err| {
                                if err.kind() != io::ErrorKind::UnexpectedEof {
                                    eprintln!("KISS prompt unavailable ({:?})", err.kind());
                                }
                                false
                            });
                        let _ = tx.send(approved);
                    });
                    pending = Some(Challenge {
                        result,
                        time: Instant::now(),
                        event,
                        subject,
                        rev: revision,
                    });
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
    #[ignore = "read-only inventory check for this Ubuntu desktop"]
    fn installed_desktop_targets() {
        let catalog = crate::targets::catalog();
        let selected = catalog.iter().cloned().collect::<Vec<_>>();
        let resolved = crate::targets::resolve(&selected, &catalog);
        let mut supported = 0;
        for (alias, paths) in &resolved {
            let valid = paths
                .iter()
                .filter(|p| candidate(p, paths.len() == 1 && *p == alias).is_ok())
                .collect::<Vec<_>>();
            if !valid.is_empty() {
                supported += 1;
            }
            println!("{} => {:?}", alias.display(), valid);
        }
        println!("Resolved {supported} of {} system entries", resolved.len());
        for name in [
            "/snap/bin/firefox",
            "/snap/bin/brave",
            "/usr/bin/gnome-calculator",
            "/usr/bin/gnome-text-editor",
            "/snap/bin/telegram-desktop",
            "/snap/bin/spotify",
            "/snap/bin/code",
        ] {
            assert!(
                resolved[Path::new(name)]
                    .iter()
                    .any(|p| candidate(p, false).is_ok()),
                "{name}"
            );
        }
    }
    #[test]
    fn protected_state_excludes_history_and_recovery() {
        let mut a = Launcher::with_reset("1234", Some("guest-reset-only")).unwrap();
        a.track(true);
        let saved = validate(&serde_json::to_vec(&a).unwrap()).unwrap();
        assert!(!saved.has_reset() && saved.history().is_none());
        assert_eq!(saved.generation(), a.generation());
        let mut malformed = serde_json::to_value(&a).unwrap();
        malformed["targets"] = serde_json::json!(["/usr/bin/../invalid"]);
        assert!(validate(&serde_json::to_vec(&malformed).unwrap()).is_err());
    }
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
