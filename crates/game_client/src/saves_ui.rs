//! Saved realms on screen, the same on the title screen and in the game. Saves are grouped by
//! realm. The player's own saves are sheets of paper with a chart of the isles and a wax seal; the
//! autosaves are plain dark entries with a clock.

use crate::autosave::{Chart, RealmKey, RealmShelf, SaveEntry, format_relative_age, shelve_by_realm};
use crate::chronicle_ui::{INK, INK_DIM, PAPER, PAPER_EDGE, SEAL, SEAL_DARK, STAMP};
use crate::kit::{self, BAD, Glyph, OAK_EDGE, glyph};
use crate::state::UiState;
use crate::ui_art::{BRASS_BRIGHT, OAK_CARD_HOVER, OAK_PANEL, PARCHMENT, PARCHMENT_DIM};
use bevy_egui::egui;
use egui::{Align2, Color32, ColorImage, CornerRadius, FontId, Rect, Sense, Stroke, TextureHandle, TextureOptions, pos2, vec2};
use sim_core::group_thousands;
use std::collections::HashMap;
use std::path::PathBuf;

/// What the player asked for in the list this frame.
pub enum SaveAction {
    Load(SaveEntry),
    /// Give a save another name, or keep an autosave under one.
    Rename(PathBuf, String),
    Delete(PathBuf),
}

/// Charts drawn for the list, kept until the save behind them changes.
#[derive(Default)]
pub struct ChartShelf(HashMap<PathBuf, (u64, Option<TextureHandle>)>);

impl ChartShelf {
    fn get(&mut self, ctx: &egui::Context, e: &SaveEntry) -> Option<TextureHandle> {
        let raw = e.meta.as_ref()?.chart.as_ref()?;
        let stamp = e.modified_unix_secs;
        match self.0.get(&e.path) {
            Some((s, tex)) if *s == stamp => tex.clone(),
            _ => {
                let tex = Chart::decode(raw).map(|c| {
                    ctx.load_texture(format!("chart_{}", e.stem), paint_chart(&c), TextureOptions::LINEAR)
                });
                self.0.insert(e.path.clone(), (stamp, tex.clone()));
                tex
            }
        }
    }
}

/// An old chart: pale seas, inked coasts, the town in red.
fn paint_chart(c: &Chart) -> ColorImage {
    const S: usize = 3;
    let colour = |v: u8| match v {
        Chart::DEEP => Color32::from_rgb(148, 176, 178),
        Chart::SHALLOW => Color32::from_rgb(172, 196, 190),
        Chart::SAND => Color32::from_rgb(222, 200, 148),
        Chart::GRASS => Color32::from_rgb(178, 182, 118),
        Chart::FOREST => Color32::from_rgb(134, 150, 92),
        Chart::ROCK => Color32::from_rgb(160, 146, 124),
        Chart::ROAD => Color32::from_rgb(196, 160, 108),
        Chart::TOWN => Color32::from_rgb(168, 58, 44),
        Chart::RIVAL => Color32::from_rgb(64, 78, 122),
        _ => Color32::from_rgb(204, 188, 152),
    };
    let sea = |v: u8| matches!(v, Chart::DEEP | Chart::SHALLOW);
    let land = |v: u8| !sea(v) && v != Chart::UNKNOWN;
    let ink = Color32::from_rgb(104, 82, 58);
    let (w, h) = (c.width * S, c.height * S);
    let at = |x: i32, y: i32| {
        if x < 0 || y < 0 || x as usize >= c.width || y as usize >= c.height {
            Chart::UNKNOWN
        } else {
            c.cells[y as usize * c.width + x as usize]
        }
    };
    let mut px = Vec::with_capacity(w * h);
    for y in 0..h {
        for x in 0..w {
            let (cx, cy) = ((x / S) as i32, (y / S) as i32);
            let v = at(cx, cy);
            // Ink the edge of a land cell where the sea begins.
            let (ex, ey) = (x % S, y % S);
            let shore = land(v)
                && ((ex == 0 && sea(at(cx - 1, cy)))
                    || (ex == S - 1 && sea(at(cx + 1, cy)))
                    || (ey == 0 && sea(at(cx, cy - 1)))
                    || (ey == S - 1 && sea(at(cx, cy + 1))));
            px.push(if shore { ink } else { colour(v) });
        }
    }
    ColorImage::new([w, h], px)
}

/// "Autumn 2025 · 364 people · 12,340 gold"
fn state_line(e: &SaveEntry) -> String {
    let Some(m) = &e.meta else {
        return "From an older version".to_string();
    };
    let mut parts: Vec<String> = m.date_label.clone().into_iter().collect();
    parts.push(format!("{} people", group_thousands(m.population as i64)));
    parts.push(format!("{} gold", kit::short_number(m.gold as i64)));
    parts.join(" · ")
}

/// Draws the realms and their saves. `playing` marks the realm on screen behind the menu.
pub fn draw_shelves(
    ui: &mut egui::Ui,
    ui_state: &mut UiState,
    playing: Option<(RealmKey, String)>,
    width: f32,
    max_h: f32,
) -> Option<SaveAction> {
    let mut action = None;
    let shelves = shelve_by_realm(&ui_state.saves_cache, playing.as_ref().map(|p| p.0));
    let newest = ui_state.saves_cache.first().map(|e| e.path.clone());
    egui::ScrollArea::vertical().id_salt("save_shelves").max_height(max_h).show(ui, |ui| {
        ui.set_width(width);
        ui.spacing_mut().item_spacing.y = 5.0;
        for (i, shelf) in shelves.iter().enumerate() {
            if i > 0 {
                ui.add_space(9.0);
            }
            let here = playing.as_ref().filter(|p| Some(p.0) == shelf.key);
            draw_shelf_head(ui, shelf, here.map(|p| p.1.as_str()), width);
            for e in &shelf.saves {
                let latest = newest.as_ref() == Some(&e.path);
                draw_player_save(ui, ui_state, e, latest, width, &mut action);
            }
            for e in &shelf.autosaves {
                let latest = newest.as_ref() == Some(&e.path);
                draw_autosave(ui, ui_state, e, &shelf.name, latest, width, &mut action);
            }
        }
    });
    action
}

fn draw_shelf_head(ui: &mut egui::Ui, shelf: &RealmShelf, playing: Option<&str>, width: f32) {
    let (r, _) = ui.allocate_exact_size(vec2(width, 24.0), Sense::hover());
    let p = ui.painter();
    let name = playing.filter(|n| !n.is_empty()).unwrap_or(&shelf.name);
    let t = kit::clipped(p, pos2(r.left(), r.top() + 1.0), name, 17.0, BRASS_BRIGHT, width * 0.5);
    let mut x = t.right() + 10.0;
    if playing.is_some() {
        x = kit::tag(p, pos2(x, r.top() + 5.0), "Playing now", Color32::from_rgb(30, 40, 20), kit::GOOD).right() + 8.0;
    }
    if let Some(m) = shelf.newest().and_then(|e| e.meta.as_ref()) {
        let mut parts: Vec<String> = m.tier_name.clone().into_iter().collect();
        parts.push(m.map_size_name.clone());
        parts.push(if m.peaceful_mode { "Peaceful".into() } else { "Skirmish".into() });
        kit::clipped(p, pos2(x, r.top() + 5.0), &parts.join(" · "), 12.5, PARCHMENT_DIM, r.right() - x);
    }
}

/// A small button painted on a row. `quiet` ones are words alone.
fn row_button(ui: &mut egui::Ui, id: egui::Id, right: f32, cy: f32, text: &str, look: Look) -> (egui::Response, f32) {
    let w = kit::text_w(ui.painter(), text, 13.0) + if look.fill.is_some() { 20.0 } else { 10.0 };
    let r = Rect::from_min_size(pos2(right - w, cy - 12.0), vec2(w, 24.0));
    let resp = ui.interact(r, id, Sense::click());
    let hot = resp.hovered();
    let p = ui.painter();
    if let Some(fill) = look.fill {
        let edge = if hot { BRASS_BRIGHT } else { look.edge };
        p.rect(r, CornerRadius::same(4), fill, Stroke::new(1.0, edge), egui::StrokeKind::Inside);
    }
    let ink = if hot { look.hot } else { look.ink };
    p.text(r.center(), Align2::CENTER_CENTER, text, FontId::proportional(13.0), ink);
    if look.fill.is_none() && hot {
        p.hline((r.left() + 5.0)..=(r.right() - 5.0), r.bottom() - 4.0, Stroke::new(1.0, ink));
    }
    if hot {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    (resp, r.left() - 4.0)
}

#[derive(Clone, Copy)]
struct Look {
    fill: Option<Color32>,
    edge: Color32,
    ink: Color32,
    hot: Color32,
}

const ON_PAPER: Look = Look { fill: Some(STAMP), edge: PAPER_EDGE, ink: PARCHMENT, hot: BRASS_BRIGHT };
const PAPER_WORD: Look = Look { fill: None, edge: PAPER_EDGE, ink: INK_DIM, hot: INK };
const PAPER_DANGER: Look = Look { fill: None, edge: PAPER_EDGE, ink: Color32::from_rgb(150, 52, 40), hot: SEAL };
const ON_OAK: Look = Look { fill: Some(Color32::from_rgb(58, 46, 34)), edge: OAK_EDGE, ink: PARCHMENT, hot: BRASS_BRIGHT };
const OAK_WORD: Look = Look { fill: None, edge: OAK_EDGE, ink: PARCHMENT_DIM, hot: PARCHMENT };
const OAK_DANGER: Look = Look { fill: None, edge: OAK_EDGE, ink: BAD, hot: Color32::from_rgb(255, 160, 140) };

/// The buttons at the right end of a row. Returns where they begin.
fn row_buttons(
    ui: &mut egui::Ui,
    ui_state: &mut UiState,
    e: &SaveEntry,
    right: f32,
    cy: f32,
    looks: (Look, Look, Look),
    keep_name: Option<&str>,
    action: &mut Option<SaveAction>,
) -> f32 {
    let id = |what: &str| egui::Id::new(("save_row", &e.path, what));
    let (solid, word, danger) = looks;
    if ui_state.delete_confirm_path.as_ref() == Some(&e.path) {
        let (no, x) = row_button(ui, id("no"), right, cy, "Cancel", solid);
        let (yes, x) = row_button(ui, id("yes"), x, cy, "Delete it for good", danger);
        if yes.clicked() {
            *action = Some(SaveAction::Delete(e.path.clone()));
        }
        if no.clicked() {
            ui_state.delete_confirm_path = None;
        }
        return x;
    }
    let (load, x) = row_button(ui, id("load"), right, cy, "Load", solid);
    if load.clicked() {
        *action = Some(SaveAction::Load(e.clone()));
    }
    let (name, x) = row_button(ui, id("name"), x, cy, if keep_name.is_some() { "Keep" } else { "Rename" }, word);
    let name = match keep_name {
        Some(_) => name.on_hover_text("Give it a name and keep it as a save of your own"),
        None => name,
    };
    if name.clicked() {
        ui_state.rename_target_path = Some(e.path.clone());
        ui_state.rename_draft = keep_name.unwrap_or(&e.display_name).to_string();
        ui_state.delete_confirm_path = None;
    }
    let (del, x) = row_button(ui, id("delete"), x, cy, "Delete", danger);
    if del.clicked() {
        ui_state.delete_confirm_path = Some(e.path.clone());
        ui_state.rename_target_path = None;
    }
    x
}

/// The line for typing a save's new name, in place of the row's own text.
fn name_editor(ui: &mut egui::Ui, ui_state: &mut UiState, e: &SaveEntry, r: Rect, action: &mut Option<SaveAction>) {
    let mut child = ui.new_child(
        egui::UiBuilder::new().max_rect(r).layout(egui::Layout::left_to_right(egui::Align::Center)),
    );
    let edit = child.add(
        egui::TextEdit::singleline(&mut ui_state.rename_draft)
            .desired_width((r.width() - 170.0).max(120.0))
            .hint_text("A name for this save"),
    );
    if !edit.has_focus() && !edit.lost_focus() {
        edit.request_focus();
    }
    let enter = edit.lost_focus() && child.input(|i| i.key_pressed(egui::Key::Enter));
    if child.button("Keep").clicked() || enter {
        *action = Some(SaveAction::Rename(e.path.clone(), ui_state.rename_draft.clone()));
    }
    if child.button("Cancel").clicked() {
        ui_state.rename_target_path = None;
        ui_state.rename_draft.clear();
    }
}

fn draw_player_save(
    ui: &mut egui::Ui,
    ui_state: &mut UiState,
    e: &SaveEntry,
    latest: bool,
    width: f32,
    action: &mut Option<SaveAction>,
) {
    const H: f32 = 82.0;
    let (r, _) = ui.allocate_exact_size(vec2(width, H), Sense::hover());
    let chart = ui_state.charts.get(ui.ctx(), e);
    let p = ui.painter().clone();
    p.rect(r, CornerRadius::same(4), PAPER, Stroke::new(1.5, PAPER_EDGE), egui::StrokeKind::Inside);

    // The chart of the isles, with the seal over its corner
    let cr = Rect::from_min_size(r.min + vec2(9.0, 9.0), vec2(84.0, H - 18.0));
    p.rect_filled(cr, CornerRadius::same(1), Color32::from_rgb(204, 188, 152));
    if let Some(tex) = &chart {
        let s = tex.size_vec2();
        let k = (cr.width() / s.x).min(cr.height() / s.y);
        kit::image(&p, Some(tex), Rect::from_center_size(cr.center(), s * k), Color32::WHITE);
    }
    p.rect_stroke(cr, CornerRadius::same(1), Stroke::new(1.0, INK_DIM), egui::StrokeKind::Inside);
    let c = cr.right_bottom() + vec2(-3.0, -5.0);
    p.circle_filled(c, 11.5, SEAL_DARK);
    p.circle_filled(c, 10.0, SEAL);
    p.circle_stroke(c, 7.0, Stroke::new(1.0, SEAL_DARK));
    let initial = e.display_name.chars().find(|c| c.is_alphanumeric()).unwrap_or('A').to_uppercase().to_string();
    p.text(c, Align2::CENTER_CENTER, initial, FontId::proportional(10.5), Color32::from_rgb(232, 170, 150));

    let x = cr.right() + 16.0;
    let right = r.right() - 10.0;
    if ui_state.rename_target_path.as_ref() == Some(&e.path) {
        name_editor(ui, ui_state, e, Rect::from_min_max(pos2(x, r.top() + 8.0), pos2(right, r.top() + 40.0)), action);
        return;
    }
    let age = p.text(
        pos2(right, r.top() + 17.0),
        Align2::RIGHT_CENTER,
        format_relative_age(e.modified_unix_secs),
        FontId::proportional(13.0),
        INK_DIM,
    );
    let t = kit::clipped(&p, pos2(x, r.top() + 7.0), &e.display_name, 18.0, INK, age.left() - x - 70.0);
    if latest {
        kit::tag(&p, pos2(t.right() + 9.0, t.center().y - 8.0), "Latest", PARCHMENT, STAMP);
    }
    let from = row_buttons(ui, ui_state, e, right, r.bottom() - 20.0, (ON_PAPER, PAPER_WORD, PAPER_DANGER), None, action);
    let tier = e.meta.as_ref().and_then(|m| m.tier_name.clone()).unwrap_or_default();
    kit::clipped(&p, pos2(x, r.top() + 32.0), &tier, 13.0, INK_DIM, right - x);
    kit::clipped(&p, pos2(x, r.bottom() - 28.0), &state_line(e), 13.0, INK, from - x - 6.0);
}

fn draw_autosave(
    ui: &mut egui::Ui,
    ui_state: &mut UiState,
    e: &SaveEntry,
    realm: &str,
    latest: bool,
    width: f32,
    action: &mut Option<SaveAction>,
) {
    let (r, resp) = ui.allocate_exact_size(vec2(width, 34.0), Sense::hover());
    let p = ui.painter().clone();
    let fill = if resp.contains_pointer() { OAK_CARD_HOVER } else { OAK_PANEL };
    p.rect(r, CornerRadius::same(3), fill, Stroke::new(1.0, OAK_EDGE), egui::StrokeKind::Inside);
    let gr = Rect::from_center_size(pos2(r.left() + 20.0, r.center().y), vec2(16.0, 16.0));
    glyph(&p, gr, Glyph::Clock, PARCHMENT_DIM);
    let x = r.left() + 38.0;
    let right = r.right() - 8.0;
    if ui_state.rename_target_path.as_ref() == Some(&e.path) {
        name_editor(ui, ui_state, e, Rect::from_min_max(pos2(x, r.top()), pos2(right, r.bottom())), action);
        return;
    }
    let from =
        row_buttons(ui, ui_state, e, right, r.center().y, (ON_OAK, OAK_WORD, OAK_DANGER), Some(realm), action);
    let tag = kit::tag(&p, pos2(x, r.center().y - 8.0), "AUTOSAVE", PARCHMENT_DIM, Color32::from_rgb(62, 50, 38));
    let mut x = tag.right() + 9.0;
    if latest {
        x = kit::tag(&p, pos2(x, r.center().y - 8.0), "Latest", PARCHMENT, Color32::from_rgb(98, 72, 36)).right() + 9.0;
    }
    let age = kit::clipped(&p, pos2(x, r.center().y - 8.5), &format_relative_age(e.modified_unix_secs), 13.5, PARCHMENT, 110.0);
    kit::clipped(&p, pos2(age.right() + 12.0, r.center().y - 8.0), &state_line(e), 12.5, PARCHMENT_DIM, from - age.right() - 18.0);
}

/// The key to the list, for its foot.
pub fn legend(ui: &mut egui::Ui) {
    kit::note(ui, "Sealed pages are your own saves. The dark entries are autosaves: the game keeps the last three of each realm.");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_chart_is_painted_with_an_inked_coast() {
        let c = Chart { width: 3, height: 1, cells: vec![Chart::DEEP, Chart::GRASS, Chart::TOWN] };
        let img = paint_chart(&c);
        assert_eq!(img.size, [9, 3]);
        assert_eq!(img.pixels[3], Color32::from_rgb(104, 82, 58), "the coast");
        assert_ne!(img.pixels[4], img.pixels[3]);
        assert_eq!(img.pixels[8], Color32::from_rgb(168, 58, 44), "the town");
    }
}
