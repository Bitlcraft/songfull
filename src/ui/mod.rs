//! Theme and shared widgets.

pub mod duel;
pub mod home;
pub mod library;
pub mod minigames;
pub mod party;
pub mod play;
pub mod profile;
pub mod setup;

use egui::{Color32, CornerRadius, FontId, Pos2, Rect, Response, RichText, Sense, Stroke, Ui, Vec2};

use crate::game::Attempt;
use crate::images::{uri, Images};

pub const BG: Color32 = Color32::from_rgb(10, 13, 19);
pub const PANEL: Color32 = Color32::from_rgb(17, 21, 31);
pub const CARD: Color32 = Color32::from_rgb(23, 29, 43);
pub const CARD_HI: Color32 = Color32::from_rgb(32, 40, 58);
pub const ACCENT: Color32 = Color32::from_rgb(124, 92, 255);
pub const ACCENT2: Color32 = Color32::from_rgb(255, 77, 141);
pub const GOOD: Color32 = Color32::from_rgb(46, 204, 113);
pub const BAD: Color32 = Color32::from_rgb(235, 77, 75);
pub const WARN: Color32 = Color32::from_rgb(255, 184, 0);
pub const DIM: Color32 = Color32::from_rgb(140, 148, 170);
pub const TEXT: Color32 = Color32::from_rgb(235, 238, 245);

pub fn setup_style(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    #[cfg(windows)]
    {
        let dir = std::path::Path::new("C:\\Windows\\Fonts");
        let mut add = |name: &str, file: &str, first: bool| {
            if let Ok(bytes) = std::fs::read(dir.join(file)) {
                fonts.font_data.insert(name.to_owned(), std::sync::Arc::new(egui::FontData::from_owned(bytes)));
                let fam = fonts.families.entry(egui::FontFamily::Proportional).or_default();
                if first {
                    fam.insert(0, name.to_owned());
                } else {
                    fam.push(name.to_owned());
                }
            }
        };
        add("segoe", "segoeui.ttf", true);
        add("segoe_sym", "seguisym.ttf", false);
        add("segoe_emoji", "seguiemj.ttf", false);
    }
    ctx.set_fonts(fonts);

    let mut style = (*ctx.style()).clone();
    style.text_styles = [
        (egui::TextStyle::Heading, FontId::proportional(26.0)),
        (egui::TextStyle::Body, FontId::proportional(15.5)),
        (egui::TextStyle::Button, FontId::proportional(15.5)),
        (egui::TextStyle::Small, FontId::proportional(12.5)),
        (egui::TextStyle::Monospace, FontId::monospace(14.0)),
    ]
    .into();
    style.spacing.item_spacing = Vec2::new(8.0, 8.0);
    style.spacing.button_padding = Vec2::new(14.0, 7.0);
    style.spacing.interact_size.y = 30.0;
    let v = &mut style.visuals;
    *v = egui::Visuals::dark();
    v.panel_fill = BG;
    v.window_fill = PANEL;
    v.extreme_bg_color = Color32::from_rgb(14, 18, 27);
    v.faint_bg_color = CARD;
    v.override_text_color = Some(TEXT);
    v.hyperlink_color = ACCENT;
    v.selection.bg_fill = ACCENT.linear_multiply(0.6);
    v.selection.stroke = Stroke::new(1.0_f32, ACCENT);
    let r = CornerRadius::same(10);
    v.widgets.noninteractive.bg_fill = CARD;
    v.widgets.noninteractive.corner_radius = r;
    v.widgets.inactive.bg_fill = CARD_HI;
    v.widgets.inactive.weak_bg_fill = CARD_HI;
    v.widgets.inactive.corner_radius = r;
    v.widgets.inactive.bg_stroke = Stroke::NONE;
    v.widgets.hovered.bg_fill = Color32::from_rgb(48, 58, 84);
    v.widgets.hovered.weak_bg_fill = Color32::from_rgb(48, 58, 84);
    v.widgets.hovered.corner_radius = r;
    v.widgets.active.bg_fill = ACCENT;
    v.widgets.active.weak_bg_fill = ACCENT;
    v.widgets.active.corner_radius = r;
    v.window_corner_radius = CornerRadius::same(14);
    ctx.set_style(style);
}

pub fn card<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    egui::Frame::default()
        .fill(CARD)
        .corner_radius(CornerRadius::same(14))
        .inner_margin(egui::Margin::same(16))
        .show(ui, add)
        .inner
}

pub fn accent_button(ui: &mut Ui, text: &str, color: Color32) -> Response {
    ui.add(
        egui::Button::new(RichText::new(text).strong().color(Color32::WHITE).size(16.0))
            .fill(color)
            .corner_radius(CornerRadius::same(12))
            .min_size(Vec2::new(140.0, 40.0)),
    )
}

pub fn pill(ui: &mut Ui, text: &str, color: Color32) {
    egui::Frame::default()
        .fill(color.linear_multiply(0.18))
        .corner_radius(CornerRadius::same(20))
        .inner_margin(egui::Margin::symmetric(8, 2))
        .show(ui, |ui| ui.label(RichText::new(text).size(11.5).color(color).strong()));
}

pub fn title(ui: &mut Ui, text: &str) {
    ui.label(RichText::new(text).size(28.0).strong());
}

pub fn subtle(ui: &mut Ui, text: &str) {
    ui.label(RichText::new(text).color(DIM));
}

/// Clickable mode tile.
pub fn mode_card(ui: &mut Ui, icon: &str, name: &str, desc: &str, color: Color32, size: Vec2) -> Response {
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let p = ui.painter();
    let hovered = resp.hovered();
    p.rect_filled(rect, CornerRadius::same(16), if hovered { CARD_HI } else { CARD });
    // accent glow strip
    let strip = Rect::from_min_size(rect.min, Vec2::new(5.0, rect.height()));
    p.rect_filled(strip.shrink2(Vec2::new(0.0, 14.0)), CornerRadius::same(3), color);
    p.text(rect.min + Vec2::new(20.0, 16.0), egui::Align2::LEFT_TOP, icon, FontId::proportional(28.0), color);
    p.text(rect.min + Vec2::new(64.0, 16.0), egui::Align2::LEFT_TOP, name, FontId::proportional(18.0), TEXT);
    let galley = p.layout(desc.to_string(), FontId::proportional(13.0), DIM, rect.width() - 84.0);
    p.galley(rect.min + Vec2::new(64.0, 42.0), galley, DIM);
    if hovered {
        p.rect_stroke(rect, CornerRadius::same(16), Stroke::new(1.5_f32, color.linear_multiply(0.8)), egui::StrokeKind::Inside);
    }
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Cover image or a deterministic gradient placeholder.
pub fn cover(ui: &mut Ui, images: &mut Images, key: Option<&str>, size: f32, seed: &str) -> Response {
    if let Some(k) = key {
        if let Some(bytes) = images.get(k) {
            return ui.add(
                egui::Image::from_bytes(uri(k), bytes)
                    .fit_to_exact_size(Vec2::splat(size))
                    .maintain_aspect_ratio(false)
                    .corner_radius(CornerRadius::same((size / 10.0).min(14.0) as u8)),
            );
        }
    }
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(size), Sense::click());
    let h = crate::util::hash_str(seed);
    let c1 = Color32::from_rgb(60 + (h & 0x7f) as u8, 40 + ((h >> 8) & 0x5f) as u8, 120 + ((h >> 16) & 0x7f) as u8);
    ui.painter().rect_filled(rect, CornerRadius::same((size / 10.0).min(14.0) as u8), c1);
    ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, "♪", FontId::proportional(size * 0.45), Color32::from_white_alpha(170));
    resp
}

/// Heardle-style progress bar: segments up to the unlocked stage, playhead.
pub fn stage_bar(ui: &mut Ui, stages: &[f32; 6], unlocked: usize, playing: Option<f32>, width: f32) {
    let total = stages[5];
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 14.0), Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, CornerRadius::same(7), Color32::from_rgb(30, 36, 52));
    let unl = stages[unlocked.min(5)] / total;
    let ur = Rect::from_min_size(rect.min, Vec2::new(rect.width() * unl, rect.height()));
    p.rect_filled(ur, CornerRadius::same(7), ACCENT.linear_multiply(0.45));
    if let Some(t) = playing {
        let pr = Rect::from_min_size(rect.min, Vec2::new(rect.width() * (t / total).min(1.0), rect.height()));
        p.rect_filled(pr, CornerRadius::same(7), ACCENT2);
    }
    for s in &stages[..5] {
        let x = rect.min.x + rect.width() * s / total;
        p.line_segment([Pos2::new(x, rect.min.y), Pos2::new(x, rect.max.y)], Stroke::new(2.0_f32, BG));
    }
}

/// Round play button. Returns clicked.
pub fn play_button(ui: &mut Ui, playing: bool, loading: bool, size: f32) -> bool {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(size), Sense::click());
    let p = ui.painter();
    let c = rect.center();
    let col = if resp.hovered() { ACCENT2 } else { ACCENT };
    p.circle_filled(c, size / 2.0, col);
    if loading {
        let t = ui.input(|i| i.time) as f32;
        for k in 0..8 {
            let a = t * 4.0 + k as f32 * std::f32::consts::TAU / 8.0;
            let pos = c + Vec2::new(a.cos(), a.sin()) * size * 0.25;
            p.circle_filled(pos, size * 0.04, Color32::from_white_alpha(60 + k * 24));
        }
        ui.ctx().request_repaint();
    } else if playing {
        let s = size * 0.16;
        p.rect_filled(Rect::from_center_size(c, Vec2::splat(s * 2.0)), CornerRadius::same(3), Color32::WHITE);
    } else {
        let s = size * 0.2;
        let pts = vec![c + Vec2::new(-s * 0.7, -s), c + Vec2::new(s * 1.1, 0.0), c + Vec2::new(-s * 0.7, s)];
        p.add(egui::Shape::convex_polygon(pts, Color32::WHITE, Stroke::NONE));
    }
    resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() && !loading
}

pub fn attempts_list(ui: &mut Ui, attempts: &[Attempt], width: f32) {
    for i in 0..6 {
        let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 30.0), Sense::hover());
        let p = ui.painter();
        let (txt, col) = match attempts.get(i) {
            Some(Attempt::Skip) => (format!("⏭  {}", crate::i18n::tr("Skipped", "Пропуск")), DIM),
            Some(Attempt::Wrong(s)) => (format!("✗  {s}"), BAD),
            Some(Attempt::Correct(s)) => (format!("✓  {s}"), GOOD),
            None => (String::new(), DIM),
        };
        p.rect_filled(rect, CornerRadius::same(8), if attempts.get(i).is_some() { col.linear_multiply(0.12) } else { Color32::from_rgb(20, 25, 37) });
        p.rect_stroke(rect, CornerRadius::same(8), Stroke::new(1.0_f32, col.linear_multiply(0.3)), egui::StrokeKind::Inside);
        let galley = p.layout_no_wrap(txt, FontId::proportional(14.0), col);
        let clip = rect.shrink(4.0);
        p.with_clip_rect(clip).galley(Pos2::new(rect.min.x + 12.0, rect.center().y - galley.size().y / 2.0), galley, col);
    }
}

/// Fixed-width centered column.
pub fn centered<R>(ui: &mut Ui, width: f32, add: impl FnOnce(&mut Ui) -> R) -> R {
    let w = width.min(ui.available_width());
    let pad = ((ui.available_width() - w) / 2.0).max(0.0);
    ui.horizontal(|ui| {
        ui.add_space(pad);
        ui.vertical(|ui| {
            ui.set_width(w);
            add(ui)
        })
        .inner
    })
    .inner
}

pub fn back_button(ui: &mut Ui) -> bool {
    ui.add(egui::Button::new(RichText::new(format!("← {}", crate::i18n::tr("Back", "Назад"))).color(DIM)).frame(false))
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .clicked()
}

pub fn stat(ui: &mut Ui, value: &str, label: &str, color: Color32) {
    ui.vertical(|ui| {
        ui.label(RichText::new(value).size(24.0).strong().color(color));
        ui.label(RichText::new(label).size(12.0).color(DIM));
    });
}
