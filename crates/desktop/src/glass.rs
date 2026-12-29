use crate::{native::Capabilities, theme::*};
use eframe::egui::*;
use serde::{Deserialize, Serialize};
use std::{
    io::{self, Read, Write},
    path::Path,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Appearance {
    pub glass: bool,
    pub opacity: u8,
    pub blur: bool,
    pub dark: bool,
}
impl Default for Appearance {
    fn default() -> Self {
        Self {
            glass: true,
            opacity: 85,
            blur: false,
            dark: true,
        }
    }
}
impl Appearance {
    fn read(path: &Path) -> io::Result<Self> {
        if !path.symlink_metadata()?.is_file() {
            return Err(io::ErrorKind::InvalidInput.into());
        }
        let mut bytes = Vec::new();
        std::fs::File::open(path)?
            .take(1025)
            .read_to_end(&mut bytes)?;
        if bytes.len() > 1024 {
            return Err(io::ErrorKind::InvalidData.into());
        }
        let prefs: Self = serde_json::from_slice(&bytes)?;
        if !(20..=100).contains(&prefs.opacity) {
            return Err(io::ErrorKind::InvalidData.into());
        }
        Ok(prefs)
    }
    pub fn load(path: &Path) -> Self {
        Self::read(path).unwrap_or_default()
    }
    pub fn save(self, path: &Path) -> io::Result<()> {
        // An unrelated file (even a vault) can have this name. Never replace it.
        let replace = match Self::read(path) {
            Ok(_) => true,
            Err(e) if e.kind() == io::ErrorKind::NotFound => false,
            Err(e) => return Err(e),
        };
        let mut tmp =
            tempfile::NamedTempFile::new_in(path.parent().ok_or(io::ErrorKind::InvalidInput)?)?;
        serde_json::to_writer(&mut tmp, &self)?;
        tmp.flush()?;
        tmp.as_file().sync_all()?;
        if replace {
            tmp.persist(path).map_err(|e| e.error)?;
        } else {
            tmp.persist_noclobber(path).map_err(|e| e.error)?;
        }
        Ok(())
    }
    pub fn effective(self, available: Capabilities, sensitive: bool) -> (u8, bool) {
        if !self.glass || sensitive || !available.alpha {
            return (100, false);
        }
        (
            self.opacity.clamp(20, 100),
            self.opacity < 100 && self.blur && available.blur,
        )
    }
    pub fn toolbar(&mut self, ui: &mut Ui, available: Capabilities, sensitive: bool) {
        let (rect, response) = ui.allocate_exact_size(vec2(39., 36.), Sense::click());
        let id = Popup::default_response_id(&response);
        let opened = Popup::is_id_open(ui.ctx(), id);
        let accent = accent(ui);
        let hover = ui.ctx().animate_bool(
            response.id.with("hover"),
            opened || response.hovered() || response.has_focus(),
        );
        let base = ui.visuals().widgets.inactive.weak_bg_fill;
        ui.painter().rect(
            rect,
            9.,
            base.lerp_to_gamma(ui.visuals().widgets.hovered.weak_bg_fill, hover),
            Stroke::new(
                1_f32,
                if opened || response.has_focus() {
                    accent
                } else {
                    edge(ui)
                },
            ),
            StrokeKind::Inside,
        );
        let tint = ui.visuals().text_color().lerp_to_gamma(accent, hover);
        let p = ui.painter();
        let c = rect.center();
        p.circle_stroke(c, 9., Stroke::new(1.6_f32, tint));
        p.with_clip_rect(rect.with_max_x(c.x))
            .circle_filled(c, 8., tint);
        for (x, y) in [(3., -4.), (3., 0.), (3., 4.), (6., -2.), (6., 2.)] {
            p.circle_filled(c + vec2(x, y), 0.9, tint);
        }
        response
            .widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, "Background opacity"));
        let response = response
            .on_hover_cursor(CursorIcon::PointingHand)
            .on_hover_text("Background opacity");
        if sensitive || !ui.input(|i| i.focused) {
            if opened {
                Popup::close_id(ui.ctx(), id)
            }
            if response.clicked() && sensitive {
                response.show_tooltip_text("Fully opaque during sensitive actions.");
            }
            return;
        }
        Popup::from_toggle_button_response(&response)
            .align(RectAlign::BOTTOM_END)
            .gap(9.)
            .width(282.)
            .layout(Layout::top_down(Align::Min))
            .frame(
                Frame::new()
                    .fill(if self.dark {
                        Color32::from_rgb(34, 35, 42)
                    } else {
                        Color32::WHITE
                    })
                    .inner_margin(18)
                    .corner_radius(15.)
                    .shadow(shadow())
                    .stroke(Stroke::new(1_f32, edge(ui))),
            )
            .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
            .show(|ui| {
                ui.set_width(270.);
                ui.spacing_mut().item_spacing.y = 10.;
                ui.label(heading("Glass appearance", 18.));
                ui.separator();
                toggle(ui, "Glass Mode", &mut self.glass, true);
                ui.horizontal(|ui| {
                    ui.label("Background opacity");
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(heading(&format!("{}%", self.opacity), 16.).color(accent));
                    });
                });
                ui.spacing_mut().slider_width = 270.;
                ui.visuals_mut().selection.bg_fill = CRIMSON;
                let slider = ui.add_enabled(
                    self.glass,
                    Slider::new(&mut self.opacity, 20..=100)
                        .show_value(false)
                        .trailing_fill(true)
                        .step_by(1.0),
                );
                slider.widget_info(|| {
                    WidgetInfo::slider(
                        ui.is_enabled() && self.glass,
                        self.opacity as f64,
                        "Background opacity",
                    )
                });
                ui.horizontal(|ui| {
                    ui.small("20%");
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.small("100%");
                    });
                });
                ui.separator();
                let mut blur = available.blur && self.blur;
                if toggle(
                    ui,
                    "Background blur",
                    &mut blur,
                    self.glass && available.blur,
                ) {
                    self.blur = blur
                }
                if !available.alpha {
                    ui.small("Opaque fallback • desktop transparency unavailable.");
                } else if !available.blur {
                    ui.small("Blur unavailable on this desktop.");
                }
                ui.add_space(2.);
                if ui
                    .add_sized([270., 35.], Button::new("Reset to default"))
                    .clicked()
                {
                    *self = Self {
                        dark: self.dark,
                        ..Self::default()
                    };
                }
            });
    }
}
fn toggle(ui: &mut Ui, label: &str, on: &mut bool, enabled: bool) -> bool {
    let (rect, mut response) = ui.allocate_exact_size(
        vec2(ui.available_width(), 28.),
        if enabled {
            Sense::click()
        } else {
            Sense::hover()
        },
    );
    if response.clicked() {
        *on = !*on;
        response.mark_changed()
    }
    response.widget_info(|| WidgetInfo::selected(WidgetType::Checkbox, enabled, *on, label));
    if enabled && response.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand)
    }
    let t = ui.ctx().animate_bool(response.id, *on);
    let p = ui.painter();
    let color = if enabled {
        ui.visuals().text_color()
    } else {
        muted(ui)
    };
    p.text(
        rect.left_center(),
        Align2::LEFT_CENTER,
        label,
        FontId::proportional(15.),
        color,
    );
    let track = Rect::from_center_size(rect.right_center() - vec2(21., 0.), vec2(42., 23.));
    let off = if ui.visuals().dark_mode {
        Color32::from_rgb(78, 80, 91)
    } else {
        Color32::from_rgb(120, 122, 134)
    };
    p.rect_filled(track, 12., off.lerp_to_gamma(CRIMSON, t));
    p.circle_filled(
        track.left_center() + vec2(11.5 + t * 19., 0.),
        8.3,
        Color32::WHITE,
    );
    if response.has_focus() {
        p.rect_stroke(
            track.expand(2.),
            13.,
            Stroke::new(1.5_f32, accent(ui)),
            StrokeKind::Outside,
        );
    }
    response.changed()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fallback_and_sensitive_override_all_preferences() {
        let mut prefs = Appearance::default();
        assert_eq!(prefs.opacity, 85);
        let full = Capabilities {
            alpha: true,
            blur: true,
        };
        for opacity in 20..=100 {
            prefs.opacity = opacity;
            prefs.blur = true;
            assert_eq!(prefs.effective(full, false), (opacity, opacity < 100));
            assert_eq!(prefs.effective(full, true), (100, false));
            assert_eq!(
                prefs.effective(Capabilities::default(), false),
                (100, false)
            );
            assert_eq!(
                prefs.effective(
                    Capabilities {
                        alpha: true,
                        blur: false
                    },
                    false
                ),
                (opacity, false)
            );
        }
        prefs.opacity = 20;
        prefs.glass = false;
        assert_eq!(prefs.effective(full, false), (100, false));
    }
    #[test]
    fn save_reload_and_reject_invalid_files() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("appearance.json");
        assert_eq!(Appearance::load(&path), Appearance::default());
        let a = Appearance {
            opacity: 30,
            glass: true,
            blur: true,
            dark: false,
        };
        a.save(&path).unwrap();
        assert_eq!(Appearance::load(&path), a);
        for bad in [0, 19, 101, 255] {
            let data = serde_json::to_vec(&Appearance { opacity: bad, ..a }).unwrap();
            std::fs::write(&path, &data).unwrap();
            assert!(a.save(&path).is_err());
            assert_eq!(std::fs::read(&path).unwrap(), data);
            assert_eq!(Appearance::load(&path), Appearance::default());
        }
        std::fs::write(&path, [0; 1025]).unwrap();
        assert!(a.save(&path).is_err());
        std::fs::write(&path, b"broken").unwrap();
        assert!(a.save(&path).is_err());
        assert_eq!(Appearance::load(&path), Appearance::default());
        #[cfg(unix)]
        {
            let link = dir.path().join("link");
            std::os::unix::fs::symlink(&path, &link).unwrap();
            assert!(a.save(&link).is_err());
            assert_eq!(std::fs::read(&path).unwrap(), b"broken");
        }
    }
}
