//! Trade at the Contor: a price list, with what is running out at the top.

use crate::kit::{self, BAD, OAK_EDGE, WARN};
use crate::state::UiState;
use crate::stores::{self, Supply};
use crate::ui_art::{BRASS_BRIGHT, OAK_CARD, OAK_CARD_HOVER, PARCHMENT, PARCHMENT_DIM, UiIconBank, oak_frame};
use bevy_egui::egui;
use egui::{Align2, Color32, CornerRadius, FontId, Rect, Sense, Stroke, pos2, vec2};
use sim_core::{Simulation, group_thousands};

const W: f32 = 620.0;
const ROW_H: f32 = 32.0;
const BTN_W: f32 = 91.0;

pub enum TradeAction {
    /// Buy (above zero) or sell (below zero) so many of a good.
    Deal(String, i32),
    /// Show how a good is made.
    Guide(String),
}

/// The goods on the price list: what the realm is short of first, then the rest by name.
fn price_list(sim: &Simulation, ui_state: &UiState) -> (Vec<String>, Vec<String>) {
    let short = ui_state.stores_book.short_goods(sim);
    let mut rest: Vec<(&str, String)> = sim
        .registry
        .resources
        .iter()
        .filter(|(id, _)| sim.is_good_known(id) && !short.contains(id))
        .map(|(id, r)| (r.name.as_str(), id.clone()))
        .collect();
    rest.sort();
    (short, rest.into_iter().map(|(_, id)| id).collect())
}

pub fn draw_trade(ctx: &egui::Context, sim: &Simulation, ui_state: &mut UiState, icons: &UiIconBank) -> Option<TradeAction> {
    if !ui_state.show_trade_panel {
        return None;
    }
    let desk = kit::desk(ctx);
    let mut open = true;
    let mut action = None;
    egui::Window::new("Trade at the Contor")
        .id(kit::panel_id("trade"))
        .open(&mut open)
        .frame(oak_frame())
        .collapsible(false)
        .resizable(false)
        .default_pos(desk.min + vec2(4.0, 4.0))
        .constrain_to(desk)
        .show(ctx, |ui| {
            ui.set_width(W);
            if !sim.buildings.iter().any(|b| b.def_id == "warehouse" && b.owner_culture_id.is_none()) {
                ui.label(
                    egui::RichText::new("Merchants call at a Coastal Contor. Build one on the shore to trade.").color(BAD),
                );
                return;
            }
            kit::note(ui, "A visiting merchant buys and sells at any time. Selling brings about a fifth of what buying costs.");
            let (head, _) = ui.allocate_exact_size(vec2(W, 20.0), Sense::hover());
            let p = ui.painter();
            let title = |x: f32, align: Align2, text: &str| {
                p.text(pos2(x, head.center().y), align, text, FontId::proportional(13.0), BRASS_BRIGHT);
            };
            title(head.left() + 4.0, Align2::LEFT_CENTER, "Good");
            title(columns(head).0, Align2::RIGHT_CENTER, "In store");
            title(columns(head).1 + BTN_W + 2.0, Align2::CENTER_CENTER, "Buy");
            title(columns(head).2 + BTN_W + 2.0, Align2::CENTER_CENTER, "Sell");

            let (short, rest) = price_list(sim, ui_state);
            let room = (desk.height() - 130.0).max(200.0);
            egui::ScrollArea::vertical().max_height(room).min_scrolled_height(room).show(ui, |ui| {
                ui.set_width(W);
                ui.spacing_mut().item_spacing.y = 3.0;
                for id in short.iter().chain(&rest) {
                    if let Some(what) = draw_row(ui, sim, ui_state, icons, id) {
                        action = Some(what);
                    }
                    if short.last() == Some(id) && !rest.is_empty() {
                        let (r, _) = ui.allocate_exact_size(vec2(W, 5.0), Sense::hover());
                        ui.painter().hline(r.x_range(), r.center().y, Stroke::new(1.0, OAK_EDGE));
                    }
                }
            });
        });
    ui_state.show_trade_panel = open;
    action
}

/// Right edge of the stock column, and the left edges of the two Buy and the two Sell buttons.
fn columns(r: Rect) -> (f32, f32, f32) {
    let sell = r.right() - 10.0 - 2.0 * BTN_W - 4.0;
    let buy = sell - 14.0 - 2.0 * BTN_W - 4.0;
    (buy - 22.0, buy, sell)
}

fn draw_row(ui: &mut egui::Ui, sim: &Simulation, ui_state: &UiState, icons: &UiIconBank, id: &str) -> Option<TradeAction> {
    let mut action = None;
    let name = sim.registry.resources.get(id).map(|r| r.name.as_str()).unwrap_or(id);
    let have = sim.stockpile.get(id).copied().unwrap_or(0);
    let (r, _) = ui.allocate_exact_size(vec2(W, ROW_H), Sense::hover());
    let (stock_x, buy_x, sell_x) = columns(r);
    let name_r = Rect::from_min_max(r.min, pos2(buy_x - 8.0, r.max.y));
    let resp = ui.interact(name_r, ui.id().with(("good", id)), Sense::click());
    let p = ui.painter();
    p.rect_filled(r, CornerRadius::same(4), if resp.hovered() { OAK_CARD_HOVER } else { OAK_CARD });
    let ir = Rect::from_min_size(pos2(r.left() + 7.0, r.center().y - 11.0), vec2(22.0, 22.0));
    kit::image(p, icons.resources.get(id), ir, Color32::WHITE);
    kit::clipped(p, pos2(ir.right() + 7.0, r.center().y - 9.0), name, 14.0, PARCHMENT, stock_x - ir.right() - 58.0);
    let col = match ui_state.stores_book.supply(id) {
        Supply::Out => BAD,
        Supply::RunningLow(_) => WARN,
        Supply::Steady => PARCHMENT,
    };
    p.text(
        pos2(stock_x, r.center().y),
        Align2::RIGHT_CENTER,
        kit::short_number(have as i64),
        FontId::proportional(14.0),
        col,
    );
    if resp.clicked() {
        action = Some(TradeAction::Guide(id.to_string()));
    }
    resp.on_hover_ui(|ui| stores::good_tip(ui, sim, &ui_state.stores_book, id));

    let (buy, sell) = (sim.registry.resource_buy_price(id), sim.registry.resource_sell_price(id));
    for (i, n) in [1, 5].into_iter().enumerate() {
        let at = |x: f32| Rect::from_min_size(pos2(x + i as f32 * (BTN_W + 4.0), r.top() + 3.0), vec2(BTN_W, ROW_H - 6.0));
        let afford = sim.economy.gold >= (buy * n) as f32;
        if deal_button(ui, icons, at(buy_x), n, buy * n, afford)
            .on_hover_text(format!("Buy {} {} for {} gold", n, name, group_thousands((buy * n) as i64)))
            .clicked()
            && afford
        {
            action = Some(TradeAction::Deal(id.to_string(), n));
        }
        if deal_button(ui, icons, at(sell_x), n, sell * n, have >= n)
            .on_hover_text(format!("Sell {} {} for {} gold", n, name, group_thousands((sell * n) as i64)))
            .clicked()
            && have >= n
        {
            action = Some(TradeAction::Deal(id.to_string(), -n));
        }
    }
    action
}

/// "5 for (coin) 180"
fn deal_button(ui: &mut egui::Ui, icons: &UiIconBank, r: Rect, n: i32, gold: i32, able: bool) -> egui::Response {
    let resp = ui.interact(r, ui.id().with((r.min.x as i32, r.min.y as i32)), Sense::click());
    let p = ui.painter();
    let hot = able && resp.hovered();
    let (fill, edge) = if hot { (Color32::from_rgb(98, 72, 36), BRASS_BRIGHT) } else { (Color32::from_rgb(38, 30, 22), OAK_EDGE) };
    p.rect(r, CornerRadius::same(4), fill, Stroke::new(1.0, edge), egui::StrokeKind::Inside);
    let ink = if able { PARCHMENT } else { Color32::from_rgb(112, 98, 78) };
    let t = p.text(
        pos2(r.left() + 9.0, r.center().y),
        Align2::LEFT_CENTER,
        format!("{} for", n),
        FontId::proportional(13.0),
        if able { PARCHMENT_DIM } else { ink },
    );
    let coin = Rect::from_center_size(pos2(t.right() + 11.0, r.center().y), vec2(14.0, 14.0));
    kit::image(p, icons.resources.get("gold"), coin, Color32::from_white_alpha(if able { 255 } else { 90 }));
    p.text(
        pos2(coin.right() + 3.0, r.center().y),
        Align2::LEFT_CENTER,
        gold.to_string(),
        FontId::proportional(13.5),
        if able { BRASS_BRIGHT } else { ink },
    );
    if hot {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_price_list_has_every_known_good_once_and_no_later_ones() {
        let packs = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data/packs");
        let sim = Simulation::new(packs, None, 1503, true).unwrap();
        let (short, rest) = price_list(&sim, &UiState::default());
        let all: Vec<&String> = short.iter().chain(&rest).collect();
        assert_eq!(all.len(), sim.registry.resources.keys().filter(|id| sim.is_good_known(id)).count());
        assert!(!all.iter().any(|id| *id == "microchips"));
        for id in all {
            assert!(sim.registry.resource_sell_price(id) < sim.registry.resource_buy_price(id), "{id} can be traded for profit");
        }
    }
}
