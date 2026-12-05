//! Crisp vector geometric icons drawn with egui::Painter (replaces monochrome/tofu emojis in UI chrome).

use egui::{Color32, CornerRadius, Painter, Pos2, Rect, Shape, Stroke, Vec2};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Icon {
    Music,
    Playlist,
    Infinity,
    Shuffle,
    Trophy,
    UpDown,
    Sparkle,
    Bolt,
    Heart,
    Calendar,
    Users,
    Swords,
    Library,
    Speaker,
    SpeakerMute,
    Play,
    Clock,
    Flame,
    Search,
    Close,
    Trash,
    Edit,
    Refresh,
    Copy,
    Skip,
    Flag,
    Home,
    Settings,
    Mic,
    Alert,
}

pub fn draw(p: &Painter, c: Pos2, size: f32, icon: Icon, col: Color32) {
    let r = size * 0.5;
    let sw = (size * 0.095).clamp(1.4, 2.4);
    let st = Stroke::new(sw, col);
    let pt = |dx: f32, dy: f32| Pos2::new(c.x + dx * r, c.y + dy * r);

    match icon {
        Icon::Music => {
            // Two beamed eighth notes
            p.line_segment([pt(-0.35, 0.45), pt(-0.35, -0.48)], st);
            p.line_segment([pt(0.45, 0.30), pt(0.45, -0.62)], st);
            p.line_segment([pt(-0.35, -0.48), pt(0.45, -0.62)], Stroke::new(sw * 1.4, col));
            p.circle_filled(pt(-0.52, 0.48), r * 0.22, col);
            p.circle_filled(pt(0.28, 0.34), r * 0.22, col);
        }
        Icon::Playlist => {
            // Three lines + small note on right
            p.line_segment([pt(-0.65, -0.42), pt(0.15, -0.42)], st);
            p.line_segment([pt(-0.65, 0.0), pt(0.15, 0.0)], st);
            p.line_segment([pt(-0.65, 0.42), pt(-0.05, 0.42)], st);
            p.line_segment([pt(0.48, 0.35), pt(0.48, -0.45)], st);
            p.line_segment([pt(0.48, -0.45), pt(0.75, -0.32)], st);
            p.circle_filled(pt(0.32, 0.40), r * 0.20, col);
        }
        Icon::Infinity => {
            p.circle_stroke(pt(-0.36, 0.0), r * 0.34, st);
            p.circle_stroke(pt(0.36, 0.0), r * 0.34, st);
        }
        Icon::Shuffle => {
            p.line_segment([pt(-0.65, 0.38), pt(0.60, -0.38)], st);
            p.line_segment([pt(-0.65, -0.38), pt(0.60, 0.38)], st);
            // Arrowheads
            p.line_segment([pt(0.32, -0.44), pt(0.64, -0.40)], st);
            p.line_segment([pt(0.56, -0.10), pt(0.64, -0.40)], st);
            p.line_segment([pt(0.32, 0.44), pt(0.64, 0.40)], st);
            p.line_segment([pt(0.56, 0.10), pt(0.64, 0.40)], st);
        }
        Icon::Trophy => {
            let cup = Rect::from_min_max(pt(-0.42, -0.58), pt(0.42, 0.08));
            p.rect_stroke(cup, CornerRadius { nw: 2, ne: 2, sw: 6, se: 6 }, st, egui::StrokeKind::Middle);
            p.line_segment([pt(0.0, 0.08), pt(0.0, 0.52)], st);
            p.line_segment([pt(-0.35, 0.54), pt(0.35, 0.54)], st);
            p.line_segment([pt(-0.64, -0.38), pt(-0.42, -0.38)], st);
            p.line_segment([pt(-0.64, -0.38), pt(-0.56, -0.08)], st);
            p.line_segment([pt(0.64, -0.38), pt(0.42, -0.38)], st);
            p.line_segment([pt(0.64, -0.38), pt(0.56, -0.08)], st);
        }
        Icon::UpDown => {
            // Up arrow left, down arrow right
            p.line_segment([pt(-0.32, 0.55), pt(-0.32, -0.52)], st);
            p.line_segment([pt(-0.58, -0.22), pt(-0.32, -0.54)], st);
            p.line_segment([pt(-0.06, -0.22), pt(-0.32, -0.54)], st);
            p.line_segment([pt(0.32, -0.55), pt(0.32, 0.52)], st);
            p.line_segment([pt(0.06, 0.22), pt(0.32, 0.54)], st);
            p.line_segment([pt(0.58, 0.22), pt(0.32, 0.54)], st);
        }
        Icon::Sparkle => {
            // Paw / Busya 4-dot + pad mark (matches Stitch!)
            p.circle_filled(pt(0.0, 0.22), r * 0.28, col);
            p.circle_filled(pt(-0.46, -0.10), r * 0.14, col);
            p.circle_filled(pt(-0.18, -0.44), r * 0.15, col);
            p.circle_filled(pt(0.18, -0.44), r * 0.15, col);
            p.circle_filled(pt(0.46, -0.10), r * 0.14, col);
        }
        Icon::Bolt => {
            let pts = vec![pt(0.12, -0.72), pt(-0.46, 0.08), pt(0.02, 0.08), pt(-0.14, 0.72), pt(0.48, -0.08), pt(0.0, -0.08)];
            p.add(Shape::closed_line(pts, st));
        }
        Icon::Heart => {
            let pts = vec![
                pt(0.0, 0.62),
                pt(-0.58, 0.04),
                pt(-0.62, -0.34),
                pt(-0.32, -0.56),
                pt(0.0, -0.28),
                pt(0.32, -0.56),
                pt(0.62, -0.34),
                pt(0.58, 0.04),
            ];
            p.add(Shape::closed_line(pts, st));
        }
        Icon::Calendar => {
            let box_r = Rect::from_min_max(pt(-0.56, -0.42), pt(0.56, 0.58));
            p.rect_stroke(box_r, CornerRadius::same(3), st, egui::StrokeKind::Middle);
            p.line_segment([pt(-0.56, -0.12), pt(0.56, -0.12)], st);
            p.line_segment([pt(-0.26, -0.62), pt(-0.26, -0.34)], st);
            p.line_segment([pt(0.26, -0.62), pt(0.26, -0.34)], st);
        }
        Icon::Users => {
            p.circle_stroke(pt(-0.22, -0.30), r * 0.24, st);
            p.line_segment([pt(-0.64, 0.50), pt(-0.46, 0.16)], st);
            p.line_segment([pt(-0.46, 0.16), pt(0.04, 0.16)], st);
            p.line_segment([pt(0.04, 0.16), pt(0.20, 0.50)], st);
            p.circle_stroke(pt(0.34, -0.22), r * 0.19, st);
            p.line_segment([pt(0.22, 0.18), pt(0.56, 0.18)], st);
            p.line_segment([pt(0.56, 0.18), pt(0.68, 0.48)], st);
        }
        Icon::Swords => {
            p.line_segment([pt(-0.55, 0.55), pt(0.58, -0.58)], st);
            p.line_segment([pt(-0.52, 0.20), pt(-0.20, 0.52)], st);
            p.line_segment([pt(0.55, 0.55), pt(-0.58, -0.58)], st);
            p.line_segment([pt(0.52, 0.20), pt(0.20, 0.52)], st);
        }
        Icon::Library => {
            p.line_segment([pt(-0.52, -0.52), pt(-0.52, 0.52)], st);
            p.line_segment([pt(-0.14, -0.52), pt(-0.14, 0.52)], st);
            p.line_segment([pt(0.22, -0.46), pt(0.54, 0.50)], st);
        }
        Icon::Speaker | Icon::SpeakerMute => {
            let pts = vec![pt(-0.60, -0.24), pt(-0.24, -0.24), pt(0.16, -0.56), pt(0.16, 0.56), pt(-0.24, 0.24), pt(-0.60, 0.24)];
            p.add(Shape::closed_line(pts, st));
            if icon == Icon::Speaker {
                p.line_segment([pt(0.42, -0.24), pt(0.52, 0.0)], st);
                p.line_segment([pt(0.52, 0.0), pt(0.42, 0.24)], st);
            } else {
                p.line_segment([pt(0.36, -0.26), pt(0.68, 0.26)], st);
                p.line_segment([pt(0.68, -0.26), pt(0.36, 0.26)], st);
            }
        }
        Icon::Play => {
            let pts = vec![pt(-0.35, -0.52), pt(0.55, 0.0), pt(-0.35, 0.52)];
            p.add(Shape::convex_polygon(pts, col, Stroke::NONE));
        }
        Icon::Clock => {
            p.circle_stroke(c, r * 0.62, st);
            p.line_segment([c, pt(0.0, -0.36)], st);
            p.line_segment([c, pt(0.28, 0.14)], st);
        }
        Icon::Flame => {
            let pts = vec![pt(0.0, -0.66), pt(0.42, -0.06), pt(0.34, 0.44), pt(0.0, 0.64), pt(-0.34, 0.44), pt(-0.42, -0.06)];
            p.add(Shape::closed_line(pts, st));
        }
        Icon::Search => {
            p.circle_stroke(pt(-0.14, -0.14), r * 0.44, st);
            p.line_segment([pt(0.20, 0.20), pt(0.58, 0.58)], st);
        }
        Icon::Close => {
            p.line_segment([pt(-0.45, -0.45), pt(0.45, 0.45)], st);
            p.line_segment([pt(0.45, -0.45), pt(-0.45, 0.45)], st);
        }
        Icon::Trash => {
            p.line_segment([pt(-0.55, -0.38), pt(0.55, -0.38)], st);
            p.line_segment([pt(-0.20, -0.58), pt(0.20, -0.58)], st);
            p.rect_stroke(Rect::from_min_max(pt(-0.38, -0.38), pt(0.38, 0.56)), CornerRadius::same(2), st, egui::StrokeKind::Middle);
            p.line_segment([pt(-0.14, -0.14), pt(-0.14, 0.34)], st);
            p.line_segment([pt(0.14, -0.14), pt(0.14, 0.34)], st);
        }
        Icon::Edit => {
            p.line_segment([pt(-0.48, 0.48), pt(0.38, -0.38)], st);
            p.line_segment([pt(0.16, -0.56), pt(0.56, -0.16)], st);
            p.line_segment([pt(-0.52, 0.52), pt(-0.18, 0.46)], st);
        }
        Icon::Refresh => {
            p.circle_stroke(c, r * 0.52, st);
            p.line_segment([pt(0.36, -0.52), pt(0.58, -0.16)], st);
            p.line_segment([pt(0.16, -0.22), pt(0.58, -0.16)], st);
        }
        Icon::Copy => {
            p.rect_stroke(Rect::from_min_max(pt(-0.48, -0.24), pt(0.22, 0.56)), CornerRadius::same(2), st, egui::StrokeKind::Middle);
            p.line_segment([pt(-0.16, -0.24), pt(-0.16, -0.54)], st);
            p.line_segment([pt(-0.16, -0.54), pt(0.52, -0.54)], st);
            p.line_segment([pt(0.52, -0.54), pt(0.52, 0.24)], st);
            p.line_segment([pt(0.52, 0.24), pt(0.22, 0.24)], st);
        }
        Icon::Skip => {
            let pts = vec![pt(-0.52, -0.46), pt(0.18, 0.0), pt(-0.52, 0.46)];
            p.add(Shape::convex_polygon(pts, col, Stroke::NONE));
            p.line_segment([pt(0.42, -0.46), pt(0.42, 0.46)], Stroke::new(sw * 1.2, col));
        }
        Icon::Flag => {
            p.line_segment([pt(-0.40, 0.62), pt(-0.40, -0.58)], st);
            p.rect_stroke(Rect::from_min_max(pt(-0.40, -0.56), pt(0.50, 0.02)), CornerRadius::same(2), st, egui::StrokeKind::Middle);
        }
        Icon::Home => {
            p.line_segment([pt(-0.62, -0.02), pt(0.0, -0.60)], st);
            p.line_segment([pt(0.0, -0.60), pt(0.62, -0.02)], st);
            p.line_segment([pt(-0.44, -0.08), pt(-0.44, 0.56)], st);
            p.line_segment([pt(0.44, -0.08), pt(0.44, 0.56)], st);
            p.line_segment([pt(-0.44, 0.56), pt(0.44, 0.56)], st);
        }
        Icon::Settings => {
            p.circle_stroke(c, r * 0.26, st);
            p.circle_stroke(c, r * 0.56, st);
        }
        Icon::Mic => {
            p.rect_stroke(Rect::from_min_max(pt(-0.24, -0.62), pt(0.24, 0.08)), CornerRadius::same(6), st, egui::StrokeKind::Middle);
            p.line_segment([pt(-0.44, -0.06), pt(-0.44, 0.24)], st);
            p.line_segment([pt(0.44, -0.06), pt(0.44, 0.24)], st);
            p.line_segment([pt(-0.44, 0.24), pt(0.44, 0.24)], st);
            p.line_segment([pt(0.0, 0.24), pt(0.0, 0.58)], st);
            p.line_segment([pt(-0.26, 0.58), pt(0.26, 0.58)], st);
        }
        Icon::Alert => {
            let pts = vec![pt(0.0, -0.62), pt(0.62, 0.54), pt(-0.62, 0.54)];
            p.add(Shape::closed_line(pts, st));
            p.line_segment([pt(0.0, -0.18), pt(0.0, 0.16)], st);
            p.circle_filled(pt(0.0, 0.36), r * 0.09, col);
        }
    }
}

/// Allocates a tiny inline vector icon widget.
pub fn inline(ui: &mut egui::Ui, icon: Icon, size: f32, col: Color32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), egui::Sense::hover());
    draw(ui.painter(), rect.center(), size, icon, col);
}
