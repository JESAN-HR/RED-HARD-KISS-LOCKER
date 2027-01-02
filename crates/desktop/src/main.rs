#![cfg_attr(windows, windows_subsystem = "windows")]
mod catalog;
mod glass;
#[cfg(target_os = "linux")]
mod guard;
mod launcher_ui;
use launcher_ui::Gate;
mod native;
mod theme;
#[cfg(any(windows, test))]
mod window_rules;
#[cfg(windows)]
mod windows_guard;
#[cfg(windows)]
mod windows_tray;
mod worker;
use glass::Appearance;
use theme::*;
#[cfg(windows)]
mod hello;
use eframe::egui::*;
use locker::{Error, Result, Retry, Vault, launcher::Launcher, recovery_key, save_secret};
use std::{
    path::{Path, PathBuf},
    time::{Duration, Instant, SystemTime},
};
use zeroize::{Zeroize, Zeroizing};

const NAME: &str = "RED-HARD-KISS-LOCKER";
const MENU: [&str; 4] = ["Applications", "Vault", "Recovery", "Settings"];
fn main() -> eframe::Result {
    #[cfg(target_os = "linux")]
    if std::env::args_os().nth(1).as_deref() == Some(std::ffi::OsStr::new("--authorize")) {
        return guard::prompt();
    }
    #[cfg(windows)]
    let startup =
        std::env::args_os().nth(1).as_deref() == Some(std::ffi::OsStr::new("--guard-at-sign-in"));
    #[cfg(windows)]
    if startup
        && !directories::ProjectDirs::from("org", "rhk", NAME)
            .and_then(|dir| Launcher::load(&dir.config_dir().join("launcher.json")).ok())
            .is_some_and(|a| a.window_guard())
    {
        return Ok(());
    }
    #[cfg(windows)]
    let Some(instance) =
        windows_guard::instance(startup).map_err(|e| eframe::Error::AppCreation(Box::new(e)))?
    else {
        return Ok(());
    };
    let alpha = native::request_alpha();
    let options = eframe::NativeOptions {
        viewport: ViewportBuilder::default()
            // On Windows, winit creates the HWND *before* selecting a WGL pixel
            // format. Use the viewport hook for DWM, keeping glutin's RGBA8
            // template free of the unrelated WGL transparent color-key filter.
            .with_transparent(alpha && !cfg!(windows))
            .with_mouse_passthrough(false)
            .with_inner_size([1000., 685.])
            .with_min_inner_size([415., 490.]),
        #[cfg(windows)]
        window_builder: Some(Box::new(move |viewport| viewport.with_transparent(alpha))),
        ..Default::default()
    };
    eframe::run_native(
        NAME,
        options,
        Box::new(move |cc| {
            fonts(&cc.egui_ctx);
            let dir = directories::ProjectDirs::from("org", "rhk", "RED-HARD-KISS-LOCKER")
                .ok_or("No private preferences directory")?;
            std::fs::create_dir_all(dir.config_dir())?;
            let app = Desktop::new(
                dir.config_dir().join("launcher.json"),
                Some(native::Effects::new(cc, alpha)),
            );
            #[cfg(windows)]
            let app = {
                let mut app = app;
                app.windows.attach(cc, instance);
                app.windows.sync(app.apps.as_ref());
                if startup && app.windows.available() {
                    app.windows.startup = true;
                    cc.egui_ctx.request_repaint();
                }
                app
            };
            Ok(Box::new(app))
        }),
    )
}

#[derive(PartialEq, Copy, Clone, Debug)]
enum Action {
    Setup,
    SetReset,
    ChangePin,
    #[cfg(windows)]
    WindowGuard(bool),
    Add,
    Launch(usize),
    Remove(usize),
    Create,
    Open,
    Recover,
    Import,
    Export(usize),
    Backup,
    Change,
    Rotate,
    Migrate,
}
use Action::*;
impl Action {
    fn title(self) -> &'static str {
        match self {
            Setup => "Set launcher PIN",
            SetReset => "Save admin reset code",
            ChangePin => "Change launcher PIN",
            #[cfg(windows)]
            WindowGuard(true) => "Enable window guard",
            #[cfg(windows)]
            WindowGuard(false) => "Disable window guard",
            Add => "Add application",
            Launch(_) => "Authenticate & launch",
            Remove(_) => "Remove rule",
            Create => "Create vault",
            Open => "Unlock vault",
            Recover => "Use recovery key",
            Import => "Import a copy",
            Export(_) => "Export plaintext",
            Backup => "Save encrypted copy",
            Change => "Change password",
            Rotate => "Rotate recovery key",
            Migrate => "Migrate to new vault",
        }
    }
}
// Protect both sides of a transition, including a form dismissed during layout.
fn sensitive_frame(before: Option<Action>, after: Option<Action>) -> bool {
    before.is_some() || after.is_some()
}
const DISCLAIMER: &str = include_str!("../../../DISCLAIMER.md");
const CHECKS: [&str; 4] = [
    "I understand this is an experimental alpha and I am using disposable test files.",
    "I saved this vault’s recovery key separately. I understand the developers cannot recover my files if I lose both credentials.",
    "I understand that clearing storage or uninstalling can delete local data. I am responsible for keeping and testing a separate backup.",
    "I understand the software is provided without warranty to the extent allowed by law, and I accept the risks of using it.",
];

// A new key always gets a new set of answers. No answers enter the profile or worker.
#[derive(Default)]
struct Issuance {
    key: Zeroizing<String>,
    checks: [bool; 4],
    reviewing: bool,
}
impl Issuance {
    fn ready(&self, action: Action) -> bool {
        match action {
            Create | Migrate => {
                !self.key.is_empty() && self.reviewing && self.checks.iter().all(|b| *b)
            }
            Rotate => !self.key.is_empty() && self.checks[1],
            _ => true,
        }
    }
}
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Reading {
    Disclaimer,
    License,
}
fn notice(ui: &mut Ui, reading: Reading) {
    let text = match reading {
        Reading::Disclaimer => DISCLAIMER,
        Reading::License => include_str!("../../../LICENSE"),
    };
    for line in text.lines().filter(|s| !s.trim().is_empty()) {
        if line.starts_with('#') {
            ui.heading(line.trim_start_matches('#').trim());
        } else {
            ui.add(
                Label::new(
                    line.replace("**", "")
                        .replace("[LICENSE](LICENSE)", "LICENSE"),
                )
                .wrap(),
            );
        }
    }
}
struct Desktop {
    profile: PathBuf,
    apps: Option<Launcher>,
    catalog: catalog::Catalog,
    #[cfg(target_os = "linux")]
    guard: guard::Guard,
    gate: Option<Gate>,
    focus_pin: bool,
    enable_reset: bool,
    reset_confirmed: bool,
    new_credential: String,
    repeat_credential: String,
    vault: Option<Vault>,
    appearance: Appearance,
    saved_appearance: Appearance,
    effects: Option<native::Effects>,
    save_error: bool,
    tab: usize,
    minutes: u64,
    retry: Retry,
    job: Option<worker::Job>,
    action: Option<Action>,
    path: String,
    pass: String,
    confirm: String,
    issued: Issuance,
    reading: Option<Reading>,
    note: String,
    last: Instant,
    wall: SystemTime,
    #[cfg(windows)]
    hello: bool,
    #[cfg(windows)]
    windows: windows_guard::Guard,
}
impl Desktop {
    fn new(profile: PathBuf, effects: Option<native::Effects>) -> Self {
        let appearance = Appearance::load(&profile.with_file_name("appearance.json"));
        let apps = Launcher::load(&profile).ok();
        let gate = if apps.is_some() {
            Some(Gate::Unlock)
        } else if profile
            .symlink_metadata()
            .is_err_and(|e| e.kind() == std::io::ErrorKind::NotFound)
        {
            None
        } else {
            Some(Gate::Damaged)
        };
        Self {
            profile,
            apps,
            catalog: catalog::Catalog::default(),
            #[cfg(target_os = "linux")]
            guard: guard::Guard::default(),
            gate,
            focus_pin: true,
            reset_confirmed: false,
            enable_reset: false,
            new_credential: String::new(),
            repeat_credential: String::new(),
            vault: None,
            appearance,
            saved_appearance: appearance,
            effects,
            save_error: false,
            tab: 0,
            minutes: 2,
            retry: Retry::default(),
            job: None,
            action: None,
            path: String::new(),
            pass: String::new(),
            confirm: String::new(),
            issued: Issuance::default(),
            reading: None,
            note: String::new(),
            last: Instant::now(),
            wall: SystemTime::now(),
            #[cfg(windows)]
            hello: false,
            #[cfg(windows)]
            windows: windows_guard::Guard::default(),
        }
    }
    fn clear(&mut self) {
        self.pass.zeroize();
        self.confirm.zeroize();
        self.new_credential.zeroize();
        self.repeat_credential.zeroize();
        self.reset_confirmed = false;
        self.enable_reset = false;
        self.issued = Issuance::default();
        self.path.zeroize();
        self.reading = None;
        self.action = None;
    }
    fn lock(&mut self) {
        self.vault = None;
        self.clear();
        self.catalog.search.zeroize();
        if self.apps.is_some() {
            self.gate = Some(Gate::Unlock);
            self.focus_pin = true;
            self.tab = 0;
        }
        self.note = match self.job.as_mut() {
            Some(job) if !job.invalid => if job.cancel() {
                "Locked. Pending work cancelled."
            } else {
                "Locked during publication. Check the destination or verify your credentials before retrying."
            },
            Some(_) => return,
            None if self.gate.is_some()=>"",
            None => "Locked. Running applications stay open.",
        }.into();
    }
    fn start(&mut self, a: Action) {
        if self.gate.is_some() || self.job.is_some() {
            return;
        }
        self.clear();
        if matches!(a, Create | Open | Recover | Migrate)
            && let Some(dirs) = directories::UserDirs::new()
        {
            let dir = dirs
                .document_dir()
                .filter(|d| d.is_dir())
                .unwrap_or(dirs.home_dir());
            let initial = dir.join("My vault.rhk");
            if matches!(a, Create | Migrate) {
                for i in 1..=1000 {
                    let next = if i == 1 {
                        initial.clone()
                    } else {
                        dir.join(format!("My vault {i}.rhk"))
                    };
                    if next.try_exists().is_ok_and(|v| !v) {
                        self.path = next.to_string_lossy().into_owned();
                        break;
                    }
                }
            } else if initial.is_file() {
                self.path = initial.to_string_lossy().into_owned();
            }
        }
        self.note.clear();
        if matches!(a, Create | Rotate | Migrate) {
            match recovery_key() {
                Ok(k) => self.issued.key = k,
                Err(e) => {
                    self.note = e.to_string();
                    return;
                }
            }
        }
        self.action = Some(a)
    }
    fn persist(&mut self) -> Result<()> {
        if let Err(e) = self
            .apps
            .as_ref()
            .ok_or(Error::Locked)?
            .save(&self.profile, true)
        {
            self.apps = Launcher::load(&self.profile).ok();
            if self.apps.is_none() {
                self.gate = Some(Gate::Damaged);
            }
            self.lock();
            return Err(e);
        }
        Ok(())
    }
    fn creation_fields_valid(&self) -> bool {
        !self.path.is_empty() && (12..=1024).contains(&self.pass.len()) && self.pass == self.confirm
    }
    fn submit(&mut self, a: Action) -> Result<&'static str> {
        if self.gate.is_some() || self.job.is_some() {
            return Err(Error::Locked);
        }
        let path = Path::new(&self.path);
        if (matches!(a, Create | Setup | Change | Migrate) && self.pass != self.confirm)
            || ((matches!(a, SetReset | ChangePin) || (a == Setup && self.enable_reset))
                && self.new_credential != self.repeat_credential)
        {
            return Err(Error::Mismatch);
        }
        if self.action != Some(a)
            || self.reading.is_some()
            || !self.issued.ready(a)
            || (matches!(a, Create | Migrate) && !self.creation_fields_valid())
        {
            return Err(Error::Denied);
        }
        match a {
            Setup => {
                if self.apps.is_some() {
                    return Err(Error::Locked);
                }
                let mut apps = Launcher::with_reset(
                    &self.pass,
                    self.enable_reset.then_some(&self.new_credential),
                )?;
                if !self.path.is_empty() {
                    apps.add(path)?;
                }
                apps.save(&self.profile, false)?;
                self.apps = Some(apps);
                #[cfg(target_os = "linux")]
                if guard::Guard::installed() {
                    return Ok(
                        "Launcher ready. Enable system locks to protect launches outside KISS.",
                    );
                }
                Ok("Launcher ready. Your PIN will be required when you reopen the locker.")
            }
            #[cfg(windows)]
            WindowGuard(enabled) => {
                let apps = self.apps.as_mut().ok_or(Error::Locked)?;
                if enabled && !apps.targets().iter().any(|p| self.windows.supported(p)) {
                    return Err(Error::Selection);
                }
                apps.set_window_guard(&self.profile, &self.pass, enabled)?;
                self.windows.sync(self.apps.as_ref());
                Ok(if enabled {
                    "Window guard on. Closing KISS keeps it running in the system tray."
                } else {
                    "Window guard off. Only KISS shortcuts require a PIN."
                })
            }
            ChangePin => {
                self.apps.as_mut().ok_or(Error::Locked)?.change_pin(
                    &self.profile,
                    &self.pass,
                    &self.new_credential,
                )?;
                #[cfg(target_os = "linux")]
                if !self.guard.sync(self.apps.as_ref().unwrap(), &self.pass) {
                    return Ok(
                        "Saved locally. System locks still use the previous rules. Choose Repair system locks.",
                    );
                }
                Ok("Launcher PIN changed. Your protected apps and reset settings are unchanged.")
            }
            SetReset => {
                self.apps.as_mut().ok_or(Error::Locked)?.change_reset(
                    &self.profile,
                    &self.pass,
                    &self.new_credential,
                )?;
                Ok("Admin reset code saved for this launcher. Keep it somewhere safe.")
            }
            Add | Remove(_) | Launch(_) => {
                let apps = self.apps.as_mut().ok_or(Error::Locked)?;
                apps.check_current(&self.profile)?;
                if let Launch(i) = a {
                    let result = apps.launch(i, Some(&self.pass));
                    let save_log = apps.history().is_some();
                    if let Ok(mut child) = result {
                        #[cfg(windows)]
                        self.windows.launched(&child, &apps.targets()[i]);
                        std::thread::spawn(move || {
                            let _ = child.wait();
                        });
                        if save_log && self.persist().is_err() {
                            return Ok("Launch requested. Could not save authentication history.");
                        }
                        return Ok("Launch requested. Authentication is required again next time.");
                    }
                    if save_log {
                        self.persist()?;
                    }
                    return result.map(|_| "Launch requested.");
                }
                apps.verify(&self.pass)?;
                if let Remove(i) = a {
                    apps.remove(i)?
                } else {
                    apps.add(path)?
                }
                self.persist()?;
                #[cfg(windows)]
                self.windows.sync(self.apps.as_ref());
                #[cfg(target_os = "linux")]
                if !self.guard.sync(self.apps.as_ref().unwrap(), &self.pass) {
                    return Ok(
                        "Saved locally. System locks still use the previous rules. Choose Repair system locks.",
                    );
                }
                Ok("Launcher rules updated.")
            }
            _ => {
                if self.job.is_some() {
                    return Err(Error::Locked);
                }
                let req = worker::Request {
                    action: a,
                    path: Zeroizing::new(std::mem::take(&mut self.path)),
                    pass: Zeroizing::new(std::mem::take(&mut self.pass)),
                    key: std::mem::take(&mut self.issued).key,
                    timeout: Duration::from_secs(self.minutes * 60),
                };
                self.job = Some(worker::Job::start(
                    req,
                    self.vault.take(),
                    self.retry.clone(),
                )?);
                Ok("")
            }
        }
    }
    fn poll_job(&mut self, ctx: &Context) {
        let Some(job) = &self.job else {
            return;
        };
        ctx.request_repaint_after(Duration::from_millis(50));
        let done = match job.poll() {
            Err(std::sync::mpsc::TryRecvError::Empty) => return,
            Err(_) => {
                self.job = None;
                self.lock();
                self.note = "Worker stopped. Verify the file before retrying.".into();
                return;
            }
            Ok(done) => done,
        };
        self.job = None;
        self.retry = done.retry;
        let Some(a) = self.action else {
            return;
        };
        self.clear();
        self.vault = done.vault;
        match done.result {
            Ok(note) => {
                if matches!(a, Open | Create | Migrate) {
                    self.tab = 1;
                }
                if a == Recover {
                    self.tab = 2;
                }
                self.note = note.into();
            }
            Err(e) => self.note = e.to_string(),
        }
    }
    fn form(&mut self, ui: &mut Ui, a: Action, _frame: &eframe::Frame) {
        if self.issued.reviewing && matches!(a, Create | Migrate) {
            ui.heading("Important recovery warning");
            ui.label("Developers cannot reset vault credentials. Losing both credentials may permanently lock you out. Keep a tested external backup.");
            if ui.button("Read full disclaimer").clicked() {
                self.reading = Some(Reading::Disclaimer);
            }
            for (checked, label) in self.issued.checks.iter_mut().zip(CHECKS) {
                ui.checkbox(checked, label);
            }
            if ui.button("Back to key").clicked() {
                self.issued.reviewing = false;
                return;
            }
        } else {
            ui.heading(a.title());
            if a == Migrate {
                ui.label("Choose a different password. This creates and verifies a fresh data key and recovery key. Earlier copies remain accessible.");
            }
            ui.add_space(6.);
            if let Launch(i) | Remove(i) = a
                && let Some(p) = self.apps.as_ref().and_then(|l| l.targets().get(i))
            {
                ui.label(p.display().to_string());
            }
            if matches!(
                a,
                Open | Create | Migrate | Recover | Backup | Import | Export(_)
            ) {
                let save = matches!(a, Create | Migrate | Backup | Export(_));
                ui.label(if save {
                    "New file • existing files are never overwritten"
                } else {
                    "Use Browse to choose your file"
                });
                ui.horizontal(|ui| {
                    ui.add(
                        TextEdit::singleline(&mut self.path)
                            .desired_width((ui.available_width() - 105.).max(90.))
                            .hint_text("Choose a file…"),
                    );
                    if ui.button("Browse…").clicked() {
                        let mut picker = rfd::FileDialog::new();
                        if matches!(a, Create | Migrate | Open | Recover | Backup) {
                            picker = picker
                                .add_filter("Encrypted vault", &["rhk"])
                                .add_filter("All files", &["*"]);
                        }
                        if save && let Some(name) = Path::new(&self.path).file_name() {
                            picker = picker.set_file_name(name.to_string_lossy());
                        }
                        if let Some(path) = if save {
                            picker.save_file()
                        } else {
                            picker.pick_file()
                        } {
                            self.path = path.to_string_lossy().into_owned();
                        }
                    }
                });
            }
            #[cfg(windows)]
            if let WindowGuard(enable) = a {
                ui.label(if enable {"Apply to all supported saved apps, including future additions. KISS checks desktop windows after they open. A brief preview is possible and background processes keep running. Closing KISS keeps it in the system tray. Exit requires your KISS PIN."}else{"After disabling, apps opened outside KISS will no longer ask for your PIN."});
                self.launcher_form(ui, a);
            }
            if matches!(a, Setup | Add | SetReset | ChangePin) {
                self.launcher_form(ui, a);
            }
            if matches!(
                a,
                Create | Change | Migrate | Launch(_) | Remove(_) | Open | Recover
            ) {
                let new = matches!(a, Create | Change | Migrate);
                secret(
                    ui,
                    if new {
                        "New vault password • use 12 or more characters"
                    } else if a == Recover {
                        "Offline recovery key"
                    } else if a == Open {
                        "Vault passphrase"
                    } else {
                        "Launcher PIN or password"
                    },
                    &mut self.pass,
                );
                if new {
                    secret(ui, "Confirm password", &mut self.confirm);
                }
            }
            if matches!(a, Create | Rotate | Migrate) {
                ui.strong(match a {
                    Rotate => "New replacement key • your previous key still opens older backups",
                    Migrate => "New vault key • the original vault and its credentials stay intact",
                    _ => "New recovery key for this vault",
                });
                if a == Rotate {
                    ui.label("Rotation keeps the data key. Test the replacement after saving it. For suspected exposure, migrate instead.");
                }
                ui.label("Anyone with this key can unlock your vault. Store it separately, away from this device.");
                ui.add(
                    Label::new(RichText::new(self.issued.key.as_str()).monospace().strong())
                        .wrap()
                        .selectable(true),
                );
                if ui.button("Save printable sheet…").clicked()
                    && let Some(p) = rfd::FileDialog::new()
                        .set_file_name("offline-recovery.txt")
                        .save_file()
                {
                    self.note = match save_secret(&p, &self.issued.key) {
                        Ok(()) => "Plaintext sheet saved. Move it to safe storage.".into(),
                        Err(e) => e.to_string(),
                    };
                }
                if a == Rotate {
                    ui.checkbox(
                        &mut self.issued.checks[1],
                        "I saved the new replacement key separately.",
                    );
                } else {
                    if ui.button("Review recovery warning").clicked() {
                        if !self.creation_fields_valid() {
                            self.note = "Choose a file and confirm your vault password. Use 12 or more characters.".into();
                        } else {
                            self.note.clear();
                            self.issued.reviewing = true;
                        }
                    }
                    if ui.button("Cancel").clicked() {
                        self.clear();
                    }
                    return;
                }
            }
        }
        if matches!(a, Import | Export(_)) {
            ui.label("Originals and exports are readable outside the vault.");
        }
        #[cfg(windows)]
        if matches!(a, Launch(_)) {
            ui.checkbox(
                &mut self.hello,
                "Also require Windows Hello for this request (PIN may qualify)",
            );
        }
        ui.add_space(6.);
        ui.horizontal_wrapped(|ui| {
            let label = match a {
                Create => "I understand — Create vault",
                Migrate => "I understand — Migrate to new vault",
                _ => a.title(),
            };
            if ui
                .add_enabled_ui(self.issued.ready(a), |ui| primary(ui, label))
                .inner
            {
                #[cfg(windows)]
                if matches!(a, Launch(_)) && self.hello && hello::verify(_frame) != Some(true) {
                    self.pass.zeroize();
                    self.note = "Windows Hello unavailable or cancelled.".into();
                    return;
                }
                match self.submit(a) {
                    Ok(msg) => {
                        self.clear();
                        if self.job.is_some() {
                            self.action = Some(a);
                        }
                        self.note = msg.into()
                    }
                    Err(e) => {
                        self.pass.zeroize();
                        self.confirm.zeroize();
                        self.new_credential.zeroize();
                        self.repeat_credential.zeroize();
                        self.note = e.to_string()
                    }
                }
            }
            if ui.button("Cancel").clicked() {
                self.clear();
                self.note = "Cancelled. No action taken.".into()
            }
        });
    }
    fn files(&mut self, ui: &mut Ui) {
        intro(
            ui,
            "Encrypted vault",
            "A vault is a password-protected file containing encrypted copies of files you import. Originals, exports and browser data stay outside it.",
        );
        if let Some(v) = self.vault.as_mut() {
            let rows = v.entries().unwrap_or_default().to_vec();
            ui.horizontal_wrapped(|ui| {
                if primary(ui, "+  Import file") {
                    self.start(Import)
                }
                if ui.button("Encrypted backup").clicked() {
                    self.start(Backup)
                }
            });
            if rows.is_empty() {
                empty(
                    ui,
                    "Your vault is empty",
                    "Import a copy, then lock and reopen to verify it.",
                )
            }
            for (i, e) in rows.iter().enumerate() {
                card(ui, |ui| {
                    ui.strong(&e.name);
                    ui.horizontal_wrapped(|ui| {
                        ui.label(format!("Encrypted vault   /   {} bytes", e.size));
                        if ui.button("Export…").clicked() {
                            self.start(Export(i))
                        }
                    });
                });
            }
        } else {
            card(ui, |ui| {
                ui.strong("Vault locked");
                ui.label("Choose an existing vault or start a new one in a private local folder.");
                ui.horizontal_wrapped(|ui| {
                    if primary(ui, "Unlock vault") {
                        self.start(Open)
                    }
                    if ui.button("Create vault").clicked() {
                        self.start(Create)
                    }
                });
            });
            readable(ui, |ui| {
                ui.label(RichText::new("To restore a backup, open it and save an encrypted copy in a new location.").color(muted(ui)));
            });
        }
    }
    fn recovery(&mut self, ui: &mut Ui) {
        intro(
            ui,
            "Offline recovery",
            "Use the matching key to reset a lost password. Developers cannot recover both lost credentials. Keep the old file and verify a separate backup.",
        );
        card(ui, |ui| {
            if self.vault.is_some() {
                ui.strong("Update credentials");
                ui.label("Old backups keep their old credentials. Rotation keeps the same data key. If a key may have leaked, migrate to a fresh vault.");
                ui.horizontal_wrapped(|ui| {
                    if primary(ui, "Change password") {
                        self.start(Change)
                    }
                    if ui.button("Rotate recovery key").clicked() {
                        self.start(Rotate)
                    }
                    if ui.button("Migrate to new vault").clicked() {
                        self.start(Migrate)
                    }
                });
            } else {
                ui.strong("Recover or test a key");
                ui.label(
                    "Select the retained encrypted vault, then enter the key from your sheet.",
                );
                if primary(ui, "Use recovery key") {
                    self.start(Recover)
                }
            }
        });
    }
    fn settings(&mut self, ui: &mut Ui) {
        intro(
            ui,
            "Privacy & appearance",
            "Appearance is saved on this device. The inactivity timer resets when you close the app.",
        );
        ui.checkbox(&mut self.appearance.dark, "Dark theme");
        ui.add_space(6.);
        ui.strong("Lock after inactivity");
        ui.horizontal_wrapped(|ui| {
            for m in [1, 2, 5, 10] {
                if ui
                    .selectable_value(&mut self.minutes, m, format!("{m} min"))
                    .changed()
                    && let Some(v) = self.vault.as_mut()
                {
                    v.timeout(Duration::from_secs(m * 60))
                }
            }
        });
        ui.label("Lock now before sharing your session. Launcher authorization is single-use.");
        ui.separator();
        if ui.button("Security & Disclaimer").clicked() {
            self.reading = Some(Reading::Disclaimer);
        }
        if ui.button("GPL-3.0-only license").clicked() {
            self.reading = Some(Reading::License);
        }
        if let Some(apps) = &self.apps {
            let label = if apps.has_reset() {
                "Change admin reset code"
            } else {
                "Set admin reset code"
            };
            ui.horizontal_wrapped(|ui| {
                if ui.button("Change launcher PIN").clicked() {
                    self.start(ChangePin);
                }
                if ui.button(label).clicked() {
                    self.start(SetReset);
                }
            });
        }
        ui.strong("Local launcher authentication history");
        ui.label("Off by default. Keep up to 32 timestamps and outcomes. Turning it off clears the history.");
        if let Some(apps) = &mut self.apps {
            let mut track = apps.history().is_some();
            if ui.checkbox(&mut track, "Remember attempts").changed() {
                if apps.check_current(&self.profile).is_err() {
                    self.lock();
                    return;
                }
                apps.track(track);
                if let Err(e) = self.persist() {
                    self.note = e.to_string()
                }
            }
            if let Some(log) = self.apps.as_ref().and_then(|l| l.history()) {
                for (time, ok) in log.iter().rev() {
                    ui.label(format!(
                        "Unix {time}    {}",
                        if *ok { "Accepted" } else { "Denied" }
                    ));
                }
            }
        } else {
            ui.label("Set up the launcher to enable history.");
        }
        card(ui, |ui| {
            ui.colored_label(accent(ui), RichText::new("PROJECT AUTHOR").strong().small());
            ui.label(heading("MD. Habibur Rahman Jesan", 20.));
            ui.colored_label(
                muted(ui),
                "Computer science undergraduate · Aspiring AI/ML researcher",
            );
            ui.add_space(6.);
            if ui.button("Open portfolio in browser").clicked() {
                self.lock();
                ui.ctx()
                    .open_url(OpenUrl::new_tab("https://jesan-hr.github.io/PORTFOLIO/"));
            }
        });
    }
}
fn secret(ui: &mut Ui, label: &str, value: &mut String) -> Response {
    let id = ui.label(label).id;
    let mut edit = TextEdit::singleline(value)
        .password(true)
        .desired_width(360.)
        .char_limit(1024)
        .show(ui);
    let response = edit.response.labelled_by(id);
    edit.state.clear_undoer();
    edit.state.store(ui.ctx(), response.id);
    response
}
impl Desktop {
    fn persist_appearance(&mut self) {
        if self.appearance == self.saved_appearance {
            self.save_error = false;
        } else {
            self.save_error = self
                .appearance
                .save(&self.profile.with_file_name("appearance.json"))
                .is_err();
            if !self.save_error {
                self.saved_appearance = self.appearance;
            }
        }
    }
}
impl eframe::App for Desktop {
    fn clear_color(&self, _: &Visuals) -> [f32; 4] {
        [0.; 4]
    }
    fn on_exit(&mut self, _: Option<&eframe::glow::Context>) {
        self.lock();
        if let Some(job) = self.job.take() {
            job.shutdown();
        }
        self.persist_appearance();
        if let Some(mut effects) = self.effects.take() {
            effects.blur(false)
        }
    }
    fn update(&mut self, ctx: &Context, frame: &mut eframe::Frame) {
        ctx.request_repaint_after(Duration::from_millis(500));
        #[cfg(windows)]
        self.window_events(ctx);
        let action_at_start = self.action;
        let timeout = Duration::from_secs(self.minutes * 60);
        let (active, esc, focus, width) = ctx.input(|i| {
            (
                i.events.iter().any(|event| {
                    matches!(
                        event,
                        Event::PointerButton { .. }
                            | Event::Key { .. }
                            | Event::MouseWheel { .. }
                            | Event::Text(_)
                            | Event::Touch { .. }
                    )
                }),
                i.key_pressed(Key::Escape),
                i.focused,
                i.screen_rect().width(),
            )
        });
        let slept = self.wall.elapsed().map_or(true, |wall| {
            wall > self.last.elapsed() + Duration::from_secs(3)
        });
        if esc
            || ((slept
                || self.last.elapsed() >= timeout
                || !focus
                || self.vault.as_mut().is_some_and(Vault::expire))
                && (self.vault.is_some()
                    || self.action.is_some()
                    || (self.apps.is_some() && self.gate.is_none())
                    || (!focus && !self.pass.is_empty())))
        {
            self.lock();
        }
        self.poll_job(ctx);
        if active && focus {
            self.last = Instant::now();
            self.wall = SystemTime::now();
            if let Some(v) = &mut self.vault {
                v.touch()
            }
        }
        if let Some(gate) = self.gate {
            if let Some(effects) = &mut self.effects {
                effects.blur(false);
            }
            style(ctx, self.appearance.dark);
            self.lock_screen(ctx, gate);
            return;
        }
        let prior = self.appearance;
        let effects = self.effects.as_mut().expect("effects live until exit");
        effects.refresh();
        let caps = effects.available;
        let sensitive = sensitive_frame(action_at_start, self.action);
        let (alpha, _) = self.appearance.effective(caps, sensitive);
        // Reserve the first background shape, then fill it *after* all transitions.
        // Both the opening and closing frames of a sensitive view stay fully opaque.
        let painter = ctx.layer_painter(LayerId::background());
        let bg = painter.add(Shape::Noop);
        let dark = self.appearance.dark;
        style(ctx, dark);
        let contrast = if alpha < 96 {
            ((96 - alpha) as u16 * 255 / (100 - alpha) as u16) as u8
        } else {
            0
        };
        ctx.data_mut(|d| d.insert_temp(Id::new("contrast"), contrast));
        let compact = width < 770.;
        let mut navigation = |ui: &mut Ui| {
            if self.job.is_some() {
                ui.disable();
            }
            for (i, label) in MENU.iter().enumerate() {
                if nav(ui, i, label, self.tab == i, compact) {
                    self.clear();
                    self.note.clear();
                    self.tab = i;
                }
            }
        };
        let rail = Frame::new()
            .fill(Color32::from_rgba_unmultiplied(18, 19, 25, 224))
            .stroke(Stroke::new(1_f32, Color32::from_white_alpha(25)))
            .inner_margin(if compact { 12 } else { 20 });
        if compact {
            TopBottomPanel::top("nav").frame(rail).show(ctx, |ui| {
                ui.spacing_mut().item_spacing.x = 6.;
                ui.horizontal_wrapped(&mut navigation);
            });
        } else {
            SidePanel::left("rail")
                .frame(rail)
                .exact_width(210.)
                .resizable(false)
                .show(ctx, |ui| {
                    ui.add_space(10.);
                    brand(ui);
                    ui.add_space(24.);
                    navigation(ui);
                    ui.with_layout(Layout::bottom_up(Align::LEFT), |ui| {
                        ui.horizontal(|ui| {
                            let (r, _) = ui.allocate_exact_size(Vec2::splat(14.), Sense::hover());
                            ui.painter().circle_filled(
                                r.center(),
                                6.5,
                                Color32::from_rgba_unmultiplied(98, 203, 165, 34),
                            );
                            ui.painter().circle_filled(
                                r.center(),
                                3.,
                                Color32::from_rgb(115, 221, 176),
                            );
                            ui.label(
                                RichText::new("Offline  •  Local only")
                                    .size(14.)
                                    .color(Color32::from_gray(207)),
                            );
                        });
                        ui.separator();
                    });
                });
        }
        CentralPanel::default()
            .frame(
                Frame::new()
                    .inner_margin(if compact { 18 } else { 36 })
                    .fill(Color32::TRANSPARENT),
            )
            .show(ctx, |ui| {
                let narrow = ui.available_width() < 515.;
                let bar = |ui: &mut Ui, this: &mut Desktop| {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        this.appearance.toolbar(ui, caps, sensitive);
                        if ui.button("Lock now").on_hover_text("Escape").clicked() {
                            this.lock()
                        }
                        let (r, status) = ui.allocate_exact_size(vec2(112., 32.), Sense::hover());
                        let label = if this.vault.is_some() {
                            "Vault open"
                        } else {
                            "Vault locked"
                        };
                        status.widget_info(|| WidgetInfo::labeled(WidgetType::Label, true, label));
                        let color = if this.vault.is_some() {
                            Color32::from_rgb(130, 229, 192)
                        } else {
                            Color32::from_rgb(226, 226, 234)
                        };
                        ui.painter()
                            .rect_filled(r, 16., Color32::from_rgb(41, 42, 51));
                        if this.vault.is_none() {
                            lock_glyph(ui.painter(), r.left_center() + vec2(16., 0.), 0.78, color);
                        }
                        ui.painter().text(
                            r.center() + vec2(if this.vault.is_some() { 0. } else { 9. }, 0.),
                            Align2::CENTER_CENTER,
                            label,
                            FontId::proportional(14.),
                            color,
                        );
                    });
                };
                ui.horizontal(|ui| {
                    readable(ui, |ui| {
                        ui.label(heading(MENU[self.tab], if compact { 25. } else { 32. }));
                    });
                    if !narrow {
                        bar(ui, self);
                    }
                });
                if narrow {
                    ui.horizontal(|ui| bar(ui, self));
                }
                ui.separator();
                if self.save_error {
                    readable(ui, |ui| {
                        ui.label("Could not save appearance. Changes apply to this session.");
                    });
                }
                if !self.note.is_empty() {
                    readable(ui, |ui| {
                        ui.strong(&self.note);
                    });
                }
                ui.add_space(8.);
                ScrollArea::vertical()
                    .id_salt((
                        self.tab,
                        self.reading,
                        self.issued.reviewing,
                        self.action.map(Action::title),
                    ))
                    .show(ui, |ui| {
                        if let Some(reading) = self.reading {
                            if ui.button("Back").clicked() {
                                self.reading = None;
                            }
                            if self.action.is_some() && ui.button("Cancel").clicked() {
                                self.clear();
                            }
                            readable(ui, |ui| notice(ui, reading));
                            if ui.button("Return").clicked() {
                                self.reading = None;
                            }
                        } else if let Some(job) = &self.job {
                            readable(ui, |ui| {
                                ui.spinner();
                                if job.invalid {
                                    ui.label("Finishing cleanup…");
                                } else {
                                    ui.label(format!(
                                        "Working…  {} KiB processed across all passes",
                                        job.bytes() / 1024
                                    ));
                                }
                            });
                            if !job.invalid && ui.button("Cancel and lock").clicked() {
                                self.lock();
                            }
                        } else if let Some(a) = self.action {
                            self.form(ui, a, frame)
                        } else {
                            match self.tab {
                                0 => self.applications(ui),
                                1 => self.files(ui),
                                2 => self.recovery(ui),
                                _ => card(ui, |ui| self.settings(ui)),
                            }
                        }
                    });
            });
        if self.gate.is_some() {
            ctx.request_repaint();
        }
        let protected = self.gate.is_some() || sensitive_frame(action_at_start, self.action);
        let (opacity, blur) = self.appearance.effective(caps, protected);
        let color = if dark { INK } else { PAPER };
        let fill = Color32::from_rgba_unmultiplied(
            color.r(),
            color.g(),
            color.b(),
            ((opacity as u16 * 255 + 50) / 100) as u8,
        );
        painter.set(bg, Shape::rect_filled(ctx.screen_rect(), 0., fill));
        if let Some(effects) = &mut self.effects {
            effects.blur(blur)
        }
        if prior != self.appearance || action_at_start != self.action {
            ctx.request_repaint()
        }
        if !ctx.input(|i| i.pointer.any_down()) && (!self.save_error || prior != self.appearance) {
            self.persist_appearance()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn creation_requires_current_key_and_all_four_answers() {
        let tmp = tempfile::tempdir().unwrap();
        let mut app = Desktop::new(tmp.path().join("profile"), None);
        for mask in 0..16 {
            app.start(Create);
            app.path = tmp.path().join("new.rhk").to_string_lossy().into_owned();
            app.pass = "synthetic disposable".into();
            app.confirm = app.pass.clone();
            app.issued.reviewing = true;
            app.issued.checks = std::array::from_fn(|i| mask & (1 << i) != 0);
            assert_eq!(app.issued.ready(Create), mask == 15);
            assert_eq!(app.issued.ready(Migrate), mask == 15);
            if mask < 15 {
                assert!(app.submit(Create).is_err());
                assert!(!Path::new(&app.path).exists() && app.job.is_none());
            }
        }
        app.reading = Some(Reading::Disclaimer);
        assert!(app.submit(Create).is_err());
        app.reading = None;
        app.submit(Create).unwrap();
        assert!(app.submit(Create).is_err());
        let ctx = Context::default();
        let timeout = Instant::now() + Duration::from_secs(30);
        while app.job.is_some() {
            assert!(Instant::now() < timeout);
            std::thread::sleep(Duration::from_millis(10));
            app.poll_job(&ctx);
        }
        assert!(Vault::open(&tmp.path().join("new.rhk"), "synthetic disposable", false).is_ok());
        assert_eq!(std::fs::read_dir(tmp.path()).unwrap().count(), 1);
    }

    #[test]
    fn cancellation_replacement_and_restart_forget_the_notice() {
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("existing.rhk");
        std::fs::write(&path, b"sentinel").unwrap();
        let profile = tmp.path().join("profile");
        let mut app = Desktop::new(profile.clone(), None);
        for action in [Create, Migrate, Rotate] {
            app.start(action);
            app.path = path.to_string_lossy().into_owned();
            app.issued.checks = [true; 4];
            app.issued.reviewing = true;
            assert!(app.issued.ready(action));
            app.start(action);
            assert!(!app.issued.ready(action));
            assert_eq!(app.issued.checks, [false; 4]);
            app.pass = "cancel me".into();
            app.lock();
            assert!(app.issued.key.is_empty() && app.pass.is_empty() && app.action.is_none());
            assert!(app.submit(action).is_err());
        }
        assert!(!Desktop::new(profile, None).issued.ready(Create));
        assert_eq!(std::fs::read(path).unwrap(), b"sentinel");
    }

    #[test]
    fn every_action_protects_entry_display_and_dismissal() {
        assert!(!sensitive_frame(None, None));
        for action in [
            Setup,
            SetReset,
            ChangePin,
            #[cfg(windows)]
            WindowGuard(true),
            Add,
            Launch(0),
            Remove(0),
            Create,
            Open,
            Recover,
            Import,
            Export(0),
            Backup,
            Change,
            Rotate,
            Migrate,
        ] {
            assert!(sensitive_frame(None, Some(action)));
            assert!(sensitive_frame(Some(action), Some(action)));
            assert!(sensitive_frame(Some(action), None));
        }
    }
}
