//! The title screen: continue the latest realm, found a new one under a charter, load a saved
//! realm, or leave. The world turns slowly behind it.

use crate::autosave::{SaveEntry, format_relative_age, shelve_by_realm};
use crate::saves_ui::{self, SaveAction};
use crate::state::UiState;
use crate::ui_art::{BRASS, BRASS_BRIGHT, OAK_CARD, OAK_CARD_HOVER, OAK_DARK, PARCHMENT, PARCHMENT_DIM};
use bevy_egui::egui;
use egui::{Color32, CornerRadius, Stroke};
use sim_core::{CHARTER_KINDS, CharterKind, MapSizePreset, Simulation};

/// What the player picked on the title screen.
pub enum TitleAction {
    /// Back to the realm already on screen (the title was opened from the Game Menu).
    Resume,
    Load(SaveEntry),
    /// Rename or delete a save from the list.
    Edit(SaveAction),
    Found,
    Quit,
}

pub const PAGE_MAIN: u8 = 0;
pub const PAGE_FOUND: u8 = 1;
pub const PAGE_LOAD: u8 = 2;

const PANEL_W: f32 = 430.0;
/// The list of saves needs more room than the buttons.
const LOAD_W: f32 = 680.0;

/// A seed for a new realm: different every time, never zero.
pub fn fresh_seed() -> u64 {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(1503);
    (nanos ^ (nanos >> 17)) % 1_000_000 + 1
}

/// A name for a new realm, the same every time for the same seed.
pub fn name_for_seed(seed: u64) -> String {
    const FIRST: [&str; 20] = [
        "Ash", "Salt", "Gull", "Thorn", "Wren", "Heron", "Alder", "Fen", "Kestrel", "Merrow", "Elder", "Raven",
        "Sand", "Hazel", "Winter", "Amber", "Otter", "Linden", "Copper", "Marsh",
    ];
    const LAST: [&str; 14] =
        ["mere", "haven", "holm", "wick", "ness", "ford", "combe", "fleet", "strand", "by", "stead", "moor", "sound", "gate"];
    let mixed = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 32;
    let (a, b) = (mixed as usize % FIRST.len(), (mixed as usize / FIRST.len()) % LAST.len());
    format!("{}{}", FIRST[a], LAST[b])
}

/// Turns to the page for founding a realm, with new isles and a name for them.
pub fn open_found_page(ui_state: &mut UiState) {
    ui_state.title_page = PAGE_FOUND;
    ui_state.new_seed = fresh_seed();
    ui_state.new_realm_name = name_for_seed(ui_state.new_seed);
    ui_state.new_name_typed = false;
}

/// "Guildfolk · Summer 1551 · autosaved 5 min ago"
pub fn save_line(entry: &SaveEntry) -> String {
    let mut parts: Vec<String> = Vec::new();
    if let Some(m) = &entry.meta {
        parts.extend(m.tier_name.clone());
        parts.extend(m.date_label.clone());
    }
    let what = if entry.is_autosave { "autosaved" } else { "saved" };
    parts.push(format!("{} {}", what, format_relative_age(entry.modified_unix_secs)));
    parts.join(" · ")
}

pub fn big_button(ui: &mut egui::Ui, label: &str, sub: Option<&str>, enabled: bool) -> egui::Response {
    const PAD_X: f32 = 16.0;
    const PAD_Y: f32 = 8.5;
    const LINE_GAP: f32 = 3.0;

    let btn_w = ui.available_width().min(PANEL_W).max(160.0);
    let text_w = (btn_w - PAD_X * 2.0).max(60.0);
    let title_galley = ui.painter().layout(
        label.to_owned(),
        egui::FontId::proportional(18.0),
        Color32::PLACEHOLDER,
        text_w,
    );
    let sub_galley = sub.map(|s| {
        ui.painter().layout(
            s.to_owned(),
            egui::FontId::proportional(13.0),
            Color32::PLACEHOLDER,
            text_w,
        )
    });
    let title_h = title_galley.size().y;
    let content_h = match &sub_galley {
        Some(sg) => title_h + LINE_GAP + sg.size().y,
        None => title_h,
    };
    let min_h = if sub_galley.is_some() { 54.0 } else { 40.0 };
    let h = (content_h + PAD_Y * 2.0).ceil().max(min_h);

    let (rect, resp) = ui.allocate_exact_size(
        egui::vec2(btn_w, h),
        if enabled { egui::Sense::click() } else { egui::Sense::hover() },
    );
    let hovered = enabled && resp.hovered();
    let fill = if hovered { OAK_CARD_HOVER } else { OAK_CARD };
    let p = ui.painter();
    p.rect_filled(rect, CornerRadius::same(4), fill);
    p.rect_stroke(
        rect,
        CornerRadius::same(4),
        Stroke::new(if hovered { 1.6 } else { 1.0 }, if hovered { BRASS_BRIGHT } else { BRASS }),
        egui::StrokeKind::Inside,
    );
    let text_col = if enabled { PARCHMENT } else { PARCHMENT_DIM.gamma_multiply(0.7) };
    let top_y = (rect.center().y - content_h * 0.5).max(rect.top() + 4.0);
    let cp = ui.painter_at(rect.shrink(2.0));
    cp.galley(
        egui::pos2(rect.left() + PAD_X, top_y),
        title_galley,
        if hovered { BRASS_BRIGHT } else { text_col },
    );
    if let Some(sg) = sub_galley {
        let sub_col = if enabled { PARCHMENT_DIM } else { PARCHMENT_DIM.gamma_multiply(0.7) };
        cp.galley(
            egui::pos2(rect.left() + PAD_X, top_y + title_h + LINE_GAP),
            sg,
            sub_col,
        );
    }
    if hovered {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp
}

/// Shades the left of the screen so the panel reads against the moving world.
fn paint_shade(ctx: &egui::Context) {
    let screen = ctx.content_rect();
    let painter = ctx.layer_painter(egui::LayerId::new(egui::Order::Background, egui::Id::new("title_shade")));
    let mut mesh = egui::Mesh::default();
    let dark = Color32::from_rgba_unmultiplied(22, 17, 12, 225);
    let clear = Color32::from_rgba_unmultiplied(22, 17, 12, 0);
    let mid = screen.left() + screen.width() * 0.62;
    let i = mesh.vertices.len() as u32;
    mesh.colored_vertex(screen.left_top(), dark);
    mesh.colored_vertex(egui::pos2(mid, screen.top()), clear);
    mesh.colored_vertex(egui::pos2(mid, screen.bottom()), clear);
    mesh.colored_vertex(screen.left_bottom(), dark);
    mesh.add_triangle(i, i + 1, i + 2);
    mesh.add_triangle(i, i + 2, i + 3);
    painter.add(egui::Shape::mesh(mesh));
}

fn heading(ui: &mut egui::Ui, width: f32) {
    ui.label(egui::RichText::new("ARCHIPELAGO").size(46.0).strong().color(BRASS_BRIGHT));
    ui.label(
        egui::RichText::new("A chronicle of the isles, 1480 to the network age")
            .size(15.0)
            .italics()
            .color(PARCHMENT_DIM),
    );
    ui.add_space(6.0);
    let (rule, _) = ui.allocate_exact_size(egui::vec2(width, 2.0), egui::Sense::hover());
    ui.painter().hline(rule.x_range(), rule.center().y, Stroke::new(1.0, BRASS));
    ui.add_space(10.0);
}

/// Draws the title screen; returns what the player chose this frame.
pub fn draw_title(ctx: &egui::Context, ui_state: &mut UiState, sim: &Simulation, version: &str) -> Option<TitleAction> {
    paint_shade(ctx);
    let panel_w = if ui_state.title_page == PAGE_LOAD { LOAD_W.min(ctx.content_rect().width() * 0.88) } else { PANEL_W };
    let mut action = None;
    let screen = ctx.content_rect();
    let max_h = (screen.height() - 120.0).max(300.0);
    egui::Area::new(egui::Id::new("title_panel"))
        .anchor(egui::Align2::LEFT_CENTER, [screen.width() * 0.06, 0.0])
        .order(egui::Order::Foreground)
        .show(ctx, |ui| {
            egui::Frame::new()
                .fill(OAK_DARK.gamma_multiply(0.92))
                .stroke(Stroke::new(1.5, BRASS))
                .corner_radius(CornerRadius::same(6))
                .inner_margin(egui::Margin::same(20))
                .show(ui, |ui| {
                    ui.set_width(panel_w - 40.0);
                    ui.set_max_width(panel_w - 40.0);
                    ui.set_max_height(max_h);
                    heading(ui, panel_w - 40.0);
                    match ui_state.title_page {
                        PAGE_FOUND => draw_found_page(ui, ui_state, sim, &mut action),
                        PAGE_LOAD => draw_load_page(ui, ui_state, &mut action, panel_w - 40.0, max_h - 190.0),
                        _ => draw_main_page(ui, ui_state, &mut action),
                    }
                    ui.add_space(8.0);
                    ui.label(
                        egui::RichText::new(format!("v{} · an independent island city-builder", version))
                            .size(11.5)
                            .color(PARCHMENT_DIM),
                    );
                });
        });
    action
}

fn draw_main_page(ui: &mut egui::Ui, ui_state: &mut UiState, action: &mut Option<TitleAction>) {
    if ui_state.title_from_game && big_button(ui, "Return to Your Realm", Some("Pick up where you left off"), true).clicked() {
        *action = Some(TitleAction::Resume);
    }
    ui.add_space(4.0);
    let shelves = shelve_by_realm(&ui_state.saves_cache, None);
    if !ui_state.title_from_game {
        // The realm played last, from its newest save of either kind.
        match shelves.first().and_then(|s| Some((s.name.clone(), s.newest()?.clone()))) {
            Some((realm, entry)) => {
                if big_button(ui, &format!("Continue {}", realm), Some(&save_line(&entry)), true).clicked() {
                    *action = Some(TitleAction::Load(entry));
                }
            }
            None => {
                big_button(ui, "Continue", Some("No saved realm yet"), false);
            }
        }
    }
    ui.add_space(4.0);
    if big_button(ui, "Found a New Realm", Some("Choose the isles, the mode and the Crown's charter"), true).clicked() {
        open_found_page(ui_state);
    }
    ui.add_space(4.0);
    let n = ui_state.saves_cache.len();
    let sub = match (shelves.len(), n) {
        (_, 0) => "No saves yet".to_string(),
        (_, 1) => "One save".to_string(),
        (1, n) => format!("{} saves of one realm", n),
        (r, n) => format!("{} saves of {} realms", n, r),
    };
    if big_button(ui, "Load a Saved Realm", Some(&sub), n > 0).clicked() {
        ui_state.title_page = PAGE_LOAD;
    }
    ui.add_space(4.0);
    if big_button(ui, "Leave the Isles", None, true).clicked() {
        *action = Some(TitleAction::Quit);
    }
}

fn chip(ui: &mut egui::Ui, on: bool, label: &str) -> bool {
    let text = egui::RichText::new(label).size(14.0).color(if on { BRASS_BRIGHT } else { PARCHMENT });
    ui.add(egui::Button::selectable(on, text)).clicked()
}

fn draw_found_page(ui: &mut egui::Ui, ui_state: &mut UiState, sim: &Simulation, action: &mut Option<TitleAction>) {
    ui.label(egui::RichText::new("Found a New Realm").size(20.0).strong().color(PARCHMENT));
    ui.add_space(6.0);
    ui.label(egui::RichText::new("The name").size(13.0).color(PARCHMENT_DIM));
    if ui
        .add(
            egui::TextEdit::singleline(&mut ui_state.new_realm_name)
                .desired_width(PANEL_W - 60.0)
                .char_limit(40)
                .font(egui::FontId::proportional(16.0))
                .hint_text(name_for_seed(ui_state.new_seed)),
        )
        .changed()
    {
        ui_state.new_name_typed = true;
    }
    ui.add_space(6.0);
    ui.label(egui::RichText::new("The isles").size(13.0).color(PARCHMENT_DIM));
    ui.horizontal_wrapped(|ui| {
        for preset in [
            MapSizePreset::Standard,
            MapSizePreset::Large,
            MapSizePreset::Huge,
            MapSizePreset::Grand,
            MapSizePreset::Continental,
        ] {
            let short = match preset {
                MapSizePreset::Standard => "Standard",
                MapSizePreset::Large => "Large",
                MapSizePreset::Huge => "Huge",
                MapSizePreset::Grand => "Grand",
                MapSizePreset::Continental => "Continental",
            };
            if chip(ui, ui_state.new_map_size == preset, short) {
                ui_state.new_map_size = preset;
            }
        }
    });
    ui.label(egui::RichText::new(ui_state.new_map_size.label()).size(12.5).color(PARCHMENT_DIM));
    ui.add_space(6.0);
    ui.label(egui::RichText::new("The mode").size(13.0).color(PARCHMENT_DIM));
    ui.horizontal(|ui| {
        if chip(ui, ui_state.new_peaceful, "Peaceful builder") {
            ui_state.new_peaceful = true;
        }
        if chip(ui, !ui_state.new_peaceful, "Skirmish with raiders") {
            ui_state.new_peaceful = false;
        }
    });
    ui.add_space(6.0);
    ui.label(egui::RichText::new("The Crown's charter").size(13.0).color(PARCHMENT_DIM));
    for kind in CHARTER_KINDS {
        // Rivals are placed when the world is made, so every charter is offered here; the
        // monument charter needs its pack.
        if kind == CharterKind::GreatLighthouse && !sim.charter_available(kind) {
            continue;
        }
        let on = ui_state.new_charter == kind;
        let resp = egui::Frame::new()
            .fill(if on { OAK_CARD_HOVER } else { OAK_CARD })
            .stroke(Stroke::new(1.0, if on { BRASS_BRIGHT } else { Color32::TRANSPARENT }))
            .corner_radius(CornerRadius::same(4))
            .inner_margin(egui::Margin::symmetric(10, 5))
            .show(ui, |ui| {
                ui.set_width(PANEL_W - 62.0);
                ui.label(egui::RichText::new(kind.title()).size(15.0).strong().color(if on { BRASS_BRIGHT } else { PARCHMENT }));
                ui.label(egui::RichText::new(kind.summary()).size(12.5).color(PARCHMENT_DIM));
            })
            .response
            .interact(egui::Sense::click());
        if resp.clicked() {
            ui_state.new_charter = kind;
        }
        if resp.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        ui.add_space(2.0);
    }
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new(format!("Seed {}", ui_state.new_seed)).size(12.5).color(PARCHMENT_DIM));
        if ui.small_button("Other isles").on_hover_text("A different seed: different islands").clicked() {
            ui_state.new_seed = fresh_seed();
            if !ui_state.new_name_typed {
                ui_state.new_realm_name = name_for_seed(ui_state.new_seed);
            }
        }
    });
    ui.add_space(8.0);
    if big_button(ui, "Found the Realm", Some("The first families come ashore in the spring of 1480"), true).clicked() {
        *action = Some(TitleAction::Found);
    }
    ui.add_space(4.0);
    if ui.add(egui::Button::new(egui::RichText::new("Back").size(14.0).color(PARCHMENT_DIM)).frame(false)).clicked() {
        ui_state.title_page = PAGE_MAIN;
    }
}

fn draw_load_page(
    ui: &mut egui::Ui,
    ui_state: &mut UiState,
    action: &mut Option<TitleAction>,
    width: f32,
    max_h: f32,
) {
    ui.label(egui::RichText::new("Load a Saved Realm").size(20.0).strong().color(PARCHMENT));
    ui.add_space(4.0);
    match saves_ui::draw_shelves(ui, ui_state, None, width, max_h.max(160.0)) {
        Some(SaveAction::Load(entry)) => *action = Some(TitleAction::Load(entry)),
        Some(edit) => *action = Some(TitleAction::Edit(edit)),
        None => {}
    }
    ui.add_space(4.0);
    saves_ui::legend(ui);
    if ui.add(egui::Button::new(egui::RichText::new("Back").size(14.0).color(PARCHMENT_DIM)).frame(false)).clicked() {
        ui_state.title_page = PAGE_MAIN;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::autosave::SaveMetadata;
    use std::path::PathBuf;

    #[test]
    fn seeds_are_never_zero_and_saves_read_plainly() {
        for _ in 0..50 {
            assert!(fresh_seed() > 0);
        }
        let entry = SaveEntry {
            path: PathBuf::from("/tmp/x.json"),
            stem: "x".into(),
            display_name: "Isles of Ashmere".into(),
            is_autosave: true,
            is_legacy: false,
            modified_unix_secs: 0,
            meta: Some(SaveMetadata {
                display_name: "Isles of Ashmere".into(),
                map_width: 128,
                map_height: 96,
                map_size_name: "Large".into(),
                population: 212,
                gold: 900,
                seed: 7,
                peaceful_mode: true,
                sim_time: 60.0,
                saved_unix_secs: 0,
                is_autosave: true,
                tier_name: Some("Guildfolk".into()),
                date_label: Some("Summer 1551".into()),
                realm_name: None,
                chart: None,
            }),
        };
        assert_eq!(save_line(&entry), "Guildfolk · Summer 1551 · autosaved some time ago");
    }

    #[test]
    fn a_realm_is_named_after_its_seed_and_the_names_vary() {
        assert_eq!(name_for_seed(1503), name_for_seed(1503));
        let names: std::collections::HashSet<String> = (1..400u64).map(name_for_seed).collect();
        assert!(names.len() > 150, "only {} names", names.len());
    }

    #[test]
    fn long_save_subtitles_wrap_inside_menu_buttons() {
        let ctx = egui::Context::default();
        let mut short_rect = egui::Rect::NOTHING;
        let mut long_rect = egui::Rect::NOTHING;
        let long_sub = "Autosave #3 · Digital Citizens · Autumn 2025 · Continental (320×240) · 364 people · autosave";
        let mut long_galley_w = 0.0_f32;
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
            ui.set_width(PANEL_W - 40.0);
            ui.set_max_width(PANEL_W - 40.0);
            short_rect = big_button(ui, "Load a Saved Realm", Some("6 saved realms"), true).rect;
            long_rect = big_button(ui, "Continue", Some(long_sub), true).rect;
            long_galley_w = ui
                .painter()
                .layout(
                    long_sub.to_owned(),
                    egui::FontId::proportional(13.0),
                    Color32::PLACEHOLDER,
                    (PANEL_W - 40.0) - 32.0,
                )
                .size()
                .x;
        });
        out.textures_delta.clear();
        assert!((short_rect.width() - (PANEL_W - 40.0)).abs() < 1.0);
        assert!((long_rect.width() - (PANEL_W - 40.0)).abs() < 1.0);
        assert!(
            long_galley_w <= (PANEL_W - 40.0) - 32.0 + 0.5,
            "wrapped subtitle width {} exceeded button inner width",
            long_galley_w
        );
        assert!(
            long_rect.height() > short_rect.height(),
            "wrapped subtitle should grow button height ({} vs {})",
            long_rect.height(),
            short_rect.height()
        );
    }
}
