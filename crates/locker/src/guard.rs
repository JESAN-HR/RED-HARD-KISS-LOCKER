//! Local IPC between an unprivileged desktop and a per-account execution guard.
use serde::{Deserialize, Serialize};
use std::{
    io::{self, Read, Write},
    os::{fd::AsRawFd, unix::net::UnixStream},
    path::PathBuf,
    time::Duration,
};
use zeroize::Zeroizing;

#[derive(Default, Serialize, Deserialize, Clone)]
pub struct Report {
    pub generation: [u8; 16],
    pub selected: Vec<PathBuf>,
    pub watched: Vec<PathBuf>,
}

/// Older snapd desktop files prepend a BAMF hint. Accept only that fixed
/// prefix and discard the hint rather than executing env or setting variables.
pub fn desktop_command(command: &str) -> Option<&str> {
    let Some(rest) = command
        .strip_prefix("env ")
        .or_else(|| command.strip_prefix("/usr/bin/env "))
    else {
        return Some(command);
    };
    let (hint, app) = rest
        .strip_prefix("BAMF_DESKTOP_FILE_HINT=")?
        .split_once(' ')?;
    if !hint.starts_with("/var/lib/snapd/desktop/applications/")
        || !hint.ends_with(".desktop")
        || hint.contains("..")
        || !app.starts_with("/snap/bin/")
    {
        return None;
    }
    Some(app)
}

pub fn peer(socket: &UnixStream, uid: u32) -> io::Result<()> {
    let mut cred = libc::ucred {
        pid: 0,
        uid: u32::MAX,
        gid: u32::MAX,
    };
    let mut size = size_of::<libc::ucred>() as libc::socklen_t;
    // SAFETY: both output buffers are live and sized for Linux SO_PEERCRED.
    let result = unsafe {
        libc::getsockopt(
            socket.as_raw_fd(),
            libc::SOL_SOCKET,
            libc::SO_PEERCRED,
            (&mut cred as *mut libc::ucred).cast(),
            &mut size,
        )
    };
    if result != 0 || size as usize != size_of::<libc::ucred>() || cred.uid != uid {
        return Err(io::ErrorKind::PermissionDenied.into());
    }
    socket.set_read_timeout(Some(Duration::from_secs(3)))?;
    socket.set_write_timeout(Some(Duration::from_secs(3)))
}

pub fn send(mut s: &UnixStream, data: &[u8]) -> io::Result<()> {
    let size = u32::try_from(data.len()).map_err(|_| io::ErrorKind::InvalidInput)?;
    s.write_all(&size.to_le_bytes())?;
    s.write_all(data)
}

pub fn receive(mut s: &UnixStream, limit: usize) -> io::Result<Zeroizing<Vec<u8>>> {
    let mut size = [0; 4];
    s.read_exact(&mut size)?;
    let len = u32::from_le_bytes(size) as usize;
    if len > limit {
        return Err(io::ErrorKind::InvalidData.into());
    }
    let mut data = Zeroizing::new(vec![0; len]);
    s.read_exact(&mut data)?;
    Ok(data)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn snap_environment_hints_are_data_only() {
        let cmd = "env BAMF_DESKTOP_FILE_HINT=/var/lib/snapd/desktop/applications/demo.desktop /snap/bin/demo %U";
        assert_eq!(desktop_command(cmd), Some("/snap/bin/demo %U"));
        assert!(desktop_command(&cmd.replace("/snap/bin/demo", "/usr/bin/snap")).is_none());
        assert!(desktop_command("env OTHER=value /snap/bin/demo").is_none());
        assert_eq!(
            desktop_command("gnome-calculator"),
            Some("gnome-calculator")
        );
    }
    #[test]
    fn check_peer_and_bound_frames() {
        let (a, b) = UnixStream::pair().unwrap();
        let uid = std::os::unix::fs::MetadataExt::uid(&std::fs::metadata("/proc/self").unwrap());
        assert!(peer(&a, uid).is_ok());
        assert!(peer(&a, uid.wrapping_add(1)).is_err());
        send(&b, b"abc").unwrap();
        assert_eq!(&**receive(&a, 3).unwrap(), b"abc");
        send(&b, b"abcd").unwrap();
        assert!(receive(&a, 3).is_err());
    }
}
