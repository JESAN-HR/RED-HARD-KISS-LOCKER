//! Local fonts and vector glyphs. Text and controls are painted at full strength.
use eframe::egui::*;
pub const CRIMSON: Color32 = Color32::from_rgb(202, 29, 62);
pub const PAPER: Color32 = Color32::from_rgb(248, 247, 245);
pub const INK: Color32 = Color32::from_rgb(22, 23, 29);
const ROSE: Color32 = Color32::from_rgb(255, 88, 114);
fn bold() -> FontFamily {
    FontFamily::Name("Lato bold".into())
}
pub fn heading(text: &str, size: f32) -> RichText {
    RichText::new(text.to_owned()).font(FontId::new(size, bold()))
}
pub fn fonts(ctx: &Context) {
    let mut defs = FontDefinitions::default();
    for (name, data) in [
        (
            "regular",
            include_bytes!("../assets/Lato-Regular.ttf").as_slice(),
        ),
        ("bold", include_bytes!("../assets/Lato-Bold.ttf").as_slice()),
    ] {
        defs.font_data
            .insert(name.into(), FontData::from_static(data).into());
    }
    let fallback = defs.families.get_mut(&FontFamily::Proportional).unwrap();
    fallback.insert(0, "regular".into());
    let mut headers = fallback.clone();
    headers.insert(0, "bold".into());
    defs.families.insert(bold(), headers);
    ctx.set_fonts(defs);
}
pub fn muted(ui: &Ui) -> Color32 {
    if ui.visuals().dark_mode {
        Color32::from_rgb(182, 184, 197)
    } else {
        Color32::from_rgb(76, 79, 93)
    }
}
pub fn accent(ui: &Ui) -> Color32 {
    if ui.visuals().dark_mode {
        ROSE
    } else {
        Color32::from_rgb(167, 15, 48)
    }
}
pub fn edge(ui: &Ui) -> Color32 {
    if ui.visuals().dark_mode {
        Color32::from_white_alpha(36)
    } else {
        Color32::from_black_alpha(36)
    }
}
pub fn shadow() -> Shadow {
    Shadow {
        offset: [0, 7],
        blur: 22,
        spread: 0,
        color: Color32::from_black_alpha(56),
    }
}
pub fn style(ctx: &Context, dark: bool) {
    ctx.set_visuals(if dark {
        Visuals::dark()
    } else {
        Visuals::light()
    });
    ctx.style_mut(|s| {
        s.animation_time = 0.14;
        s.spacing.item_spacing = vec2(10., 11.);
        s.spacing.button_padding = vec2(14., 9.);
        s.text_styles
            .insert(TextStyle::Body, FontId::proportional(16.));
        s.text_styles
            .insert(TextStyle::Small, FontId::proportional(13.));
        s.text_styles
            .insert(TextStyle::Button, FontId::new(15., bold()));
        s.text_styles
            .insert(TextStyle::Heading, FontId::new(22., bold()));
        let v = &mut s.visuals;
        v.override_text_color = Some(if dark { PAPER } else { INK });
        v.selection.bg_fill = if dark {
            CRIMSON
        } else {
            Color32::from_rgb(248, 196, 205)
        };
        v.selection.stroke = Stroke::new(1.5_f32, if dark { ROSE } else { CRIMSON });
        v.text_cursor.stroke.color = if dark { ROSE } else { CRIMSON };
        v.extreme_bg_color = if dark {
            Color32::from_rgb(16, 17, 22)
        } else {
            Color32::WHITE
        };
        v.widgets.noninteractive.bg_stroke = Stroke::new(
            1_f32,
            if dark {
                Color32::from_white_alpha(30)
            } else {
                Color32::from_black_alpha(27)
            },
        );
        for (state, shade, light) in [
            (&mut v.widgets.inactive, 48, 231),
            (&mut v.widgets.hovered, 65, 217),
            (&mut v.widgets.active, 78, 204),
        ] {
            state.corner_radius = CornerRadius::same(8);
            let color = if dark {
                Color32::from_rgb(shade, shade + 1, shade + 9)
            } else {
                Color32::from_rgb(light, light, light + 4)
            };
            state.bg_fill = color;
            state.weak_bg_fill = color;
            state.bg_stroke = Stroke::new(
                1_f32,
                if dark {
                    Color32::from_white_alpha(38)
                } else {
                    Color32::from_black_alpha(32)
                },
            );
            state.expansion = 0.;
        }
    });
}
pub fn primary(ui: &mut Ui, label: &str) -> bool {
    let id = ui.next_auto_id();
    let t = ui.ctx().animate_bool(
        id.with("hot"),
        ui.ctx()
            .read_response(id)
            .is_some_and(|r| r.hovered() || r.has_focus()),
    );
    ui.add(
        Button::new(heading(label, 15.).color(Color32::WHITE))
            .fill(CRIMSON.lerp_to_gamma(Color32::from_rgb(225, 40, 74), t))
            .stroke(Stroke::new(1_f32, Color32::from_white_alpha(32)))
            .corner_radius(8.),
    )
    .on_hover_cursor(CursorIcon::PointingHand)
    .clicked()
}
pub fn card(ui: &mut Ui, content: impl FnOnce(&mut Ui)) {
    ui.add_space(8.);
    let fill = if ui.visuals().dark_mode {
        Color32::from_rgba_unmultiplied(37, 38, 46, 230)
    } else {
        Color32::from_white_alpha(240)
    };
    Frame::new()
        .fill(fill)
        .stroke(Stroke::new(1_f32, edge(ui)))
        .shadow(shadow())
        .corner_radius(15.)
        .inner_margin(20)
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            content(ui)
        });
}
// A contrast backing only behind copy exposed to arbitrary desktop colors.
pub fn readable(ui: &mut Ui, content: impl FnOnce(&mut Ui)) {
    let slot = ui.painter().add(Shape::Noop);
    let rect = ui.scope(content).response.rect;
    let alpha = ui
        .ctx()
        .data(|d| d.get_temp::<u8>(Id::new("contrast")))
        .unwrap_or(0);
    if alpha > 0 {
        let color = if ui.visuals().dark_mode { INK } else { PAPER };
        ui.painter().set(
            slot,
            Shape::rect_filled(
                rect.expand2(vec2(11., 5.)),
                9.,
                color.gamma_multiply(alpha as f32 / 255.),
            ),
        );
    }
}
pub fn intro(ui: &mut Ui, title: &str, body: &str) {
    readable(ui, |ui| {
        ui.label(heading(title, 19.));
        ui.label(RichText::new(body).color(muted(ui)));
    });
    ui.add_space(12.);
}
pub fn empty(ui: &mut Ui, title: &str, detail: &str) {
    card(ui, |ui| {
        ui.label(heading(title, 17.));
        ui.label(detail);
    });
}

pub fn lock_glyph(p: &Painter, c: Pos2, scale: f32, color: Color32) {
    let ring = (0..=16)
        .map(|i| {
            let a = std::f32::consts::PI * (1. + i as f32 / 16.);
            c + vec2(a.cos() * 5., -2. + a.sin() * 6.) * scale
        })
        .collect();
    p.add(Shape::line(ring, Stroke::new(1.8 * scale, color)));
    p.rect_filled(
        Rect::from_center_size(c + vec2(0., 3.) * scale, vec2(15., 11.) * scale),
        2.5 * scale,
        color,
    );
    p.circle_filled(c + vec2(0., 2.3) * scale, 1.45 * scale, INK);
    p.line_segment(
        [c + vec2(0., 2.3) * scale, c + vec2(0., 5.4) * scale],
        Stroke::new(1.5 * scale, INK),
    );
}

pub fn brand(ui: &mut Ui) {
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 99.), Sense::hover());
    let p = ui.painter();
    let a = r.min;
    let bg = Rect::from_min_size(a, vec2(42., 42.));
    p.rect_filled(bg, 13., CRIMSON);
    p.rect_stroke(
        bg,
        13.,
        Stroke::new(1_f32, Color32::from_white_alpha(55)),
        StrokeKind::Inside,
    );
    lock_glyph(p, bg.center(), 1.35, PAPER);
    p.text(
        a + vec2(0., 55.),
        Align2::LEFT_TOP,
        "RED-HARD-KISS",
        FontId::new(18., bold()),
        PAPER,
    );
    p.text(
        a + vec2(0., 77.),
        Align2::LEFT_TOP,
        "L O C K E R",
        FontId::new(13., bold()),
        ROSE,
    );
}
pub fn nav(ui: &mut Ui, i: usize, label: &str, selected: bool, compact: bool) -> bool {
    let width = if compact {
        [126., 80., 103., 95.][i]
    } else {
        ui.available_width()
    };
    let (r, response) = ui.allocate_exact_size(vec2(width, 39.), Sense::click());
    response
        .widget_info(|| WidgetInfo::selected(WidgetType::SelectableLabel, true, selected, label));
    let hover = ui.ctx().animate_bool(
        response.id.with("nav"),
        response.hovered() || response.has_focus(),
    );
    let p = ui.painter();
    let base = if selected {
        CRIMSON
    } else {
        Color32::from_rgb(28, 29, 36)
    };
    let to = if selected {
        Color32::from_rgb(221, 35, 69)
    } else {
        Color32::from_rgb(51, 51, 62)
    };
    p.rect_filled(r, 9., base.lerp_to_gamma(to, hover));
    if response.has_focus() {
        p.rect_stroke(r, 9., Stroke::new(1_f32, PAPER), StrokeKind::Outside);
    }
    let tint = if selected {
        Color32::WHITE
    } else {
        Color32::from_rgb(217, 217, 226)
    };
    let c = r.left_center() + vec2(if compact { 17. } else { 23. }, 0.);
    let s = Stroke::new(1.6_f32, tint);
    match i {
        0 => {
            for x in [-5., 5.] {
                for y in [-5., 5.] {
                    p.rect_stroke(
                        Rect::from_center_size(c + vec2(x, y), Vec2::splat(7.)),
                        2.,
                        s,
                        StrokeKind::Inside,
                    );
                }
            }
        }
        1 => {
            p.rect_stroke(
                Rect::from_center_size(c, Vec2::splat(18.)),
                4.,
                s,
                StrokeKind::Inside,
            );
            p.circle_stroke(c, 3.3, s);
            p.line_segment([c + vec2(2., -2.), c + vec2(5., -5.)], s);
        }
        2 => {
            p.circle_stroke(c + vec2(3.5, -3.), 5., s);
            p.add(Shape::line(
                vec![
                    c + vec2(0., 0.),
                    c + vec2(-8., 8.),
                    c + vec2(-4., 8.),
                    c + vec2(-4., 5.),
                    c + vec2(-1., 5.),
                ],
                s,
            ));
        }
        _ => {
            for (dy, dx) in [(-6., -3.), (0., 4.), (6., -2.)] {
                p.line_segment([c + vec2(-8., dy), c + vec2(8., dy)], s);
                p.circle_filled(c + vec2(dx, dy), 2.6, tint);
            }
        }
    }
    p.text(
        c + vec2(if compact { 15. } else { 21. }, 0.),
        Align2::LEFT_CENTER,
        label,
        FontId::new(if compact { 14. } else { 15. }, bold()),
        tint,
    );
    response.on_hover_cursor(CursorIcon::PointingHand).clicked()
}

// Decorative vault seal in the onboarding card. Vector artwork only.
pub fn seal(p: &Painter, c: Pos2, dark: bool) {
    let rim = if dark { ROSE } else { CRIMSON };
    for (radius, weight) in [(68., 0.12), (56., 0.23), (44., 0.4)] {
        p.circle_stroke(c, radius, Stroke::new(1_f32, rim.gamma_multiply(weight)));
    }
    for (a, r) in [(0.6_f32, 56.), (-0.55, 68.), (-2.52, 56.), (2.45, 68.)] {
        let point = c + Vec2::angled(a) * r;
        p.circle_filled(point, 5., rim.gamma_multiply(0.17));
        p.circle_filled(point, 2.1, rim);
    }
    let shape = |scale: f32| {
        [
            (0., -37.),
            (30., -24.),
            (28., 4.),
            (22., 17.),
            (13., 28.),
            (0., 37.),
            (-13., 28.),
            (-22., 17.),
            (-28., 4.),
            (-30., -24.),
        ]
        .map(|(x, y)| c + vec2(x, y) * scale)
        .to_vec()
    };
    p.add(Shape::convex_polygon(
        shape(1.08),
        rim.gamma_multiply(0.12),
        Stroke::new(1_f32, rim.gamma_multiply(0.6)),
    ));
    p.add(Shape::convex_polygon(
        shape(0.95),
        CRIMSON,
        Stroke::new(1.3_f32, ROSE),
    ));
    lock_glyph(p, c - vec2(0., 1.), 1.65, PAPER);
}
