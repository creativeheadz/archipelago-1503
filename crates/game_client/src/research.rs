//! Research: what the scholars can study now, what waits for a building, and what is done.

use crate::kit::{self, GOOD, OAK_EDGE, WARN};
use crate::state::UiState;
use crate::ui_art::{BRASS, BRASS_BRIGHT, OAK_CARD, OAK_PANEL, PARCHMENT, PARCHMENT_DIM, UiIconBank, oak_frame};
use bevy_egui::egui;
use egui::{CornerRadius, Stroke, vec2};
use sim_core::{SimCommand, Simulation};

/// The subjects the realm can know of, open ones first, and how many belong to later ages.
fn subjects(sim: &Simulation) -> (Vec<String>, usize) {
    let mut ids: Vec<(u8, usize, String)> = Vec::new();
    let mut later = 0;
    for (i, id) in sim.registry.tech_order.iter().enumerate() {
        let tech = &sim.registry.techs[id];
        let done = sim.economy.researched_techs.contains(id);
        let known = sim.registry.buildings.get(&tech.required_building).is_none_or(|b| sim.is_building_known(b));
        if !done && !known {
            later += 1;
            continue;
        }
        let rank = if done { 2 } else if has_school(sim, &tech.required_building) { 0 } else { 1 };
        ids.push((rank, i, id.clone()));
    }
    ids.sort();
    (ids.into_iter().map(|(_, _, id)| id).collect(), later)
}

fn has_school(sim: &Simulation, def_id: &str) -> bool {
    sim.buildings.iter().any(|b| b.def_id == def_id && b.owner_culture_id.is_none())
}

/// Draws the window. Returns whether something was clicked, for the sound.
pub fn draw_research(ctx: &egui::Context, sim: &mut Simulation, ui_state: &mut UiState, icons: &UiIconBank) -> bool {
    if !ui_state.show_tech_panel {
        return false;
    }
    const W: f32 = 500.0;
    let desk = kit::desk(ctx);
    let mut open = true;
    let mut start: Option<String> = None;
    egui::Window::new("Research")
        .id(kit::panel_id("research"))
        .open(&mut open)
        .frame(oak_frame())
        .collapsible(false)
        .resizable(false)
        .default_pos(desk.min + vec2(4.0, 4.0))
        .constrain_to(desk)
        .show(ctx, |ui| {
            ui.set_width(W);
            let active = sim.economy.active_research.as_ref();
            match active {
                Some(a) => {
                    let frac = (a.progress_seconds / a.total_seconds).clamp(0.0, 1.0);
                    let name = sim.registry.techs.get(&a.tech_id).map(|t| t.name.as_str()).unwrap_or(&a.tech_id);
                    ui.label(egui::RichText::new(format!("The scholars are studying {}.", name)).color(PARCHMENT));
                    ui.add(egui::ProgressBar::new(frac).desired_width(W).desired_height(12.0).fill(BRASS));
                }
                None => kit::note(ui, "The scholars are free. They study one subject at a time."),
            }
            ui.add_space(4.0);
            let (ids, later) = subjects(sim);
            let room = (desk.height() - 130.0).max(200.0);
            egui::ScrollArea::vertical().max_height(room).min_scrolled_height(room).show(ui, |ui| {
                ui.set_width(W);
                ui.spacing_mut().item_spacing.y = 5.0;
                for id in &ids {
                    let tech = &sim.registry.techs[id];
                    let done = sim.economy.researched_techs.contains(id);
                    let school = sim.registry.buildings.get(&tech.required_building);
                    let ready = has_school(sim, &tech.required_building);
                    egui::Frame::new()
                        .fill(if ready && !done { OAK_CARD } else { OAK_PANEL })
                        .stroke(Stroke::new(1.0, if ready && !done { BRASS } else { OAK_EDGE }))
                        .corner_radius(CornerRadius::same(4))
                        .inner_margin(egui::Margin::symmetric(9, 7))
                        .show(ui, |ui| {
                            ui.set_width(W - 20.0);
                            ui.horizontal(|ui| {
                                if let Some(tex) = school.and_then(|b| icons.building_icon(&b.id, &b.archetype)) {
                                    let tint = if done || !ready { 120 } else { 255 };
                                    ui.add(
                                        egui::Image::new((tex.id(), vec2(34.0, 34.0)))
                                            .tint(egui::Color32::from_white_alpha(tint)),
                                    );
                                }
                                ui.vertical(|ui| {
                                    ui.set_width(W - 220.0);
                                    ui.spacing_mut().item_spacing.y = 2.0;
                                    ui.label(
                                        egui::RichText::new(&tech.name)
                                            .size(15.0)
                                            .color(if done { PARCHMENT_DIM } else { PARCHMENT }),
                                    );
                                    ui.label(egui::RichText::new(&tech.description).size(12.5).color(PARCHMENT_DIM));
                                });
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    if done {
                                        ui.label(egui::RichText::new("Learned").color(GOOD));
                                    } else if !ready {
                                        let name = school.map(|b| b.name.as_str()).unwrap_or("school");
                                        ui.label(egui::RichText::new(format!("Needs a {}", name)).size(12.5).color(WARN));
                                    } else {
                                        let label = format!("Study, {} gold", sim_core::group_thousands(tech.gold_cost as i64));
                                        let enough = sim.economy.gold >= tech.gold_cost as f32;
                                        let resp = ui.add_enabled(
                                            active.is_none() && enough,
                                            egui::Button::new(egui::RichText::new(label).color(BRASS_BRIGHT)),
                                        );
                                        let why = if enough { "The scholars are busy." } else { "The treasury cannot pay for it yet." };
                                        if resp.on_disabled_hover_text(why).clicked() {
                                            start = Some(id.clone());
                                        }
                                    }
                                });
                            });
                        });
                }
            });
            if later > 0 {
                kit::note(ui, format!("{} more subjects belong to later ages.", later));
            }
        });
    ui_state.show_tech_panel = open;
    let clicked = start.is_some();
    if let Some(tech_id) = start {
        if let Err(err) = sim.issue_command(SimCommand::StartResearch { tech_id }) {
            ui_state.status_banner = Some((err, 3.0));
        }
    }
    clicked
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_realm_is_not_shown_electric_trams() {
        let packs = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data/packs");
        let mut sim = Simulation::new(packs, None, 1503, true).unwrap();
        let all = sim.registry.techs.len();
        let (now, later) = subjects(&sim);
        assert!(now.len() < all && now.len() + later == all);
        sim.economy.highest_tier_order = 8;
        assert_eq!(subjects(&sim), (subjects(&sim).0, 0));
        assert_eq!(subjects(&sim).0.len(), all);
    }
}
