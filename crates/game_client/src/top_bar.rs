//! The top bar, always one row: the treasury, the people, the sky and the date on the left; the
//! goods in the middle; the clock and the panels on the right. The goods strip shows what the
//! player pinned, then anything that is running out, and holds as many as fit.

use crate::kit::{self, BAD, GOOD, Glyph, INFO, TOP_BAR_H, WARN, bar_button, glyph};
use crate::state::UiState;
use crate::stores::{self, Supply};
use crate::ui_art::{BRASS, BRASS_BRIGHT, PARCHMENT, PARCHMENT_DIM, UiIconBank};
use bevy_egui::egui;
use egui::{Align, Color32, Layout, Rect, Sense, Stroke, UiBuilder, pos2, vec2};
use sim_core::{Simulation, WeatherKind, group_thousands};

/// What the update button has to say, if anything.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpdateNews {
    None,
    Available,
    RestartReady,
}

pub struct BarNews {
    pub update: UpdateNews,
    pub muted: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BarAction {
    Stores,
    Trade,
    Research,
    Neighbours,
    Updates,
    Sound,
    Menu,
    Chronicle,
    Letter,
}

/// The names beside the panel buttons are dropped on narrower screens.
const NAMES_FROM: f32 = 1240.0;

/// Draws the bar; returns what was pressed.
pub fn draw_top_bar(
    ctx: &egui::Context,
    sim: &mut Simulation,
    ui_state: &mut UiState,
    icons: &UiIconBank,
    news: &BarNews,
) -> Option<BarAction> {
    let mut action = None;
    let screen = ctx.content_rect();
    let bar = Rect::from_min_size(screen.min, vec2(screen.width(), TOP_BAR_H));
    egui::Area::new(egui::Id::new("top_bar")).fixed_pos(bar.min).constrain(false).show(ctx, |ui| {
        let (r, _) = ui.allocate_exact_size(bar.size(), Sense::click());
        let p = ui.painter();
        p.rect_filled(r, 0.0, Color32::from_rgb(34, 27, 20));
        p.hline(r.x_range(), r.bottom() - 0.75, Stroke::new(1.5, BRASS));
        let inner = r.shrink2(vec2(12.0, 6.0));
        let names = screen.width() >= NAMES_FROM;

        // The right end first, then the left; the goods take what is left between them.
        let mut right = ui.new_child(UiBuilder::new().max_rect(inner).layout(Layout::right_to_left(Align::Center)));
        right.spacing_mut().item_spacing.x = 5.0;
        draw_right(&mut right, sim, ui_state, news, names, &mut action);
        let right_edge = right.min_rect().left();

        let mut left = ui.new_child(UiBuilder::new().max_rect(inner).layout(Layout::left_to_right(Align::Center)));
        left.spacing_mut().item_spacing.x = 6.0;
        draw_left(&mut left, sim, ui_state, icons, screen.width() >= 1000.0, &mut action);
        let left_edge = left.min_rect().right();

        let mid = Rect::from_min_max(pos2(left_edge + 10.0, inner.top()), pos2(right_edge - 10.0, inner.bottom()));
        if mid.width() > 60.0 {
            let mut goods = ui.new_child(UiBuilder::new().max_rect(mid).layout(Layout::left_to_right(Align::Center)));
            goods.spacing_mut().item_spacing.x = 4.0;
            draw_goods(&mut goods, sim, ui_state, icons, mid.width(), names, &mut action);
        }
    });
    action
}

fn draw_left(
    ui: &mut egui::Ui,
    sim: &Simulation,
    ui_state: &mut UiState,
    icons: &UiIconBank,
    roomy: bool,
    action: &mut Option<BarAction>,
) {
    let e = &sim.economy;
    // The treasury
    let gold = ui
        .horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 5.0;
            if let Some(tex) = icons.resources.get("gold") {
                ui.image((tex.id(), vec2(20.0, 20.0)));
            }
            ui.label(egui::RichText::new(group_thousands(e.gold as i64)).size(16.0).strong().color(BRASS_BRIGHT));
            let net = e.net_gold_per_min;
            let sign = if net < 0.0 { "" } else { "+" };
            ui.label(
                egui::RichText::new(format!("{}{}", sign, group_thousands(net.round() as i64)))
                    .size(13.0)
                    .color(if net >= 0.0 { GOOD } else { BAD }),
            );
        })
        .response;
    gold.on_hover_ui(|ui| {
        ui.label(egui::RichText::new("The treasury, each minute").strong().color(BRASS_BRIGHT));
        let row = |ui: &mut egui::Ui, name: &str, n: f32| {
            ui.label(name);
            let col = if n < 0.0 { BAD } else { PARCHMENT };
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(egui::RichText::new(format!("{:+.1}", n)).color(col));
            });
            ui.end_row();
        };
        egui::Grid::new("treasury_tip").num_columns(2).min_col_width(70.0).show(ui, |ui| {
            row(ui, "Taxes", e.tax_gold_per_min);
            row(ui, "Market stalls", e.stall_gold_per_min);
            row(ui, "Upkeep", -e.upkeep_gold_per_min);
            row(ui, "In all", e.net_gold_per_min);
        });
    });
    ui.add_space(6.0);

    // The people
    let people = ui
        .horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            let (r, _) = ui.allocate_exact_size(vec2(15.0, 15.0), Sense::hover());
            glyph(ui.painter(), r, Glyph::Person, PARCHMENT_DIM);
            ui.label(egui::RichText::new(group_thousands(e.total_population as i64)).size(15.0).color(PARCHMENT));
        })
        .response;
    people.on_hover_ui(|ui| {
        ui.label(egui::RichText::new("The people of the realm").strong().color(BRASS_BRIGHT));
        egui::Grid::new("people_tip").num_columns(2).show(ui, |ui| {
            for id in &sim.registry.tier_order {
                let n = e.pop_by_tier.get(id).copied().unwrap_or(0);
                if n > 0 {
                    ui.label(&sim.registry.tiers[id].name);
                    ui.label(format!("{}", n));
                    ui.end_row();
                }
            }
        });
        if e.total_population == 0 {
            ui.label("Build a house and the first founders move in.");
        }
        if let Some(next) = sim.next_tier() {
            ui.set_max_width(300.0);
            ui.label(egui::RichText::new(crate::build_menu::how_to_reach(sim, &next.id)).color(PARCHMENT_DIM));
        }
    });
    ui.add_space(6.0);

    draw_sky(ui, sim, ui_state, icons, roomy);

    let date = egui::Button::new(
        egui::RichText::new(crate::chronicle_ui::date_label(&sim.chronicle)).size(13.5).color(BRASS_BRIGHT),
    );
    if ui
        .add(date)
        .on_hover_text(format!(
            "{}. Open the Chronicle: the realm's story and its milestones. (C)",
            crate::chronicle_ui::current_age_name(sim)
        ))
        .clicked()
    {
        *action = Some(BarAction::Chronicle);
    }
    let waiting = sim.chronicle.open_letter.is_some() && ui_state.letter_set_aside == sim.chronicle.open_letter;
    if waiting
        && bar_button(ui, Glyph::Letter, None, false, Color32::from_rgb(236, 150, 120))
            .on_hover_text("A letter is waiting for your answer.")
            .clicked()
    {
        *action = Some(BarAction::Letter);
    }
}

fn weather_colour(kind: WeatherKind) -> Color32 {
    match kind {
        WeatherKind::Fair => PARCHMENT_DIM,
        WeatherKind::Rain => Color32::from_rgb(150, 196, 236),
        WeatherKind::Storm => Color32::from_rgb(236, 214, 120),
        WeatherKind::Drought => Color32::from_rgb(240, 160, 90),
    }
}

/// A picture of the sky, with a word when the weather matters or the Observatory sees it turn.
fn draw_sky(ui: &mut egui::Ui, sim: &Simulation, ui_state: &UiState, icons: &UiIconBank, roomy: bool) {
    let w = &sim.weather;
    let phase = crate::sky::phase_name(ui_state.day_phase);
    let forecast = sim.weather_forecast().filter(|(_, secs)| *secs <= 120.0);
    let in_time = |secs: f32| {
        if secs >= 60.0 {
            format!("{}m {:02}s", (secs / 60.0) as i32, secs as i32 % 60)
        } else {
            format!("{}s", secs.ceil() as i32)
        }
    };
    let icon = if phase == "Night" && w.kind == WeatherKind::Fair { "night" } else { w.kind.id() };
    let resp = ui
        .horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            if let Some(tex) = icons.weather.get(icon) {
                ui.image((tex.id(), vec2(20.0, 20.0)));
            }
            if roomy {
                // Fair weather needs no words.
                let news = match forecast {
                    Some((next, secs)) => Some((format!("{} in {}", next.label(), in_time(secs)), weather_colour(next))),
                    None if w.kind == WeatherKind::Fair => None,
                    None => Some((w.kind.label().to_string(), weather_colour(w.kind))),
                };
                if let Some((text, col)) = news {
                    ui.label(egui::RichText::new(text).size(13.0).color(col));
                }
            }
        })
        .response;
    resp.on_hover_ui(|ui| {
        ui.set_max_width(320.0);
        ui.label(egui::RichText::new(format!("{}, {}", phase, w.kind.label().to_lowercase())).strong().color(BRASS_BRIGHT));
        ui.label(w.kind.effects());
        if w.kind != WeatherKind::Fair {
            ui.label(if w.spell_progress() > 0.75 { "It is easing." } else { "It has some way to run yet." });
        }
        if w.kind == WeatherKind::Storm && !w.battered.is_empty() {
            let n = w.battered.len();
            ui.label(
                egui::RichText::new(format!(
                    "{} of the realm's ships {} taking a beating at sea.",
                    n,
                    if n == 1 { "is" } else { "are" }
                ))
                .color(WARN),
            );
        }
        if let Some((next, secs)) = forecast {
            ui.label(
                egui::RichText::new(format!(
                    "The Observatory expects {} in about {}. {}",
                    next.label().to_lowercase(),
                    in_time(secs),
                    next.effects()
                ))
                .color(INFO),
            );
        }
        let (dir, knots) = sim.wind_compass_label();
        ui.label(
            egui::RichText::new(format!(
                "Wind {} at {} knots. Ships run faster before it and slower against it.",
                dir, knots
            ))
            .color(PARCHMENT_DIM),
        );
        if ui_state.ui_settings.hold_afternoon {
            ui.label(egui::RichText::new("The afternoon light is held (Settings).").color(PARCHMENT_DIM));
        }
    });
}

fn draw_right(
    ui: &mut egui::Ui,
    sim: &mut Simulation,
    ui_state: &UiState,
    news: &BarNews,
    names: bool,
    action: &mut Option<BarAction>,
) {
    let mut press = |resp: egui::Response, tip: &str, what: BarAction| {
        if resp.on_hover_text(tip).clicked() {
            *action = Some(what);
        }
    };
    let named = |s: &'static str| names.then_some(s);
    press(
        bar_button(ui, Glyph::Menu, named("Menu"), ui_state.show_game_menu, BRASS_BRIGHT),
        "Save, load, settings and leaving the game (Esc)",
        BarAction::Menu,
    );
    let g = if news.muted { Glyph::Muted } else { Glyph::Sound };
    press(bar_button(ui, g, None, false, PARCHMENT_DIM), "Sound, music and the radio", BarAction::Sound);
    match news.update {
        UpdateNews::None => {}
        UpdateNews::Available => press(
            bar_button(ui, Glyph::Up, Some("Update"), false, GOOD),
            "A newer version of the game is ready to fetch.",
            BarAction::Updates,
        ),
        UpdateNews::RestartReady => press(
            bar_button(ui, Glyph::Up, Some("Restart"), true, GOOD),
            "The new version is in place. Restart the game to use it.",
            BarAction::Updates,
        ),
    }
    ui.add_space(6.0);
    let met = sim.cultures.iter().filter(|c| c.discovered).count();
    press(
        bar_button(ui, Glyph::Pennants, named("Neighbours"), ui_state.show_diplomacy_panel, PARCHMENT),
        if met == 0 {
            "The other peoples of the isles. You have met none yet: sail out and explore."
        } else {
            "The other peoples of the isles: pacts, gifts and war."
        },
        BarAction::Neighbours,
    );
    let studying = sim.economy.active_research.is_some();
    press(
        bar_button(ui, Glyph::Book, named("Research"), ui_state.show_tech_panel, if studying { GOOD } else { PARCHMENT }),
        if studying { "The scholars are at work. See what they study." } else { "What the scholars can study." },
        BarAction::Research,
    );
    press(
        bar_button(ui, Glyph::Scales, named("Trade"), ui_state.show_trade_panel, PARCHMENT),
        "Buy and sell at the Contor (T)",
        BarAction::Trade,
    );
    ui.add_space(6.0);

    // The clock, drawn from the right: 4, 2, 1, pause
    ui.spacing_mut().item_spacing.x = 2.0;
    for (spd, key) in [(4.0_f32, "3"), (2.0, "2"), (1.0, "1")] {
        let on = !sim.paused && (sim.speed_multiplier - spd).abs() < 0.1;
        let text = egui::RichText::new(format!("{}×", spd as i32)).size(14.0).color(if on { BRASS_BRIGHT } else { PARCHMENT_DIM });
        if ui
            .add(egui::Button::selectable(on, text).min_size(vec2(28.0, 28.0)))
            .on_hover_text(format!("Run at {}× speed ({})", spd as i32, key))
            .clicked()
        {
            sim.paused = false;
            sim.speed_multiplier = spd;
        }
    }
    let (r, resp) = ui.allocate_exact_size(vec2(30.0, 28.0), Sense::click());
    let fill = if sim.paused {
        Color32::from_rgb(70, 98, 128)
    } else if resp.hovered() {
        crate::ui_art::OAK_CARD_HOVER
    } else {
        Color32::TRANSPARENT
    };
    ui.painter().rect_filled(r, 4.0, fill);
    glyph(
        ui.painter(),
        Rect::from_center_size(r.center(), vec2(14.0, 14.0)),
        Glyph::Pause,
        if sim.paused { Color32::WHITE } else { PARCHMENT_DIM },
    );
    if resp.on_hover_text(if sim.paused { "Let time run on (P)" } else { "Stop the clock (P)" }).clicked() {
        sim.paused = !sim.paused;
    }
}

fn draw_goods(
    ui: &mut egui::Ui,
    sim: &Simulation,
    ui_state: &mut UiState,
    icons: &UiIconBank,
    width: f32,
    names: bool,
    action: &mut Option<BarAction>,
) {
    let pinned = stores::pinned_goods(ui_state, sim);
    let short: Vec<String> =
        ui_state.stores_book.short_goods(sim).into_iter().filter(|id| !pinned.contains(id)).collect();
    let gap = ui.spacing().item_spacing.x;
    let label = names.then_some("Stores");
    let stores_w = 34.0 + label.map(|l| kit::text_w(ui.painter(), l, 14.0) + 6.0).unwrap_or(0.0);
    let mut room = width - stores_w - gap - 26.0;
    let mut clicked: Option<String> = None;

    // Food is one figure, whatever is on the table, unless its goods are pinned themselves.
    let foods: Vec<&sim_core::ResourceDef> =
        sim.registry.matching_resources("food").into_iter().filter(|r| sim.is_good_known(&r.id)).collect();
    let food_total: i32 = foods.iter().map(|r| sim.stockpile.get(&r.id).copied().unwrap_or(0)).sum();
    let show_food = !foods.is_empty() && !foods.iter().any(|r| pinned.contains(&r.id));

    let mut hidden_pins = 0;
    if show_food {
        let flow = foods.iter().filter_map(|r| ui_state.stores_book.per_minute(&r.id)).reduce(|a, b| (a.0 + b.0, a.1 + b.1));
        let supply = match flow {
            _ if food_total <= 0 && sim.economy.total_population > 0 => Supply::Out,
            Some((c, w)) if w > c + 0.25 && food_total as f32 / (w - c) <= 3.0 => {
                Supply::RunningLow(food_total as f32 / (w - c))
            }
            _ => Supply::Steady,
        };
        if let Some(resp) = chip(ui, &mut room, icons, "food", food_total, supply, flow, false) {
            if resp.clicked() {
                *action = Some(BarAction::Stores);
            }
            resp.on_hover_ui(|ui| {
                ui.label(egui::RichText::new("Food in the stores").strong().color(BRASS_BRIGHT));
                for r in &foods {
                    ui.label(format!("{}: {}", r.name, sim.stockpile.get(&r.id).copied().unwrap_or(0)));
                }
                if let Some((c, w)) = flow {
                    ui.label(
                        egui::RichText::new(format!("Lately {:.1} came in and {:.1} went out each minute.", c, w))
                            .color(PARCHMENT_DIM),
                    );
                }
            });
        }
    }
    for id in &pinned {
        let n = sim.stockpile.get(id).copied().unwrap_or(0);
        let (supply, flow) = (ui_state.stores_book.supply(id), ui_state.stores_book.per_minute(id));
        let on = ui_state.resource_guide_id.as_ref() == Some(id);
        match chip(ui, &mut room, icons, id, n, supply, flow, on) {
            Some(resp) => {
                if resp.clicked() {
                    clicked = Some(id.clone());
                }
                resp.on_hover_ui(|ui| stores::good_tip(ui, sim, &ui_state.stores_book, id));
            }
            None => hidden_pins += 1,
        }
    }
    if !short.is_empty() && room > 60.0 {
        let (r, _) = ui.allocate_exact_size(vec2(5.0, 22.0), Sense::hover());
        ui.painter().vline(r.center().x, r.y_range(), Stroke::new(1.0, kit::OAK_EDGE));
        room -= 9.0;
    }
    let mut hidden_short = 0;
    for id in &short {
        let n = sim.stockpile.get(id).copied().unwrap_or(0);
        let (supply, flow) = (ui_state.stores_book.supply(id), ui_state.stores_book.per_minute(id));
        let on = ui_state.resource_guide_id.as_ref() == Some(id);
        match chip(ui, &mut room, icons, id, n, supply, flow, on) {
            Some(resp) => {
                if resp.clicked() {
                    clicked = Some(id.clone());
                }
                resp.on_hover_ui(|ui| stores::good_tip(ui, sim, &ui_state.stores_book, id));
            }
            None => hidden_short += 1,
        }
    }
    let resp = bar_button(ui, Glyph::Crate, label, ui_state.show_full_stockpile, BRASS_BRIGHT);
    if hidden_short > 0 {
        let c = resp.rect.right_top() + vec2(-3.0, 4.0);
        ui.painter().circle_filled(c, 8.0, Color32::from_rgb(168, 52, 40));
        ui.painter().text(
            c,
            egui::Align2::CENTER_CENTER,
            format!("{}", hidden_short),
            egui::FontId::proportional(11.0),
            Color32::WHITE,
        );
    }
    let mut tip = "Every good, how much there is and where it is heading (G)".to_string();
    if hidden_short > 0 {
        tip.push_str(&format!("\n{} more running out.", hidden_short));
    }
    if hidden_pins > 0 {
        tip.push_str(&format!("\n{} pinned goods do not fit on this screen.", hidden_pins));
    }
    if resp.on_hover_text(tip).clicked() {
        *action = Some(BarAction::Stores);
    }
    if let Some(id) = clicked {
        let same = ui_state.resource_guide_id.as_deref() == Some(id.as_str());
        ui_state.resource_guide_id = (!same).then_some(id);
    }
}

/// A good on the bar if there is room for it, which it then takes up.
#[allow(clippy::too_many_arguments)]
fn chip(
    ui: &mut egui::Ui,
    room: &mut f32,
    icons: &UiIconBank,
    icon: &str,
    n: i32,
    supply: Supply,
    flow: Option<(f32, f32)>,
    on: bool,
) -> Option<egui::Response> {
    let text = kit::short_number(n as i64);
    let w = stores::chip_width(ui.painter(), &text) + ui.spacing().item_spacing.x;
    if w > *room {
        return None;
    }
    *room -= w;
    Some(stores::draw_chip(ui, icons, icon, &text, supply, flow, on))
}
