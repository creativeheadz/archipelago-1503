//! Our neighbours: every people we have met, how they feel about us, what they sell and want, and
//! what can be done next. A request that waits for an answer stands at the top.

use crate::chronicle_ui::{INK, INK_DIM, PAPER, PAPER_EDGE};
use crate::kit::{self, BAD, GOOD, INFO, Look, OAK_EDGE, Part, WARN};
use crate::sound::SoundEffect;
use crate::state::UiState;
use crate::ui_art::{BRASS, BRASS_BRIGHT, OAK_CARD, PARCHMENT, PARCHMENT_DIM, UiIconBank, oak_frame};
use bevy_egui::egui;
use egui::{Align2, Color32, CornerRadius, FontId, Rect, Sense, Shape, Stroke, pos2, vec2};
use sim_core::{
    ALLIANCE_ATTITUDE, AiCulture, DiplomaticRelation, NeighbourRequest, PACT_ATTITUDE, REQUEST_ATTITUDE, SimCommand,
    Simulation, UnitFaction, group_thousands,
};

const W: f32 = 620.0;
/// Text inside a card starts here, clear of the pennant.
const TEXT_X: f32 = 36.0;
/// The second column of a card: what they sell and want.
const GOODS_X: f32 = 292.0;
const GIFT_GOLD: i32 = 100;
const DEAL: i32 = 5;

pub enum NeighbourAction {
    /// Give this order, and play this if it is carried out.
    Order(SimCommand, SoundEffect),
    /// Fly to their town.
    Go((u16, u16)),
    /// Show how a good is made.
    Guide(String),
}

pub fn draw_neighbours(
    ctx: &egui::Context,
    sim: &Simulation,
    ui_state: &mut UiState,
    icons: &UiIconBank,
) -> Option<NeighbourAction> {
    if !ui_state.show_diplomacy_panel {
        return None;
    }
    let desk = kit::desk(ctx);
    let mut open = true;
    let mut action = None;
    egui::Window::new("Our neighbours")
        .id(kit::panel_id("neighbours"))
        .open(&mut open)
        .frame(oak_frame())
        .collapsible(false)
        .resizable(false)
        .default_pos(desk.min + vec2(4.0, 4.0))
        .constrain_to(desk)
        .show(ctx, |ui| {
            ui.set_width(W);
            let met: Vec<&AiCulture> = sim.cultures.iter().filter(|c| c.discovered).collect();
            let unmet = match sim.cultures.len() - met.len() {
                0 => "We have met every people who shares these waters.".to_string(),
                1 => "One more people lives somewhere on these waters.".to_string(),
                n => format!("{} more peoples live somewhere on these waters.", n),
            };
            let income: i32 = met.iter().map(|c| income(sim, c)).sum();
            kit::note(ui, match income {
                0 => unmet,
                n => format!("Trade and tribute bring {} gold a minute. {}", n, unmet),
            });
            if met.is_empty() {
                ui.add_space(4.0);
                ui.label(
                    egui::RichText::new(
                        "No other town has been sighted yet. Train a ship at the Shipyard and send it to the edge of the chart.",
                    )
                    .color(PARCHMENT),
                );
                return;
            }
            if let Some(r) = sim.open_request() {
                if let Some(c) = met.iter().find(|c| c.id == r.culture_id) {
                    action = draw_request(ui, sim, icons, r, c).or(action.take());
                }
            }
            let room = (desk.bottom() - ui.cursor().top() - 16.0).max(200.0);
            egui::ScrollArea::vertical().max_height(room).min_scrolled_height(room).show(ui, |ui| {
                ui.set_width(W);
                ui.spacing_mut().item_spacing.y = 6.0;
                for c in met {
                    action = draw_card(ui, sim, icons, c).or(action.take());
                }
            });
        });
    ui_state.show_diplomacy_panel = open;
    action
}

/// Gold a minute from this people.
fn income(sim: &Simulation, c: &AiCulture) -> i32 {
    match c.relation {
        _ if c.defeated || c.capitulated => 0,
        DiplomaticRelation::TradePact => (48.0 * sim.fleet_trade_multiplier()).round() as i32,
        DiplomaticRelation::Alliance => (88.0 * sim.fleet_trade_multiplier()).round() as i32,
        DiplomaticRelation::Vassal => c.tribute_per_min as i32,
        _ => 0,
    }
}

/// A letter pinned over the cards: who asks, for what, and what they pay.
fn draw_request(
    ui: &mut egui::Ui,
    sim: &Simulation,
    icons: &UiIconBank,
    r: &NeighbourRequest,
    c: &AiCulture,
) -> Option<NeighbourAction> {
    let mut action = None;
    let good = sim.registry.need_label(&r.good);
    egui::Frame::new()
        .fill(PAPER)
        .stroke(Stroke::new(1.5, PAPER_EDGE))
        .corner_radius(3.0)
        .inner_margin(egui::Margin::symmetric(12, 9))
        .show(ui, |ui| {
            ui.set_width(W - 27.0);
            ui.spacing_mut().item_spacing.y = 3.0;
            let (head, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 38.0), Sense::click());
            let p = ui.painter();
            let pic = Rect::from_min_size(head.min + vec2(0.0, 1.0), vec2(36.0, 36.0));
            kit::image(p, icons.resources.get(&r.good), pic, Color32::WHITE);
            let left = format!("{} left", crate::feast_menu::clock(r.left));
            let time = p.text(head.right_top(), Align2::RIGHT_TOP, left, FontId::proportional(13.0), INK_DIM);
            let x = pic.right() + 10.0;
            let asks = format!("{} asks for {} {}", c.leader_name, r.amount, good);
            kit::clipped(p, pos2(x, head.top()), &asks, 15.5, INK, time.left() - x - 8.0);
            kit::clipped(p, pos2(x, head.top() + 20.0), &format!("\"{}\"", r.reason), 13.5, INK_DIM, head.right() - x);
            if resp.on_hover_text(format!("Click to see how {} is made", good)).clicked() {
                action = Some(NeighbourAction::Guide(r.good.clone()));
            }
            ui.horizontal(|ui| {
                ui.add_space(46.0);
                let able = sim.can_answer_request();
                let send = kit::act(ui, icons, &[Part::Say("Send them, for"), Part::Gold(r.gold)], Look::Main, able.is_ok());
                if send.clicked() {
                    action = Some(NeighbourAction::Order(SimCommand::AnswerRequest, SoundEffect::CoinChime));
                }
                let (text, ink) = match &able {
                    Ok(()) => (format!("They will think better of us ({} more).", REQUEST_ATTITUDE), INK_DIM),
                    Err(why) => (format!("{}.", why), Color32::from_rgb(146, 34, 30)),
                };
                ui.label(egui::RichText::new(text).size(13.0).color(ink));
            });
        });
    ui.add_space(2.0);
    action
}

fn status(c: &AiCulture) -> (&'static str, Color32) {
    match c.relation {
        _ if c.defeated => ("Part of our realm", PARCHMENT_DIM),
        _ if c.capitulated => ("Surrendered", WARN),
        DiplomaticRelation::Alliance => ("Allies", GOOD),
        DiplomaticRelation::TradePact => ("Trade pact", INFO),
        DiplomaticRelation::Neutral => ("At peace", PARCHMENT_DIM),
        DiplomaticRelation::War => ("At war", BAD),
        DiplomaticRelation::Vassal => ("Vassal", WARN),
    }
}

/// Their pennant: a pole and a swallow-tailed flag in the colour that flies over their town.
fn draw_pennant(p: &egui::Painter, at: egui::Pos2, col: Color32) {
    p.line_segment([at, at + vec2(0.0, 38.0)], Stroke::new(2.0, BRASS));
    p.circle_filled(at, 2.5, BRASS_BRIGHT);
    let q = |x: f32, y: f32| at + vec2(x, y);
    // In two halves, since a notch cannot be filled in one piece.
    p.add(Shape::convex_polygon(vec![q(1.0, 3.0), q(23.0, 3.0), q(16.0, 12.0), q(1.0, 12.0)], col, Stroke::NONE));
    p.add(Shape::convex_polygon(vec![q(1.0, 12.0), q(16.0, 12.0), q(23.0, 21.0), q(1.0, 21.0)], col.gamma_multiply(0.84), Stroke::NONE));
}

/// What the player reads under the bar: how they feel, and what the next step needs.
fn feeling(c: &AiCulture) -> String {
    let word = c.attitude_label();
    let more = |goal: i32, what: &str| match goal - c.attitude {
        d if d > 0 => format!("{}, {} short of {}", word, d, what),
        _ => format!("{}, ready for {}", word, what),
    };
    match c.relation {
        DiplomaticRelation::Neutral => more(PACT_ATTITUDE, "a pact"),
        DiplomaticRelation::TradePact => more(ALLIANCE_ATTITUDE, "an alliance"),
        _ => format!("{} towards us", word),
    }
}

fn draw_attitude(p: &egui::Painter, r: Rect, c: &AiCulture) {
    let col = match c.attitude {
        n if n >= PACT_ATTITUDE => GOOD,
        n if n >= 25 => WARN,
        _ => BAD,
    };
    p.rect_filled(r, CornerRadius::same(4), Color32::from_rgb(24, 18, 13));
    let mut full = r;
    full.set_width(r.width() * c.attitude.clamp(0, 100) as f32 / 100.0);
    p.rect_filled(full, CornerRadius::same(4), col);
    // The marks at which they sign a pact and become allies.
    for mark in [PACT_ATTITUDE, ALLIANCE_ATTITUDE] {
        let x = r.left() + r.width() * mark as f32 / 100.0;
        p.vline(x, (r.top() - 3.0)..=(r.bottom() + 3.0), Stroke::new(1.5, BRASS_BRIGHT));
    }
    p.rect_stroke(r, CornerRadius::same(4), Stroke::new(1.0, OAK_EDGE), egui::StrokeKind::Outside);
}

/// "Sells (salt) Salt for (coin) 31"
fn goods_line(p: &egui::Painter, icons: &UiIconBank, at: egui::Pos2, lead: &str, id: &str, name: &str, gold: i32) {
    let font = FontId::proportional(13.5);
    let say = |x: f32, text: &str, col: Color32| p.text(pos2(x, at.y), Align2::LEFT_CENTER, text, font.clone(), col).right();
    let x = at.x + 68.0;
    say(at.x, lead, PARCHMENT_DIM);
    kit::image(p, icons.resources.get(id), Rect::from_min_size(pos2(x, at.y - 9.0), vec2(18.0, 18.0)), Color32::WHITE);
    let x = say(x + 23.0, name, PARCHMENT);
    let x = say(x + 6.0, "at", PARCHMENT_DIM);
    kit::image(p, icons.resources.get("gold"), Rect::from_min_size(pos2(x + 6.0, at.y - 7.0), vec2(14.0, 14.0)), Color32::WHITE);
    say(x + 23.0, &gold.to_string(), BRASS_BRIGHT);
}

fn draw_card(ui: &mut egui::Ui, sim: &Simulation, icons: &UiIconBank, c: &AiCulture) -> Option<NeighbourAction> {
    let mut action = None;
    let order = |command: SimCommand, sound: SoundEffect| Some(NeighbourAction::Order(command, sound));
    let (word, word_col) = status(c);
    let edge = if c.relation == DiplomaticRelation::War && !c.defeated { Color32::from_rgb(134, 66, 52) } else { OAK_EDGE };
    egui::Frame::new()
        .fill(OAK_CARD)
        .stroke(Stroke::new(1.0, edge))
        .corner_radius(5.0)
        .inner_margin(egui::Margin::symmetric(11, 9))
        .show(ui, |ui| {
            ui.set_width(W - 24.0);
            ui.spacing_mut().item_spacing.y = 6.0;
            let (head, _) = ui.allocate_exact_size(vec2(ui.available_width(), 38.0), Sense::hover());
            let p = ui.painter();
            let [red, green, blue] = c.color.map(|v| (v * 255.0) as u8);
            draw_pennant(p, head.min + vec2(3.0, 1.0), Color32::from_rgb(red, green, blue));
            let x = head.left() + TEXT_X;
            let name = kit::clipped(p, pos2(x, head.top() - 1.0), &c.name, 16.0, BRASS_BRIGHT, 330.0);
            kit::tag(p, pos2(name.right() + 9.0, head.top() + 2.0), word, word_col, Color32::from_rgb(28, 21, 15));
            let tier = sim.registry.tiers.get(&c.tier_id).map(|t| t.name.as_str()).unwrap_or(&c.tier_id);
            let who = if c.defeated {
                "Their town answers to our Marketplace and Contor now.".to_string()
            } else {
                format!("{}. {} people, {}.", c.leader_name, group_thousands(c.population as i64), tier)
            };
            kit::clipped(p, pos2(x, head.top() + 20.0), &who, 13.0, PARCHMENT_DIM, head.right() - x - 90.0);
            let words = Rect::from_min_max(pos2(x, head.top()), pos2(head.right() - 90.0, head.bottom()));
            ui.interact(words, ui.id().with(("people", c.id)), Sense::hover())
                .on_hover_text(format!("\"{}\"", c.motto));
            let go = Rect::from_min_max(pos2(head.right() - 84.0, head.top()), pos2(head.right(), head.top() + 27.0));
            // A child of its own: a scope would pull the next row up to the button.
            let mut side = ui.new_child(egui::UiBuilder::new().max_rect(go).layout(egui::Layout::right_to_left(egui::Align::Min)));
            if kit::act(&mut side, icons, &[Part::Say("Show me")], Look::Plain, true).clicked() {
                action = Some(NeighbourAction::Go(c.hub_tile));
            }
            if c.defeated {
                return;
            }

            egui::Frame::new().inner_margin(egui::Margin { left: TEXT_X as i8, ..Default::default() }).show(ui, |ui| {
                let (body, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 42.0), Sense::hover());
                let p = ui.painter();
                let left = body.left();
                draw_attitude(p, Rect::from_min_size(pos2(left, body.top() + 7.0), vec2(220.0, 8.0)), c);
                p.text(pos2(left, body.top() + 32.0), Align2::LEFT_CENTER, feeling(c), FontId::proportional(13.5), PARCHMENT);
                let (sells, wants) = (&c.specialty_export, &c.desired_import);
                let right = body.left() + GOODS_X - TEXT_X;
                let (asks, pays) = (sim.neighbour_asks_price(c), sim.neighbour_pays_price(c));
                goods_line(p, icons, pos2(right, body.top() + 11.0), "They sell", sells, &sim.registry.need_label(sells), asks);
                goods_line(p, icons, pos2(right, body.top() + 32.0), "They buy", wants, &sim.registry.need_label(wants), pays);
                resp.on_hover_ui(|ui| {
                    ui.set_max_width(330.0);
                    ui.label(format!(
                        "They think {} of 100 of us. At {} they sign a trade pact, and at {} they become our allies. \
                         Gifts, feasts and answered requests all help.",
                        c.attitude, PACT_ATTITUDE, ALLIANCE_ATTITUDE
                    ));
                    ui.label("With a pact they sell below the price at the quay, and pay above it.");
                });

                if let Some((text, col)) = situation(sim, c) {
                    ui.label(egui::RichText::new(text).size(13.0).color(col));
                }
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    if c.capitulated {
                        let tribute = c.tribute_terms() as i32;
                        if kit::act(ui, icons, &[Part::Say("Ask for tribute,"), Part::Gold(tribute), Part::Say("a minute")], Look::Main, true)
                            .on_hover_text("They keep their island as our vassal, pay every minute and trade with us.")
                            .clicked()
                        {
                            let command = SimCommand::DiplomacyResolveCapitulation { culture_id: c.id, annex: false };
                            action = order(command, SoundEffect::CoinChime);
                        }
                        let tip = "Their buildings and treasury become ours, and the people as such are gone for good. The others will think less of us.";
                        if kit::act_twice(ui, icons, ("annex", c.id), "Take the island", tip) {
                            let command = SimCommand::DiplomacyResolveCapitulation { culture_id: c.id, annex: true };
                            action = order(command, SoundEffect::TierUpgrade);
                        }
                        return;
                    }
                    let gold = sim.economy.gold;
                    let next = match c.relation {
                        DiplomaticRelation::Neutral => {
                            Some((DiplomaticRelation::TradePact, PACT_ATTITUDE, "Sign a trade pact", "Trade brings gold every minute, and we trade their goods at better prices."))
                        }
                        DiplomaticRelation::TradePact => {
                            Some((DiplomaticRelation::Alliance, ALLIANCE_ATTITUDE, "Become allies", "Trade brings almost twice as much, and they share their charts."))
                        }
                        _ => None,
                    };
                    if let Some((relation, needs, label, tip)) = next {
                        let ready = c.attitude >= needs;
                        let tip = if ready { tip.to_string() } else { format!("{} They must think {} of 100 of us first.", tip, needs) };
                        if kit::act(ui, icons, &[Part::Say(label)], Look::Main, ready).on_hover_text(tip).clicked() {
                            action = order(SimCommand::DiplomacySetRelation { culture_id: c.id, relation }, SoundEffect::TierUpgrade);
                        }
                    }
                    if c.relation == DiplomaticRelation::War {
                        let price = c.reparations();
                        if kit::act(ui, icons, &[Part::Say("Make peace for"), Part::Gold(price)], Look::Main, gold >= price as f32)
                            .on_hover_text("The price of peace grows with the damage our soldiers have done.")
                            .clicked()
                        {
                            let command = SimCommand::DiplomacySetRelation { culture_id: c.id, relation: DiplomaticRelation::Neutral };
                            action = order(command, SoundEffect::UiClick);
                        }
                    }
                    if matches!(c.relation, DiplomaticRelation::TradePact | DiplomaticRelation::Alliance | DiplomaticRelation::Vassal) {
                        let price = asks * DEAL;
                        if kit::act(ui, icons, &[Part::Say("Buy 5"), Part::Good(sells), Part::Gold(price)], Look::Plain, gold >= price as f32).clicked() {
                            let command = SimCommand::DiplomacyTrade { culture_id: c.id, buy_export: true, amount: DEAL };
                            action = order(command, SoundEffect::MarketSaleChime);
                        }
                        let have = sim.stockpile.get(wants).copied().unwrap_or(0);
                        if kit::act(ui, icons, &[Part::Say("Sell 5"), Part::Good(wants), Part::Gold(pays * DEAL)], Look::Plain, have >= DEAL)
                            .on_hover_text(format!("{} in our stores", group_thousands(have as i64)))
                            .clicked()
                        {
                            let command = SimCommand::DiplomacyTrade { culture_id: c.id, buy_export: false, amount: DEAL };
                            action = order(command, SoundEffect::MarketSaleChime);
                        }
                    }
                    if c.attitude < 100
                        && kit::act(ui, icons, &[Part::Say("Gift"), Part::Gold(GIFT_GOLD)], Look::Plain, gold >= GIFT_GOLD as f32)
                            .on_hover_text("Send them 100 gold. They will think better of us (10 more).")
                            .clicked()
                    {
                        action = order(SimCommand::DiplomacyOfferGift { culture_id: c.id, gold: GIFT_GOLD }, SoundEffect::UiClick);
                    }
                    if c.relation != DiplomaticRelation::War {
                        let tip = "Trade and tribute stop, and their towers fire on us. Taking their Contor forces a surrender. The others will trust us less.";
                        if kit::act_twice(ui, icons, ("war", c.id), "Declare war", tip) {
                            let command = SimCommand::DiplomacySetRelation { culture_id: c.id, relation: DiplomaticRelation::War };
                            action = order(command, SoundEffect::RaidHorn);
                        }
                    }
                });
            });
        });
    action
}

/// A line on how things stand, where there is something to say.
fn situation(sim: &Simulation, c: &AiCulture) -> Option<(String, Color32)> {
    if c.capitulated {
        return Some(("Their Contor has fallen, and they wait to hear our terms.".into(), BRASS_BRIGHT));
    }
    match c.relation {
        DiplomaticRelation::War => {
            let standing = sim.buildings.iter().filter(|b| b.owner_culture_id == Some(c.id)).count();
            let garrison = sim
                .units
                .iter()
                .filter(|u| u.faction == UnitFaction::Culture(c.id) && !u.is_ship && !u.is_flying)
                .count();
            let count = |n: usize, one: &str| if n == 1 { format!("1 {}", one) } else { format!("{} {}s", n, one) };
            Some((
                format!(
                    "{} standing, {}. Select soldiers and right-click a building to attack it.",
                    count(standing, "building"),
                    count(garrison, "defender")
                ),
                BAD,
            ))
        }
        DiplomaticRelation::TradePact | DiplomaticRelation::Alliance => {
            let more = if sim.pirates_lurking() {
                "Pirates off the point halve it."
            } else if sim.fleet_trade_multiplier() > 1.001 {
                "Our East Indiamen help."
            } else {
                "East Indiamen in our fleet would raise it."
            };
            Some((format!("Trade brings {} gold a minute. {}", income(sim, c), more), PARCHMENT_DIM))
        }
        DiplomaticRelation::Vassal => Some((format!("They pay {} gold in tribute every minute.", income(sim, c)), PARCHMENT_DIM)),
        DiplomaticRelation::Neutral => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_card_says_how_far_the_next_step_is() {
        let packs = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data/packs");
        let sim = Simulation::new(packs, None, 1503, true).unwrap();
        let mut c = sim.cultures[0].clone();
        c.attitude = 42;
        c.relation = DiplomaticRelation::Neutral;
        assert!(feeling(&c).ends_with("8 short of a pact"), "{}", feeling(&c));
        c.attitude = PACT_ATTITUDE;
        assert!(feeling(&c).ends_with("ready for a pact"));
        c.relation = DiplomaticRelation::TradePact;
        assert!(feeling(&c).ends_with("short of an alliance"));
        c.relation = DiplomaticRelation::War;
        assert!(feeling(&c).ends_with("towards us"));
        assert_eq!(income(&sim, &c), 0);
    }
}
