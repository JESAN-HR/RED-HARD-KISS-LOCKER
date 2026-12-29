#![cfg_attr(windows, windows_subsystem = "windows")]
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
const RED: Color32 = Color32::from_rgb(184, 26, 57);
const PAPER: Color32 = Color32::from_rgb(249, 248, 244);
const INK: Color32 = Color32::from_rgb(31, 32, 37);
const MENU: [&str; 4] = ["Applications", "Vault", "Recovery", "Settings"];
fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: ViewportBuilder::default()
            .with_inner_size([1000., 685.])
            .with_min_inner_size([415., 490.]),
        ..Default::default()
    };
    eframe::run_native(
        NAME,
        options,
        Box::new(|_| {
            let dir = directories::ProjectDirs::from("org", "rhk", "RED-HARD-KISS-LOCKER")
                .ok_or("No private preferences directory")?;
            std::fs::create_dir_all(dir.config_dir())?;
            Ok(Box::new(Desktop::new(
                dir.config_dir().join("launcher.json"),
            )))
        }),
    )
}

#[derive(PartialEq, Copy, Clone, Debug)]
enum Action {
    Setup,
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
}
use Action::*;
impl Action {
    fn title(self) -> &'static str {
        match self {
            Setup => "Set launcher passphrase",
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
        }
    }
}
struct Desktop {
    profile: PathBuf,
    apps: Option<Launcher>,
    vault: Option<Vault>,
    dark: bool,
    tab: usize,
    minutes: u64,
    retry: Retry,
    action: Option<Action>,
    path: String,
    pass: String,
    confirm: String,
    key: Zeroizing<String>,
    saved: bool,
    note: String,
    last: Instant,
    wall: SystemTime,
    #[cfg(windows)]
    hello: bool,
}
impl Desktop {
    fn new(profile: PathBuf) -> Self {
        let apps = Launcher::load(&profile).ok();
        let damaged = profile.exists() && apps.is_none();
        Self {
            profile,
            apps,
            vault: None,
            dark: false,
            tab: 0,
            minutes: 2,
            retry: Retry::default(),
            action: None,
            path: String::new(),
            pass: String::new(),
            confirm: String::new(),
            key: Zeroizing::default(),
            saved: false,
            note: if damaged {
                "Cannot read launcher settings. Move the damaged profile aside to start fresh."
                    .into()
            } else {
                String::new()
            },
            last: Instant::now(),
            wall: SystemTime::now(),
            #[cfg(windows)]
            hello: false,
        }
    }
    fn clear(&mut self) {
        self.pass.zeroize();
        self.confirm.zeroize();
        self.key.zeroize();
        self.path.zeroize();
        self.saved = false;
        self.action = None;
    }
    fn lock(&mut self) {
        self.vault = None;
        self.clear();
        self.note = "Locked. Running applications stay open.".into();
    }
    fn start(&mut self, a: Action) {
        self.clear();
        self.note.clear();
        if matches!(a, Create | Rotate) {
            match recovery_key() {
                Ok(k) => self.key = k,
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
            return Err(e);
        }
        Ok(())
    }
    fn submit(&mut self, a: Action) -> Result<&'static str> {
        let path = Path::new(&self.path);
        if matches!(a, Create | Setup | Change) && self.pass != self.confirm {
            return Err(Error::Denied);
        }
        if matches!(a, Create | Rotate) && !self.saved {
            return Err(Error::Denied);
        }
        match a {
            Setup => {
                let apps = Launcher::new(&self.pass)?;
                apps.save(&self.profile, false)?;
                self.apps = Some(apps);
                Ok("Launcher ready. Add an executable to begin.")
            }
            Add | Remove(_) | Launch(_) => {
                let apps = self.apps.as_mut().ok_or(Error::Locked)?;
                if let Launch(i) = a {
                    let result = apps.launch(i, Some(&self.pass));
                    let save_log = apps.history().is_some();
                    if let Ok(mut child) = result {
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
                Ok("Launcher rules updated.")
            }
            Create => {
                Vault::create(path, &self.pass, &self.key)?;
                self.tab = 1;
                Ok("Vault created and locked. Test your saved key in Recovery.")
            }
            Open | Recover => {
                let mut v = self
                    .retry
                    .attempt(|| Vault::open(path, &self.pass, a == Recover))?;
                v.timeout(Duration::from_secs(self.minutes * 60));
                self.vault = Some(v);
                self.tab = if a == Recover { 2 } else { 1 };
                Ok("Verified every encrypted record.")
            }
            _ => {
                let v = self.vault.as_mut().ok_or(Error::Locked)?;
                match a {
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
                    _ => unreachable!(),
                }
            }
        }
    }
    fn form(&mut self, ui: &mut Ui, a: Action, _frame: &eframe::Frame) {
        ui.heading(a.title());
        ui.add_space(6.);
        if let Launch(i) | Remove(i) = a
            && let Some(p) = self.apps.as_ref().and_then(|l| l.targets().get(i))
        {
            ui.label(p.display().to_string());
        }
        if matches!(
            a,
            Add | Open | Create | Recover | Backup | Import | Export(_)
        ) {
            let save = matches!(a, Create | Backup | Export(_));
            ui.label(if save {
                "New file • existing files are never overwritten"
            } else {
                "Choose a file or type its absolute path"
            });
            ui.horizontal(|ui| {
                ui.add(
                    TextEdit::singleline(&mut self.path)
                        .desired_width((ui.available_width() - 105.).max(90.))
                        .hint_text("File path"),
                );
                if ui.button("Browse…").clicked() {
                    let picker = rfd::FileDialog::new();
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
        if matches!(
            a,
            Setup | Create | Change | Launch(_) | Remove(_) | Open | Recover | Add
        ) {
            let new = matches!(a, Setup | Create | Change);
            secret(
                ui,
                if new {
                    "New passphrase • 12+ bytes"
                } else if a == Recover {
                    "Offline recovery key"
                } else if a == Open {
                    "Vault passphrase"
                } else {
                    "Launcher passphrase"
                },
                &mut self.pass,
            );
            if new {
                secret(ui, "Confirm passphrase", &mut self.confirm)
            }
        }
        if matches!(a, Create | Rotate) {
            ui.strong("One-time recovery key");
            ui.label("Anyone with this key can unlock your vault. Store it separately, away from this device.");
            ui.add(
                Label::new(RichText::new(self.key.as_str()).monospace().strong())
                    .wrap()
                    .selectable(true),
            );
            if ui.button("Save printable sheet…").clicked()
                && let Some(p) = rfd::FileDialog::new()
                    .set_file_name("offline-recovery.txt")
                    .save_file()
            {
                self.note = match save_secret(&p, &self.key) {
                    Ok(()) => "Plaintext sheet saved. Move it to safe storage.".into(),
                    Err(e) => e.to_string(),
                };
            }
            ui.checkbox(&mut self.saved, "I saved this key separately.");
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
            if primary(ui, a.title()) {
                #[cfg(windows)]
                if matches!(a, Launch(_)) && self.hello && hello::verify(_frame) != Some(true) {
                    self.pass.zeroize();
                    self.note = "Windows Hello unavailable or cancelled.".into();
                    return;
                }
                match self.submit(a) {
                    Ok(msg) => {
                        self.clear();
                        self.note = msg.into()
                    }
                    Err(e) => {
                        self.pass.zeroize();
                        self.confirm.zeroize();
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
    fn applications(&mut self, ui: &mut Ui) {
        intro(
            ui,
            "Launcher lock",
            "Require a separate passphrase every time you open an app here. Direct launch bypasses this check. Signed-in sessions and notifications stay available.",
        );
        if let Some(apps) = &self.apps {
            let paths = apps.targets().to_vec();
            if primary(ui, "+  Add application") {
                self.start(Add)
            }
            if paths.is_empty() {
                empty(
                    ui,
                    "No launcher rules yet",
                    "Select a trusted executable to add it here.",
                )
            }
            for (i, p) in paths.iter().enumerate() {
                card(ui, |ui| {
                    ui.strong(p.file_name().unwrap_or_default().to_string_lossy());
                    ui.label(RichText::new(p.display().to_string()).size(13.));
                    ui.horizontal_wrapped(|ui| {
                        ui.label("Launcher lock");
                        if primary(ui, "Launch") {
                            self.start(Launch(i))
                        }
                        if ui.button("Remove").clicked() {
                            self.start(Remove(i))
                        }
                    });
                });
            }
        } else {
            card(ui, |ui| {
                ui.strong("Protect your first launch");
                ui.label(
                    "Create a launcher passphrase. Use a different one for your encrypted files.",
                );
                if primary(ui, "Set up launcher") {
                    self.start(Setup)
                }
            });
        }
        ui.add_space(10.);
        ui.strong("OS-enforced restriction");
        ui.label("No OS policy is managed here. Only an administrator can restrict direct execution for a separate user. See the platform guide.");
    }
    fn files(&mut self, ui: &mut Ui) {
        intro(
            ui,
            "Encrypted vault",
            "Only imported copies are encrypted. The originals, exports and data held by other apps remain readable.",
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
            ui.label("To restore a backup, open it and save an encrypted copy in a new location.");
        }
    }
    fn recovery(&mut self, ui: &mut Ui) {
        intro(
            ui,
            "Offline recovery",
            "Your saved key opens the vault without the password. If both are lost, start a new vault and keep the old file. No reset can recover its contents.",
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
            "Settings stay on this device. Appearance and timeout reset when you close the app.",
        );
        ui.checkbox(&mut self.dark, "Dark theme");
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
        ui.strong("Local launcher authentication history");
        ui.label("Off by default. Keep up to 32 timestamps and outcomes. Turning it off clears the history.");
        if let Some(apps) = &mut self.apps {
            let mut track = apps.history().is_some();
            if ui.checkbox(&mut track, "Remember attempts").changed() {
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
    }
}
fn secret(ui: &mut Ui, label: &str, value: &mut String) {
    let id = ui.label(label).id;
    let mut edit = TextEdit::singleline(value)
        .password(true)
        .desired_width(360.)
        .char_limit(1024)
        .show(ui);
    let response = edit.response.labelled_by(id);
    edit.state.clear_undoer();
    edit.state.store(ui.ctx(), response.id);
}
fn primary(ui: &mut Ui, label: &str) -> bool {
    ui.add(
        Button::new(RichText::new(label).color(Color32::WHITE).strong())
            .fill(RED)
            .corner_radius(7.),
    )
    .clicked()
}
fn intro(ui: &mut Ui, title: &str, body: &str) {
    ui.label(RichText::new(title).strong().size(19.));
    ui.label(body);
    ui.add_space(12.);
}
fn card(ui: &mut Ui, content: impl FnOnce(&mut Ui)) {
    ui.add_space(8.);
    Frame::new()
        .fill(if ui.visuals().dark_mode {
            Color32::from_rgb(44, 45, 51)
        } else {
            Color32::WHITE
        })
        .stroke(Stroke::new(
            1_f32,
            ui.visuals().widgets.noninteractive.bg_stroke.color,
        ))
        .corner_radius(12.)
        .inner_margin(20)
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            content(ui)
        });
}
fn empty(ui: &mut Ui, title: &str, detail: &str) {
    card(ui, |ui| {
        ui.strong(title);
        ui.label(detail);
    });
}
fn emblem(ui: &mut Ui) {
    let (r, _) = ui.allocate_exact_size(vec2(42., 46.), Sense::hover());
    let c = r.center();
    let p = ui.painter();
    p.circle_stroke(
        c - vec2(0., 7.),
        11.,
        Stroke::new(4_f32, Color32::from_rgb(239, 59, 85)),
    );
    p.rect_filled(
        Rect::from_center_size(c + vec2(0., 7.), vec2(35., 26.)),
        7.,
        RED,
    );
    p.circle_filled(c + vec2(0., 5.), 3.5, PAPER);
    p.line_segment(
        [c + vec2(0., 6.), c + vec2(0., 13.)],
        Stroke::new(3_f32, PAPER),
    );
}
impl eframe::App for Desktop {
    fn update(&mut self, ctx: &Context, frame: &mut eframe::Frame) {
        ctx.request_repaint_after(Duration::from_millis(500));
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
                && (self.vault.is_some() || self.action.is_some()))
        {
            self.lock();
        }
        if active && focus {
            self.last = Instant::now();
            self.wall = SystemTime::now();
            if let Some(v) = &mut self.vault {
                v.touch()
            }
        }
        ctx.set_visuals(if self.dark {
            Visuals::dark()
        } else {
            Visuals::light()
        });
        ctx.style_mut(|s| {
            s.spacing.item_spacing = vec2(10., 11.);
            s.spacing.button_padding = vec2(14., 9.);
            s.text_styles
                .insert(TextStyle::Body, FontId::proportional(16.));
            s.text_styles
                .insert(TextStyle::Button, FontId::proportional(15.));
            s.visuals.override_text_color = Some(if self.dark { PAPER } else { INK });
            s.visuals.selection.bg_fill = if self.dark {
                RED
            } else {
                Color32::from_rgb(248, 196, 205)
            };
        });
        let compact = width < 770.;
        let mut nav = |ui: &mut Ui| {
            for (i, label) in MENU.iter().enumerate() {
                let selected = self.tab == i;
                let text = RichText::new(*label)
                    .color(if selected {
                        Color32::WHITE
                    } else {
                        Color32::from_gray(213)
                    })
                    .strong();
                if ui
                    .add(
                        Button::new(text)
                            .min_size(vec2(if compact { 0. } else { 166. }, 39.))
                            .fill(if selected { RED } else { INK })
                            .corner_radius(7.),
                    )
                    .clicked()
                {
                    self.clear();
                    self.note.clear();
                    self.tab = i;
                }
            }
        };
        let rail = Frame::new()
            .fill(INK)
            .inner_margin(if compact { 12 } else { 20 });
        if compact {
            TopBottomPanel::top("nav").frame(rail).show(ctx, |ui| {
                ui.horizontal_wrapped(&mut nav);
            });
        } else {
            SidePanel::left("rail")
                .frame(rail)
                .exact_width(210.)
                .resizable(false)
                .show(ctx, |ui| {
                    ui.add_space(12.);
                    emblem(ui);
                    ui.add_space(4.);
                    ui.label(
                        RichText::new("RED-HARD-KISS-\nLOCKER")
                            .size(19.)
                            .strong()
                            .color(PAPER),
                    );
                    ui.add_space(30.);
                    nav(ui);
                    ui.with_layout(Layout::bottom_up(Align::LEFT), |ui| {
                        ui.label(
                            RichText::new("Offline  /  Local only").color(Color32::from_gray(195)),
                        );
                    });
                });
        }
        CentralPanel::default()
            .frame(
                Frame::new()
                    .inner_margin(if compact { 18 } else { 36 })
                    .fill(if self.dark {
                        Color32::from_rgb(24, 25, 29)
                    } else {
                        PAPER
                    }),
            )
            .show(ctx, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new(MENU[self.tab]).strong().size(if compact {
                        24.
                    } else {
                        32.
                    }));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui.button("Lock now").on_hover_text("Escape").clicked() {
                            self.lock()
                        }
                        ui.strong(if self.vault.is_some() {
                            "Vault open"
                        } else {
                            "Vault locked"
                        });
                    });
                });
                ui.separator();
                if !self.note.is_empty() {
                    ui.strong(&self.note);
                }
                ui.add_space(8.);
                ScrollArea::vertical().show(ui, |ui| {
                    if let Some(a) = self.action {
                        self.form(ui, a, frame)
                    } else {
                        match self.tab {
                            0 => self.applications(ui),
                            1 => self.files(ui),
                            2 => self.recovery(ui),
                            _ => self.settings(ui),
                        }
                    }
                });
            });
    }
}
