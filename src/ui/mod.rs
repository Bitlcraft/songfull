//! Stitch-designed dark UI system ("Songfull Obsidian Studio") implemented natively in egui 0.31.

pub mod duel;
pub mod home;
pub mod icons;
pub mod library;
pub mod minigames;
pub mod party;
pub mod play;
pub mod profile;
pub mod setup;

use egui::{Align2, Color32, CornerRadius, FontFamily, FontId, Pos2, Rect, Response, RichText, Sense, Shadow, Stroke, Ui, Vec2};

use crate::game::Attempt;
use crate::images::{uri, Images};
use crate::ui::icons::Icon;

/// Real bold FontId (backed by Segoe UI Bold on Windows — egui's `.strong()` doesn't bold!).
pub fn font_bold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("bold".into()))
}

pub fn bold_text(text: impl Into<String>, size: f32, color: Color32) -> RichText {
    RichText::new(text).font(font_bold(size)).color(color)
}

// Exact Stitch Design Tokens (from generated Home Hub & Gameplay screens)
pub const BG: Color32 = Color32::from_rgb(11, 13, 20);          // #0B0D14 obsidian matte
pub const PANEL: Color32 = Color32::from_rgb(14, 17, 26);       // #0E111A recessed wells / nav
pub const CARD: Color32 = Color32::from_rgb(20, 24, 36);        // #141824 charcoal card
pub const CARD_HI: Color32 = Color32::from_rgb(28, 33, 50);     // #1C2132 hover / interactive
pub const BORDER: Color32 = Color32::from_rgb(35, 41, 61);      // #23293D hairline border
pub const BORDER_HI: Color32 = Color32::from_rgb(56, 65, 96);   // #384160 hover border

pub const ACCENT: Color32 = Color32::from_rgb(139, 110, 255);   // #8B6EFF electric lavender-violet
pub const ACCENT_DARK: Color32 = Color32::from_rgb(124, 92, 255); // #7C5CFF deep violet
pub const ACCENT2: Color32 = Color32::from_rgb(255, 77, 121);   // #FF4D79 warm coral
pub const GOOD: Color32 = Color32::from_rgb(34, 211, 138);      // #22D38A emerald
pub const BAD: Color32 = Color32::from_rgb(244, 75, 92);        // #F44B5C coral red
pub const WARN: Color32 = Color32::from_rgb(251, 191, 36);      // #FBBF24 amber
pub const DIM: Color32 = Color32::from_rgb(142, 151, 173);      // #8E97AD muted slate
pub const TEXT: Color32 = Color32::from_rgb(244, 246, 251);     // #F4F6FB crisp white

pub fn alpha(c: Color32, a: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), a)
}

pub fn setup_style(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    #[cfg(windows)]
    {
        let dir = std::path::Path::new("C:\\Windows\\Fonts");
        let mut add_fam = |name: &str, file: &str, fam: FontFamily, first: bool| {
            if let Ok(bytes) = std::fs::read(dir.join(file)) {
                fonts.font_data.insert(name.to_owned(), std::sync::Arc::new(egui::FontData::from_owned(bytes)));
                let list = fonts.families.entry(fam).or_default();
                if first {
                    list.insert(0, name.to_owned());
                } else {
                    list.push(name.to_owned());
                }
            }
        };
        add_fam("segoe", "segoeui.ttf", FontFamily::Proportional, true);
        add_fam("segoe_sym", "seguisym.ttf", FontFamily::Proportional, false);
        add_fam("segoe_emoji", "seguiemj.ttf", FontFamily::Proportional, false);

        // True Bold family for headings, card titles & primary CTAs!
        let bold_fam = FontFamily::Name("bold".into());
        add_fam("segoe_bold", "segoeuib.ttf", bold_fam.clone(), true);
        let list = fonts.families.entry(bold_fam).or_default();
        list.push("segoe".to_owned());
        list.push("segoe_sym".to_owned());
        list.push("segoe_emoji".to_owned());
    }
    #[cfg(not(windows))]
    {
        let base = fonts.families.get(&FontFamily::Proportional).cloned().unwrap_or_default();
        fonts.families.insert(FontFamily::Name("bold".into()), base);
    }
    ctx.set_fonts(fonts);

    let mut style = (*ctx.style()).clone();
    style.text_styles = [
        (egui::TextStyle::Heading, FontId::proportional(26.0)),
        (egui::TextStyle::Body, FontId::proportional(14.5)),
        (egui::TextStyle::Button, FontId::proportional(14.0)),
        (egui::TextStyle::Small, FontId::proportional(12.0)),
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
    v.extreme_bg_color = BG;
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
    v.widgets.hovered.bg_fill = Color32::from_rgb(36, 43, 64);
    v.widgets.hovered.weak_bg_fill = Color32::from_rgb(36, 43, 64);
    v.widgets.hovered.corner_radius = r;
    v.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, BORDER_HI);
    v.widgets.active.bg_fill = ACCENT_DARK;
    v.widgets.active.weak_bg_fill = ACCENT_DARK;
    v.widgets.active.corner_radius = r;
    v.widgets.active.bg_stroke = Stroke::new(1.0_f32, ACCENT);
    v.window_corner_radius = CornerRadius::same(14);
    ctx.set_style(style);
}

/// Stitch charcoal card (`#141824`, `1px solid #23293D`, 16px radius, 20px padding).
pub fn card<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    card_min_h(ui, 0.0, add)
}

pub fn card_min_h<R>(ui: &mut Ui, min_h: f32, add: impl FnOnce(&mut Ui) -> R) -> R {
    egui::Frame::default()
        .fill(CARD)
        .stroke(Stroke::new(1.0_f32, BORDER))
        .corner_radius(CornerRadius::same(16))
        .inner_margin(egui::Margin::same(20))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            if min_h > 0.0 {
                ui.set_min_height(min_h);
            }
            add(ui)
        })
        .inner
}

/// Primary Stitch CTA button (luminous lavender `#8B6EFF` with crisp contrast).
pub fn accent_button(ui: &mut Ui, text: &str, color: Color32) -> Response {
    let dark_text = color == ACCENT || color == WARN || color == GOOD;
    let txt_col = if dark_text { Color32::from_rgb(11, 13, 20) } else { Color32::WHITE };
    ui.add(
        egui::Button::new(bold_text(text, 14.0, txt_col))
            .fill(color)
            .stroke(Stroke::NONE)
            .corner_radius(CornerRadius::same(10))
            .min_size(Vec2::new(112.0, 38.0)),
    )
    .on_hover_cursor(egui::CursorIcon::PointingHand)
}

pub fn secondary_button(ui: &mut Ui, text: &str) -> Response {
    ui.add(
        egui::Button::new(RichText::new(text).size(13.5).color(TEXT))
            .fill(CARD_HI)
            .stroke(Stroke::new(1.0_f32, BORDER))
            .corner_radius(CornerRadius::same(10))
            .min_size(Vec2::new(0.0, 36.0)),
    )
    .on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Muted coral-outlined destructive/give-up button (Stitch Gameplay screen).
pub fn danger_button(ui: &mut Ui, text: &str) -> Response {
    ui.add(
        egui::Button::new(RichText::new(text).size(13.5).color(ACCENT2))
            .fill(alpha(ACCENT2, 22))
            .stroke(Stroke::new(1.0_f32, alpha(ACCENT2, 95)))
            .corner_radius(CornerRadius::same(10))
            .min_size(Vec2::new(0.0, 36.0)),
    )
    .on_hover_cursor(egui::CursorIcon::PointingHand)
}

pub fn pill(ui: &mut Ui, text: &str, color: Color32) {
    egui::Frame::default()
        .fill(alpha(color, 28))
        .stroke(Stroke::new(1.0_f32, alpha(color, 72)))
        .corner_radius(CornerRadius::same(20))
        .inner_margin(egui::Margin::symmetric(10, 3))
        .show(ui, |ui| ui.label(RichText::new(text).size(11.5).color(color).strong()));
}

pub fn title(ui: &mut Ui, text: &str) {
    ui.label(bold_text(text, 26.0, TEXT));
}

pub fn section_header(ui: &mut Ui, left: &str, right_meta: &str) {
    ui.horizontal(|ui| {
        ui.label(bold_text(left, 19.0, TEXT));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(bold_text(right_meta, 10.5, DIM));
        });
    });
}

pub fn subtle(ui: &mut Ui, text: &str) {
    ui.label(RichText::new(text).size(13.5).color(DIM));
}

pub fn grid_metrics(avail: f32, min_col_w: f32, max_cols: usize, gap: f32) -> (usize, f32) {
    let cols = ((avail + gap) / (min_col_w + gap)).floor().clamp(1.0, max_cols as f32) as usize;
    let item_w = ((avail - gap * (cols.saturating_sub(1)) as f32) / cols as f32).floor();
    (cols, item_w.max(110.0))
}

/// Stitch "Quiz Modes" card: top-left vector icon badge + top-right subtle `→` arrow,
/// real Bold title below, crisp description underneath.
pub fn mode_card(ui: &mut Ui, icon: Icon, name: &str, desc: &str, color: Color32, size: Vec2) -> Response {
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let p = ui.painter();
    let hovered = resp.hovered();
    let r = CornerRadius::same(14);

    p.rect_filled(rect, r, if hovered { CARD_HI } else { CARD });
    p.rect_stroke(
        rect,
        r,
        Stroke::new(1.0_f32, if hovered { alpha(color, 185) } else { BORDER }),
        egui::StrokeKind::Inside,
    );

    // Top-left icon badge (38x38) with crisp vector icon
    let badge = Rect::from_min_size(rect.min + Vec2::new(20.0, 18.0), Vec2::splat(38.0));
    p.rect_filled(badge, CornerRadius::same(10), alpha(color, 34));
    p.rect_stroke(badge, CornerRadius::same(10), Stroke::new(1.0_f32, alpha(color, 78)), egui::StrokeKind::Inside);
    icons::draw(p, badge.center(), 18.0, icon, color);

    // Top-right subtle arrow
    p.text(
        Pos2::new(rect.max.x - 18.0, badge.center().y),
        Align2::RIGHT_CENTER,
        "→",
        FontId::proportional(16.0),
        if hovered { TEXT } else { alpha(DIM, 140) },
    );

    // True Bold Title + Description clipped cleanly inside card
    let clip = Rect::from_min_max(
        Pos2::new(rect.min.x + 20.0, badge.max.y + 12.0),
        Pos2::new(rect.max.x - 18.0, rect.max.y - 12.0),
    );
    let tp = p.with_clip_rect(clip);
    let g_title = tp.layout_no_wrap(name.to_string(), font_bold(16.5), TEXT);
    tp.galley(Pos2::new(clip.min.x, clip.min.y), g_title, TEXT);

    let g_desc = tp.layout(desc.to_string(), FontId::proportional(12.5), DIM, clip.width());
    tp.galley(Pos2::new(clip.min.x, clip.min.y + 25.0), g_desc, DIM);

    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Stitch "Original Modes" card: 3px colored left accent bar, real Bold title top-left,
/// crisp vector icon top-right, desc below.
pub fn mode_card_strip(ui: &mut Ui, icon: Icon, name: &str, desc: &str, color: Color32, size: Vec2) -> Response {
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let p = ui.painter();
    let hovered = resp.hovered();
    let r = CornerRadius::same(14);

    p.rect_filled(rect, r, if hovered { CARD_HI } else { CARD });
    p.rect_stroke(
        rect,
        r,
        Stroke::new(1.0_f32, if hovered { alpha(color, 185) } else { BORDER }),
        egui::StrokeKind::Inside,
    );

    // 3px colored left strip clipped to rounded card
    let cp = p.with_clip_rect(rect);
    cp.rect_filled(
        Rect::from_min_size(rect.min + Vec2::new(0.0, 8.0), Vec2::new(3.5, rect.height() - 16.0)),
        CornerRadius::same(2),
        color,
    );

    // Top-right crisp vector icon
    icons::draw(p, Pos2::new(rect.max.x - 24.0, rect.min.y + 26.0), 16.0, icon, color);

    let clip = Rect::from_min_max(
        Pos2::new(rect.min.x + 22.0, rect.min.y + 16.0),
        Pos2::new(rect.max.x - 44.0, rect.max.y - 12.0),
    );
    let tp = p.with_clip_rect(clip);
    let g_title = tp.layout_no_wrap(name.to_string(), font_bold(16.0), TEXT);
    tp.galley(Pos2::new(clip.min.x, clip.min.y), g_title, TEXT);

    let desc_clip = Rect::from_min_max(
        Pos2::new(rect.min.x + 22.0, rect.min.y + 42.0),
        Pos2::new(rect.max.x - 18.0, rect.max.y - 10.0),
    );
    let dp = p.with_clip_rect(desc_clip);
    let g_desc = dp.layout(desc.to_string(), FontId::proportional(12.5), DIM, desc_clip.width());
    dp.galley(desc_clip.min, g_desc, DIM);

    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Cover image or gradient placeholder — ALWAYS clickable (`Sense::click()`).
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

/// Clean 2-line choice card for Lite / Lifeline / Duel modes.
pub fn lite_choice_card(ui: &mut Ui, title_txt: &str, artist_txt: &str, width: f32, hotkey: usize, disabled: bool) -> bool {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, 60.0), if disabled { Sense::hover() } else { Sense::click() });
    let p = ui.painter();
    let hovered = !disabled && resp.hovered();
    let rad = CornerRadius::same(12);

    let fill = if disabled {
        alpha(BAD, 24)
    } else if hovered {
        CARD_HI
    } else {
        PANEL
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

    let badge = Rect::from_min_size(Pos2::new(rect.min.x + 12.0, rect.center().y - 13.0), Vec2::splat(26.0));
    p.rect_filled(badge, CornerRadius::same(7), if hovered { ACCENT } else { alpha(DIM, 36) });
    p.text(
        badge.center(),
        Align2::CENTER_CENTER,
        format!("{hotkey}"),
        FontId::proportional(12.5),
        if hovered { Color32::from_rgb(11, 13, 20) } else { DIM },
    );

    let tl = badge.max.x + 12.0;
    let clip = Rect::from_min_max(Pos2::new(tl, rect.min.y + 6.0), Pos2::new(rect.max.x - 10.0, rect.max.y - 6.0));
    let cp = p.with_clip_rect(clip);
    let t_col = if disabled { DIM } else { TEXT };
    let g1 = cp.layout_no_wrap(title_txt.to_string(), FontId::proportional(14.5), t_col);
    cp.galley(Pos2::new(tl, rect.min.y + 10.0), g1, t_col);
    if !artist_txt.is_empty() {
        let g2 = cp.layout_no_wrap(artist_txt.to_string(), FontId::proportional(12.5), DIM);
        cp.galley(Pos2::new(tl, rect.min.y + 32.0), g2, DIM);
    }

    if disabled {
        false
    } else {
        resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
    }
}

/// Animated equalizer waveform bars (Stitch Gameplay screen).
pub fn equalizer_bars(ui: &mut Ui, playing: bool, width: f32, height: f32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());
    let p = ui.painter();
    let t = ui.input(|i| i.time) as f32;
    let bars = 18usize;
    let gap = 5.0;
    let bw = ((width - gap * (bars - 1) as f32) / bars as f32).clamp(2.5, 4.5);
    for i in 0..bars {
        let frac = if playing {
            let phase = i as f32 * 0.62;
            let wave = ((t * 5.4 + phase).sin() * 0.5 + 0.5) * 0.65 + ((t * 9.0 - phase * 1.4).cos() * 0.5 + 0.5) * 0.35;
            (0.2 + wave * 0.8).clamp(0.18, 1.0)
        } else {
            let static_h = [0.35, 0.55, 0.85, 0.45, 0.95, 0.65, 0.40, 0.90, 0.60, 0.75, 0.42, 0.55, 0.30, 0.45, 0.25, 0.35, 0.22, 0.28];
            static_h[i % static_h.len()]
        };
        let bh = height * frac;
        let x = rect.min.x + i as f32 * (bw + gap);
        let y = rect.center().y - bh / 2.0;
        let col = if playing {
            if i < 12 { ACCENT } else { alpha(ACCENT, 140) }
        } else if i < 10 {
            alpha(ACCENT, 190)
        } else {
            alpha(DIM, 65)
        };
        p.rect_filled(Rect::from_min_size(Pos2::new(x, y), Vec2::new(bw, bh)), CornerRadius::same(2), col);
    }
    if playing {
        ui.ctx().request_repaint();
    }
}

/// Stitch 6-segment Heardle timeline bar (`1s`, `2s`, `4s`, `7s`, `11s`, `16s`) — discrete rounded pills!
pub fn stage_bar(ui: &mut Ui, stages: &[f32; 6], unlocked: usize, playing: Option<f32>, width: f32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 30.0), Sense::hover());
    let p = ui.painter();
    let gap = 8.0;
    let seg_w = ((width - gap * 5.0) / 6.0).max(20.0);

    for i in 0..6 {
        let x = rect.min.x + i as f32 * (seg_w + gap);
        let seg = Rect::from_min_size(Pos2::new(x, rect.min.y + 3.0), Vec2::new(seg_w, 5.0));
        let is_unlocked = i <= unlocked;

        // Base segment track
        p.rect_filled(seg, CornerRadius::same(3), if is_unlocked { alpha(ACCENT, 120) } else { CARD_HI });

        // Active playback progress inside this segment
        if let Some(t) = playing {
            let prev_t = if i == 0 { 0.0 } else { stages[i - 1] };
            let cur_t = stages[i];
            if t >= cur_t {
                p.rect_filled(seg, CornerRadius::same(3), ACCENT);
            } else if t > prev_t {
                let f = ((t - prev_t) / (cur_t - prev_t).max(0.1)).clamp(0.0, 1.0);
                p.rect_filled(Rect::from_min_size(seg.min, Vec2::new((seg_w * f).max(4.0), seg.height())), CornerRadius::same(3), ACCENT);
            }
        } else if is_unlocked {
            p.rect_filled(seg, CornerRadius::same(3), ACCENT);
        }

        // Centered time label underneath
        let s = stages[i];
        let lbl = if s.fract() == 0.0 { format!("{}s", s as i32) } else { format!("{s:.1}s") };
        p.text(
            Pos2::new(seg.center().x, seg.max.y + 6.0),
            Align2::CENTER_TOP,
            lbl,
            FontId::proportional(11.0),
            if is_unlocked { TEXT } else { alpha(DIM, 130) },
        );
    }
}

/// Stitch luminous lavender round Play button with ambient halo.
pub fn play_button(ui: &mut Ui, playing: bool, loading: bool, size: f32) -> bool {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(size + 12.0), Sense::click());
    let p = ui.painter();
    let c = rect.center();
    let t = ui.input(|i| i.time) as f32;

    if playing {
        let pulse = (t * 4.0).sin() * 0.5 + 0.5;
        p.circle_filled(c, size / 2.0 + 4.0 + pulse * 4.0, alpha(ACCENT, 55));
        ui.ctx().request_repaint();
    } else if resp.hovered() {
        p.circle_filled(c, size / 2.0 + 5.0, alpha(ACCENT, 45));
    } else {
        p.circle_filled(c, size / 2.0 + 2.5, alpha(ACCENT, 26));
    }

    let col = if playing { ACCENT2 } else if resp.hovered() { Color32::from_rgb(158, 132, 255) } else { ACCENT };
    p.circle_filled(c, size / 2.0, col);

    let icon_col = if playing { Color32::WHITE } else { Color32::from_rgb(11, 13, 20) };
    if loading {
        for k in 0..8 {
            let a = t * 4.5 + k as f32 * std::f32::consts::TAU / 8.0;
            let pos = c + Vec2::new(a.cos(), a.sin()) * size * 0.24;
            p.circle_filled(pos, size * 0.045, alpha(icon_col, 80 + k * 22));
        }
        ui.ctx().request_repaint();
    } else if playing {
        let s = size * 0.14;
        p.rect_filled(Rect::from_center_size(c, Vec2::splat(s * 2.0)), CornerRadius::same(3), icon_col);
    } else {
        let s = size * 0.19;
        let pts = vec![c + Vec2::new(-s * 0.55, -s), c + Vec2::new(s * 1.15, 0.0), c + Vec2::new(-s * 0.55, s)];
        p.add(egui::Shape::convex_polygon(pts, icon_col, Stroke::NONE));
    }
    resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() && !loading
}

/// Stitch 6 horizontal compact attempt slots at the bottom of the gameplay card!
pub fn attempts_strip(ui: &mut Ui, attempts: &[Attempt], current_stage: usize, width: f32) {
    let gap = 8.0;
    let slot_w = ((width - gap * 5.0) / 6.0).max(40.0);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 34.0), Sense::hover());
    let p = ui.painter();

    for i in 0..6 {
        let x = rect.min.x + i as f32 * (slot_w + gap);
        let sr = Rect::from_min_size(Pos2::new(x, rect.min.y), Vec2::new(slot_w, 34.0));
        let (fill, stroke, label, lcol) = match attempts.get(i) {
            Some(Attempt::Skip) => (PANEL, Stroke::new(1.0_f32, BORDER), format!("✕ {}", crate::i18n::tr("Skip", "Пропуск")), DIM),
            Some(Attempt::Wrong(s)) => {
                let short: String = s.chars().take(10).collect();
                (alpha(BAD, 24), Stroke::new(1.0_f32, alpha(BAD, 100)), format!("✕ {short}"), BAD)
            }
            Some(Attempt::Correct(_)) => (alpha(GOOD, 28), Stroke::new(1.0_f32, alpha(GOOD, 130)), "✓ OK".into(), GOOD),
            None if i == current_stage => (alpha(ACCENT, 20), Stroke::new(1.2_f32, ACCENT), "•".into(), ACCENT),
            None => (PANEL, Stroke::new(1.0_f32, BORDER), String::new(), DIM),
        };
        p.rect_filled(sr, CornerRadius::same(8), fill);
        p.rect_stroke(sr, CornerRadius::same(8), stroke, egui::StrokeKind::Inside);
        if !label.is_empty() {
            let cp = p.with_clip_rect(sr.shrink(4.0));
            cp.text(sr.center(), Align2::CENTER_CENTER, label, FontId::proportional(11.5), lcol);
        }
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
        egui::Button::new(RichText::new(format!("← {}", crate::i18n::tr("Back", "Назад"))).color(DIM).size(13.5))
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

pub fn shadow_popover() -> Shadow {
    Shadow {
        offset: [0, 8],
        blur: 22,
        spread: 0,
        color: Color32::from_black_alpha(120),
    }
}
