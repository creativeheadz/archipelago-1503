//! Choosing a feast: what it costs, and what each one does for the realm.

use crate::kit::{self, BAD, OAK_EDGE};
use crate::state::UiState;
use crate::ui_art::{BRASS, BRASS_BRIGHT, OAK_CARD, OAK_PANEL, PARCHMENT, PARCHMENT_DIM, UiIconBank};
use bevy_egui::egui;
use egui::{Color32, CornerRadius, Sense, Stroke, vec2};
use sim_core::{FEASTS, FeastKind, Simulation};

/// "1 min 20 s", "45 s"
pub fn clock(secs: f32) -> String {
    let s = secs.ceil().max(0.0) as i32;
    match (s / 60, s % 60) {
        (0, s) => format!("{} s", s),
        (m, 0) => format!("{} min", m),
        (m, s) => format!("{} min {:02} s", m, s),
    }
}

pub fn picture(kind: FeastKind) -> &'static str {
    match kind {
        FeastKind::HarvestHome => "food",
        FeastKind::CraftsmensFair => "tools",
        FeastKind::Regatta => "regatta",
    }
}

/// Draws the menu; returns the feast chosen.
pub fn draw_feast_menu(ctx: &egui::Context, sim: &Simulation, ui_state: &mut UiState, icons: &UiIconBank) -> Option<FeastKind> {
    if !ui_state.show_feasts {
        return None;
    }
    const W: f32 = 540.0;
    let mut chosen = None;
    let open = kit::menu(ctx, "feast_menu", "Hold a Feast", W, |ui| {
        kit::note(
            ui,
            "The town puts up its garlands and shuts its ledgers. A feast lasts two minutes, and then the town wants four minutes' rest.",
        );
        ui.add_space(4.0);
        let cost = sim.feast_cost();
        let food: i32 = sim
            .registry
            .matching_resources("food")
            .iter()
            .map(|r| sim.stockpile.get(&r.id).copied().unwrap_or(0))
            .sum();
        let ale = sim.stockpile.get("alcohol").copied().unwrap_or(0);
        let ink = |have: i32, need: i32| if have >= need { BRASS_BRIGHT } else { BAD };
        let (r, _) = ui.allocate_exact_size(vec2(W, 24.0), Sense::hover());
        let p = ui.painter();
        let label = p.text(r.left_center(), egui::Align2::LEFT_CENTER, "Whichever it is, it costs", egui::FontId::proportional(14.0), PARCHMENT);
        kit::goods_row(
            p,
            icons,
            egui::pos2(label.right() + 10.0, r.center().y),
            18.0,
            [
                ("gold".to_string(), Some(cost.gold), ink(sim.economy.gold as i32, cost.gold)),
                ("food".to_string(), Some(cost.food), ink(food, cost.food)),
                ("alcohol".to_string(), Some(cost.ale), ink(ale, cost.ale)),
            ]
            .into_iter()
            .filter(|(_, n, _)| n.is_some_and(|n| n > 0)),
        );
        ui.add_space(4.0);
        for kind in FEASTS {
            let ready = sim.can_hold_feast(kind);
            egui::Frame::new()
                .fill(if ready.is_ok() { OAK_CARD } else { OAK_PANEL })
                .stroke(Stroke::new(1.0, if ready.is_ok() { BRASS } else { OAK_EDGE }))
                .corner_radius(CornerRadius::same(5))
                .inner_margin(egui::Margin::symmetric(12, 10))
                .show(ui, |ui| {
                    ui.set_width(W - 26.0);
                    ui.horizontal(|ui| {
                        if let Some(tex) = icons.resources.get(picture(kind)) {
                            let tint = Color32::from_white_alpha(if ready.is_ok() { 255 } else { 120 });
                            ui.add(egui::Image::new((tex.id(), vec2(36.0, 36.0))).tint(tint));
                        }
                        ui.vertical(|ui| {
                            ui.set_width(W - 210.0);
                            ui.spacing_mut().item_spacing.y = 2.0;
                            ui.label(egui::RichText::new(kind.name()).size(16.0).color(PARCHMENT));
                            ui.label(egui::RichText::new(kind.effect()).size(13.0).color(PARCHMENT_DIM));
                            if let Err(why) = &ready {
                                ui.label(egui::RichText::new(format!("{}.", why)).size(13.0).color(BAD));
                            }
                        });
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let text = egui::RichText::new("Hold it").size(15.0).color(BRASS_BRIGHT);
                            if ui.add_enabled(ready.is_ok(), egui::Button::new(text).min_size(vec2(86.0, 32.0))).clicked() {
                                chosen = Some(kind);
                            }
                        });
                    });
                });
            ui.add_space(2.0);
        }
    });
    if !open || chosen.is_some() {
        ui_state.show_feasts = false;
    }
    chosen
}

/// The line about feasts on the Marketplace's card. Returns whether the menu was asked for.
pub fn feast_line(ui: &mut egui::Ui, sim: &Simulation) -> bool {
    if let Some(kind) = sim.feast_on() {
        ui.label(
            egui::RichText::new(format!("{}: {} left.", kind.name(), clock(sim.feast.left))).size(14.0).color(BRASS_BRIGHT),
        );
        ui.label(egui::RichText::new(kind.effect()).size(12.5).color(PARCHMENT_DIM));
        return false;
    }
    if !sim.knows_feasts() {
        ui.label(egui::RichText::new("The Homesteaders will want a feast here now and then.").size(12.5).color(PARCHMENT_DIM));
        return false;
    }
    if sim.feast.rest > 0.0 {
        ui.label(
            egui::RichText::new(format!("The town rests after its feast. Ready for another in {}.", clock(sim.feast.rest)))
                .size(12.5)
                .color(PARCHMENT_DIM),
        );
        return false;
    }
    ui.button(egui::RichText::new("Hold a feast...").size(14.0).color(BRASS_BRIGHT))
        .on_hover_text("Spend gold, food and ale on a good time. Something goes better while it lasts.")
        .clicked()
}
