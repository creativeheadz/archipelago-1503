//! The card for a house: who lives there, how well each need is met, and what still stands
//! between the household and the next tier.

use crate::kit::{self, BAD, GOOD, WARN};
use crate::ui_art::{BRASS_BRIGHT, PARCHMENT, PARCHMENT_DIM, UiIconBank};
use bevy_egui::egui;
use egui::{Color32, CornerRadius, Rect, Sense, pos2, vec2};
use sim_core::{HouseState, Simulation};

/// The picture for a need, which may be a good or a kind of good.
fn need_icon(sim: &Simulation, tag: &str) -> String {
    if tag == "food" || sim.registry.resources.contains_key(tag) {
        return tag.to_string();
    }
    sim.registry.matching_resources(tag).first().map(|r| r.id.clone()).unwrap_or_default()
}

pub fn draw_house(ui: &mut egui::Ui, sim: &Simulation, icons: &UiIconBank, house: &HouseState) {
    let Some(tier) = sim.registry.tiers.get(&house.tier_id) else {
        return;
    };
    ui.label(
        egui::RichText::new(format!(
            "{}, {:.0} of {} people",
            tier.name,
            house.residents.floor(),
            tier.max_residents_per_house
        ))
        .size(14.5)
        .color(PARCHMENT),
    );
    // Two columns, so a late household with a dozen needs still fits.
    let cell = vec2(((ui.available_width() - 8.0) * 0.5).clamp(110.0, 190.0), 27.0);
    ui.spacing_mut().item_spacing.y = 3.0;
    for pair in tier.needs.chunks(2) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            for need in pair {
                let met = house.need_satisfaction.get(&need.resource_or_tag).copied().unwrap_or(0.0).clamp(0.0, 1.0);
                draw_need(ui, sim, icons, &need.resource_or_tag, met, cell);
            }
        });
    }
    ui.spacing_mut().item_spacing.y = 5.0;
    let next = tier.next_tier_id.as_ref().and_then(|n| sim.registry.tiers.get(n));
    match next {
        Some(next) if !house.missing_for_upgrade.is_empty() => {
            ui.label(egui::RichText::new(format!("Before they become {}:", next.name)).size(13.0).color(BRASS_BRIGHT));
            ui.label(egui::RichText::new(house.missing_for_upgrade.join(" · ")).size(13.0).color(PARCHMENT));
        }
        Some(next) => {
            let full = tier.max_residents_per_house as f32 * 0.75;
            let text = if house.residents >= full {
                format!("Ready to become {}.", next.name)
            } else {
                format!("They become {} once {:.0} people live here.", next.name, full.ceil())
            };
            ui.label(egui::RichText::new(text).size(13.0).color(GOOD));
        }
        None => {}
    }
}

fn draw_need(ui: &mut egui::Ui, sim: &Simulation, icons: &UiIconBank, tag: &str, met: f32, size: egui::Vec2) {
    let (r, resp) = ui.allocate_exact_size(size, Sense::hover());
    let label = sim.registry.need_label(tag);
    // 70% is what the next tier asks for.
    let col = if met >= 0.7 { GOOD } else if met >= 0.35 { WARN } else { BAD };
    let p = ui.painter();
    let ir = Rect::from_min_size(pos2(r.left(), r.center().y - 9.0), vec2(18.0, 18.0));
    kit::image(p, icons.resources.get(&need_icon(sim, tag)), ir, Color32::WHITE);
    let x = ir.right() + 6.0;
    kit::clipped(p, pos2(x, r.top() + 1.0), &label, 13.0, PARCHMENT, r.right() - x - 36.0);
    p.text(
        pos2(r.right(), r.top() + 9.0),
        egui::Align2::RIGHT_CENTER,
        format!("{:.0}%", met * 100.0),
        egui::FontId::proportional(12.0),
        PARCHMENT_DIM,
    );
    let bar = Rect::from_min_max(pos2(x, r.bottom() - 7.0), pos2(r.right(), r.bottom() - 2.0));
    p.rect_filled(bar, CornerRadius::same(2), Color32::from_rgb(20, 16, 12));
    let fill = Rect::from_min_size(bar.min, vec2(bar.width() * met, bar.height()));
    p.rect_filled(fill, CornerRadius::same(2), col);
    resp.on_hover_text(format!(
        "{}: {:.0}% met. A household needs 70% of everything it asks for before it can rise.",
        label,
        met * 100.0
    ));
}
