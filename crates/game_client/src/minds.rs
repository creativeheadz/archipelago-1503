//! Villager minds: who lives here, how they feel and what is on their mind. A language model on
//! the player's own computer can write the thoughts; how to reach it is set up here and kept.

use crate::kit::{self, BAD, GOOD, Look, OAK_EDGE, Part, WARN};
use crate::npc_mind::{NpcMindConfig, NpcMindManager};
use crate::state::UiState;
use crate::ui_art::{BRASS_BRIGHT, OAK_CARD, OAK_CARD_HOVER, PARCHMENT, PARCHMENT_DIM, UiIconBank, oak_frame};
use bevy_egui::egui;
use egui::{Align2, Color32, CornerRadius, FontId, Sense, Stroke, pos2, vec2};
use sim_core::{ActorKind, NpcProfile, Simulation, UnitFaction};

const W: f32 = 590.0;
const ROW_H: f32 = 42.0;
/// Settings are written this long after the last change, so typing does not write every letter.
const KEEP_AFTER_SECS: f64 = 1.0;

/// Someone was picked from the list.
pub struct Picked {
    pub is_unit: bool,
    pub id: u32,
    pub at: (f32, f32),
}

/// Ready-made addresses: a label, where the model answers, and its name there.
const READY_MADE: [(&str, &str, &str); 4] = [
    ("Gemma 3, small", "http://127.0.0.1:11434/v1/chat/completions", "gemma3:1b"),
    ("Gemma 3, tiny", "http://127.0.0.1:11434/v1/chat/completions", "gemma3:270m"),
    ("Qwen 2.5, tiny", "http://127.0.0.1:11434/v1/chat/completions", "qwen2.5:0.5b"),
    ("llama.cpp", "http://127.0.0.1:8080/v1/chat/completions", "gemma-4-12b"),
];

/// Writes the settings a moment after they change, whether or not the window is still open.
pub fn keep_settings(ctx: &egui::Context, mind: &mut NpcMindManager) {
    let id = egui::Id::new("minds_changed_at");
    let now = ctx.input(|i| i.time);
    if mind.config == mind.kept {
        return;
    }
    let seen: Option<(NpcMindConfig, f64)> = ctx.data(|d| d.get_temp(id));
    match seen {
        Some((c, t)) if c == mind.config => {
            if now - t >= KEEP_AFTER_SECS {
                mind.config.save();
                mind.kept = mind.config.clone();
                ctx.data_mut(|d| d.remove::<(NpcMindConfig, f64)>(id));
            }
        }
        _ => {
            ctx.data_mut(|d| d.insert_temp(id, (mind.config.clone(), now)));
        }
    }
}

pub fn draw_minds(
    ctx: &egui::Context,
    sim: &Simulation,
    ui_state: &mut UiState,
    mind: &mut NpcMindManager,
    icons: &UiIconBank,
) -> Option<Picked> {
    if !ui_state.show_npc_panel {
        return None;
    }
    let desk = kit::desk(ctx);
    let mut open = true;
    let mut picked = None;
    egui::Window::new("Villager minds")
        .id(kit::panel_id("minds"))
        .open(&mut open)
        .frame(oak_frame())
        .collapsible(false)
        .resizable(false)
        .default_pos(desk.min + vec2(4.0, 4.0))
        .constrain_to(desk)
        .show(ctx, |ui| {
            ui.set_width(W);
            kit::note(ui, "Everyone in the realm has a mood, a wish and something on their mind. Click a name to go to them.");
            draw_model(ui, mind, icons);
            ui.add_space(2.0);
            let folk = folk(sim);
            let room = (desk.bottom() - ui.cursor().top() - 16.0).max(180.0);
            egui::ScrollArea::vertical().max_height(room).min_scrolled_height(room).show_rows(ui, ROW_H, folk.len(), |ui, range| {
                ui.set_width(W);
                ui.spacing_mut().item_spacing.y = 3.0;
                for f in &folk[range] {
                    let on = if f.is_unit { ui_state.selected_unit_ids.contains(&f.id) } else { ui_state.selected_actor_id == Some(f.id) };
                    if draw_person(ui, f, on) {
                        picked = Some(Picked { is_unit: f.is_unit, id: f.id, at: f.at });
                    }
                }
            });
        });
    ui_state.show_npc_panel = open;
    picked
}

struct Person<'a> {
    is_unit: bool,
    id: u32,
    at: (f32, f32),
    mind: &'a NpcProfile,
}

/// Everyone with a mind of their own; those with a complaint first, then the lonely.
fn folk(sim: &Simulation) -> Vec<Person<'_>> {
    let townsfolk = sim.actors.iter().filter(|a| a.kind != ActorKind::MarketCart).filter_map(|a| {
        Some(Person { is_unit: false, id: a.id, at: (a.x, a.y), mind: a.profile.as_ref()? })
    });
    let units = sim.units.iter().filter(|u| !u.is_ship && u.faction == UnitFaction::Player).filter_map(|u| {
        Some(Person { is_unit: true, id: u.id, at: (u.x, u.y), mind: u.profile.as_ref()? })
    });
    let mut all: Vec<Person> = townsfolk.chain(units).collect();
    all.sort_by_key(|f| (f.mind.complaints.is_empty(), !f.mind.is_lonely(), f.is_unit, f.id));
    all
}

fn draw_person(ui: &mut egui::Ui, f: &Person, on: bool) -> bool {
    let (r, resp) = ui.allocate_exact_size(vec2(W - 12.0, ROW_H), Sense::click());
    let p = ui.painter();
    let hot = resp.hovered();
    p.rect_filled(r, CornerRadius::same(4), if hot || on { OAK_CARD_HOVER } else { OAK_CARD });
    if on {
        p.rect_stroke(r, CornerRadius::same(4), Stroke::new(1.0, BRASS_BRIGHT), egui::StrokeKind::Inside);
    }
    let x = r.left() + 10.0;
    let name = p.text(pos2(x, r.top() + 4.0), Align2::LEFT_TOP, &f.mind.name, FontId::proportional(14.5), BRASS_BRIGHT);
    let trade = p.text(
        pos2(name.right() + 8.0, r.top() + 5.0),
        Align2::LEFT_TOP,
        format!("{}, {}", f.mind.role_title, f.mind.mood),
        FontId::proportional(13.0),
        PARCHMENT_DIM,
    );
    let (word, col) = match (f.mind.complaints.first(), f.mind.is_lonely()) {
        (Some(what), _) => (capital(what), WARN),
        (None, true) => ("Lonely".into(), WARN),
        _ => (f.mind.intent.label().to_string(), PARCHMENT_DIM),
    };
    let w = kit::text_w(p, &word, 11.0) + 12.0;
    if trade.right() + w + 20.0 < r.right() {
        kit::tag(p, pos2(r.right() - w - 8.0, r.top() + 5.0), &word, col, Color32::from_rgb(28, 21, 15));
    }
    kit::clipped(p, pos2(x, r.top() + 22.0), &format!("\"{}\"", f.mind.thought), 13.0, PARCHMENT, r.width() - 20.0);
    if hot {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp.clicked()
}

fn draw_model(ui: &mut egui::Ui, mind: &mut NpcMindManager, icons: &UiIconBank) {
    egui::Frame::new()
        .fill(OAK_CARD)
        .stroke(Stroke::new(1.0, OAK_EDGE))
        .corner_radius(5.0)
        .inner_margin(egui::Margin::symmetric(11, 8))
        .show(ui, |ui| {
            ui.set_width(W - 24.0);
            ui.checkbox(&mut mind.config.enabled, "Let a language model write their thoughts");
            if !mind.config.enabled {
                kit::note(
                    ui,
                    "Optional. The villagers have thoughts of their own without it. If a language model runs on this computer, it can write new ones for them.",
                );
                return;
            }
            let row = |ui: &mut egui::Ui, label: &str, body: &mut dyn FnMut(&mut egui::Ui)| {
                ui.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(vec2(76.0, 26.0), Sense::hover());
                    ui.painter().text(r.left_center(), Align2::LEFT_CENTER, label, FontId::proportional(13.5), PARCHMENT_DIM);
                    body(ui);
                });
            };
            let c = &mut mind.config;
            row(ui, "Ready-made", &mut |ui| {
                for (label, address, model) in READY_MADE {
                    if kit::choice(ui, c.endpoint_url == address && c.model == model, label) {
                        c.endpoint_url = address.into();
                        c.model = model.into();
                    }
                }
            });
            row(ui, "Address", &mut |ui| {
                ui.add(egui::TextEdit::singleline(&mut c.endpoint_url).desired_width(450.0));
            });
            row(ui, "Model", &mut |ui| {
                ui.add(egui::TextEdit::singleline(&mut c.model).desired_width(170.0));
                ui.add_space(10.0);
                ui.label(egui::RichText::new("Key").size(13.5).color(PARCHMENT_DIM));
                ui.add(egui::TextEdit::singleline(&mut c.api_key).password(true).desired_width(170.0).hint_text("only if it asks for one"))
                    .on_hover_text("Kept in a file on this computer, and sent only to the address above.");
            });
            row(ui, "Asks", &mut |ui| {
                if kit::choice(ui, c.on_demand_only, "Only when I click someone") {
                    c.on_demand_only = true;
                }
                if kit::choice(ui, !c.on_demand_only, "Now and then for everyone") {
                    c.on_demand_only = false;
                }
            });
            row(ui, "Pauses", &mut |ui| {
                ui.add_enabled(
                    !c.on_demand_only,
                    egui::DragValue::new(&mut c.interval_secs).range(5.0..=120.0).fixed_decimals(0).suffix(" s"),
                )
                .on_hover_text("The least time between one question and the next");
                ui.label(egui::RichText::new("between questions,").size(13.5).color(PARCHMENT_DIM));
                ui.add(egui::DragValue::new(&mut c.per_npc_cooldown_secs).range(30.0..=300.0).fixed_decimals(0).suffix(" s"))
                    .on_hover_text("The least time before the same villager is asked again");
                ui.label(egui::RichText::new("before the same one again").size(13.5).color(PARCHMENT_DIM));
            });
            let (text, col) = match (&mind.last_error, mind.last_latency_ms) {
                (Some(_), _) => ("No answer came from that address. Is the model running there?".to_string(), BAD),
                (None, Some(ms)) => (
                    format!("{} answers so far. The last one took {:.1} s.", mind.total_queries, ms as f32 / 1000.0),
                    GOOD,
                ),
                (None, None) if mind.in_flight => ("Waiting for the first answer.".to_string(), PARCHMENT_DIM),
                (None, None) => ("No questions asked yet. Click a villager in the town to ask one.".to_string(), PARCHMENT_DIM),
            };
            ui.horizontal(|ui| {
                let resp = ui.label(egui::RichText::new(text).size(13.0).color(col));
                if let Some(err) = &mind.last_error {
                    resp.on_hover_text(err);
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if kit::act(ui, icons, &[Part::Say("Back to the first settings")], Look::Plain, true).clicked() {
                        mind.config = NpcMindConfig { enabled: true, ..Default::default() };
                    }
                });
            });
        });
}

/// The card of the villager who is selected: how they are, and what is on their mind.
pub fn draw_mind_card(
    ui: &mut egui::Ui,
    sim: &Simulation,
    mind: &mut NpcMindManager,
    icons: &UiIconBank,
    is_unit: bool,
    id: u32,
    who: &NpcProfile,
) {
    ui.separator();
    ui.horizontal_wrapped(|ui| {
        ui.label(egui::RichText::new(&who.name).size(16.5).strong().color(BRASS_BRIGHT));
        ui.label(egui::RichText::new(&who.role_title).size(14.0).color(PARCHMENT_DIM));
    });
    ui.label(egui::RichText::new(format!("\"{}\"", who.thought)).size(14.0).italics().color(PARCHMENT));
    ui.label(
        egui::RichText::new(format!("{}, and {} today. {}.", capital(&who.traits.join(" and ")), who.mood, who.intent.label()))
            .size(13.5)
            .color(PARCHMENT_DIM),
    );
    for what in &who.complaints {
        ui.label(egui::RichText::new(format!("{}.", capital(what))).size(13.5).color(WARN));
    }
    let bar = |ui: &mut egui::Ui, label: &str, part: f32, col: Color32, tip: String| {
        let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width().min(260.0), 18.0), Sense::hover());
        let p = ui.painter();
        p.text(r.left_center(), Align2::LEFT_CENTER, label, FontId::proportional(13.0), PARCHMENT_DIM);
        let mut track = r;
        track.min = pos2(r.left() + 78.0, r.center().y - 4.0);
        track.max.y = r.center().y + 4.0;
        p.rect_filled(track, CornerRadius::same(4), Color32::from_rgb(24, 18, 13));
        let mut full = track;
        full.set_width(track.width() * part.clamp(0.0, 1.0));
        p.rect_filled(full, CornerRadius::same(4), col);
        resp.on_hover_text(tip);
    };
    let near = match who.nearby_people {
        0 => "Nobody is near.".to_string(),
        1 => "One other is near.".to_string(),
        n => format!("{} others are near.", n),
    };
    let col = if who.energy < 0.35 { WARN } else { GOOD };
    bar(ui, "Energy", who.energy, col, format!("{:.0} of 100", who.energy * 100.0));
    let company = 1.0 - who.loneliness;
    let col = if who.is_lonely() { WARN } else { GOOD };
    bar(ui, "Company", company, col, format!("{:.0} of 100. {}", company * 100.0, near));
    if mind.config.enabled && kit::act(ui, icons, &[Part::Say("Ask what is on their mind")], Look::Plain, !mind.in_flight).clicked() {
        mind.request_npc_thought(sim, is_unit, id);
    }
    ui.collapsing("Their character sheet", |ui| {
        if let Ok(pretty) = serde_json::to_string_pretty(who) {
            egui::ScrollArea::vertical().id_salt(("character_sheet", id)).max_height(150.0).show(ui, |ui| {
                ui.label(egui::RichText::new(pretty).monospace().size(12.5).color(PARCHMENT_DIM));
            });
        }
    });
}

/// The same words as the start of a sentence.
fn capital(text: &str) -> String {
    let mut letters = text.chars();
    letters.next().map(|c| c.to_uppercase().chain(letters).collect()).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn those_with_a_complaint_come_first() {
        let packs = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data/packs");
        let mut sim = Simulation::new(packs, None, 1503, true).unwrap();
        for _ in 0..40 {
            sim.step(0.1);
        }
        let last = sim.units.iter().rposition(|u| u.profile.is_some() && !u.is_ship && u.faction == UnitFaction::Player).unwrap();
        for p in sim.actors.iter_mut().filter_map(|a| a.profile.as_mut()).chain(sim.units.iter_mut().filter_map(|u| u.profile.as_mut())) {
            p.complaints.clear();
            p.loneliness = 0.0;
        }
        sim.units[last].profile.as_mut().unwrap().complaints.push("No bread".into());
        let id = sim.units[last].id;
        let all = folk(&sim);
        assert!(all.len() > 1);
        assert!(all[0].is_unit && all[0].id == id);
        assert_eq!(capital("no Tavern in town"), "No Tavern in town");
    }
}
