//! The build menu in the lower right corner: what the realm can build, by trade. It shows the
//! buildings of the ages the realm has reached; the next age waits as a row of shadows.

use crate::kit::{self, BAD, GOOD, Glyph, OAK_EDGE, WARN, glyph};
use crate::state::{ToolMode, UiState};
use crate::ui_art::{BRASS, BRASS_BRIGHT, OAK_CARD, OAK_CARD_HOVER, OAK_PANEL, PARCHMENT, PARCHMENT_DIM, UiIconBank, oak_frame};
use bevy_egui::egui;
use egui::{Align2, Color32, CornerRadius, FontId, Rect, Sense, Stroke, pos2, vec2};
use sim_core::{BuildingCategory, BuildingDef, Simulation};
use std::collections::HashSet;

pub const TABS: [(BuildingCategory, &str); 8] = [
    (BuildingCategory::Infrastructure, "Town"),
    (BuildingCategory::Housing, "Houses"),
    (BuildingCategory::Gathering, "Gather"),
    (BuildingCategory::Food, "Food"),
    (BuildingCategory::Processing, "Industry"),
    (BuildingCategory::Civic, "Civic"),
    (BuildingCategory::Military, "Military"),
    (BuildingCategory::Ornament, "Gardens"),
];

pub fn tab_label(cat: BuildingCategory) -> &'static str {
    TABS.iter().find(|(c, _)| *c == cat).map(|(_, l)| *l).unwrap_or("Build")
}

const CARD_H: f32 = 74.0;
const GAP: f32 = 8.0;

/// Which buildings have just come within the player's reach, so they can be marked as new.
#[derive(Debug, Default)]
pub struct Novelties {
    realm: Option<crate::autosave::RealmKey>,
    seen: HashSet<String>,
    pub fresh: HashSet<String>,
    looks: u32,
}

impl Novelties {
    pub fn observe(&mut self, sim: &Simulation) {
        let key = crate::autosave::realm_key(sim);
        let first_look = self.realm != Some(key);
        self.looks = self.looks.wrapping_add(1);
        if !first_look && self.looks % 30 != 0 {
            return;
        }
        if first_look {
            *self = Self { realm: Some(key), ..Default::default() };
        }
        for (id, def) in &sim.registry.buildings {
            if sim.is_building_unlocked(def).is_ok() && self.seen.insert(id.clone()) && !first_look {
                self.fresh.insert(id.clone());
            }
        }
    }

    fn any_in(&self, sim: &Simulation, cat: BuildingCategory) -> bool {
        self.fresh.iter().any(|id| sim.registry.buildings.get(id).is_some_and(|d| d.category == cat))
    }
}

/// What a tab holds: the cards to show, and the next age's additions to it.
pub struct Tab {
    pub cards: Vec<String>,
    pub next: Option<(String, Vec<String>)>,
}

pub fn tab_of(sim: &Simulation, cat: BuildingCategory, all_ages: bool) -> Tab {
    let of_cat: Vec<&BuildingDef> = sim
        .registry
        .building_order
        .iter()
        .filter_map(|id| sim.registry.buildings.get(id))
        .filter(|d| d.category == cat)
        .collect();
    let mut cards: Vec<&BuildingDef> =
        of_cat.iter().copied().filter(|d| all_ages || sim.is_building_known(d)).collect();
    cards.sort_by_key(|d| sim.building_tier_order(d));
    // Only the very next age is hinted at, unless the tab would be empty without a word.
    let coming = sim.next_tier().map(|t| t.order);
    let next_rank = of_cat
        .iter()
        .filter(|d| !sim.is_building_known(d))
        .map(|d| sim.building_tier_order(d))
        .min()
        .filter(|rank| cards.is_empty() || Some(*rank) == coming);
    let next = next_rank.filter(|_| !all_ages).and_then(|rank| {
        let tier = sim.registry.tiers.values().find(|t| t.order == rank)?;
        let ids = of_cat
            .iter()
            .filter(|d| !sim.is_building_known(d) && sim.building_tier_order(d) == rank)
            .map(|d| d.id.clone())
            .collect();
        Some((tier.id.clone(), ids))
    });
    Tab { cards: cards.into_iter().map(|d| d.id.clone()).collect(), next }
}

/// How the realm comes to house a tier, in a sentence.
pub fn how_to_reach(sim: &Simulation, tier_id: &str) -> String {
    let Some(tier) = sim.registry.tiers.get(tier_id) else {
        return String::new();
    };
    let below = sim.registry.tiers.values().filter(|t| t.order < tier.order).max_by_key(|t| t.order);
    match below {
        Some(b) if b.min_island_pop_for_upgrade > 0 => format!(
            "The first {} appear once {} people live in the realm and a house of {} is full and has all it asks for. Click such a house to see what it still wants.",
            tier.name, b.min_island_pop_for_upgrade, b.name
        ),
        Some(b) => format!("The first {} appear when a house of {} has all it asks for.", tier.name, b.name),
        None => String::new(),
    }
}

/// Draws the menu. Returns whether something was clicked, for the sound.
pub fn draw_build_menu(ctx: &egui::Context, sim: &Simulation, ui_state: &mut UiState, icons: &UiIconBank) -> bool {
    let screen = ctx.content_rect();
    let cols = (((screen.width() * 0.52) / 224.0) as usize).clamp(2, 4);
    let tight = cols == 2;
    let card_w = 214.0;
    let width = cols as f32 * (card_w + GAP) - GAP + 14.0;
    let rows = if screen.height() >= 1000.0 { 4 } else { 3 };
    let all_ages = ui_state.ui_settings.show_later_ages;
    let cat = ui_state.build_category;
    let tab = tab_of(sim, cat, all_ages);
    let mut clicked = false;

    egui::Window::new("Build Palette")
        .id(kit::panel_id("build_menu"))
        .anchor(egui::Align2::RIGHT_BOTTOM, [-10.0, -10.0])
        .resizable(false)
        .collapsible(false)
        .title_bar(false)
        .frame(oak_frame())
        .show(ctx, |ui| {
            ui.set_width(width);
            egui::ScrollArea::vertical()
                .id_salt(("build_cards", tab_label(cat)))
                .max_height(rows as f32 * (CARD_H + GAP) - GAP)
                .show(ui, |ui| {
                    ui.set_width(width);
                    ui.spacing_mut().item_spacing = vec2(GAP, GAP);
                    for row in tab.cards.chunks(cols) {
                        ui.horizontal(|ui| {
                            for id in row {
                                clicked |= draw_card(ui, sim, ui_state, icons, id, vec2(card_w, CARD_H));
                            }
                        });
                    }
                });
            if let Some((tier_id, ids)) = &tab.next {
                draw_next_age(ui, sim, icons, tier_id, ids, tab.cards.is_empty());
            }
            // The tabs stand at the foot of the panel, which is fixed to the corner, so they stay
            // where they are when a tab has more or fewer cards.
            let (rule, _) = ui.allocate_exact_size(vec2(width, 3.0), Sense::hover());
            ui.painter().hline(rule.x_range(), rule.center().y, Stroke::new(1.0, OAK_EDGE));
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = if tight { 0.0 } else { 2.0 };
                if tight {
                    ui.spacing_mut().button_padding.x = 5.0;
                }
                for (c, label) in TABS {
                    let on = cat == c;
                    let text = egui::RichText::new(label).size(if tight { 12.5 } else { 14.5 }).color(if on { BRASS_BRIGHT } else { PARCHMENT });
                    let resp = ui.add(egui::Button::selectable(on, text));
                    if ui_state.novelties.any_in(sim, c) {
                        ui.painter().circle_filled(resp.rect.right_top() + vec2(-5.0, 5.0), 3.5, BRASS_BRIGHT);
                    }
                    if resp.clicked() && !on {
                        ui_state.build_category = c;
                        clicked = true;
                    }
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let on = ui_state.tool == ToolMode::Demolish;
                    let text = if tight { "Raze" } else { "Demolish" };
                    let size = if tight { 12.5 } else { 14.0 };
                    if ui
                        .add(egui::Button::selectable(on, egui::RichText::new(text).size(size).color(BAD)))
                        .on_hover_text("Pull down buildings and roads. Half the gold and goods come back. (X)")
                        .clicked()
                    {
                        ui_state.tool = if on { ToolMode::Select } else { ToolMode::Demolish };
                        clicked = true;
                    }
                });
            });
        });
    clicked
}

fn draw_card(
    ui: &mut egui::Ui,
    sim: &Simulation,
    ui_state: &mut UiState,
    icons: &UiIconBank,
    id: &str,
    size: egui::Vec2,
) -> bool {
    let Some(def) = sim.registry.buildings.get(id) else {
        return false;
    };
    let lock = sim.is_building_unlocked(def).err();
    let selected = ui_state.tool == ToolMode::Build(id.to_string());
    let fresh = ui_state.novelties.fresh.contains(id);
    let (r, resp) = ui.allocate_exact_size(size, Sense::click());
    let hot = resp.hovered();
    let p = ui.painter().with_clip_rect(r.intersect(ui.clip_rect()));
    let (fill, edge, edge_w) = match (&lock, selected, hot) {
        (_, true, _) => (Color32::from_rgb(98, 72, 36), BRASS_BRIGHT, 2.0),
        (None, _, true) => (OAK_CARD_HOVER, BRASS_BRIGHT, 1.2),
        (None, _, false) => (OAK_CARD, BRASS, 1.0),
        (Some(_), _, _) => (OAK_PANEL, OAK_EDGE, 1.0),
    };
    p.rect(r, CornerRadius::same(5), fill, Stroke::new(edge_w, edge), egui::StrokeKind::Inside);

    let tint = if lock.is_none() { Color32::WHITE } else { Color32::from_white_alpha(110) };
    let ir = Rect::from_min_size(pos2(r.left() + 9.0, r.center().y - 22.0), vec2(44.0, 44.0));
    kit::image(&p, icons.building_icon(&def.id, &def.archetype), ir, tint);

    let x = ir.right() + 9.0;
    let text_w = r.right() - x - 6.0;
    let name_col = if lock.is_none() { PARCHMENT } else { PARCHMENT_DIM };
    kit::clipped(&p, pos2(x, r.top() + 7.0), &def.name, 14.5, name_col, text_w);

    // What it costs, or what it is waiting for
    let mid = r.top() + 38.0;
    let mut long_bill = false;
    match &lock {
        Some(why) => {
            glyph(&p, Rect::from_center_size(pos2(x + 6.0, mid), vec2(12.0, 12.0)), Glyph::Lock, WARN);
            kit::clipped(&p, pos2(x + 17.0, mid - 8.0), why, 12.5, WARN, text_w - 17.0);
        }
        None => {
            let col = |have: i32, need: i32| if have >= need { BRASS_BRIGHT } else { BAD };
            let gold = ("gold".to_string(), Some(def.gold_cost), col(sim.economy.gold as i32, def.gold_cost));
            let goods = def.resource_cost.iter().map(|(g, n)| {
                (g.clone(), Some(*n), col(sim.stockpile.get(g).copied().unwrap_or(0), *n))
            });
            let mut costs: Vec<_> = std::iter::once(gold).chain(goods).collect();
            // A long bill takes the second line too.
            let mut over = Vec::new();
            while kit::goods_row_w(&p, 15.0, &costs) > text_w && costs.len() > 1 {
                over.insert(0, costs.remove(costs.len() - 1));
            }
            kit::goods_row(&p, icons, pos2(x, mid), 15.0, costs);
            long_bill = !over.is_empty();
            kit::goods_row(&p, icons, pos2(x, r.top() + 59.0), 15.0, over);
        }
    }

    // What it does
    let low = r.top() + 59.0;
    if long_bill {
        // The tip says what it does.
    } else if !def.outputs.is_empty() {
        let plain = |(g, n): (&String, &i32)| (g.clone(), (*n > 1).then_some(*n), PARCHMENT_DIM);
        let mut end = x;
        if !def.inputs.is_empty() {
            end = kit::goods_row(&p, icons, pos2(x, low), 14.0, def.inputs.iter().map(plain));
        }
        glyph(&p, Rect::from_center_size(pos2(end + 5.0, low), vec2(11.0, 11.0)), Glyph::Arrow, PARCHMENT_DIM);
        let end = kit::goods_row(&p, icons, pos2(end + 14.0, low), 14.0, def.outputs.iter().map(plain));
        if def.inputs.is_empty() {
            if let Some((g, _)) = def.outputs.iter().next() {
                let name = sim.registry.resources.get(g).map(|r| r.name.as_str()).unwrap_or(g);
                kit::clipped(&p, pos2(end, low - 8.0), name, 12.0, PARCHMENT_DIM, r.right() - end - 6.0);
            }
        }
    } else if !def.sells_resources.is_empty() {
        let t = p.text(pos2(x, low), Align2::LEFT_CENTER, "Sells", FontId::proportional(12.0), PARCHMENT_DIM);
        kit::goods_row(
            &p,
            icons,
            pos2(t.right() + 5.0, low),
            14.0,
            def.sells_resources.iter().map(|g| (g.clone(), None, PARCHMENT_DIM)),
        );
    } else {
        kit::clipped(&p, pos2(x, low - 8.0), &def.description, 12.0, PARCHMENT_DIM, text_w);
    }

    if fresh {
        kit::tag(&p, pos2(r.left() + 5.0, r.top() + 5.0), "New", Color32::from_rgb(40, 28, 14), BRASS_BRIGHT);
        if hot {
            ui_state.novelties.fresh.remove(id);
        }
    }
    if hot && lock.is_none() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    let picked = resp.clicked() && lock.is_none();
    if picked {
        ui_state.novelties.fresh.remove(id);
        ui_state.tool = if selected { ToolMode::Select } else { ToolMode::Build(id.to_string()) };
    }
    resp.on_hover_ui(|ui| building_tip(ui, sim, def, lock.as_deref()));
    picked
}

/// Everything about a building in words.
pub fn building_tip(ui: &mut egui::Ui, sim: &Simulation, def: &BuildingDef, lock: Option<&str>) {
    let good = |id: &str| sim.registry.resources.get(id).map(|r| r.name.clone()).unwrap_or_else(|| id.to_string());
    let list = |goods: &std::collections::BTreeMap<String, i32>| {
        goods.iter().map(|(g, n)| format!("{} {}", n, good(g))).collect::<Vec<_>>().join(" and ")
    };
    ui.set_max_width(340.0);
    ui.label(egui::RichText::new(&def.name).size(15.5).strong().color(BRASS_BRIGHT));
    ui.label(egui::RichText::new(&def.description).color(PARCHMENT));
    if !def.outputs.is_empty() {
        let line = if def.inputs.is_empty() {
            format!("Brings in {}.", list(&def.outputs))
        } else {
            format!("Makes {} from {}.", list(&def.outputs), list(&def.inputs))
        };
        ui.label(egui::RichText::new(line).color(PARCHMENT));
    }
    if !def.sells_resources.is_empty() {
        let goods: Vec<String> = def.sells_resources.iter().map(|g| good(g)).collect();
        ui.label(egui::RichText::new(format!("Sells {}.", goods.join(", "))).color(PARCHMENT));
    }
    if let Some(ground) = &def.required_nearby_terrain {
        ui.label(
            egui::RichText::new(format!(
                "Must stand within {:.0} tiles of {}.",
                def.nearby_radius,
                ground.replace("_deposit", " deposits").replace('_', " ")
            ))
            .color(PARCHMENT_DIM),
        );
    }
    let mut costs: Vec<(String, i32, i32)> = vec![("Gold".into(), sim.economy.gold as i32, def.gold_cost)];
    costs.extend(def.resource_cost.iter().map(|(g, n)| (good(g), sim.stockpile.get(g).copied().unwrap_or(0), *n)));
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 5.0;
        ui.label(egui::RichText::new("Costs").color(PARCHMENT_DIM));
        for (name, have, need) in costs.iter().filter(|c| c.2 > 0) {
            let ok = have >= need;
            let text = if ok { format!("{} {}", need, name) } else { format!("{} {} (we have {})", need, name, have) };
            ui.label(egui::RichText::new(text).color(if ok { GOOD } else { BAD }));
        }
    });
    if def.upkeep_per_min > 0.0 {
        ui.label(egui::RichText::new(format!("Upkeep: {:.0} gold a minute.", def.upkeep_per_min)).color(PARCHMENT_DIM));
    }
    if let Some(why) = lock {
        ui.label(egui::RichText::new(format!("{}.", why)).color(WARN));
    }
}

/// The next age's additions to a tab, as shadows with their names on hover.
fn draw_next_age(
    ui: &mut egui::Ui,
    sim: &Simulation,
    icons: &UiIconBank,
    tier_id: &str,
    ids: &[String],
    tab_empty: bool,
) {
    let Some(tier) = sim.registry.tiers.get(tier_id) else {
        return;
    };
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 5.0;
        let lead = if tab_empty { "Arrives with the" } else { "With the" };
        ui.label(egui::RichText::new(format!("{} {}:", lead, tier.name)).size(12.5).color(PARCHMENT_DIM))
            .on_hover_text(how_to_reach(sim, tier_id));
        for id in ids {
            let Some(def) = sim.registry.buildings.get(id) else {
                continue;
            };
            let (r, resp) = ui.allocate_exact_size(vec2(28.0, 28.0), Sense::hover());
            let tint = if resp.hovered() { Color32::WHITE } else { Color32::from_rgb(150, 132, 112) };
            kit::image(ui.painter(), icons.building_icon(&def.id, &def.archetype), r, tint);
            resp.on_hover_ui(|ui| {
                ui.set_max_width(320.0);
                ui.label(egui::RichText::new(&def.name).size(15.0).strong().color(BRASS_BRIGHT));
                ui.label(egui::RichText::new(&def.description).color(PARCHMENT));
                ui.label(egui::RichText::new(how_to_reach(sim, tier_id)).color(PARCHMENT_DIM));
            });
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn realm() -> Simulation {
        let packs = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data/packs");
        Simulation::new(packs, None, 1503, true).unwrap()
    }

    #[test]
    fn later_ages_stay_out_of_the_menu_and_the_next_one_is_named() {
        let mut sim = realm();
        let industry = tab_of(&sim, BuildingCategory::Processing, false);
        assert_eq!(industry.cards, ["weaver"], "a new realm sees one workshop, not twenty-one");
        let (tier, ids) = industry.next.unwrap();
        assert_eq!(tier, "settlers");
        assert!(ids.iter().any(|i| i == "brewery") && !ids.iter().any(|i| i == "glassworks"));
        assert!(how_to_reach(&sim, "settlers").contains("20 people"));

        // Asked for, every age is shown.
        let all = tab_of(&sim, BuildingCategory::Processing, true);
        assert_eq!(all.cards.len(), 21);
        assert!(all.next.is_none());

        // At the top of the ladder nothing is held back.
        sim.economy.highest_tier_order = 8;
        for (cat, _) in TABS {
            let t = tab_of(&sim, cat, false);
            assert!(t.next.is_none() && !t.cards.is_empty());
        }
        let shown: usize = TABS.iter().map(|(c, _)| tab_of(&sim, *c, false).cards.len()).sum();
        assert_eq!(shown, sim.registry.buildings.len(), "every building is on some tab");
    }

    #[test]
    fn a_building_is_new_once_and_a_loaded_realm_starts_with_nothing_new() {
        let mut sim = realm();
        let mut n = Novelties::default();
        n.observe(&sim);
        assert!(n.fresh.is_empty());
        sim.economy.highest_tier_order = 2;
        for _ in 0..31 {
            n.observe(&sim);
        }
        assert!(n.fresh.contains("brewery") && !n.fresh.contains("fisher"));
        n.fresh.remove("brewery");
        for _ in 0..31 {
            n.observe(&sim);
        }
        assert!(!n.fresh.contains("brewery"));
    }
}
