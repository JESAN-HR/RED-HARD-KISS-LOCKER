//! Linux-only controls. The desktop process never receives an OS password.
use super::*;
use std::os::unix::fs::MetadataExt;
use std::process::{Child, Command, Stdio};

const HELPER: &str = "/usr/lib/red-hard-kiss-locker/rhk-brave-guard";
const NATIVE: &str = "/opt/brave.com/brave/brave";
const SNAP: &str = "/snap/brave/current/opt/brave.com/brave/brave";

pub(super) fn browser(path: &Path) -> bool {
    path == Path::new("/snap/bin/brave")
        || path == Path::new("/opt/brave.com/brave/brave-browser")
        || path == Path::new(NATIVE)
}

#[derive(Default)]
pub(super) struct Guard {
    child: Option<Child>,
    error: bool,
    checked: Option<Instant>,
    state: State,
}

#[derive(Default, PartialEq, Debug)]
enum State {
    #[default]
    Hidden,
    Uninstalled,
    Off,
    Waiting,
    Active,
}

fn marked(targets: &[(u64, u64)], report: &str) -> bool {
    !targets.is_empty()
        && targets
            .iter()
            .all(|(d, i)| report.lines().any(|line| line == format!("{d} {i}")))
}

fn inspect(uid: u32, listed: bool) -> State {
    let installed = Path::new(HELPER).is_file();
    let mut targets = Vec::new();
    for name in [SNAP, NATIVE] {
        if let Ok(m) = std::fs::metadata(name) {
            targets.push((m.dev(), m.ino()));
        }
    }
    let rule = PathBuf::from(format!(
        "/etc/systemd/system/multi-user.target.wants/rhk-brave@{uid}.service"
    ));
    let status = PathBuf::from(format!("/run/rhk-brave-{uid}/marked"));
    if !installed {
        return if listed {
            State::Uninstalled
        } else {
            State::Hidden
        };
    }
    if let Ok(m) = status.symlink_metadata()
        && m.is_file()
        && m.uid() == 0
        && m.mode() & 0o022 == 0
        && m.len() <= 8192
    {
        let report = std::fs::read_to_string(&status).unwrap_or_default();
        return if marked(&targets, &report) {
            State::Active
        } else {
            State::Waiting
        };
    }
    if rule.is_symlink() {
        State::Waiting
    } else if !targets.is_empty() {
        State::Off
    } else {
        State::Hidden
    }
}

impl Guard {
    pub(super) fn show(&mut self, ui: &mut Ui, listed: bool) -> bool {
        let Ok(meta) = std::fs::metadata("/proc/self") else {
            return false;
        };
        let uid = meta.uid();
        if let Some(child) = &mut self.child {
            match child.try_wait() {
                Ok(None) => (),
                result => {
                    self.error = !matches!(result,Ok(Some(status)) if status.success());
                    self.child = None;
                    self.checked = None;
                }
            }
        }
        if self
            .checked
            .is_none_or(|t| t.elapsed() >= Duration::from_millis(750))
        {
            self.state = inspect(uid, listed);
            self.checked = Some(Instant::now());
        }
        if self.state == State::Hidden {
            return false;
        }
        let active = self.state == State::Active;
        let configured = active || self.state == State::Waiting;
        card(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(heading("Brave  •  Linux system lock", 20.));
                ui.strong(if active {
                    "Watching Brave"
                } else if configured {
                    "Protection unconfirmed"
                } else {
                    "Off"
                });
            });
            ui.label("Ask for your Linux account password when this account starts Brave from the menu, a shortcut or a terminal. Close all Brave windows first.");
            ui.label(RichText::new("This stays on after closing KISS. Existing windows, browser data and other apps are outside this lock.").color(muted(ui)));
            if self.state == State::Uninstalled {
                ui.label("Install the Linux .deb to enable this feature.");
                return;
            }
            if self.child.is_some() {
                ui.spinner();
                ui.label("Waiting for Ubuntu administrator approval…");
                return;
            }
            if self.state == State::Waiting {
                ui.label("No confirmed watch on every installed Brave binary. Check the service before relying on it.");
            }
            if self.error {
                ui.label("The system change failed or was cancelled. Check administrator approval and systemd.");
            }
            let text = if configured {
                "Disable system lock"
            } else {
                "Protect Brave"
            };
            if primary(ui, text) {
                // Only the OS administrator can manage the fixed systemd instance.
                let unit = format!("rhk-brave@{uid}.service");
                let verb = if configured { "disable" } else { "enable" };
                self.child = Command::new("/usr/bin/pkexec")
                    .args([
                        "--disable-internal-agent",
                        "/usr/bin/systemctl",
                        verb,
                        "--now",
                        &unit,
                    ])
                    .stdin(Stdio::null())
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .spawn()
                    .ok();
                self.error = self.child.is_none();
            }
            ui.label("Requires administrator approval. Removing the package also stops this lock.");
        });
        ui.add_space(8.);
        self.state != State::Uninstalled
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn status_must_cover_every_current_browser_image() {
        assert!(!marked(&[], ""));
        assert!(!marked(&[(1, 12)], "1 123\n"));
        assert!(!marked(&[(1, 12), (2, 23)], "1 12\n"));
        assert!(marked(&[(1, 12), (2, 23)], "2 23\n1 12\n"));
        assert!(browser(Path::new("/snap/bin/brave")));
        assert!(!browser(Path::new("/usr/bin/snap")));
        assert!(!browser(Path::new("/tmp/brave")));
    }
}
