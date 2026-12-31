//! Enumerate user-facing applications without running discovery commands or desktop files.
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, TryRecvError};

#[derive(Clone, Debug)]
pub struct App {
    pub name: String,
    pub path: PathBuf,
}

#[derive(Default)]
pub struct Catalog {
    pub entries: Vec<App>,
    pub search: String,
    pending: Option<Receiver<Vec<App>>>,
    started: bool,
}

impl Catalog {
    pub fn refresh(&mut self) {
        if self.pending.is_some() {
            return;
        }
        let (tx, rx) = mpsc::sync_channel(1);
        self.pending = Some(rx);
        self.started = true;
        let _ = std::thread::Builder::new()
            .name("app-discovery".into())
            .spawn(move || {
                let _ = tx.send(discover());
            });
    }

    pub fn loading(&mut self) -> bool {
        if !self.started {
            self.refresh();
        }
        if let Some(rx) = &self.pending {
            match rx.try_recv() {
                Ok(entries) => self.entries = entries,
                Err(TryRecvError::Empty) => return true,
                Err(TryRecvError::Disconnected) => self.entries.clear(),
            }
            self.pending = None;
        }
        false
    }

    pub fn name(&self, path: &Path) -> String {
        self.entries
            .iter()
            .find(|item| item.path == path)
            .map(|item| item.name.clone())
            .unwrap_or_else(|| {
                path.file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .into_owned()
            })
    }
}

fn discover() -> Vec<App> {
    let mut entries = platform::scan();
    let me = std::env::current_exe().ok();
    entries.retain(|app| {
        !app.name.is_empty()
            && app.name.len() <= 256
            && !app.name.chars().any(|c| {
                c.is_control() || matches!(c,'\u{202a}'..='\u{202e}'|'\u{2066}'..='\u{2069}')
            })
            && Some(&app.path) != me.as_ref()
            && app.path.to_str().is_some()
    });
    entries.sort_by_cached_key(|e| (e.name.to_lowercase(), e.path.clone()));
    let mut paths = std::collections::HashSet::new();
    entries.retain(|e| paths.insert(e.path.clone()));
    entries
}

#[cfg(target_os = "linux")]
mod platform {
    use super::*;
    use std::{collections::HashSet, env, fs, io::Read, os::unix::fs::PermissionsExt};

    fn resolve(token: &str, bins: &[PathBuf]) -> Option<PathBuf> {
        let p = Path::new(token);
        if token.is_empty()
            || token
                .chars()
                .any(|c| c.is_control() || "%$;|&<>\\\x60".contains(c))
        {
            return None;
        }
        let p = if p.is_absolute() {
            p.to_owned()
        } else {
            if token.contains('/') {
                return None;
            }
            bins.iter()
                .filter(|d| d.is_absolute())
                .map(|d| d.join(p))
                .find(|f| {
                    f.is_file()
                        && f.metadata()
                            .is_ok_and(|m| m.permissions().mode() & 0o111 != 0)
                })?
        };
        // Use exactly the same canonical target and Snap alias checks as launching.
        let p = locker::launcher::target(&p).ok()?;
        if matches!(
            p.file_name()?.to_str()?,
            "true"
                | "false"
                | "env"
                | "snap"
                | "flatpak"
                | "sh"
                | "dash"
                | "bash"
                | "xdg-open"
                | "red-hard-kiss-locker"
        ) {
            return None;
        }
        Some(p)
    }

    fn parse(text: &str, bins: &[PathBuf], desktops: &[String]) -> Option<App> {
        let mut section = false;
        let mut fields = std::collections::HashMap::new();
        for line in text.lines().map(str::trim) {
            if line.starts_with('[') {
                if section {
                    break;
                }
                section = line == "[Desktop Entry]";
            } else if section
                && !line.starts_with('#')
                && let Some((k, v)) = line.split_once('=')
                && fields.insert(k.trim(), v.trim()).is_some()
            {
                return None;
            }
        }
        let field = |k: &str| fields.get(k).copied().unwrap_or("");
        let listed = |k: &str| {
            field(k)
                .split(';')
                .any(|d| !d.is_empty() && desktops.iter().any(|x| x == d))
        };
        if field("Type") != "Application"
            || ["Hidden", "NoDisplay", "Terminal"]
                .iter()
                .any(|k| field(k).eq_ignore_ascii_case("true"))
            || (!field("OnlyShowIn").is_empty() && !listed("OnlyShowIn"))
            || listed("NotShowIn")
        {
            return None;
        }
        let command = locker::guard::desktop_command(field("Exec"))?;
        let (exe, rest) = if let Some(q) = command.strip_prefix('"') {
            q.split_once('"')?
        } else {
            command
                .split_once(char::is_whitespace)
                .unwrap_or((command, ""))
        };
        // Support file/URL placeholders with no supplied files. Never pass desktop
        // arguments, environment assignments, URLs or shell expressions to a process.
        if !rest
            .split_ascii_whitespace()
            .all(|s| matches!(s, "%U" | "%u" | "%F" | "%f" | "--" | "--force-user-env"))
        {
            return None;
        }
        if !field("TryExec").is_empty() {
            resolve(field("TryExec"), bins)?;
        }
        Some(App {
            name: field("Name").to_owned(),
            path: resolve(exe, bins)?,
        })
    }

    fn collect(dirs: Vec<PathBuf>, bins: &[PathBuf], desktops: &[String]) -> Vec<App> {
        let mut ids = HashSet::new();
        let mut apps = Vec::new();
        for dir in dirs.into_iter().filter(|d| d.is_absolute()) {
            let Ok(items) = fs::read_dir(&dir) else {
                continue;
            };
            for item in items.flatten().take(4096) {
                let path = item.path();
                if !path.extension().is_some_and(|e| e == "desktop")
                    || !ids.insert(item.file_name())
                    || !path.is_file()
                {
                    continue;
                }
                let mut text = String::new();
                if let Ok(f) = fs::File::open(path)
                    && f.take(131073).read_to_string(&mut text).is_ok()
                    && text.len() <= 131072
                    && let Some(app) = parse(&text, bins, desktops)
                {
                    apps.push(app);
                }
            }
        }
        apps
    }

    pub fn scan() -> Vec<App> {
        let mut dirs = Vec::new();
        if let Some(user) = directories::BaseDirs::new() {
            dirs.push(user.data_dir().join("applications"));
        }
        if let Some(data) = env::var_os("XDG_DATA_DIRS").filter(|s| !s.is_empty()) {
            dirs.extend(
                env::split_paths(&data)
                    .filter(|d| d.is_absolute())
                    .map(|d| d.join("applications")),
            );
        } else {
            dirs.extend(
                [
                    "/usr/local/share/applications",
                    "/usr/share/applications",
                    "/var/lib/snapd/desktop/applications",
                ]
                .map(PathBuf::from),
            );
        }
        let snap_dir = PathBuf::from("/var/lib/snapd/desktop/applications");
        if dirs
            .iter()
            .any(|dir| dir == Path::new("/usr/share/applications"))
            && !dirs.contains(&snap_dir)
        {
            dirs.push(snap_dir);
        }
        let bins: Vec<_> = env::split_paths(&env::var_os("PATH").unwrap_or_default()).collect();
        let desktops: Vec<_> = env::var("XDG_CURRENT_DESKTOP")
            .unwrap_or_default()
            .split(':')
            .map(String::from)
            .collect();
        collect(dirs, &bins, &desktops)
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        #[test]
        fn installed_entries_are_data_not_commands() {
            let d = tempfile::tempdir().unwrap();
            let root = d.path();
            let exe = root.join("Test app");
            fs::write(&exe, b"not executed").unwrap();
            fs::set_permissions(&exe, fs::Permissions::from_mode(0o700)).unwrap();
            let entry = format!(
                "[Desktop Entry]\nName=Test\nType=Application\nExec=\"{}\" %U\n",
                exe.display()
            );
            let p = |s: &str| parse(s, &[], &["GNOME".into()]);
            assert_eq!(p(&entry).unwrap().path, exe);
            for line in [
                "Hidden=true",
                "NoDisplay=true",
                "Terminal=true",
                "OnlyShowIn=KDE;",
                "NotShowIn=GNOME;",
                "Exec=echo",
            ] {
                assert!(p(&format!("{entry}{line}")).is_none());
            }
            assert!(p(&entry.replace("%U", "; touch /tmp/ignored")).is_none());
            assert!(p(&entry.replace("%U", "--execute")).is_none());
            let user = root.join("user");
            fs::create_dir(&user).unwrap();
            fs::write(root.join("app.desktop"), &entry).unwrap();
            fs::write(user.join("app.desktop"), "[Desktop Entry]\nHidden=true").unwrap();
            assert!(collect(vec![user, root.into()], &[], &[]).is_empty());
        }
    }
}

#[cfg(windows)]
mod platform {
    use super::*;
    use windows::{
        Win32::System::Registry::*,
        core::{PCWSTR, PWSTR, w},
    };

    pub fn scan() -> Vec<App> {
        let mut apps = Vec::new();
        for hive in [HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE] {
            for view in [KEY_WOW64_64KEY, KEY_WOW64_32KEY] {
                let mut key = HKEY::default();
                // Read only local App Paths registrations. Never invoke a shortcut,
                // registered shell verb or command line during discovery.
                unsafe {
                    if RegOpenKeyExW(
                        hive,
                        w!("Software\\Microsoft\\Windows\\CurrentVersion\\App Paths"),
                        None,
                        KEY_READ | view,
                        &mut key,
                    )
                    .is_err()
                    {
                        continue;
                    }
                    let mut data = vec![0u16; 32768];
                    for i in 0..4096 {
                        let mut name = [0u16; 256];
                        let mut n = 255;
                        if RegEnumKeyExW(
                            key,
                            i,
                            Some(PWSTR(name.as_mut_ptr())),
                            &mut n,
                            None,
                            None,
                            None,
                            None,
                        )
                        .is_err()
                        {
                            break;
                        }
                        let mut len = (data.len() * 2) as u32;
                        if RegGetValueW(
                            key,
                            PCWSTR(name.as_ptr()),
                            PCWSTR::null(),
                            RRF_RT_REG_SZ | RRF_RT_REG_EXPAND_SZ,
                            None,
                            Some(data.as_mut_ptr().cast()),
                            Some(&mut len),
                        )
                        .is_err()
                        {
                            continue;
                        }
                        let value = String::from_utf16_lossy(&data[..len as usize / 2]);
                        let path = Path::new(value.trim_end_matches('\0').trim_matches('"'));
                        if !matches!(path.components().next(),Some(std::path::Component::Prefix(p)) if matches!(p.kind(),std::path::Prefix::Disk(_)))
                        {
                            continue;
                        }
                        if let Ok(path) = locker::launcher::target(path) {
                            let name = path
                                .file_stem()
                                .unwrap_or_default()
                                .to_string_lossy()
                                .into_owned();
                            apps.push(App { name, path });
                        }
                    }
                    let _ = RegCloseKey(key);
                }
            }
        }
        apps
    }
}

#[cfg(not(any(target_os = "linux", windows)))]
mod platform {
    pub fn scan() -> Vec<super::App> {
        Vec::new()
    }
}
