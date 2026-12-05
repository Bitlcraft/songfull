//! High-craft pure-Rust egui 0.31 UI system (Stitch Obsidian Studio tokens + custom animated widgets + Twemoji).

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

// Stitch Obsidian Studio Tokens
pub const BG: Color32 = Color32::from_rgb(11, 13, 20);
pub const PANEL: Color32 = Color32::from_rgb(15, 18, 28);
pub const CARD: Color32 = Color32::from_rgb(20, 24, 36);
pub const CARD_HI: Color32 = Color32::from_rgb(29, 35, 52);
pub const BORDER: Color32 = Color32::from_rgb(35, 41, 61);
pub const BORDER_HI: Color32 = Color32::from_rgb(62, 72, 106);

pub const ACCENT: Color32 = Color32::from_rgb(139, 110, 255);
pub const ACCENT_DARK: Color32 = Color32::from_rgb(124, 92, 255);
pub const ACCENT2: Color32 = Color32::from_rgb(255, 77, 121);
pub const GOOD: Color32 = Color32::from_rgb(34, 211, 138);
pub const BAD: Color32 = Color32::from_rgb(244, 75, 92);
pub const WARN: Color32 = Color32::from_rgb(251, 191, 36);
pub const DIM: Color32 = Color32::from_rgb(142, 151, 173);
pub const TEXT: Color32 = Color32::from_rgb(244, 246, 251);

pub fn alpha(c: Color32, a: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), a)
}

pub fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let mix = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgba_unmultiplied(mix(a.r(), b.r()), mix(a.g(), b.g()), mix(a.b(), b.b()), mix(a.a(), b.a()))
}

pub fn font_bold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("bold".into()))
}

pub fn bold_text(text: impl Into<String>, size: f32, color: Color32) -> RichText {
    RichText::new(text).font(font_bold(size)).color(color)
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
        (egui::TextStyle::Heading, font_bold(24.0)),
        (egui::TextStyle::Body, FontId::proportional(14.0)),
        (egui::TextStyle::Button, FontId::proportional(13.5)),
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
    v.widgets.hovered.bg_fill = Color32::from_rgb(38, 46, 68);
    v.widgets.hovered.weak_bg_fill = Color32::from_rgb(38, 46, 68);
    v.widgets.hovered.corner_radius = r;
    v.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, BORDER_HI);
    v.widgets.active.bg_fill = ACCENT_DARK;
    v.widgets.active.weak_bg_fill = ACCENT_DARK;
    v.widgets.active.corner_radius = r;
    v.widgets.active.bg_stroke = Stroke::new(1.0_f32, ACCENT);
    v.window_corner_radius = CornerRadius::same(14);
    ctx.set_style(style);
}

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

/// Custom animated primary CTA button (real smooth hover + press brightening!).
pub fn accent_button(ui: &mut Ui, text: &str, color: Color32) -> Response {
    custom_button(ui, text, None, color, true, 112.0, 38.0)
}

pub fn secondary_button(ui: &mut Ui, text: &str) -> Response {
    custom_button(ui, text, None, CARD_HI, false, 0.0, 36.0)
}

pub fn danger_button(ui: &mut Ui, text: &str) -> Response {
    let g = ui.painter().layout_no_wrap(text.to_string(), font_bold(13.5), ACCENT2);
    let w = g.size().x + 28.0;
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 36.0), Sense::click());
    let h = ui.ctx().animate_bool_with_time(resp.id, resp.hovered(), 0.11);
    let p = ui.painter();
    let rad = CornerRadius::same(10);
    p.rect_filled(rect, rad, alpha(ACCENT2, (20.0 + h * 28.0) as u8));
    p.rect_stroke(rect, rad, Stroke::new(1.0_f32, alpha(ACCENT2, (95.0 + h * 110.0) as u8)), egui::StrokeKind::Inside);
    p.text(rect.center(), Align2::CENTER_CENTER, text, font_bold(13.5), ACCENT2);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

pub fn custom_button(ui: &mut Ui, text: &str, icon: Option<Icon>, bg: Color32, is_accent: bool, min_w: f32, h: f32) -> Response {
    let dark_txt = is_accent && (bg == ACCENT || bg == WARN || bg == GOOD);
    let txt_col = if dark_txt { BG } else { TEXT };
    let font = if is_accent { font_bold(14.0) } else { FontId::proportional(13.5) };
    let g = ui.painter().layout_no_wrap(text.to_string(), font.clone(), txt_col);
    let icon_w = if icon.is_some() { 22.0 } else { 0.0 };
    let w = (g.size().x + 30.0 + icon_w).max(min_w);
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, h), Sense::click());
    let hov = ui.ctx().animate_bool_with_time(resp.id, resp.hovered(), 0.11);
    let p = ui.painter();
    let rad = CornerRadius::same(10);

    let fill = if is_accent {
        lerp_color(bg, Color32::WHITE, hov * 0.14)
    } else {
        lerp_color(bg, Color32::from_rgb(40, 48, 72), hov)
    };
    let stroke = if is_accent {
        Stroke::NONE
    } else {
        Stroke::new(1.0_f32, lerp_color(BORDER, BORDER_HI, hov))
    };

    if is_accent && hov > 0.05 {
        p.rect_filled(rect.expand(2.0), CornerRadius::same(12), alpha(bg, (hov * 42.0) as u8));
    }
    p.rect_filled(rect, rad, fill);
    if stroke != Stroke::NONE {
        p.rect_stroke(rect, rad, stroke, egui::StrokeKind::Inside);
    }

    if let Some(ic) = icon {
        let total = icon_w + g.size().x;
        let start_x = rect.center().x - total * 0.5;
        icons::draw(p, Pos2::new(start_x + 7.0, rect.center().y), 14.0, ic, txt_col);
        p.galley(Pos2::new(start_x + icon_w, rect.center().y - g.size().y * 0.5), g, txt_col);
    } else {
        p.galley(Pos2::new(rect.center().x - g.size().x * 0.5, rect.center().y - g.size().y * 0.5), g, txt_col);
    }
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Compact square vector icon button (replaces ugly `small_button("🗑")` / `"✕"`).
pub fn icon_button(ui: &mut Ui, icon: Icon, color: Color32, size: f32) -> Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(size), Sense::click());
    let h = ui.ctx().animate_bool_with_time(resp.id, resp.hovered(), 0.10);
    let p = ui.painter();
    if h > 0.01 {
        p.rect_filled(rect, CornerRadius::same(8), alpha(CARD_HI, (h * 230.0) as u8));
    }
    icons::draw(p, rect.center(), size * 0.52, icon, lerp_color(DIM, color, h));
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Sleek animated pill toggle switch (replaces ugly default egui Checkbox).
pub fn toggle_switch(ui: &mut Ui, on: &mut bool, label: &str) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        let (rect, sw) = ui.allocate_exact_size(Vec2::new(40.0, 22.0), Sense::click());
        let lbl = ui.add(egui::Label::new(RichText::new(label).size(14.0).color(TEXT)).sense(Sense::click()));
        if sw.clicked() || lbl.clicked() {
            *on = !*on;
            changed = true;
        }
        let hovered = sw.hovered() || lbl.hovered();
        let t = ui.ctx().animate_bool_with_time(sw.id, *on, 0.14);
        let h = ui.ctx().animate_bool_with_time(sw.id.with("hov"), hovered, 0.10);

        let p = ui.painter();
        let rad = CornerRadius::same(11);
        let track_col = lerp_color(lerp_color(PANEL, CARD_HI, h), ACCENT, t);
        let border_col = lerp_color(lerp_color(BORDER, BORDER_HI, h), ACCENT, t);
        p.rect_filled(rect, rad, track_col);
        p.rect_stroke(rect, rad, Stroke::new(1.0_f32, border_col), egui::StrokeKind::Inside);

        let cx = egui::lerp((rect.left() + 11.0)..=(rect.right() - 11.0), t);
        let c = Pos2::new(cx, rect.center().y);
        p.circle_filled(c + Vec2::new(0.0, 1.0), 8.0, Color32::from_black_alpha(65));
        p.circle_filled(c, 8.0, Color32::WHITE);

        sw.on_hover_cursor(egui::CursorIcon::PointingHand);
        lbl.on_hover_cursor(egui::CursorIcon::PointingHand);
    });
    changed
}

/// Custom search input with embedded vector magnifier, animated violet focus glow, and clear `✕`.
pub fn search_input(ui: &mut Ui, id_salt: &str, value: &mut String, hint: &str, width: f32) -> Response {
    let id = ui.make_persistent_id(("search_box", id_salt));
    let was_focused = ui.memory(|m| m.has_focus(id));
    let focus_t = ui.ctx().animate_bool_with_time(id.with("foc"), was_focused, 0.12);

    let frame = egui::Frame::default()
        .fill(PANEL)
        .stroke(Stroke::new(1.0_f32 + 0.5_f32 * focus_t, lerp_color(BORDER, ACCENT, focus_t)))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(egui::Margin::symmetric(12, 8));

    let out = frame.show(ui, |ui| {
        ui.set_width((width - 24.0).max(80.0));
        ui.horizontal(|ui| {
            icons::inline(ui, Icon::Search, 14.0, lerp_color(DIM, ACCENT, focus_t));
            ui.add_space(4.0);
            let clear_w = if value.is_empty() { 0.0 } else { 22.0 };
            let te = ui.add(
                egui::TextEdit::singleline(value)
                    .id(id)
                    .frame(false)
                    .desired_width((ui.available_width() - clear_w).max(60.0))
                    .hint_text(RichText::new(hint).color(alpha(DIM, 160))),
            );
            if !value.is_empty() && icon_button(ui, Icon::Close, TEXT, 20.0).clicked() {
                value.clear();
                te.request_focus();
            }
            te
        })
        .inner
    });

    if focus_t > 0.01 {
        ui.painter().rect_stroke(
            out.response.rect.expand(1.5),
            CornerRadius::same(11),
            Stroke::new(2.0_f32, alpha(ACCENT, (focus_t * 48.0) as u8)),
            egui::StrokeKind::Outside,
        );
    }
    out.inner
}

/// Sliding pill segmented control (replaces ugly default `selectable_label` groups).
pub fn segmented_control<T: Copy + PartialEq>(
    ui: &mut Ui,
    id_salt: impl std::hash::Hash,
    current: &mut T,
    items: &[(T, &str)],
) -> bool {
    let mut changed = false;
    let base_id = ui.make_persistent_id(id_salt);
    let pad_x = 14.0;
    let h = 30.0;
    let inset = 3.0;

    let widths: Vec<f32> = items
        .iter()
        .map(|(_, lbl)| ui.painter().layout_no_wrap((*lbl).to_string(), font_bold(13.0), TEXT).size().x + pad_x * 2.0)
        .collect();
    let total_w = widths.iter().sum::<f32>() + inset * 2.0;

    let (outer, _) = ui.allocate_exact_size(Vec2::new(total_w, h + inset * 2.0), Sense::hover());
    let p = ui.painter();
    p.rect_filled(outer, CornerRadius::same(11), PANEL);
    p.rect_stroke(outer, CornerRadius::same(11), Stroke::new(1.0_f32, BORDER), egui::StrokeKind::Inside);

    let mut rects = Vec::with_capacity(items.len());
    let mut x = outer.left() + inset;
    let mut active_idx = 0usize;
    for (i, ((val, _), &w)) in items.iter().zip(&widths).enumerate() {
        rects.push(Rect::from_min_size(Pos2::new(x, outer.top() + inset), Vec2::new(w, h)));
        if *val == *current {
            active_idx = i;
        }
        x += w;
    }

    let target = rects[active_idx];
    let anim_x = ui.ctx().animate_value_with_time(base_id.with("x"), target.left() - outer.left(), 0.14);
    let anim_w = ui.ctx().animate_value_with_time(base_id.with("w"), target.width(), 0.14);
    let pill_r = Rect::from_min_size(Pos2::new(outer.left() + anim_x, outer.top() + inset), Vec2::new(anim_w, h));
    p.rect_filled(pill_r, CornerRadius::same(8), ACCENT);

    for (i, ((val, lbl), rect)) in items.iter().zip(rects).enumerate() {
        let resp = ui.interact(rect, base_id.with(i), Sense::click());
        let selected = *val == *current;
        let hov = ui.ctx().animate_bool_with_time(resp.id, resp.hovered() && !selected, 0.10);
        if !selected && hov > 0.01 {
            p.rect_filled(rect, CornerRadius::same(8), alpha(CARD_HI, (hov * 150.0) as u8));
        }
        let col = if selected { BG } else { lerp_color(DIM, TEXT, hov) };
        let font = if selected { font_bold(13.0) } else { FontId::proportional(13.0) };
        p.text(rect.center(), Align2::CENTER_CENTER, *lbl, font, col);
        if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() && !selected {
            *current = *val;
            changed = true;
        }
    }
    changed
}

/// Animated pill filter chip (for genres, playlists, etc.).
pub fn filter_chip(ui: &mut Ui, selected: bool, text: &str, color: Color32) -> bool {
    let g = ui.painter().layout_no_wrap(text.to_string(), font_bold(12.5), TEXT);
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(g.size().x + 22.0, 30.0), Sense::click());
    let sel_t = ui.ctx().animate_bool_with_time(resp.id.with("sel"), selected, 0.12);
    let hov_t = ui.ctx().animate_bool_with_time(resp.id.with("hov"), resp.hovered(), 0.10);
    let p = ui.painter();
    let fill = lerp_color(lerp_color(PANEL, CARD_HI, hov_t), alpha(color, 42), sel_t);
    let stroke = lerp_color(lerp_color(BORDER, BORDER_HI, hov_t), color, sel_t);
    let tcol = lerp_color(lerp_color(DIM, TEXT, hov_t), color, sel_t);
    p.rect_filled(rect, CornerRadius::same(15), fill);
    p.rect_stroke(rect, CornerRadius::same(15), Stroke::new(1.0_f32, stroke), egui::StrokeKind::Inside);
    p.text(rect.center(), Align2::CENTER_CENTER, text, if selected { font_bold(12.5) } else { FontId::proportional(12.5) }, tcol);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
}

/// Sleek 4px-track custom slider (replaces chunky default egui Slider).
pub fn slim_slider(ui: &mut Ui, value: &mut f32, min: f32, max: f32, width: f32) -> bool {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, 22.0), Sense::click_and_drag());
    let pad = 7.0;
    let left = rect.left() + pad;
    let right = rect.right() - pad;
    let span = (right - left).max(1.0);
    let mut changed = false;
    if resp.clicked() || resp.dragged() {
        if let Some(pos) = resp.interact_pointer_pos() {
            let f = ((pos.x - left) / span).clamp(0.0, 1.0);
            let nv = min + f * (max - min);
            if (nv - *value).abs() > f32::EPSILON {
                *value = nv;
                changed = true;
            }
        }
    }
    let frac = ((*value - min) / (max - min).max(0.0001)).clamp(0.0, 1.0);
    let h = ui.ctx().animate_bool_with_time(resp.id, resp.hovered() || resp.dragged(), 0.10);
    let p = ui.painter();
    let cy = rect.center().y;
    let track = Rect::from_min_max(Pos2::new(left, cy - 2.0), Pos2::new(right, cy + 2.0));
    p.rect_filled(track, CornerRadius::same(2), BORDER);
    let tx = left + span * frac;
    p.rect_filled(Rect::from_min_max(track.min, Pos2::new(tx.max(left + 2.0), track.max.y)), CornerRadius::same(2), ACCENT);
    if h > 0.01 {
        p.circle_filled(Pos2::new(tx, cy), 9.5, alpha(ACCENT, (h * 65.0) as u8));
    }
    p.circle_filled(Pos2::new(tx, cy), 5.5 + h * 1.0, Color32::WHITE);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    changed
}

/// Sleek rounded XP progress bar (replaces raw egui::ProgressBar).
pub fn xp_bar(ui: &mut Ui, frac: f32, text: &str) {
    let w = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, 22.0), Sense::hover());
    let p = ui.painter();
    let rad = CornerRadius::same(11);
    p.rect_filled(rect, rad, PANEL);
    p.rect_stroke(rect, rad, Stroke::new(1.0_f32, BORDER), egui::StrokeKind::Inside);
    let fw = (w * frac.clamp(0.0, 1.0)).max(if frac > 0.0 { 16.0 } else { 0.0 });
    if fw > 0.0 {
        p.rect_filled(Rect::from_min_size(rect.min, Vec2::new(fw, rect.height())), rad, ACCENT);
    }
    p.text(rect.center(), Align2::CENTER_CENTER, text, font_bold(11.5), TEXT);
}

/// Full-color Twemoji PNG renderer for Emoji mode riddles (cached on disk via Images!).
pub fn emoji_riddle_strip(ui: &mut Ui, images: &mut Images, riddle: &str, icon_size: f32, tiled: bool) {
    let clusters = crate::emoji::split_clusters(riddle);
    let tile = if tiled { icon_size + 22.0 } else { icon_size };
    let gap = if tiled { 12.0 } else { 5.0 };
    let total_w = clusters.len() as f32 * tile + (clusters.len().saturating_sub(1) as f32) * gap;

    ui.allocate_ui_with_layout(
        Vec2::new(total_w.min(ui.available_width()), tile),
        egui::Layout::left_to_right(egui::Align::Center),
        |ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for tok in &clusters {
                let bytes = crate::emoji::twemoji_url(tok).and_then(|u| images.get(&u).map(|b| (u, b)));
                if tiled {
                    let (rect, _) = ui.allocate_exact_size(Vec2::splat(tile), Sense::hover());
                    let p = ui.painter();
                    p.rect_filled(rect, CornerRadius::same(14), CARD);
                    p.rect_stroke(rect, CornerRadius::same(14), Stroke::new(1.0_f32, BORDER), egui::StrokeKind::Inside);
                    if let Some((u, b)) = bytes {
                        let img_r = Rect::from_center_size(rect.center(), Vec2::splat(icon_size));
                        egui::Image::from_bytes(uri(&u), b).paint_at(ui, img_r);
                    } else {
                        p.text(rect.center(), Align2::CENTER_CENTER, tok, FontId::proportional(icon_size * 0.72), TEXT);
                        ui.ctx().request_repaint_after(std::time::Duration::from_millis(80));
                    }
                } else if let Some((u, b)) = bytes {
                    ui.add(egui::Image::from_bytes(uri(&u), b).fit_to_exact_size(Vec2::splat(icon_size)));
                } else {
                    ui.label(RichText::new(tok).size(icon_size * 0.85));
                    ui.ctx().request_repaint_after(std::time::Duration::from_millis(80));
                }
            }
        },
    );
}

pub fn pill(ui: &mut Ui, text: &str, color: Color32) {
    egui::Frame::default()
        .fill(alpha(color, 28))
        .stroke(Stroke::new(1.0_f32, alpha(color, 72)))
        .corner_radius(CornerRadius::same(20))
        .inner_margin(egui::Margin::symmetric(10, 3))
        .show(ui, |ui| ui.label(bold_text(text, 11.5, color)));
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

/// Stitch "Quiz Modes" card with smooth hover animation & arrow slide.
pub fn mode_card(ui: &mut Ui, icon: Icon, name: &str, desc: &str, color: Color32, size: Vec2) -> Response {
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let h = ui.ctx().animate_bool_with_time(resp.id, resp.hovered(), 0.13);
    let p = ui.painter();
    let r = CornerRadius::same(14);

    p.rect_filled(rect, r, lerp_color(CARD, CARD_HI, h));
    p.rect_stroke(
        rect,
        r,
        Stroke::new(1.0_f32 + 0.3_f32 * h, lerp_color(BORDER, alpha(color, 195), h)),
        egui::StrokeKind::Inside,
    );

    let badge = Rect::from_min_size(rect.min + Vec2::new(20.0, 18.0), Vec2::splat(38.0));
    p.rect_filled(badge, CornerRadius::same(10), alpha(color, (32.0 + h * 16.0) as u8));
    p.rect_stroke(badge, CornerRadius::same(10), Stroke::new(1.0_f32, alpha(color, (78.0 + h * 50.0) as u8)), egui::StrokeKind::Inside);
    icons::draw(p, badge.center(), 18.0, icon, color);

    p.text(
        Pos2::new(rect.max.x - 18.0 + 3.0 * h, badge.center().y),
        Align2::RIGHT_CENTER,
        "→",
        FontId::proportional(16.0),
        lerp_color(alpha(DIM, 140), TEXT, h),
    );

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

/// Stitch "Original Modes" card with 3px colored left accent bar & smooth hover animation.
pub fn mode_card_strip(ui: &mut Ui, icon: Icon, name: &str, desc: &str, color: Color32, size: Vec2) -> Response {
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let h = ui.ctx().animate_bool_with_time(resp.id, resp.hovered(), 0.13);
    let p = ui.painter();
    let r = CornerRadius::same(14);

    p.rect_filled(rect, r, lerp_color(CARD, CARD_HI, h));
    p.rect_stroke(
        rect,
        r,
        Stroke::new(1.0_f32 + 0.3_f32 * h, lerp_color(BORDER, alpha(color, 195), h)),
        egui::StrokeKind::Inside,
    );

    let cp = p.with_clip_rect(rect);
    cp.rect_filled(
        Rect::from_min_size(rect.min + Vec2::new(0.0, 8.0), Vec2::new(3.5 + h * 1.0, rect.height() - 16.0)),
        CornerRadius::same(2),
        color,
    );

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
    icons::draw(ui.painter(), rect.center(), size * 0.36, Icon::Music, alpha(Color32::WHITE, 190));
    resp
}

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
    let h = ui.ctx().animate_bool_with_time(resp.id, !disabled && resp.hovered(), 0.11);
    let rect = resp.rect;
    let p = ui.painter();

    if disabled {
        p.rect_filled(rect, rad, Color32::from_black_alpha(155));
        p.rect_stroke(rect, rad, Stroke::new(2.0_f32, alpha(BAD, 190)), egui::StrokeKind::Inside);
        icons::draw(p, rect.center(), 38.0, Icon::Close, BAD);
    } else if h > 0.01 {
        p.rect_stroke(rect.expand(1.5), rad, Stroke::new(2.5_f32, alpha(ACCENT, (h * 255.0) as u8)), egui::StrokeKind::Outside);
        p.rect_filled(rect, rad, alpha(ACCENT, (h * 26.0) as u8));
    } else {
        p.rect_stroke(rect, rad, Stroke::new(1.2_f32, BORDER_HI), egui::StrokeKind::Inside);
    }

    let badge = Rect::from_min_size(rect.min + Vec2::new(8.0, 8.0), Vec2::new(26.0, 24.0));
    p.rect_filled(badge, CornerRadius::same(7), Color32::from_black_alpha(195));
    p.rect_stroke(badge, CornerRadius::same(7), Stroke::new(1.0_f32, alpha(Color32::WHITE, 60)), egui::StrokeKind::Inside);
    p.text(badge.center(), Align2::CENTER_CENTER, format!("{hotkey}"), font_bold(12.5), Color32::WHITE);

    if disabled {
        false
    } else {
        resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
    }
}

pub fn lite_choice_card(ui: &mut Ui, title_txt: &str, artist_txt: &str, width: f32, hotkey: usize, disabled: bool) -> bool {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, 60.0), if disabled { Sense::hover() } else { Sense::click() });
    let h = ui.ctx().animate_bool_with_time(resp.id, !disabled && resp.hovered(), 0.11);
    let p = ui.painter();
    let rad = CornerRadius::same(12);

    let fill = if disabled { alpha(BAD, 24) } else { lerp_color(PANEL, CARD_HI, h) };
    let stroke = if disabled {
        Stroke::new(1.0_f32, alpha(BAD, 90))
    } else {
        Stroke::new(1.0_f32 + 0.5_f32 * h, lerp_color(BORDER, ACCENT, h))
    };
    p.rect_filled(rect, rad, fill);
    p.rect_stroke(rect, rad, stroke, egui::StrokeKind::Inside);

    let badge = Rect::from_min_size(Pos2::new(rect.min.x + 12.0, rect.center().y - 13.0), Vec2::splat(26.0));
    p.rect_filled(badge, CornerRadius::same(7), lerp_color(alpha(DIM, 36), ACCENT, h));
    p.text(
        badge.center(),
        Align2::CENTER_CENTER,
        format!("{hotkey}"),
        font_bold(12.0),
        lerp_color(DIM, BG, h),
    );

    let tl = badge.max.x + 12.0;
    let clip = Rect::from_min_max(Pos2::new(tl, rect.min.y + 6.0), Pos2::new(rect.max.x - 10.0, rect.max.y - 6.0));
    let cp = p.with_clip_rect(clip);
    let t_col = if disabled { DIM } else { TEXT };
    let g1 = cp.layout_no_wrap(title_txt.to_string(), font_bold(14.0), t_col);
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

pub fn equalizer_bars(ui: &mut Ui, playing: bool, width: f32, height: f32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());
    let p = ui.painter();
    let t = ui.input(|i| i.time) as f32;
    let bars = ((width / 9.0) as usize).clamp(12, 32);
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
            if i < (bars * 2) / 3 { ACCENT } else { alpha(ACCENT, 140) }
        } else if i < bars / 2 {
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

pub fn stage_bar(ui: &mut Ui, stages: &[f32; 6], unlocked: usize, playing: Option<f32>, width: f32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 30.0), Sense::hover());
    let p = ui.painter();
    let gap = 8.0;
    let seg_w = ((width - gap * 5.0) / 6.0).max(20.0);

    for i in 0..6 {
        let x = rect.min.x + i as f32 * (seg_w + gap);
        let seg = Rect::from_min_size(Pos2::new(x, rect.min.y + 3.0), Vec2::new(seg_w, 5.0));
        let is_unlocked = i <= unlocked;

        p.rect_filled(seg, CornerRadius::same(3), if is_unlocked { alpha(ACCENT, 115) } else { CARD_HI });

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

pub fn play_button(ui: &mut Ui, playing: bool, loading: bool, size: f32) -> bool {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(size + 12.0), Sense::click());
    let p = ui.painter();
    let c = rect.center();
    let t = ui.input(|i| i.time) as f32;
    let h = ui.ctx().animate_bool_with_time(resp.id, resp.hovered(), 0.11);

    if playing {
        let pulse = (t * 4.0).sin() * 0.5 + 0.5;
        p.circle_filled(c, size / 2.0 + 4.0 + pulse * 4.0, alpha(ACCENT, 55));
        ui.ctx().request_repaint();
    } else {
        p.circle_filled(c, size / 2.0 + 2.5 + h * 3.0, alpha(ACCENT, (24.0 + h * 30.0) as u8));
    }

    let col = if playing { ACCENT2 } else { lerp_color(ACCENT, Color32::WHITE, h * 0.16) };
    p.circle_filled(c, size / 2.0, col);

    let icon_col = if playing { Color32::WHITE } else { BG };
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
                ui.label(bold_text(value, 22.0, color));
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
