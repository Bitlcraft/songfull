//! Theme and shared widgets — cohesive "midnight studio" design system for egui 0.31.

pub mod duel;
pub mod home;
pub mod library;
pub mod minigames;
pub mod party;
pub mod play;
pub mod profile;
pub mod setup;

use egui::{Align2, Color32, CornerRadius, FontId, Pos2, Rect, Response, RichText, Sense, Shadow, Stroke, Ui, Vec2};

use crate::game::Attempt;
use crate::images::{uri, Images};

pub const BG: Color32 = Color32::from_rgb(9, 11, 18);
pub const PANEL: Color32 = Color32::from_rgb(14, 17, 27);
pub const CARD: Color32 = Color32::from_rgb(20, 25, 38);
pub const CARD_HI: Color32 = Color32::from_rgb(28, 35, 53);
pub const BORDER: Color32 = Color32::from_rgba_premultiplied(40, 46, 66, 255);
pub const BORDER_HI: Color32 = Color32::from_rgba_premultiplied(70, 82, 114, 255);

pub const ACCENT: Color32 = Color32::from_rgb(124, 92, 255);
pub const ACCENT2: Color32 = Color32::from_rgb(244, 63, 134);
pub const GOOD: Color32 = Color32::from_rgb(34, 211, 138);
pub const BAD: Color32 = Color32::from_rgb(244, 75, 92);
pub const WARN: Color32 = Color32::from_rgb(251, 191, 36);
pub const DIM: Color32 = Color32::from_rgb(138, 148, 173);
pub const TEXT: Color32 = Color32::from_rgb(241, 245, 252);

/// Translucent version of a color without muddying its RGB channels.
pub fn alpha(c: Color32, a: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), a)
}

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
        (egui::TextStyle::Heading, FontId::proportional(25.0)),
        (egui::TextStyle::Body, FontId::proportional(14.5)),
        (egui::TextStyle::Button, FontId::proportional(14.5)),
        (egui::TextStyle::Small, FontId::proportional(12.5)),
        (egui::TextStyle::Monospace, FontId::monospace(13.5)),
    ]
    .into();
    style.spacing.item_spacing = Vec2::new(10.0, 10.0);
    style.spacing.button_padding = Vec2::new(14.0, 8.0);
    style.spacing.interact_size.y = 34.0;
    style.spacing.slider_width = 200.0;

    let v = &mut style.visuals;
    *v = egui::Visuals::dark();
    v.panel_fill = BG;
    v.window_fill = PANEL;
    v.extreme_bg_color = Color32::from_rgb(13, 16, 26);
    v.faint_bg_color = CARD;
    v.override_text_color = Some(TEXT);
    v.hyperlink_color = ACCENT;
    v.selection.bg_fill = alpha(ACCENT, 140);
    v.selection.stroke = Stroke::new(1.0_f32, ACCENT);
    let r = CornerRadius::same(10);
    v.widgets.noninteractive.bg_fill = CARD;
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, BORDER);
    v.widgets.noninteractive.corner_radius = r;
    v.widgets.inactive.bg_fill = CARD_HI;
    v.widgets.inactive.weak_bg_fill = CARD_HI;
    v.widgets.inactive.corner_radius = r;
    v.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, BORDER);
    v.widgets.hovered.bg_fill = Color32::from_rgb(38, 46, 68);
    v.widgets.hovered.weak_bg_fill = Color32::from_rgb(38, 46, 68);
    v.widgets.hovered.corner_radius = r;
    v.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, BORDER_HI);
    v.widgets.active.bg_fill = ACCENT;
    v.widgets.active.weak_bg_fill = ACCENT;
    v.widgets.active.corner_radius = r;
    v.widgets.active.bg_stroke = Stroke::new(1.0_f32, ACCENT);
    v.window_corner_radius = CornerRadius::same(14);
    ctx.set_style(style);
}

/// Full-width elevated card with subtle hairline border and soft drop shadow.
pub fn card<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    card_min_h(ui, 0.0, add)
}

pub fn card_min_h<R>(ui: &mut Ui, min_h: f32, add: impl FnOnce(&mut Ui) -> R) -> R {
    egui::Frame::default()
        .fill(CARD)
        .stroke(Stroke::new(1.0_f32, BORDER))
        .corner_radius(CornerRadius::same(16))
        .inner_margin(egui::Margin::same(18))
        .shadow(Shadow {
            offset: [0, 4],
            blur: 14,
            spread: 0,
            color: Color32::from_black_alpha(65),
        })
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            if min_h > 0.0 {
                ui.set_min_height(min_h);
            }
            add(ui)
        })
        .inner
}

pub fn accent_button(ui: &mut Ui, text: &str, color: Color32) -> Response {
    ui.add(
        egui::Button::new(RichText::new(text).strong().color(Color32::WHITE).size(14.5))
            .fill(color)
            .stroke(Stroke::new(1.0_f32, alpha(Color32::WHITE, 35)))
            .corner_radius(CornerRadius::same(11))
            .min_size(Vec2::new(116.0, 38.0)),
    )
    .on_hover_cursor(egui::CursorIcon::PointingHand)
}

pub fn secondary_button(ui: &mut Ui, text: &str) -> Response {
    ui.add(
        egui::Button::new(RichText::new(text).size(14.0).color(TEXT))
            .fill(CARD_HI)
            .stroke(Stroke::new(1.0_f32, BORDER))
            .corner_radius(CornerRadius::same(11))
            .min_size(Vec2::new(0.0, 38.0)),
    )
    .on_hover_cursor(egui::CursorIcon::PointingHand)
}

pub fn pill(ui: &mut Ui, text: &str, color: Color32) {
    egui::Frame::default()
        .fill(alpha(color, 34))
        .stroke(Stroke::new(1.0_f32, alpha(color, 75)))
        .corner_radius(CornerRadius::same(20))
        .inner_margin(egui::Margin::symmetric(9, 3))
        .show(ui, |ui| ui.label(RichText::new(text).size(11.5).color(color).strong()));
}

pub fn title(ui: &mut Ui, text: &str) {
    ui.label(RichText::new(text).size(26.0).strong());
}

pub fn section_label(ui: &mut Ui, text: &str) {
    ui.label(RichText::new(text).size(13.0).color(DIM).strong());
}

pub fn subtle(ui: &mut Ui, text: &str) {
    ui.label(RichText::new(text).size(13.5).color(DIM));
}

/// Computes responsive column count & exact item width so grids never overflow or leave ragged right edges.
pub fn grid_metrics(avail: f32, min_col_w: f32, max_cols: usize, gap: f32) -> (usize, f32) {
    let cols = ((avail + gap) / (min_col_w + gap)).floor().clamp(1.0, max_cols as f32) as usize;
    let item_w = ((avail - gap * (cols.saturating_sub(1)) as f32) / cols as f32).floor();
    (cols, item_w.max(110.0))
}

/// Clickable mode tile with icon badge, clipped title/desc, subtle resting border and hover glow.
pub fn mode_card(ui: &mut Ui, icon: &str, name: &str, desc: &str, color: Color32, size: Vec2) -> Response {
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let p = ui.painter();
    let hovered = resp.hovered();
    let r = CornerRadius::same(16);

    p.rect_filled(rect, r, if hovered { CARD_HI } else { CARD });

    // Subtle colored ambient corner glow
    let clip_p = p.with_clip_rect(rect);
    clip_p.circle_filled(
        rect.min + Vec2::new(34.0, 34.0),
        if hovered { 64.0 } else { 48.0 },
        alpha(color, if hovered { 28 } else { 14 }),
    );

    // Border
    p.rect_stroke(
        rect,
        r,
        Stroke::new(if hovered { 1.5_f32 } else { 1.0_f32 }, if hovered { alpha(color, 190) } else { BORDER }),
        egui::StrokeKind::Inside,
    );

    // Icon badge
    let icon_rect = Rect::from_min_size(rect.min + Vec2::new(16.0, 18.0), Vec2::splat(44.0));
    p.rect_filled(icon_rect, CornerRadius::same(12), alpha(color, 36));
    p.rect_stroke(icon_rect, CornerRadius::same(12), Stroke::new(1.0_f32, alpha(color, 85)), egui::StrokeKind::Inside);
    p.text(icon_rect.center(), Align2::CENTER_CENTER, icon, FontId::proportional(22.0), color);

    // Clipped title + wrapped description
    let text_left = icon_rect.max.x + 14.0;
    let text_w = (rect.max.x - text_left - 14.0).max(40.0);
    let text_clip = Rect::from_min_max(Pos2::new(text_left, rect.min.y + 12.0), Pos2::new(rect.max.x - 12.0, rect.max.y - 10.0));
    let tp = p.with_clip_rect(text_clip);

    let title_galley = tp.layout_no_wrap(name.to_string(), FontId::proportional(16.0), TEXT);
    tp.galley(Pos2::new(text_left, rect.min.y + 16.0), title_galley, TEXT);

    let desc_galley = tp.layout(desc.to_string(), FontId::proportional(12.5), DIM, text_w);
    tp.galley(Pos2::new(text_left, rect.min.y + 40.0), desc_galley, DIM);

    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Cover image or deterministic gradient placeholder — ALWAYS clickable (`Sense::click()`).
pub fn cover(ui: &mut Ui, images: &mut Images, key: Option<&str>, size: f32, seed: &str) -> Response {
    let rad = CornerRadius::same((size / 10.0).min(14.0) as u8);
    if let Some(k) = key {
        if let Some(bytes) = images.get(k) {
            return ui.add(
                egui::Image::from_bytes(uri(k), bytes)
                    .fit_to_exact_size(Vec2::splat(size))
                    .maintain_aspect_ratio(false)
                    .corner_radius(rad)
                    .sense(Sense::click()),
            );
        }
    }
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(size), Sense::click());
    let h = crate::util::hash_str(seed);
    let c1 = Color32::from_rgb(55 + (h & 0x6f) as u8, 38 + ((h >> 8) & 0x5f) as u8, 115 + ((h >> 16) & 0x6f) as u8);
    ui.painter().rect_filled(rect, rad, c1);
    ui.painter().rect_stroke(rect, rad, Stroke::new(1.0_f32, BORDER), egui::StrokeKind::Inside);
    ui.painter().text(rect.center(), Align2::CENTER_CENTER, "♪", FontId::proportional(size * 0.42), alpha(Color32::WHITE, 180));
    resp
}

/// Interactive album-cover choice tile for Covers mode (working clicks, hover glow, hotkey badge [1..4]).
pub fn cover_choice_card(
    ui: &mut Ui,
    images: &mut Images,
    key: Option<&str>,
    seed: &str,
    size: f32,
    hotkey: usize,
    disabled: bool,
) -> bool {
    let rad = CornerRadius::same(14);
    let resp = cover(ui, images, key, size, seed);
    let rect = resp.rect;
    let p = ui.painter();

    if disabled {
        p.rect_filled(rect, rad, Color32::from_black_alpha(155));
        p.rect_stroke(rect, rad, Stroke::new(2.0_f32, alpha(BAD, 190)), egui::StrokeKind::Inside);
        p.text(rect.center(), Align2::CENTER_CENTER, "✕", FontId::proportional(40.0), BAD);
    } else if resp.hovered() {
        p.rect_stroke(rect.expand(1.5), rad, Stroke::new(3.0_f32, ACCENT), egui::StrokeKind::Outside);
        p.rect_filled(rect, rad, alpha(ACCENT, 24));
    } else {
        p.rect_stroke(rect, rad, Stroke::new(1.5_f32, BORDER_HI), egui::StrokeKind::Inside);
    }

    // Hotkey badge in top-left corner
    let badge = Rect::from_min_size(rect.min + Vec2::new(8.0, 8.0), Vec2::new(26.0, 24.0));
    p.rect_filled(badge, CornerRadius::same(7), Color32::from_black_alpha(190));
    p.rect_stroke(badge, CornerRadius::same(7), Stroke::new(1.0_f32, alpha(Color32::WHITE, 60)), egui::StrokeKind::Inside);
    p.text(badge.center(), Align2::CENTER_CENTER, format!("{hotkey}"), FontId::proportional(13.0), Color32::WHITE);

    if disabled {
        false
    } else {
        resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
    }
}

/// Clean 2-line choice card for Lite / Lifeline / Duel modes (fixed width, truncated text, hotkey badge).
pub fn lite_choice_card(ui: &mut Ui, title_txt: &str, artist_txt: &str, width: f32, hotkey: usize, disabled: bool) -> bool {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, 62.0), if disabled { Sense::hover() } else { Sense::click() });
    let p = ui.painter();
    let hovered = !disabled && resp.hovered();
    let rad = CornerRadius::same(12);

    let fill = if disabled {
        alpha(BAD, 24)
    } else if hovered {
        CARD_HI
    } else {
        Color32::from_rgb(24, 30, 46)
    };
    let stroke = if disabled {
        Stroke::new(1.0_f32, alpha(BAD, 90))
    } else if hovered {
        Stroke::new(1.5_f32, ACCENT)
    } else {
        Stroke::new(1.0_f32, BORDER)
    };
    p.rect_filled(rect, rad, fill);
    p.rect_stroke(rect, rad, stroke, egui::StrokeKind::Inside);

    // Hotkey badge
    let badge = Rect::from_min_size(Pos2::new(rect.min.x + 12.0, rect.center().y - 13.0), Vec2::splat(26.0));
    p.rect_filled(badge, CornerRadius::same(7), if hovered { ACCENT } else { alpha(DIM, 36) });
    p.text(
        badge.center(),
        Align2::CENTER_CENTER,
        format!("{hotkey}"),
        FontId::proportional(12.5),
        if hovered { Color32::WHITE } else { DIM },
    );

    // Clipped text
    let tl = badge.max.x + 12.0;
    let clip = Rect::from_min_max(Pos2::new(tl, rect.min.y + 6.0), Pos2::new(rect.max.x - 10.0, rect.max.y - 6.0));
    let cp = p.with_clip_rect(clip);
    let t_col = if disabled { DIM } else { TEXT };
    let g1 = cp.layout_no_wrap(title_txt.to_string(), FontId::proportional(14.5), t_col);
    cp.galley(Pos2::new(tl, rect.min.y + 11.0), g1, t_col);
    if !artist_txt.is_empty() {
        let g2 = cp.layout_no_wrap(artist_txt.to_string(), FontId::proportional(12.5), DIM);
        cp.galley(Pos2::new(tl, rect.min.y + 33.0), g2, DIM);
    }

    if disabled {
        false
    } else {
        resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
    }
}

/// Animated equalizer bars for audio feedback.
pub fn equalizer_bars(ui: &mut Ui, playing: bool, width: f32, height: f32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());
    let p = ui.painter();
    let t = ui.input(|i| i.time) as f32;
    let bars = 24usize;
    let gap = 4.0;
    let bw = ((width - gap * (bars - 1) as f32) / bars as f32).max(2.0);
    for i in 0..bars {
        let frac = if playing {
            let phase = i as f32 * 0.55;
            let wave = ((t * 5.2 + phase).sin() * 0.5 + 0.5) * 0.65 + ((t * 8.7 - phase * 1.3).cos() * 0.5 + 0.5) * 0.35;
            (0.18 + wave * 0.82).clamp(0.15, 1.0)
        } else {
            let center = 1.0 - ((i as f32 / (bars - 1) as f32) - 0.5).abs() * 1.4;
            (0.16 + center.max(0.0) * 0.22).clamp(0.14, 0.4)
        };
        let bh = height * frac;
        let x = rect.min.x + i as f32 * (bw + gap);
        let y = rect.center().y - bh / 2.0;
        let col = if playing {
            let mix = i as f32 / (bars - 1) as f32;
            Color32::from_rgb(
                (ACCENT.r() as f32 * (1.0 - mix) + ACCENT2.r() as f32 * mix) as u8,
                (ACCENT.g() as f32 * (1.0 - mix) + ACCENT2.g() as f32 * mix) as u8,
                (ACCENT.b() as f32 * (1.0 - mix) + ACCENT2.b() as f32 * mix) as u8,
            )
        } else {
            alpha(DIM, 65)
        };
        p.rect_filled(Rect::from_min_size(Pos2::new(x, y), Vec2::new(bw, bh)), CornerRadius::same(2), col);
    }
    if playing {
        ui.ctx().request_repaint();
    }
}

/// Heardle-style progress bar with time labels and playhead dot.
pub fn stage_bar(ui: &mut Ui, stages: &[f32; 6], unlocked: usize, playing: Option<f32>, width: f32) {
    let total = stages[5];
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 30.0), Sense::hover());
    let bar = Rect::from_min_size(rect.min + Vec2::new(0.0, 2.0), Vec2::new(width, 10.0));
    let p = ui.painter();

    p.rect_filled(bar, CornerRadius::same(5), PANEL);
    p.rect_stroke(bar, CornerRadius::same(5), Stroke::new(1.0_f32, BORDER), egui::StrokeKind::Inside);

    let unl = (stages[unlocked.min(5)] / total).clamp(0.0, 1.0);
    let ur = Rect::from_min_size(bar.min, Vec2::new((bar.width() * unl).max(6.0), bar.height()));
    p.rect_filled(ur, CornerRadius::same(5), alpha(ACCENT, 110));

    if let Some(t) = playing {
        let frac = (t / total).clamp(0.0, 1.0);
        let pw = (bar.width() * frac).max(6.0);
        let pr = Rect::from_min_size(bar.min, Vec2::new(pw, bar.height()));
        p.rect_filled(pr, CornerRadius::same(5), ACCENT2);
        let tip = Pos2::new(bar.min.x + bar.width() * frac, bar.center().y);
        p.circle_filled(tip, 6.5, Color32::WHITE);
        p.circle_stroke(tip, 6.5, Stroke::new(2.0_f32, ACCENT2));
    }

    for &s in &stages[..5] {
        let x = bar.min.x + bar.width() * s / total;
        p.line_segment([Pos2::new(x, bar.min.y), Pos2::new(x, bar.max.y)], Stroke::new(2.0_f32, BG));
    }

    // Stage time labels underneath
    for (i, &s) in stages.iter().enumerate() {
        let x = (bar.min.x + bar.width() * s / total).min(bar.max.x - 10.0);
        let lbl = if s.fract() == 0.0 { format!("{}s", s as i32) } else { format!("{s:.1}s") };
        let col = if i <= unlocked { TEXT } else { alpha(DIM, 130) };
        p.text(Pos2::new(x, bar.max.y + 4.0), Align2::CENTER_TOP, lbl, FontId::proportional(10.5), col);
    }
}

/// Round play button with pulsing halo when playing.
pub fn play_button(ui: &mut Ui, playing: bool, loading: bool, size: f32) -> bool {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(size + 12.0), Sense::click());
    let p = ui.painter();
    let c = rect.center();
    let t = ui.input(|i| i.time) as f32;

    if playing {
        let pulse = (t * 4.0).sin() * 0.5 + 0.5;
        p.circle_filled(c, size / 2.0 + 3.0 + pulse * 4.0, alpha(ACCENT2, 45));
        ui.ctx().request_repaint();
    } else if resp.hovered() {
        p.circle_filled(c, size / 2.0 + 4.0, alpha(ACCENT, 40));
    }

    let col = if playing { ACCENT2 } else if resp.hovered() { Color32::from_rgb(144, 114, 255) } else { ACCENT };
    p.circle_filled(c, size / 2.0, col);
    p.circle_stroke(c, size / 2.0, Stroke::new(1.5_f32, alpha(Color32::WHITE, 50)));

    if loading {
        for k in 0..8 {
            let a = t * 4.5 + k as f32 * std::f32::consts::TAU / 8.0;
            let pos = c + Vec2::new(a.cos(), a.sin()) * size * 0.25;
            p.circle_filled(pos, size * 0.045, Color32::from_white_alpha(60 + k * 24));
        }
        ui.ctx().request_repaint();
    } else if playing {
        let s = size * 0.15;
        p.rect_filled(Rect::from_center_size(c, Vec2::splat(s * 2.0)), CornerRadius::same(3), Color32::WHITE);
    } else {
        let s = size * 0.2;
        let pts = vec![c + Vec2::new(-s * 0.55, -s), c + Vec2::new(s * 1.15, 0.0), c + Vec2::new(-s * 0.55, s)];
        p.add(egui::Shape::convex_polygon(pts, Color32::WHITE, Stroke::NONE));
    }
    resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() && !loading
}

pub fn attempts_list(ui: &mut Ui, attempts: &[Attempt], width: f32) {
    for i in 0..6 {
        let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 32.0), Sense::hover());
        let p = ui.painter();
        let (txt, col, filled) = match attempts.get(i) {
            Some(Attempt::Skip) => (format!("⏭  {}", crate::i18n::tr("Skipped", "Пропуск")), DIM, true),
            Some(Attempt::Wrong(s)) => (format!("✕  {s}"), BAD, true),
            Some(Attempt::Correct(s)) => (format!("✓  {s}"), GOOD, true),
            None => (format!("{}", i + 1), alpha(DIM, 90), false),
        };
        p.rect_filled(rect, CornerRadius::same(9), if filled { alpha(col, 28) } else { PANEL });
        p.rect_stroke(
            rect,
            CornerRadius::same(9),
            Stroke::new(1.0_f32, if filled { alpha(col, 90) } else { BORDER }),
            egui::StrokeKind::Inside,
        );
        let galley = p.layout_no_wrap(txt, FontId::proportional(13.5), col);
        let clip = rect.shrink(4.0);
        p.with_clip_rect(clip).galley(Pos2::new(rect.min.x + 12.0, rect.center().y - galley.size().y / 2.0), galley, col);
    }
}

/// Truly centered fixed-max-width column (zero outer spacing drift).
pub fn centered<R>(ui: &mut Ui, max_width: f32, add: impl FnOnce(&mut Ui) -> R) -> R {
    let avail = ui.available_width();
    let w = max_width.min(avail);
    let pad = ((avail - w) / 2.0).max(0.0);
    let saved_spacing = ui.spacing().item_spacing;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        if pad > 0.0 {
            ui.add_space(pad);
        }
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing = saved_spacing;
            ui.set_width(w);
            ui.set_max_width(w);
            add(ui)
        })
        .inner
    })
    .inner
}

pub fn back_button(ui: &mut Ui) -> bool {
    ui.add(
        egui::Button::new(RichText::new(format!("← {}", crate::i18n::tr("Back", "Назад"))).color(DIM).size(14.0))
            .fill(Color32::TRANSPARENT)
            .stroke(Stroke::NONE),
    )
    .on_hover_cursor(egui::CursorIcon::PointingHand)
    .clicked()
}

pub fn stat(ui: &mut Ui, value: &str, label: &str, color: Color32) {
    egui::Frame::default()
        .fill(PANEL)
        .stroke(Stroke::new(1.0_f32, BORDER))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(egui::Margin::symmetric(12, 10))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.vertical_centered(|ui| {
                ui.label(RichText::new(value).size(22.0).strong().color(color));
                ui.label(RichText::new(label).size(11.5).color(DIM));
            });
        });
}
