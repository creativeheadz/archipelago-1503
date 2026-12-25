//! The proclamation when the realm enters a new age: what the new people can build and what they
//! will ask for. The build menu keeps later ages out of sight, so this is where they come to light.

use crate::chronicle_ui::{INK, INK_DIM, PAPER, PAPER_EDGE, SEAL, SEAL_DARK, STAMP};
use crate::kit;
use crate::ui_art::{BRASS, PARCHMENT, UiIconBank};
use bevy_egui::egui;
use egui::{Align2, Color32, CornerRadius, FontId, Rect, Sense, Stroke, pos2, vec2};
use sim_core::{BuildingCategory, BuildingDef, Simulation};

pub enum AgeAction {
    CarryOn,
    /// Open the build menu on the tab with the first new building.
    Build(BuildingCategory),
}

/// The buildings that come with a tier.
pub fn brought_by<'a>(sim: &'a Simulation, tier_id: &str) -> Vec<&'a BuildingDef> {
    sim.registry
        .building_order
        .iter()
        .filter_map(|id| sim.registry.buildings.get(id))
        .filter(|d| d.unlock_tier.as_deref() == Some(tier_id))
        .collect()
}

/// What a tier asks for that the tier below it did not, in plain names.
pub fn new_wants(sim: &Simulation, tier_id: &str) -> Vec<String> {
    let Some(tier) = sim.registry.tiers.get(tier_id) else {
        return Vec::new();
    };
    let below = sim.registry.tiers.values().filter(|t| t.order < tier.order).max_by_key(|t| t.order);
    let goods = tier
        .needs
        .iter()
        .filter(|n| !below.is_some_and(|b| b.needs.iter().any(|m| m.resource_or_tag == n.resource_or_tag)))
        .map(|n| sim.registry.need_label(&n.resource_or_tag));
    let services = tier
        .service_needs
        .iter()
        .filter(|n| !below.is_some_and(|b| b.service_needs.iter().any(|m| m.service_tag == n.service_tag)))
        .map(|n| format!("a {}", sim.registry.service_label(&n.service_tag)));
    goods.chain(services).collect()
}

fn listed(items: &[String]) -> String {
    match items {
        [] => String::new(),
        [one] => one.clone(),
        [most @ .., last] => format!("{} and {}", most.join(", "), last),
    }
}

pub fn draw_new_age(ctx: &egui::Context, sim: &Simulation, icons: &UiIconBank, tier_id: &str) -> Option<AgeAction> {
    const W: f32 = 580.0;
    const COLS: usize = 6;
    let Some(tier) = sim.registry.tiers.get(tier_id) else {
        return Some(AgeAction::CarryOn);
    };
    let new_buildings = brought_by(sim, tier_id);
    let wants = new_wants(sim, tier_id);
    let mut action = None;
    let frame = egui::Frame::new()
        .fill(PAPER)
        .stroke(Stroke::new(2.0, PAPER_EDGE))
        .corner_radius(CornerRadius::same(3))
        .inner_margin(egui::Margin::symmetric(28, 22));
    egui::Modal::new(egui::Id::new("new_age"))
        .frame(frame)
        .backdrop_color(Color32::from_rgba_unmultiplied(16, 12, 8, 130))
        .show(ctx, |ui| {
            ui.set_width(W);
            ui.spacing_mut().item_spacing.y = 4.0;
            let top = ui.max_rect();
            ui.vertical_centered(|ui| {
                ui.label(
                    egui::RichText::new(crate::chronicle_ui::date_label(&sim.chronicle)).size(14.0).italics().color(INK_DIM),
                );
                let title = tier.age_name.clone().unwrap_or_else(|| format!("The First {}", tier.name));
                ui.label(egui::RichText::new(title).size(30.0).color(INK));
                ui.label(
                    egui::RichText::new(format!("The first {} have moved into their new homes.", tier.name))
                        .size(15.5)
                        .color(INK),
                );
            });
            ui.add_space(4.0);
            let (rule, _) = ui.allocate_exact_size(vec2(W, 3.0), Sense::hover());
            ui.painter().hline(rule.x_range(), rule.center().y, Stroke::new(1.0, PAPER_EDGE));
            if !new_buildings.is_empty() {
                ui.add_space(4.0);
                ui.label(egui::RichText::new("They bring the craft to build").size(14.0).color(INK_DIM));
                let max_h = (ctx.content_rect().height() - 380.0).max(150.0);
                egui::ScrollArea::vertical().max_height(max_h).show(ui, |ui| {
                    ui.set_width(W);
                    for row in new_buildings.chunks(COLS) {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 4.0;
                            let cell = (W - 4.0 * (COLS as f32 - 1.0)) / COLS as f32;
                            for def in row {
                                draw_craft(ui, icons, def, vec2(cell, 82.0));
                            }
                        });
                    }
                });
            }
            if !wants.is_empty() {
                ui.add_space(2.0);
                ui.label(
                    egui::RichText::new(format!("In return they will ask for {}.", listed(&wants))).size(15.0).color(INK),
                );
            }
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                let stamp = |text: &str| {
                    egui::Button::new(egui::RichText::new(text).size(15.0).color(PARCHMENT))
                        .fill(STAMP)
                        .stroke(Stroke::new(1.0, PAPER_EDGE))
                        .min_size(vec2((W - 10.0) * 0.5, 34.0))
                };
                ui.spacing_mut().item_spacing.x = 10.0;
                if let Some(first) = new_buildings.first() {
                    if ui.add(stamp("Show me in the build menu")).clicked() {
                        action = Some(AgeAction::Build(first.category));
                    }
                }
                if ui.add(stamp("Carry on")).clicked() {
                    action = Some(AgeAction::CarryOn);
                }
            });
            let c = pos2(top.right() - 14.0, top.top() + 14.0);
            let p = ui.painter();
            p.circle_filled(c, 21.0, SEAL_DARK);
            p.circle_filled(c, 18.5, SEAL);
            p.circle_stroke(c, 13.0, Stroke::new(1.4, SEAL_DARK));
            p.text(c, Align2::CENTER_CENTER, "A", FontId::proportional(18.0), Color32::from_rgb(222, 150, 130));
        });
    action
}

fn draw_craft(ui: &mut egui::Ui, icons: &UiIconBank, def: &BuildingDef, size: egui::Vec2) {
    let (r, resp) = ui.allocate_exact_size(size, Sense::hover());
    let p = ui.painter();
    let ir = Rect::from_center_size(pos2(r.center().x, r.top() + 25.0), vec2(46.0, 46.0));
    p.rect(ir.expand(2.0), CornerRadius::same(3), Color32::from_rgb(52, 41, 30), Stroke::new(1.0, BRASS), egui::StrokeKind::Outside);
    kit::image(p, icons.building_icon(&def.id, &def.archetype), ir, Color32::WHITE);
    let mut job = egui::text::LayoutJob::simple(def.name.clone(), FontId::proportional(12.0), INK, size.x);
    job.halign = egui::Align::Center;
    job.wrap.max_rows = 2;
    let galley = p.layout_job(job);
    p.galley(pos2(r.center().x, ir.bottom() + 5.0), galley, INK);
    resp.on_hover_text(&def.description);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_age_says_what_it_brings_and_what_it_asks() {
        let packs = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data/packs");
        let sim = Simulation::new(packs, None, 1503, true).unwrap();
        for id in sim.registry.tier_order.iter().skip(1).filter(|id| *id != "innovators") {
            assert!(!brought_by(&sim, id).is_empty(), "{id} brings no building");
        }
        assert_eq!(listed(&new_wants(&sim, "settlers")), "Ale, Salt, Manuscripts, a Tavern and a Royal Academy");
        assert!(!new_wants(&sim, "machinists").is_empty());
        assert!(!new_wants(&sim, "citizens").iter().any(|w| w == "Food"));
    }
}
