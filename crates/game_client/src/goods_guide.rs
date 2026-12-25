//! The goods guide: how one good is made from the first step to the last, what is missing on the
//! way, and who wants it.

use crate::build_menu;
use crate::kit::{self, BAD, GOOD, Glyph, INFO, Look, OAK_EDGE, Part, WARN};
use crate::state::UiState;
use crate::stores::Supply;
use crate::ui_art::{BRASS_BRIGHT, OAK_CARD, PARCHMENT, PARCHMENT_DIM, UiIconBank, oak_frame};
use bevy_egui::egui;
use egui::{Align2, Color32, FontId, Rect, Sense, Stroke, pos2, vec2};
use sim_core::{BuildingDef, ContentRegistry, DiplomaticRelation, ResourceCategory, Simulation, group_thousands};

const W: f32 = 560.0;
const DEAL: i32 = 5;

pub enum GuideAction {
    /// Buy (above zero) or sell (below zero) so many of a good at the quay.
    Deal(String, i32),
    /// Take this building in hand.
    Build(String),
    /// Turn to the page of another good.
    Show(String),
}

fn kind_of(cat: ResourceCategory) -> &'static str {
    match cat {
        ResourceCategory::Raw => "Raw material",
        ResourceCategory::Processed => "Worked material",
        ResourceCategory::Food => "Food",
        ResourceCategory::Consumer => "For the households",
        ResourceCategory::Strategic => "For building and arms",
    }
}

pub fn draw_goods_guide(
    ctx: &egui::Context,
    sim: &Simulation,
    ui_state: &mut UiState,
    icons: &UiIconBank,
) -> Option<GuideAction> {
    let id = ui_state.resource_guide_id.clone()?;
    let Some(good) = sim.registry.resources.get(&id) else {
        ui_state.resource_guide_id = None;
        return None;
    };
    let desk = kit::desk(ctx);
    // Beside the panel it was opened from, where there is room.
    let beside = desk.min + vec2(692.0, 4.0);
    let at = if beside.x + W + 30.0 <= desk.right() { beside } else { pos2(desk.right() - W - 30.0, desk.top() + 4.0) };
    let mut open = true;
    let mut action = None;
    // The window keeps its place while the good in it changes.
    egui::Window::new(good.name.clone())
        .id(kit::panel_id("goods_guide"))
        .open(&mut open)
        .frame(oak_frame())
        .collapsible(false)
        .resizable(false)
        .default_pos(at)
        .constrain_to(desk)
        .show(ctx, |ui| {
            ui.set_width(W);
            draw_head(ui, sim, ui_state, icons, &id, kind_of(good.category), &mut action);
            // The build menu stays in reach: this is where the player goes next.
            let room = (kit::above_build_menu(ctx, desk) - ui.cursor().top() - 16.0).max(240.0);
            egui::ScrollArea::vertical().max_height(room).min_scrolled_height(room).show(ui, |ui| {
                ui.set_width(W);
                ui.spacing_mut().item_spacing.y = 5.0;
                let chain = sim.registry.production_chain_for_resource(&id);
                if chain.is_empty() {
                    kit::note(ui, format!("Nobody here knows how to make {}. The merchants at the quay sell it.", good.name));
                } else {
                    kit::heading(ui, if chain.len() > 1 { "How it is made, from the first step to the last" } else { "How it is made" });
                }
                for step in &chain {
                    if let Some(def) = sim.registry.buildings.get(&step.building_id) {
                        draw_step(ui, sim, icons, def, &mut action);
                    }
                }
                if let Some(ground) = ContentRegistry::villager_gather_source(&id) {
                    kit::note(
                        ui,
                        format!("Villagers can gather it too: select one and right-click {}.", ground.to_lowercase()),
                    );
                }
                draw_wanted_by(ui, sim, icons, &id);
            });
        });
    if !open {
        ui_state.resource_guide_id = None;
    }
    action
}

fn draw_head(
    ui: &mut egui::Ui,
    sim: &Simulation,
    ui_state: &UiState,
    icons: &UiIconBank,
    id: &str,
    kind: &str,
    action: &mut Option<GuideAction>,
) {
    let have = sim.stockpile.get(id).copied().unwrap_or(0);
    let book = &ui_state.stores_book;
    ui.horizontal(|ui| {
        let (r, _) = ui.allocate_exact_size(vec2(250.0, 46.0), Sense::hover());
        let p = ui.painter();
        let pic = Rect::from_min_size(r.min, vec2(44.0, 44.0));
        kit::image(p, icons.resources.get(id), pic, Color32::WHITE);
        let x = pic.right() + 10.0;
        let col = match book.supply(id) {
            Supply::Out => BAD,
            Supply::RunningLow(_) => WARN,
            Supply::Steady => PARCHMENT,
        };
        let text = format!("{} in the stores", group_thousands(have as i64));
        p.text(pos2(x, r.top() + 2.0), Align2::LEFT_TOP, text, FontId::proportional(15.5), col);
        let second = match book.per_minute(id) {
            Some((came, went)) if came >= 0.05 || went >= 0.05 => format!("Each minute {:.1} in, {:.1} out", came, went),
            _ => kind.to_string(),
        };
        p.text(pos2(x, r.top() + 24.0), Align2::LEFT_TOP, second, FontId::proportional(13.0), PARCHMENT_DIM);
        if !sim.buildings.iter().any(|b| b.def_id == "warehouse" && b.owner_culture_id.is_none()) {
            return;
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let (buy, sell) = (sim.registry.resource_buy_price(id) * DEAL, sim.registry.resource_sell_price(id) * DEAL);
            if kit::act(ui, icons, &[Part::Say("Sell 5"), Part::Gold(sell)], Look::Plain, have >= DEAL)
                .on_hover_text("To the merchant at our Contor")
                .clicked()
            {
                *action = Some(GuideAction::Deal(id.to_string(), -DEAL));
            }
            if kit::act(ui, icons, &[Part::Say("Buy 5"), Part::Gold(buy)], Look::Plain, sim.economy.gold >= buy as f32)
                .on_hover_text("From the merchant at our Contor")
                .clicked()
            {
                *action = Some(GuideAction::Deal(id.to_string(), DEAL));
            }
        });
    });
}

/// How a step of the chain is doing: the words on its tag, their colour, and what is wrong.
fn state_of(sim: &Simulation, def: &BuildingDef) -> (String, Color32, Option<String>) {
    let ours: Vec<_> = sim.buildings.iter().filter(|b| b.owner_culture_id.is_none() && b.def_id == def.id).collect();
    if ours.is_empty() {
        return match sim.is_building_unlocked(def) {
            Ok(()) => ("None yet".into(), BAD, None),
            Err(why) => ("Not yet known".into(), PARCHMENT_DIM, Some(format!("{}.", why))),
        };
    }
    let troubles: Vec<String> =
        ours.iter().filter_map(|b| sim.building_diagnostic(b)).filter(|(_, bad)| *bad).map(|(text, _)| text).collect();
    let working = ours.len() - troubles.len();
    match troubles.into_iter().next() {
        None => (format!("{} at work", working), GOOD, None),
        Some(why) if working > 0 => (format!("{} at work, {} waiting", working, ours.len() - working), WARN, Some(why)),
        Some(why) => (format!("{} waiting", ours.len()), WARN, Some(why)),
    }
}

/// A good with a number beside it that opens its own page.
fn good_link(ui: &mut egui::Ui, sim: &Simulation, icons: &UiIconBank, id: &str, n: i32, short: bool, tip: &str) -> bool {
    let name = sim.registry.need_label(id);
    let text = format!("{} {}", n, name);
    let w = 18.0 + 4.0 + kit::text_w(ui.painter(), &text, 13.5);
    let (r, resp) = ui.allocate_exact_size(vec2(w, 20.0), Sense::click());
    let hot = resp.hovered();
    let col = if short { BAD } else if hot { BRASS_BRIGHT } else { PARCHMENT };
    let p = ui.painter();
    kit::image(p, icons.resources.get(id), Rect::from_min_size(r.min + vec2(0.0, 1.0), vec2(18.0, 18.0)), Color32::WHITE);
    p.text(pos2(r.left() + 22.0, r.center().y), Align2::LEFT_CENTER, text, FontId::proportional(13.5), col);
    if hot {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp.on_hover_text(tip).clicked()
}

fn draw_step(ui: &mut egui::Ui, sim: &Simulation, icons: &UiIconBank, def: &BuildingDef, action: &mut Option<GuideAction>) {
    let (word, col, why) = state_of(sim, def);
    let built = sim.buildings.iter().any(|b| b.owner_culture_id.is_none() && b.def_id == def.id);
    let unlocked = sim.is_building_unlocked(def);
    egui::Frame::new()
        .fill(OAK_CARD)
        .stroke(Stroke::new(1.0, OAK_EDGE))
        .corner_radius(5.0)
        .inner_margin(egui::Margin::symmetric(9, 7))
        .show(ui, |ui| {
            ui.set_width(W - 20.0);
            ui.horizontal(|ui| {
                let (pic, resp) = ui.allocate_exact_size(vec2(42.0, 42.0), Sense::hover());
                let tint = if unlocked.is_ok() || built { Color32::WHITE } else { Color32::from_white_alpha(90) };
                kit::image(ui.painter(), icons.building_icon(&def.id, &def.archetype), pic, tint);
                let lock = unlocked.as_ref().err().map(String::as_str);
                resp.on_hover_ui(|ui| build_menu::building_tip(ui, sim, def, lock));
                ui.vertical(|ui| {
                    ui.set_width(W - 20.0 - 42.0 - 130.0);
                    ui.spacing_mut().item_spacing.y = 3.0;
                    let (line, _) = ui.allocate_exact_size(vec2(ui.available_width(), 19.0), Sense::hover());
                    let p = ui.painter();
                    let name = p.text(line.left_top(), Align2::LEFT_TOP, &def.name, FontId::proportional(15.0), PARCHMENT);
                    kit::tag(p, pos2(name.right() + 8.0, line.top() + 1.0), &word, col, Color32::from_rgb(28, 21, 15));
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 7.0;
                        for (good, need) in &def.inputs {
                            let have = sim.stockpile.get(good).copied().unwrap_or(0);
                            let tip = format!("{} in the stores. Click to see how it is made.", group_thousands(have as i64));
                            if good_link(ui, sim, icons, good, *need, have < *need, &tip) {
                                *action = Some(GuideAction::Show(good.clone()));
                            }
                        }
                        if def.inputs.is_empty() {
                            let from = match &def.required_nearby_terrain {
                                Some(ground) => format!("From the {} nearby", ground.replace("_deposit", " deposits").replace('_', " ")),
                                None => "Needs nothing".to_string(),
                            };
                            ui.label(egui::RichText::new(from).size(13.5).color(PARCHMENT_DIM));
                        }
                        let (arrow, _) = ui.allocate_exact_size(vec2(16.0, 20.0), Sense::hover());
                        kit::glyph(ui.painter(), Rect::from_center_size(arrow.center(), vec2(14.0, 14.0)), Glyph::Arrow, BRASS_BRIGHT);
                        for (good, n) in &def.outputs {
                            if good_link(ui, sim, icons, good, *n, false, "What it makes") {
                                *action = Some(GuideAction::Show(good.clone()));
                            }
                        }
                    });
                    if let Some(why) = why {
                        ui.label(egui::RichText::new(why).size(12.5).color(if built { WARN } else { PARCHMENT_DIM }));
                    }
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let (label, look) = if built { ("Build another", Look::Plain) } else { ("Build", Look::Main) };
                    if kit::act(ui, icons, &[Part::Say(label)], look, unlocked.is_ok())
                        .on_hover_ui(|ui| build_menu::building_tip(ui, sim, def, lock))
                        .clicked()
                    {
                        *action = Some(GuideAction::Build(def.id.clone()));
                    }
                });
            });
        });
}

/// Who uses the good: the people, the workshops, the builders and the neighbours.
struct Wanted {
    tiers: Vec<String>,
    /// Workshops the realm knows, with what they make.
    workshops: Vec<(String, String)>,
    /// How many of the known buildings cost some of it.
    builds: usize,
    /// Neighbours who pay for it, and whether a pact lets us sell to them.
    neighbours: Vec<(String, i32, bool)>,
}

fn wanted_by(sim: &Simulation, id: &str) -> Wanted {
    let reached = sim.reached_tier_order();
    let mut tiers: Vec<_> = sim
        .registry
        .tiers
        .values()
        .filter(|t| t.order <= reached)
        .filter(|t| {
            t.needs.iter().any(|n| sim.registry.matching_resources(&n.resource_or_tag).iter().any(|r| r.id == id))
        })
        .collect();
    tiers.sort_by_key(|t| t.order);
    Wanted {
        tiers: tiers.into_iter().map(|t| t.name.clone()).collect(),
        workshops: sim
            .registry
            .consumers_of(id)
            .into_iter()
            .filter(|d| sim.is_building_known(d))
            .map(|d| (d.name.clone(), d.outputs.keys().map(|g| sim.registry.need_label(g)).collect::<Vec<_>>().join(", ")))
            .collect(),
        builds: sim
            .registry
            .buildings
            .values()
            .filter(|d| d.resource_cost.contains_key(id) && sim.is_building_known(d))
            .count(),
        neighbours: sim
            .cultures
            .iter()
            .filter(|c| c.discovered && !c.defeated && !c.capitulated && c.desired_import == id)
            .filter(|c| c.relation != DiplomaticRelation::War)
            .map(|c| (c.name.clone(), sim.neighbour_pays_price(c), c.relation != DiplomaticRelation::Neutral))
            .collect(),
    }
}

fn draw_wanted_by(ui: &mut egui::Ui, sim: &Simulation, icons: &UiIconBank, id: &str) {
    let w = wanted_by(sim, id);
    let mut rows: Vec<(&str, String, Color32)> = Vec::new();
    if !w.tiers.is_empty() {
        rows.push(("Households", w.tiers.join(", "), PARCHMENT));
    }
    if !w.workshops.is_empty() {
        let text: Vec<String> = w
            .workshops
            .iter()
            .map(|(name, makes)| if makes.is_empty() { name.clone() } else { format!("{} (makes {})", name, makes) })
            .collect();
        rows.push(("Workshops", text.join(", "), PARCHMENT));
    }
    if w.builds > 0 {
        let text = if w.builds == 1 { "One building costs some".into() } else { format!("{} kinds of building cost some", w.builds) };
        rows.push(("Builders", text, PARCHMENT));
    }
    for (name, gold, pact) in &w.neighbours {
        let text = if *pact {
            format!("The {} pay {} gold for each", name, gold)
        } else {
            format!("The {} would pay {} gold for each, with a trade pact", name, gold)
        };
        rows.push(("Neighbours", text, INFO));
    }
    ui.add_space(3.0);
    kit::heading(ui, "Who wants it");
    if rows.is_empty() {
        kit::note(ui, "Nobody in the realm yet. The merchants at the quay will take it.");
    }
    for (lead, text, col) in rows {
        ui.horizontal_top(|ui| {
            let (r, _) = ui.allocate_exact_size(vec2(82.0, 18.0), Sense::hover());
            ui.painter().text(r.left_center(), Align2::LEFT_CENTER, lead, FontId::proportional(13.0), PARCHMENT_DIM);
            ui.add(egui::Label::new(egui::RichText::new(text).size(13.5).color(col)).wrap());
        });
    }
    if let Some(r) = sim.open_request().filter(|r| r.good == id) {
        ui.horizontal(|ui| {
            let words = format!("A neighbour is asking for {} of it now.", r.amount);
            ui.label(egui::RichText::new(words).size(13.5).color(BRASS_BRIGHT));
            kit::image(
                ui.painter(),
                icons.resources.get("gold"),
                Rect::from_min_size(ui.cursor().min + vec2(0.0, 2.0), vec2(15.0, 15.0)),
                Color32::WHITE,
            );
            ui.add_space(18.0);
            ui.label(egui::RichText::new(group_thousands(r.gold as i64)).size(13.5).color(BRASS_BRIGHT));
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_guide_counts_our_own_workshops_and_names_who_wants_a_good() {
        let packs = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data/packs");
        let mut sim = Simulation::new(packs, None, 1503, true).unwrap();
        let def = sim.registry.buildings["woodcutter"].clone();
        let (word, _, _) = state_of(&sim, &def);
        assert!(word.contains("at work") || word.contains("waiting"), "{word}");
        // A neighbour's woodcutter is no help to us.
        for b in &mut sim.buildings {
            b.owner_culture_id = Some(1);
        }
        assert_eq!(state_of(&sim, &def).0, "None yet");
        assert!(!wanted_by(&sim, "fish").tiers.is_empty(), "the founders eat fish");
        assert!(wanted_by(&sim, "wood").builds > 3);
    }
}
