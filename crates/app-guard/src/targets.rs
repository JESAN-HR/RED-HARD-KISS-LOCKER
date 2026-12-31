//! Only system-installed, visible desktop entries may supply executable names.
//! Never run a desktop command, parse a user's desktop files or mark a dispatcher.
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    os::unix::fs::MetadataExt,
    path::{Path, PathBuf},
};

fn safe_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 150
        && !name.starts_with('.')
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"-._+".contains(&b))
        && ![
            "python",
            "perl",
            "ruby",
            "node",
            "java",
            "gjs",
            "gnome-shell",
            "systemd",
            "polkit",
            "rhk-",
            "red-hard-kiss",
            "xdg-",
            "pkexec",
            "snap-store",
            "firmware-updater",
            "desktop-security-center",
            "update-manager",
            "gnome-control-center",
            "gnome-session",
            "gnome-terminal",
            "gnome-console",
            "gnome-initial-setup",
            "gnome-software",
            "ubuntu-app-center",
            "xwayland",
            "gcr-",
            "ibus",
            "dbus",
            "sudo",
            "login",
            "passwd",
            "apt",
            "dpkg",
        ]
        .iter()
        .any(|p| name.to_ascii_lowercase().starts_with(p))
        && !matches!(
            name,
            "sh" | "bash"
                | "dash"
                | "fish"
                | "zsh"
                | "env"
                | "flatpak"
                | "snap"
                | "wine"
                | "electron"
                | "false"
                | "true"
                | "su"
                | "ptyxis"
                | "seahorse"
                | "resources"
                | "gnome-system-monitor"
                | "kgx"
                | "konsole"
                | "xterm"
                | "rhk"
                | "zenity"
                | "gio"
                | "busybox"
                | "systemctl"
        )
}

fn entry(text: &str) -> Option<&str> {
    let mut section = false;
    let mut app = false;
    let mut command = None;
    for l in text.lines().map(str::trim) {
        if l.starts_with('[') {
            if section {
                break;
            }
            section = l == "[Desktop Entry]";
        } else if section {
            if l == "Type=Application" {
                app = true;
            }
            if let Some((key, v)) = l.split_once('=')
                && matches!(key, "NoDisplay" | "Hidden" | "Terminal")
                && v.eq_ignore_ascii_case("true")
            {
                return None;
            }
            if let Some(exec) = l.strip_prefix("Exec=") {
                if command.is_some() {
                    return None;
                }
                let exec = locker::guard::desktop_command(exec)?;
                command = if let Some(rest) = exec.strip_prefix('"') {
                    rest.split_once('"').map(|(a, _)| a)
                } else {
                    exec.split_ascii_whitespace().next()
                };
            }
        }
    }
    command.filter(|_| app)
}

fn installed(exe: &str) -> Option<PathBuf> {
    let path = Path::new(exe);
    if !safe_name(path.file_name()?.to_str()?) {
        return None;
    }
    if path.parent() == Some(Path::new("/snap/bin")) {
        return Some(path.to_owned());
    }
    let p = if path.is_absolute() {
        path.canonicalize().ok()?
    } else if safe_name(exe) {
        ["/usr/local/bin", "/usr/bin"]
            .iter()
            .find_map(|d| Path::new(d).join(exe).canonicalize().ok())?
    } else {
        return None;
    };
    ([
        "/usr/bin",
        "/usr/local/bin",
        "/usr/lib",
        "/usr/libexec",
        "/usr/share",
        "/usr/local/share",
        "/opt",
    ]
    .iter()
    .any(|dir| p.starts_with(dir))
        && safe_name(p.file_name()?.to_str()?))
    .then_some(p)
}

pub(super) fn catalog() -> BTreeSet<PathBuf> {
    let mut result = BTreeSet::new();
    for dir in [
        "/usr/share/applications",
        "/usr/local/share/applications",
        "/var/lib/snapd/desktop/applications",
    ] {
        let Ok(files) = fs::read_dir(dir) else {
            continue;
        };
        for f in files.flatten().take(8192) {
            let p = f.path();
            if p.extension().is_some_and(|v| v == "desktop")
                && p.symlink_metadata().is_ok_and(|m| {
                    m.is_file() && m.uid() == 0 && m.mode() & 0o022 == 0 && m.len() < 524288
                })
                && let Ok(text) = fs::read_to_string(p)
                && let Some(path) = entry(&text).and_then(installed)
            {
                result.insert(path);
            }
        }
    }
    result
}

fn package_files(base: &Path, name: &str, paths: &mut BTreeSet<PathBuf>) {
    for rel in [
        name.to_string(),
        format!("bin/{name}"),
        format!("usr/bin/{name}"),
        format!("usr/local/bin/{name}"),
        format!("usr/libexec/{name}"),
        format!("usr/lib/{name}/{name}"),
        format!("usr/lib/{name}/{name}-bin"),
        format!("usr/share/{name}/{name}"),
        format!("opt/{name}/{name}"),
        format!("opt/{name}.com/{name}/{name}"),
    ] {
        if let Ok(p) = base.join(rel).canonicalize()
            && p.starts_with(base)
            && p.file_name()
                .and_then(|v| v.to_str())
                .is_some_and(|v| v == name || v == format!("{name}-bin"))
        {
            paths.insert(p);
        }
    }
}

fn snaps(name: &str, paths: &mut BTreeSet<PathBuf>) {
    if !safe_name(name) {
        return;
    }
    if let Ok(revisions) = fs::read_dir(Path::new("/snap").join(name)) {
        for rev in revisions.flatten().take(32) {
            if rev
                .file_name()
                .as_encoded_bytes()
                .iter()
                .all(u8::is_ascii_digit)
                && rev.file_type().is_ok_and(|t| t.is_dir())
            {
                package_files(&rev.path(), name, paths);
            }
        }
    }
}

pub fn resolve(
    selected: &[PathBuf],
    apps: &BTreeSet<PathBuf>,
) -> BTreeMap<PathBuf, BTreeSet<PathBuf>> {
    let mut result = BTreeMap::new();
    for p in selected {
        let mut files = BTreeSet::new();
        let Some(name) = p.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        let snap = Path::new("/snap/bin").join(name);
        if p == &snap && apps.contains(p) {
            snaps(name, &mut files);
        } else if apps.contains(p)
            || (p == &Path::new("/usr/bin").join(name) && apps.contains(&snap))
        {
            if apps.contains(p) {
                files.insert(p.clone());
            }
            if apps.contains(&snap) {
                snaps(name, &mut files);
            }
            if p.parent() == Some(Path::new("/usr/bin")) {
                package_files(Path::new("/"), name, &mut files);
            }
            // Stable vendor wrappers are shell scripts. Their sibling ELF is the real entry point.
            for (wrapper, program) in [
                ("/usr/bin/remmina-file-wrapper", "remmina"),
                ("/opt/brave.com/brave/brave-browser", "brave"),
                ("/opt/google/chrome/google-chrome", "chrome"),
                ("/opt/microsoft/msedge/microsoft-edge", "msedge"),
                ("/usr/lib/libreoffice/program/soffice", "soffice.bin"),
            ] {
                if p == Path::new(wrapper) {
                    files.insert(p.with_file_name(program));
                }
            }
        }
        result.insert(p.clone(), files);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reject_dispatchers_and_hidden_entries() {
        for name in [
            "snap",
            "bash",
            "python3.14",
            "pkexec",
            "systemctl",
            "../x",
            "rhk-guard",
            "red-hard-kiss-locker",
            "gnome-shell",
        ] {
            assert!(!safe_name(name));
        }
        for name in [
            "firefox",
            "music-client",
            "org.gnome.Calculator",
            "telegram-desktop",
        ] {
            assert!(safe_name(name));
        }
        let d = "[Desktop Entry]\nType=Application\nExec=/snap/bin/firefox %u";
        assert_eq!(entry(d), Some("/snap/bin/firefox"));
        assert_eq!(entry(&format!("{d}\nHidden=true")), None);
        assert_eq!(entry(&format!("{d}\nExec=sh")), None);
    }
    #[test]
    fn arbitrary_local_paths_are_not_rules() {
        let path = PathBuf::from("/tmp/private-app");
        assert!(resolve(std::slice::from_ref(&path), &catalog())[&path].is_empty());
    }
}
