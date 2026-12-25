//! The interface kit: the parts every panel shares. Line pictures drawn as shapes, goods with
//! numbers beside them, buttons for the top bar, and the frame of a full menu.

use crate::ui_art::{BRASS, BRASS_BRIGHT, OAK_CARD, OAK_CARD_HOVER, PARCHMENT, PARCHMENT_DIM, UiIconBank};
use bevy_egui::egui;
use egui::{Align2, Color32, CornerRadius, FontId, Painter, Pos2, Rect, Response, Sense, Shape, Stroke, Ui, pos2, vec2};
use sim_core::group_thousands;

/// State colours from the Design Bible, section 15.
pub const GOOD: Color32 = Color32::from_rgb(143, 191, 106);
pub const WARN: Color32 = Color32::from_rgb(224, 168, 60);
pub const BAD: Color32 = Color32::from_rgb(228, 122, 100);
pub const INFO: Color32 = Color32::from_rgb(127, 179, 200);
/// The edge of a card that is there but not in use.
pub const OAK_EDGE: Color32 = Color32::from_rgb(84, 68, 50);

pub const TOP_BAR_H: f32 = 44.0;

/// The part of the screen below the top bar. Windows stay inside it, so the bar is never covered.
pub fn desk(ctx: &egui::Context) -> Rect {
    let mut r = ctx.content_rect();
    r.min.y += TOP_BAR_H + 6.0;
    r.shrink2(vec2(8.0, 4.0))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Glyph {
    Crate,
    Scales,
    Book,
    Pennants,
    Menu,
    Clock,
    Person,
    Pin,
    Up,
    Down,
    Pause,
    Lock,
    Cross,
    Arrow,
    Letter,
    Sound,
    Muted,
}

/// Draws a small line picture into `r`. Shapes stay sharp at every interface size.
pub fn glyph(p: &Painter, r: Rect, g: Glyph, col: Color32) {
    let at = |x: f32, y: f32| pos2(r.left() + r.width() * x, r.top() + r.height() * y);
    let w = (r.width() * 0.09).max(1.2);
    let s = Stroke::new(w, col);
    let line = |pts: &[(f32, f32)]| {
        p.add(Shape::line(pts.iter().map(|(x, y)| at(*x, *y)).collect(), s));
    };
    let closed = |pts: &[(f32, f32)]| {
        p.add(Shape::closed_line(pts.iter().map(|(x, y)| at(*x, *y)).collect(), s));
    };
    let solid = |pts: &[(f32, f32)]| {
        p.add(Shape::convex_polygon(pts.iter().map(|(x, y)| at(*x, *y)).collect(), col, Stroke::NONE));
    };
    match g {
        Glyph::Crate => {
            closed(&[(0.12, 0.2), (0.88, 0.2), (0.88, 0.86), (0.12, 0.86)]);
            line(&[(0.12, 0.42), (0.88, 0.42)]);
            line(&[(0.36, 0.42), (0.36, 0.86)]);
            line(&[(0.64, 0.42), (0.64, 0.86)]);
        }
        Glyph::Scales => {
            line(&[(0.5, 0.1), (0.5, 0.88)]);
            line(&[(0.3, 0.88), (0.7, 0.88)]);
            line(&[(0.14, 0.26), (0.86, 0.26)]);
            closed(&[(0.02, 0.6), (0.3, 0.6), (0.16, 0.28)]);
            closed(&[(0.7, 0.6), (0.98, 0.6), (0.84, 0.28)]);
        }
        Glyph::Book => {
            line(&[(0.5, 0.26), (0.5, 0.86)]);
            line(&[(0.5, 0.26), (0.32, 0.16), (0.08, 0.18), (0.08, 0.76), (0.32, 0.76), (0.5, 0.86)]);
            line(&[(0.5, 0.26), (0.68, 0.16), (0.92, 0.18), (0.92, 0.76), (0.68, 0.76), (0.5, 0.86)]);
        }
        Glyph::Pennants => {
            line(&[(0.2, 0.92), (0.2, 0.1)]);
            solid(&[(0.2, 0.12), (0.58, 0.26), (0.2, 0.42)]);
            line(&[(0.62, 0.92), (0.62, 0.36)]);
            solid(&[(0.62, 0.38), (0.98, 0.52), (0.62, 0.66)]);
        }
        Glyph::Menu => {
            for y in [0.24, 0.5, 0.76] {
                line(&[(0.12, y), (0.88, y)]);
            }
        }
        Glyph::Clock => {
            p.circle_stroke(at(0.5, 0.5), r.width() * 0.42, s);
            line(&[(0.5, 0.24), (0.5, 0.52), (0.7, 0.62)]);
        }
        Glyph::Person => {
            p.circle_filled(at(0.5, 0.28), r.width() * 0.18, col);
            p.add(Shape::convex_polygon(
                vec![at(0.18, 0.92), at(0.2, 0.66), at(0.36, 0.52), at(0.64, 0.52), at(0.8, 0.66), at(0.82, 0.92)],
                col,
                Stroke::NONE,
            ));
        }
        Glyph::Pin => {
            p.circle_filled(at(0.5, 0.32), r.width() * 0.22, col);
            line(&[(0.5, 0.5), (0.5, 0.92)]);
        }
        Glyph::Up => solid(&[(0.5, 0.2), (0.88, 0.76), (0.12, 0.76)]),
        Glyph::Down => solid(&[(0.5, 0.8), (0.12, 0.24), (0.88, 0.24)]),
        Glyph::Pause => {
            p.rect_filled(Rect::from_min_max(at(0.2, 0.16), at(0.42, 0.84)), 1.0, col);
            p.rect_filled(Rect::from_min_max(at(0.58, 0.16), at(0.8, 0.84)), 1.0, col);
        }
        Glyph::Lock => {
            p.rect_filled(Rect::from_min_max(at(0.18, 0.46), at(0.82, 0.9)), 1.5, col);
            line(&[(0.32, 0.46), (0.32, 0.26), (0.42, 0.14), (0.58, 0.14), (0.68, 0.26), (0.68, 0.46)]);
        }
        Glyph::Cross => {
            line(&[(0.22, 0.22), (0.78, 0.78)]);
            line(&[(0.78, 0.22), (0.22, 0.78)]);
        }
        Glyph::Arrow => {
            line(&[(0.08, 0.5), (0.86, 0.5)]);
            line(&[(0.6, 0.26), (0.88, 0.5), (0.6, 0.74)]);
        }
        Glyph::Sound | Glyph::Muted => {
            solid(&[(0.08, 0.36), (0.26, 0.36), (0.5, 0.16), (0.5, 0.84), (0.26, 0.64), (0.08, 0.64)]);
            if g == Glyph::Sound {
                line(&[(0.66, 0.34), (0.74, 0.5), (0.66, 0.66)]);
                line(&[(0.8, 0.2), (0.94, 0.5), (0.8, 0.8)]);
            } else {
                line(&[(0.66, 0.36), (0.94, 0.64)]);
                line(&[(0.94, 0.36), (0.66, 0.64)]);
            }
        }
        Glyph::Letter => {
            closed(&[(0.08, 0.22), (0.92, 0.22), (0.92, 0.8), (0.08, 0.8)]);
            line(&[(0.08, 0.24), (0.5, 0.56), (0.92, 0.24)]);
        }
    }
}

/// One line of text cut to a width, with an ellipsis if it does not fit.
pub fn clipped(p: &Painter, pos: Pos2, text: &str, size: f32, col: Color32, max_w: f32) -> Rect {
    let mut job = egui::text::LayoutJob::simple_singleline(text.to_owned(), FontId::proportional(size), col);
    job.wrap = egui::text::TextWrapping::truncate_at_width(max_w.max(8.0));
    let galley = p.layout_job(job);
    let rect = Rect::from_min_size(pos, galley.size());
    p.galley(pos, galley, col);
    rect
}

pub fn text_w(p: &Painter, text: &str, size: f32) -> f32 {
    p.layout_no_wrap(text.to_owned(), FontId::proportional(size), Color32::WHITE).size().x
}

/// "950", "12,340", "1.2 M" for tight places.
pub fn short_number(n: i64) -> String {
    match n.abs() {
        0..=99_999 => group_thousands(n),
        100_000..=999_999 => format!("{}k", n / 1000),
        _ => format!("{:.1} M", n as f64 / 1_000_000.0),
    }
}

/// How wide `goods_row` would draw these.
pub fn goods_row_w(p: &Painter, size: f32, goods: &[(String, Option<i32>, Color32)]) -> f32 {
    let one = |amount: Option<i32>| {
        let text = amount.map(|n| text_w(p, &group_thousands(n as i64), size * 0.86)).unwrap_or(0.0);
        size + 2.0 + text + size * 0.45
    };
    goods.iter().map(|(_, n, _)| one(*n)).sum::<f32>() - size * 0.45
}

/// A row of goods with numbers beside them, painted at `pos` (its left, vertical centre).
/// Returns where it ended.
pub fn goods_row(
    p: &Painter,
    icons: &UiIconBank,
    pos: Pos2,
    size: f32,
    goods: impl IntoIterator<Item = (String, Option<i32>, Color32)>,
) -> f32 {
    let mut x = pos.x;
    for (id, amount, col) in goods {
        if let Some(tex) = icons.resources.get(&id) {
            let r = Rect::from_min_size(pos2(x, pos.y - size * 0.5), vec2(size, size));
            p.image(tex.id(), r, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
            x += size + 2.0;
        }
        if let Some(n) = amount {
            let r = p.text(
                pos2(x, pos.y),
                Align2::LEFT_CENTER,
                group_thousands(n as i64),
                FontId::proportional(size * 0.86),
                col,
            );
            x = r.right();
        }
        x += size * 0.45;
    }
    x
}

pub fn image(p: &Painter, tex: Option<&egui::TextureHandle>, r: Rect, tint: Color32) {
    if let Some(t) = tex {
        p.image(t.id(), r, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), tint);
    }
}

/// A button for the top bar: a line picture and, where there is room, its name.
pub fn bar_button(ui: &mut Ui, g: Glyph, label: Option<&str>, on: bool, col: Color32) -> Response {
    let h = 30.0;
    let label_w = label.map(|l| text_w(ui.painter(), l, 14.0) + 6.0).unwrap_or(0.0);
    let (r, resp) = ui.allocate_exact_size(vec2(16.0 + label_w + 16.0, h), Sense::click());
    let hot = resp.hovered();
    let (fill, edge) = if on {
        (Color32::from_rgb(98, 72, 36), BRASS_BRIGHT)
    } else if hot {
        (OAK_CARD_HOVER, BRASS_BRIGHT)
    } else {
        (OAK_CARD, OAK_EDGE)
    };
    let p = ui.painter();
    p.rect(r, CornerRadius::same(4), fill, Stroke::new(1.0, edge), egui::StrokeKind::Inside);
    let ink = if on || hot { BRASS_BRIGHT } else { col };
    glyph(p, Rect::from_center_size(pos2(r.left() + 16.0, r.center().y), vec2(16.0, 16.0)), g, ink);
    if let Some(l) = label {
        p.text(pos2(r.left() + 30.0, r.center().y), Align2::LEFT_CENTER, l, FontId::proportional(14.0), ink);
    }
    if hot {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp
}

/// A small capsule with a word in it ("AUTOSAVE", "Playing now").
pub fn tag(p: &Painter, pos: Pos2, text: &str, ink: Color32, fill: Color32) -> Rect {
    let galley = p.layout_no_wrap(text.to_owned(), FontId::proportional(11.0), ink);
    let r = Rect::from_min_size(pos, galley.size() + vec2(12.0, 4.0));
    p.rect_filled(r, CornerRadius::same(7), fill);
    p.galley(r.min + vec2(6.0, 2.0), galley, ink);
    r
}

/// The frame every full menu shares: the world dims behind it, the heading sits on a brass rule,
/// and a click outside or on the cross closes it. Returns whether it should stay open.
pub fn menu(ctx: &egui::Context, id: &str, title: &str, width: f32, body: impl FnOnce(&mut Ui)) -> bool {
    let mut open = true;
    let frame = egui::Frame::new()
        .fill(Color32::from_rgb(38, 30, 22))
        .stroke(Stroke::new(1.5, BRASS))
        .corner_radius(CornerRadius::same(6))
        .inner_margin(egui::Margin::symmetric(20, 16));
    let resp = egui::Modal::new(egui::Id::new(id))
        .frame(frame)
        .backdrop_color(Color32::from_rgba_unmultiplied(16, 12, 8, 150))
        .show(ctx, |ui| {
            ui.set_width(width);
            let (head, _) = ui.allocate_exact_size(vec2(width, 28.0), Sense::hover());
            ui.painter().text(head.left_center(), Align2::LEFT_CENTER, title, FontId::proportional(21.0), BRASS_BRIGHT);
            let cross = Rect::from_center_size(pos2(head.right() - 12.0, head.center().y), vec2(24.0, 24.0));
            let c = ui.interact(cross, ui.id().with("close"), Sense::click()).on_hover_text("Close (Esc)");
            glyph(ui.painter(), cross.shrink(5.0), Glyph::Cross, if c.hovered() { BRASS_BRIGHT } else { PARCHMENT_DIM });
            if c.clicked() {
                open = false;
            }
            let (rule, _) = ui.allocate_exact_size(vec2(width, 3.0), Sense::hover());
            ui.painter().hline(rule.x_range(), rule.center().y, Stroke::new(1.0, BRASS));
            ui.add_space(4.0);
            body(ui);
        });
    open && !resp.backdrop_response.clicked()
}

/// A small heading over a group.
pub fn heading(ui: &mut Ui, text: &str) {
    ui.label(egui::RichText::new(text).size(13.0).strong().color(BRASS_BRIGHT));
}

/// A line of quiet explanation.
pub fn note(ui: &mut Ui, text: impl Into<String>) {
    ui.label(egui::RichText::new(text).size(12.5).color(PARCHMENT_DIM));
}

/// One of a few choices side by side.
pub fn choice(ui: &mut Ui, on: bool, label: &str) -> bool {
    let text = egui::RichText::new(label).size(14.0).color(if on { BRASS_BRIGHT } else { PARCHMENT });
    ui.add(egui::Button::selectable(on, text)).clicked() && !on
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_stay_short_where_room_is_tight() {
        assert_eq!(short_number(950), "950");
        assert_eq!(short_number(12_340), "12,340");
        assert_eq!(short_number(364_900), "364k");
        assert_eq!(short_number(1_874_000), "1.9 M");
    }
}
