use super::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Gate {
    Unlock,
    Reset,
    Damaged,
}

impl Desktop {
    pub(super) fn choose_application(&mut self, path: PathBuf) {
        match locker::launcher::target(&path) {
            Ok(path) => {
                self.start(if self.apps.is_some() { Add } else { Setup });
                self.path = path.to_string_lossy().into_owned();
            }
            Err(_) => self.note = "Choose an installed application that can run directly.".into(),
        }
    }

    pub(super) fn applications(&mut self, ui: &mut Ui) {
        let loading = self.catalog.loading();
        #[cfg(target_os = "linux")]
        let installed = guard::Guard::installed();
        #[cfg(not(target_os = "linux"))]
        let installed = false;
        #[cfg(target_os = "linux")]
        if installed {
            self.guard.show(ui, self.apps.as_ref());
        }
        if !installed {
            intro(
                ui,
                "PIN shortcuts",
                "These shortcuts ask for a PIN only inside KISS. Opening an app outside KISS bypasses its shortcut PIN.",
            );
        }
        let paths = self
            .apps
            .as_ref()
            .map(|a| a.targets().to_vec())
            .unwrap_or_default();
        if self.apps.is_none() {
            card(ui, |ui| {
                let mut copy = ui.available_rect_before_wrap();
                if copy.width() > 490. {
                    seal(
                        ui.painter(),
                        copy.right_top() + vec2(-89., 70.),
                        ui.visuals().dark_mode,
                    );
                    copy.max.x -= 184.;
                    ui.set_min_height(140.);
                }
                ui.scope_builder(UiBuilder::new().max_rect(copy), |ui| {
                    ui.add_space(6.);
                    ui.label(heading("Choose your launcher PIN", 23.));
                    ui.label(RichText::new("Set a PIN now or pick an installed app below. You’ll need it every time you reopen this locker.").color(muted(ui)));
                    ui.add_space(3.);
                    if primary(ui, "Set up launcher") { self.start(Setup); }
                });
            });
        } else {
            ui.horizontal_wrapped(|ui| {
                ui.label(heading("My apps", 19.));
                ui.label(format!("{} saved here", paths.len()));
            });
            for (i, path) in paths.iter().enumerate() {
                ui.push_id(("saved", i), |ui| {
                    card(ui, |ui| {
                        ui.strong(self.catalog.name(path))
                            .on_hover_text(path.display().to_string());
                        ui.horizontal_wrapped(|ui| {
                            #[cfg(target_os = "linux")]
                            let locked = installed && self.guard.watched(path);
                            #[cfg(not(target_os = "linux"))]
                            let locked = false;
                            if locked {
                                ui.colored_label(
                                    Color32::from_rgb(93, 193, 153),
                                    "System locked • KISS password",
                                );
                            } else {
                                ui.label(if installed {
                                    "Shortcut only • no confirmed system lock"
                                } else {
                                    "PIN shortcut"
                                });
                            }
                            if primary(ui, "Launch") {
                                self.start(Launch(i))
                            }
                            if ui.button("Remove").clicked() {
                                self.start(Remove(i))
                            }
                        });
                    })
                });
            }
        }
        ui.add_space(10.);
        readable(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(heading("Installed apps", 19.));
                if ui.button("Refresh").clicked() {
                    self.catalog.refresh();
                }
                if ui.button("Browse for another app…").clicked()
                    && let Some(path) = rfd::FileDialog::new()
                        .set_title("Choose an application")
                        .pick_file()
                {
                    self.choose_application(path);
                }
            });
            ui.add(
                TextEdit::singleline(&mut self.catalog.search)
                    .hint_text("Search installed apps")
                    .char_limit(100)
                    .desired_width(f32::INFINITY),
            );
        });
        let query = self.catalog.search.trim().to_lowercase();
        let mut picked = None;
        let mut count = 0;
        for app in self.catalog.entries.iter().filter(|entry| {
            !paths.contains(&entry.path) && entry.name.to_lowercase().contains(&query)
        }) {
            count += 1;
            ui.push_id(&app.path, |ui| {
                Frame::new()
                    .fill(if ui.visuals().dark_mode {
                        Color32::from_rgb(35, 36, 44)
                    } else {
                        Color32::from_rgb(252, 252, 253)
                    })
                    .stroke(Stroke::new(1_f32, edge(ui)))
                    .inner_margin(12)
                    .corner_radius(12.)
                    .show(ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        ui.horizontal(|ui| {
                            let (r, _) = ui.allocate_exact_size(vec2(36., 36.), Sense::hover());
                            ui.painter()
                                .rect_filled(r, 9., Color32::from_rgb(77, 33, 48));
                            ui.painter().text(
                                r.center(),
                                Align2::CENTER_CENTER,
                                app.name.chars().next().unwrap_or('?'),
                                FontId::proportional(19.),
                                Color32::from_rgb(255, 184, 196),
                            );
                            let width = (ui.available_width() - 102.).max(65.);
                            let name = ui
                                .allocate_ui_with_layout(
                                    vec2(width, 34.),
                                    Layout::left_to_right(Align::Center),
                                    |ui| {
                                        ui.set_min_width(width);
                                        ui.add(
                                            Label::new(RichText::new(&app.name).strong())
                                                .truncate()
                                                .sense(Sense::click()),
                                        )
                                        .on_hover_text(app.path.display().to_string())
                                    },
                                )
                                .inner;
                            let button = ui.button(if installed { "Select" } else { "Add" });
                            if name.clicked() || button.clicked() {
                                picked = Some(app.path.clone());
                            }
                        });
                    });
            });
        }
        if let Some(p) = picked {
            self.choose_application(p);
        }
        if loading {
            ui.spinner();
            ui.label("Finding installed apps…");
        } else if count == 0 {
            readable(ui, |ui| {
                ui.label(
                    "No matching apps. Clear your search or use Browse to choose an application.",
                );
            });
        }
    }

    pub(super) fn launcher_form(&mut self, ui: &mut Ui, a: Action) {
        if !self.path.is_empty() {
            let path = Path::new(&self.path);
            ui.label(heading(&self.catalog.name(path), 21.));
            ui.label(
                RichText::new(path.display().to_string())
                    .size(13.)
                    .color(muted(ui)),
            );
        }
        if a == Setup {
            ui.label("Use one PIN or password to reopen the locker and launch your selected apps. A longer password is harder to guess.");
            secret(
                ui,
                "New launcher PIN or password • 4 or more characters",
                &mut self.pass,
            );
            secret(ui, "Confirm PIN or password", &mut self.confirm);
            if ui
                .checkbox(&mut self.enable_reset, "Set a separate admin reset code")
                .changed()
            {
                self.new_credential.zeroize();
                self.repeat_credential.zeroize();
            }
        } else {
            secret(ui, "Launcher PIN or password", &mut self.pass);
        }
        if a == ChangePin {
            secret(
                ui,
                "New launcher PIN or password • 4 or more characters",
                &mut self.new_credential,
            );
            secret(
                ui,
                "Confirm new PIN or password",
                &mut self.repeat_credential,
            );
        }
        if a == SetReset || (a == Setup && self.enable_reset) {
            ui.label("Use a different code and keep it somewhere safe. It can clear this launcher’s settings and app list. It cannot unlock vaults or change your computer login.");
            secret(
                ui,
                "New admin reset code • 8 or more characters",
                &mut self.new_credential,
            );
            secret(ui, "Confirm reset code", &mut self.repeat_credential);
        }
    }

    pub(super) fn finish_gate(&mut self) -> Result<()> {
        if self.job.is_some() {
            return Err(Error::Locked);
        }
        let apps = self.apps.as_mut().ok_or(Error::Locked)?;
        match self.gate {
            Some(Gate::Unlock) => {
                apps.check_current(&self.profile)?;
                let result = apps.verify(&self.pass);
                if apps.history().is_some() {
                    self.persist()?;
                }
                result?;
                self.note.clear();
            }
            Some(Gate::Reset) if self.reset_confirmed => {
                apps.reset_profile(&self.profile, &self.pass)?;
                self.apps = None;
                self.vault = None;
                self.tab = 0;
                self.minutes = 2;
                self.appearance = Appearance::default();
                self.persist_appearance();
                self.note = "Launcher reset. Your encrypted vaults have not been changed.".into();
            }
            _ => return Err(Error::Denied),
        }
        self.clear();
        self.gate = None;
        self.last = Instant::now();
        self.wall = SystemTime::now();
        Ok(())
    }

    pub(super) fn lock_screen(&mut self, ctx: &Context, gate: Gate) {
        let ink = if self.appearance.dark { INK } else { PAPER };
        CentralPanel::default()
            .frame(Frame::new().fill(ink).inner_margin(18))
            .show(ctx, |ui| {
                ScrollArea::vertical()
                    .id_salt(("lock", gate as usize))
                    .show(ui, |ui| {
                        let pad = ((ui.available_width() - 440.) / 2.).max(0.);
                        ui.add_space(((ui.available_height() - 475.) * 0.38).max(0.));
                        ui.horizontal_top(|ui| {
                            ui.spacing_mut().item_spacing.x = 0.;
                            ui.add_space(pad);
                            ui.vertical(|ui| {
                                ui.set_width(ui.available_width().min(440.));
                                ui.spacing_mut().item_spacing.x = 10.;
                                card(ui, |ui| {
                                    self.gate_contents(ui, gate);
                                });
                            });
                        });
                    });
            });
    }

    fn gate_contents(&mut self, ui: &mut Ui, gate: Gate) {
        ui.horizontal(|ui| {
            let (r, _) = ui.allocate_exact_size(vec2(35., 35.), Sense::hover());
            ui.painter().rect_filled(r, 10., CRIMSON);
            lock_glyph(ui.painter(), r.center(), 1., Color32::WHITE);
            ui.label(heading(NAME, 15.));
        });
        ui.add_space(8.);
        if gate == Gate::Damaged {
            ui.heading("Launcher settings unavailable");
            ui.label("Close the locker and restore your launcher profile from a trusted backup. Your vault files are separate.");
        } else if self.job.is_some() {
            ui.spinner();
            ui.label("Finishing cleanup…");
        } else {
            let reset = gate == Gate::Reset;
            ui.label(heading(
                if reset {
                    "Reset launcher"
                } else {
                    "Welcome back"
                },
                28.,
            ));
            ui.label(if reset {"This removes your PIN, shortcuts, history and reset code. Vaults and any Linux system lock stay unchanged."} else {"Unlock this device’s launcher to continue."});
            let result = secret(
                ui,
                if reset {
                    "Admin reset code"
                } else {
                    "Launcher PIN or password"
                },
                &mut self.pass,
            );
            if self.focus_pin {
                result.request_focus();
                self.focus_pin = false;
            }
            if reset {
                ui.checkbox(
                    &mut self.reset_confirmed,
                    "Clear my launcher settings and start over",
                );
            }
            if !self.note.is_empty() {
                ui.label(RichText::new(&self.note).color(accent(ui)));
            }
            let enabled = !self.pass.is_empty() && (!reset || self.reset_confirmed);
            let clicked = ui
                .add_enabled_ui(enabled, |ui| {
                    primary(ui, if reset { "Reset launcher" } else { "Unlock" })
                })
                .inner;
            let enter = result.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
            if enabled && (clicked || enter) {
                let outcome = self.finish_gate();
                self.pass.zeroize();
                if let Err(err) = outcome {
                    self.focus_pin = true;
                    self.note = match err {
                        Error::Denied if reset => "Incorrect admin reset code.".into(),
                        Error::Denied => "Incorrect launcher PIN or password.".into(),
                        Error::Delay => "Wait a moment before trying again.".into(),
                        _ => "Launcher settings changed or could not be saved. Reopen the locker."
                            .into(),
                    };
                }
                ui.ctx().request_repaint();
                return;
            }
            ui.separator();
            if reset || self.apps.as_ref().is_some_and(Launcher::has_reset) {
                if ui
                    .button(if reset {
                        "Back to unlock"
                    } else {
                        "Forgot PIN? Use admin reset code"
                    })
                    .clicked()
                {
                    self.clear();
                    self.note.clear();
                    self.focus_pin = true;
                    self.gate = Some(if reset { Gate::Unlock } else { Gate::Reset });
                }
            } else {
                ui.label(RichText::new("No admin reset code was set. Vault recovery keys work only with their matching vault.").size(14.).color(muted(ui)));
            }
        }
        if ui.button("Close").clicked() {
            ui.ctx().send_viewport_cmd(ViewportCommand::Close);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selected_app_is_saved_and_restart_stays_locked_until_verified() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("launcher.json");
        let mut first = Desktop::new(file.clone(), None);
        let executable = std::env::current_exe().unwrap();
        first.choose_application(executable.clone());
        assert_eq!(first.action, Some(Setup));
        first.pass = "7049".into();
        first.confirm = "7048".into();
        assert!(first.submit(Setup).is_err());
        assert!(!file.exists());
        first.confirm = first.pass.clone();
        first.enable_reset = true;
        first.new_credential = "separate test code".into();
        first.repeat_credential = first.new_credential.clone();
        first.submit(Setup).unwrap();
        drop(first);
        let mut app = Desktop::new(file.clone(), None);
        assert_eq!(app.gate, Some(Gate::Unlock));
        assert_eq!(
            app.apps.as_ref().unwrap().targets(),
            &[executable.canonicalize().unwrap()]
        );
        app.start(Launch(0));
        assert_eq!(app.action, None);
        app.pass = "invalid".into();
        assert!(app.finish_gate().is_err());
        assert!(app.gate.is_some());
        std::thread::sleep(Duration::from_millis(300));
        app.pass = "7049".into();
        app.finish_gate().unwrap();
        assert!(app.gate.is_none() && app.pass.is_empty());
        app.lock();
        assert_eq!(app.gate, Some(Gate::Unlock));
        app.gate = Some(Gate::Reset);
        app.pass = "separate test code".into();
        assert!(app.finish_gate().is_err());
        assert!(file.exists());
        app.reset_confirmed = true;
        app.finish_gate().unwrap();
        assert!(app.apps.is_none() && app.gate.is_none() && app.pass.is_empty());
        assert!(!file.exists());
    }

    #[test]
    fn damaged_profile_does_not_open_or_overwrite() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("launcher.json");
        std::fs::write(&file, b"unreadable").unwrap();
        let mut app = Desktop::new(file.clone(), None);
        assert_eq!(app.gate, Some(Gate::Damaged));
        app.start(Setup);
        assert!(app.submit(Setup).is_err());
        assert_eq!(std::fs::read(file).unwrap(), b"unreadable");
    }
}
