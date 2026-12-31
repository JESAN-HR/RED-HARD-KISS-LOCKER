//! Per-account Linux guard controls. Only setup, repair and shutdown use pkexec.
use super::*;
use locker::guard::{self, Report};
use std::{
    io::{self, Read, Write},
    os::{
        fd::AsFd,
        unix::{
            fs::{FileTypeExt, MetadataExt},
            net::UnixStream,
        },
    },
    process::{Command, Stdio},
    sync::mpsc::{self, Receiver},
};

const HELPER: &str = "/usr/lib/red-hard-kiss-locker/rhk-guard";
fn uid() -> io::Result<u32> {
    Ok(std::fs::metadata("/proc/self")?.uid())
}
fn connect() -> io::Result<UnixStream> {
    let sock = UnixStream::connect(format!("/run/rhk-guard-{}/control", uid()?))?;
    guard::peer(&sock, 0)?;
    Ok(sock)
}
fn report() -> io::Result<Report> {
    let mut s = connect()?;
    s.write_all(b"?")?;
    Ok(serde_json::from_slice(&guard::receive(&s, 2_097_152)?)?)
}
fn enabled() -> bool {
    uid().is_ok_and(|u| {
        Path::new(&format!(
            "/etc/systemd/system/multi-user.target.wants/rhk-guard@{u}.service"
        ))
        .is_symlink()
            || Path::new(&format!("/run/rhk-guard-{u}/control")).exists()
    })
}
fn user_unit(args: &[&str]) -> bool {
    Command::new("/usr/bin/systemctl")
        .arg("--user")
        .args(args)
        .stdin(Stdio::null())
        .status()
        .is_ok_and(|s| s.success())
}
fn configure(data: Option<Vec<u8>>) -> io::Result<()> {
    let on = data.is_some();
    let mut child = Command::new("/usr/bin/pkexec")
        .args([
            "--disable-internal-agent",
            HELPER,
            if on { "apply" } else { "off" },
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .spawn()?;
    let write = child
        .stdin
        .take()
        .unwrap()
        .write_all(&data.unwrap_or_default());
    if !child.wait()?.success() {
        return Err(io::ErrorKind::PermissionDenied.into());
    }
    write?;
    if on && (!user_unit(&["daemon-reload"]) || !user_unit(&["start", "rhk-prompt.socket"])) {
        return Err(io::Error::other("Cannot start KISS prompt"));
    }
    if !on {
        user_unit(&["stop", "rhk-prompt.socket"]);
    }
    Ok(())
}

#[derive(Default)]
pub(super) struct Guard {
    configuring: Option<Receiver<bool>>,
    reading: Option<Receiver<Option<Report>>>,
    last: Option<Instant>,
    report: Option<Report>,
    failed: bool,
    ready: bool,
}
impl Guard {
    pub(super) fn installed() -> bool {
        Path::new(HELPER).is_file()
    }
    pub(super) fn sync(&mut self, apps: &Launcher, pass: &str) -> bool {
        if !enabled() {
            return true;
        }
        self.report = None;
        self.reading = None;
        self.last = None;
        let update = || -> io::Result<bool> {
            let mut s = connect()?;
            s.write_all(b"!")?;
            guard::send(&s, pass.as_bytes())?;
            guard::send(&s, &serde_json::to_vec(&apps.system_rules())?)?;
            let mut b = [0; 1];
            s.read_exact(&mut b)?;
            Ok(b == *b"1")
        };
        self.failed = !matches!(update(), Ok(true));
        !self.failed
    }
    pub(super) fn watched(&self, path: &Path) -> bool {
        self.ready
            && self
                .report
                .as_ref()
                .is_some_and(|r| r.watched.iter().any(|p| p == path))
    }
    pub(super) fn show(&mut self, ui: &mut Ui, apps: Option<&Launcher>) {
        if let Some(rx) = &self.configuring
            && let Ok(ok) = rx.try_recv()
        {
            self.configuring = None;
            self.failed = !ok;
            self.last = None;
            self.reading = None;
            self.report = None;
        }
        if let Some(rx) = &self.reading
            && let Ok(r) = rx.try_recv()
        {
            self.report = r;
            self.reading = None;
        }
        let on = enabled();
        if !on {
            self.report = None;
        }
        if on
            && self.reading.is_none()
            && self
                .last
                .is_none_or(|t| t.elapsed() > Duration::from_millis(750))
        {
            self.last = Some(Instant::now());
            let (tx, rx) = mpsc::sync_channel(1);
            self.reading = Some(rx);
            std::thread::spawn(move || {
                let _ = tx.send(report().ok());
            });
        }
        let prompt = uid().is_ok_and(|u| {
            std::fs::symlink_metadata(format!("/run/user/{u}/rhk-prompt.sock"))
                .is_ok_and(|meta| meta.file_type().is_socket() && meta.uid() == u)
        });
        self.ready = on
            && prompt
            && self.configuring.is_none()
            && apps
                .zip(self.report.as_ref())
                .is_some_and(|(a, r)| a.generation() == r.generation && a.targets() == r.selected);
        if on || self.configuring.is_some() {
            ui.ctx().request_repaint_after(Duration::from_millis(300));
        }
        card(ui, |ui| {
            ui.label(heading("Linux app locks", 21.));
            if self.ready {
                let n = self.report.as_ref().unwrap().watched.len();
                ui.strong(format!(
                    "{n} of {} selected apps locked",
                    apps.unwrap().targets().len()
                ));
                ui.label("Fresh launches ask for your KISS password, even when KISS is closed. Quit existing windows and background processes first.");
            } else if on {
                ui.label("Locks unconfirmed. The service or password prompt may be unavailable, or the saved rules differ. Repair before relying on them.");
            } else {
                ui.label("System locks are off. Saved shortcuts only ask for your PIN inside KISS. Enable locks for selected apps to cover menu and terminal launches.");
            }
            if self.failed {
                ui.colored_label(accent(ui),"Change cancelled or failed. Check the service and repair any out-of-date rules.");
            }
            if self.configuring.is_some() {
                ui.spinner();
                ui.label("Waiting for administrator approval…");
                return;
            }
            if apps.is_none() && !on {
                ui.label("Pick an app and set your KISS password below to get started.");
                return;
            }
            ui.horizontal_wrapped(|ui| {
                if !self.ready
                    && let Some(a) = apps
                    && primary(
                        ui,
                        if on {
                            "Repair system locks"
                        } else {
                            "Enable system locks"
                        },
                    )
                {
                    self.begin(Some(a));
                }
                if on && ui.button("Disable system locks").clicked() {
                    self.begin(None);
                }
            });
            ui.label(RichText::new("Ubuntu approves service setup and removal. App launches use your KISS PIN or password.").color(muted(ui)));
        });
        ui.add_space(8.);
    }
    fn begin(&mut self, apps: Option<&Launcher>) {
        let data = apps
            .map(|a| serde_json::to_vec(&a.system_rules()))
            .transpose();
        let (tx, rx) = mpsc::sync_channel(1);
        self.configuring = Some(rx);
        std::thread::spawn(move || {
            let _ = tx.send(data.is_ok_and(|d| configure(d).is_ok()));
        });
    }
}

struct Prompt {
    stream: UnixStream,
    label: String,
    pass: Zeroizing<String>,
    focus: bool,
    attempts: u8,
    start: Instant,
}
impl eframe::App for Prompt {
    fn update(&mut self, ctx: &Context, _: &mut eframe::Frame) {
        let close = || ctx.send_viewport_cmd(ViewportCommand::Close);
        if self.start.elapsed() >= Duration::from_secs(60)
            || ctx.input(|i| i.key_pressed(Key::Escape))
        {
            close();
            return;
        }
        ctx.request_repaint_after(Duration::from_millis(400));
        CentralPanel::default()
            .frame(Frame::new().fill(INK).inner_margin(24))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    let (rect, _) = ui.allocate_exact_size(vec2(34., 34.), Sense::hover());
                    ui.painter().rect_filled(rect, 9., CRIMSON);
                    lock_glyph(ui.painter(), rect.center(), 1., Color32::WHITE);
                    ui.label(heading("KISS  /  App lock", 18.));
                });
                ui.add_space(10.);
                ui.add(Label::new(heading(&format!("Open {}?", self.label), 23.)).truncate());
                let field = secret(ui, "KISS PIN or password", &mut self.pass);
                if self.focus {
                    field.request_focus();
                    self.focus = false;
                }
                if self.attempts > 0 {
                    ui.colored_label(accent(ui), "Incorrect PIN or password. Try again.");
                }
                ui.horizontal(|ui| {
                    let enter = field.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
                    if (primary(ui, "Open once") || enter) && !self.pass.is_empty() {
                        let mut b = [0; 1];
                        let sent = guard::send(&self.stream, self.pass.as_bytes());
                        self.pass.zeroize();
                        self.attempts += 1;
                        if sent.is_err()
                            || self.stream.read_exact(&mut b).is_err()
                            || b != *b"0"
                            || self.attempts >= 3
                        {
                            close();
                        }
                        self.focus = true;
                    }
                    if ui.button("Cancel").clicked() {
                        close();
                    }
                });
            });
    }
}

pub(super) fn prompt() -> eframe::Result {
    let prepare = || -> io::Result<Prompt> {
        let stream = UnixStream::from(io::stdin().as_fd().try_clone_to_owned()?);
        guard::peer(&stream, 0)?;
        let label = String::from_utf8(guard::receive(&stream, 160)?.to_vec())
            .map_err(|_| io::ErrorKind::InvalidData)?;
        Ok(Prompt {
            stream,
            label,
            pass: Zeroizing::default(),
            focus: true,
            attempts: 0,
            start: Instant::now(),
        })
    };
    let Ok(prompt) = prepare() else {
        return Ok(());
    };
    eframe::run_native(
        "KISS App Lock",
        eframe::NativeOptions {
            viewport: ViewportBuilder::default()
                .with_inner_size([440., 305.])
                .with_resizable(false)
                .with_always_on_top()
                .with_transparent(false),
            centered: true,
            ..Default::default()
        },
        Box::new(move |cc| {
            fonts(&cc.egui_ctx);
            style(&cc.egui_ctx, true);
            Ok(Box::new(prompt))
        }),
    )
}
