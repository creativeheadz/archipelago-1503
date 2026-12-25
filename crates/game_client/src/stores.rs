//! The Stores: every good the realm knows, how much of it there is, and whether it is growing or
//! running out. The same figures feed the goods in the top bar.

use crate::kit::{self, BAD, GOOD, Glyph, OAK_EDGE, WARN, glyph};
use crate::state::UiState;
use crate::ui_art::{BRASS_BRIGHT, OAK_CARD, OAK_CARD_HOVER, PARCHMENT, PARCHMENT_DIM, UiIconBank, oak_frame};
use bevy_egui::egui;
use egui::{Align2, Color32, CornerRadius, FontId, Rect, Sense, Stroke, pos2, vec2};
use sim_core::{ResourceCategory, Simulation};
use std::collections::{BTreeMap, HashSet};

/// Goods in and out are counted in slices of the realm's clock and added up over the last two
/// minutes, which is long enough to smooth over a cart's round trip.
const SLICE_SECS: f32 = 10.0;
const SLICES: usize = 12;
/// Too little has been seen before this to call a trend.
const SETTLE_SECS: f32 = 20.0;
/// A good that will be gone within this many minutes is worth a warning.
const LOW_MINUTES: f32 = 3.0;

#[derive(Debug, Clone, Default)]
struct Flow {
    last: i32,
    came: [i32; SLICES],
    went: [i32; SLICES],
}

/// Watches the stockpile and keeps what came in and went out of each good.
#[derive(Debug, Default)]
pub struct StoresBook {
    seed: u64,
    slice: i64,
    clock: f32,
    since: f32,
    flows: BTreeMap<String, Flow>,
    /// Goods something in the realm uses: a workshop, a stall or a household.
    wanted: HashSet<String>,
    looks: u32,
}

/// How a good is doing.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Supply {
    Steady,
    /// None left, and something needs it.
    Out,
    /// Gone in this many minutes at the present rate.
    RunningLow(f32),
}

impl StoresBook {
    /// Call once a frame.
    pub fn observe(&mut self, sim: &Simulation) {
        let new_realm = self.seed != sim.seed || sim.sim_time < self.clock || self.flows.is_empty();
        if new_realm {
            *self = Self { seed: sim.seed, since: sim.sim_time, clock: sim.sim_time, ..Default::default() };
            self.slice = (sim.sim_time / SLICE_SECS) as i64;
            for (id, n) in &sim.stockpile {
                self.flows.insert(id.clone(), Flow { last: *n, ..Default::default() });
            }
        }
        self.clock = sim.sim_time;
        let slice = (sim.sim_time / SLICE_SECS) as i64;
        let turned = (slice - self.slice).clamp(0, SLICES as i64);
        for k in 0..turned {
            let i = (slice - k).rem_euclid(SLICES as i64) as usize;
            for f in self.flows.values_mut() {
                f.came[i] = 0;
                f.went[i] = 0;
            }
        }
        self.slice = slice;
        let i = slice.rem_euclid(SLICES as i64) as usize;
        for (id, n) in &sim.stockpile {
            let f = self.flows.entry(id.clone()).or_insert_with(|| Flow { last: *n, ..Default::default() });
            let d = n - f.last;
            if d > 0 {
                f.came[i] += d;
            } else {
                f.went[i] -= d;
            }
            f.last = *n;
        }
        if self.looks % 60 == 0 {
            self.wanted = goods_in_use(sim);
        }
        self.looks = self.looks.wrapping_add(1);
    }

    fn seen_secs(&self) -> f32 {
        (self.clock - self.since).min(SLICE_SECS * (SLICES as f32 - 0.5))
    }

    /// What came in and went out each minute lately, once enough has been seen.
    pub fn per_minute(&self, id: &str) -> Option<(f32, f32)> {
        let seen = self.seen_secs();
        if seen < SETTLE_SECS {
            return None;
        }
        let f = self.flows.get(id)?;
        let scale = 60.0 / seen;
        Some((f.came.iter().sum::<i32>() as f32 * scale, f.went.iter().sum::<i32>() as f32 * scale))
    }

    pub fn supply(&self, id: &str) -> Supply {
        let Some(f) = self.flows.get(id) else {
            return Supply::Steady;
        };
        if f.last <= 0 {
            return if self.wanted.contains(id) { Supply::Out } else { Supply::Steady };
        }
        match self.per_minute(id) {
            Some((came, went)) if went > came + 0.25 => {
                let left = f.last as f32 / (went - came);
                if left <= LOW_MINUTES { Supply::RunningLow(left) } else { Supply::Steady }
            }
            _ => Supply::Steady,
        }
    }

    /// The goods that are out or running out, worst first.
    pub fn short_goods(&self, sim: &Simulation) -> Vec<String> {
        let mut out: Vec<(f32, String)> = self
            .flows
            .keys()
            .filter(|id| sim.is_good_known(id))
            .filter_map(|id| match self.supply(id) {
                Supply::Out => Some((-1.0, id.clone())),
                Supply::RunningLow(m) => Some((m, id.clone())),
                Supply::Steady => None,
            })
            .collect();
        out.sort_by(|a, b| a.0.total_cmp(&b.0));
        out.into_iter().map(|(_, id)| id).collect()
    }
}

/// Goods some building or household of the realm uses.
fn goods_in_use(sim: &Simulation) -> HashSet<String> {
    let mut used = HashSet::new();
    let built: HashSet<&str> = sim
        .buildings
        .iter()
        .filter(|b| b.owner_culture_id.is_none())
        .map(|b| b.def_id.as_str())
        .collect();
    for id in built {
        if let Some(def) = sim.registry.buildings.get(id) {
            used.extend(def.inputs.keys().cloned());
        }
    }
    for (tier, people) in &sim.economy.pop_by_tier {
        if *people <= 0 {
            continue;
        }
        if let Some(t) = sim.registry.tiers.get(tier) {
            // "food" stands for any food, which the top bar counts as one.
            used.extend(t.needs.iter().map(|n| n.resource_or_tag.clone()).filter(|r| sim.registry.resources.contains_key(r)));
        }
    }
    used
}

/// The goods the realm builds with. These stand in the top bar until the player pins their own.
/// Their order never changes: goods of an earlier age first, raw before made, then the most used.
pub fn building_goods(sim: &Simulation) -> Vec<String> {
    struct Use {
        id: String,
        known: u32,
        all: u32,
        first_tier: u32,
    }
    let mut uses: Vec<Use> = Vec::new();
    for def in sim.registry.buildings.values() {
        let (known, tier) = (sim.is_building_known(def) as u32, sim.building_tier_order(def));
        for r in def.resource_cost.keys() {
            match uses.iter_mut().find(|u| u.id == *r) {
                Some(u) => {
                    u.known += known;
                    u.all += 1;
                    u.first_tier = u.first_tier.min(tier);
                }
                None => uses.push(Use { id: r.clone(), known, all: 1, first_tier: tier }),
            }
        }
    }
    uses.retain(|u| u.known >= 3);
    let made = |id: &str| sim.registry.resources.get(id).is_some_and(|r| r.category != ResourceCategory::Raw);
    uses.sort_by(|a, b| {
        (a.first_tier, made(&a.id), std::cmp::Reverse(a.all), &a.id)
            .cmp(&(b.first_tier, made(&b.id), std::cmp::Reverse(b.all), &b.id))
    });
    uses.into_iter().map(|u| u.id).collect()
}

pub fn pinned_goods(ui_state: &UiState, sim: &Simulation) -> Vec<String> {
    match &ui_state.ui_settings.pinned_goods {
        Some(list) => list.iter().filter(|id| sim.is_good_known(id)).cloned().collect(),
        None => building_goods(sim),
    }
}

fn amount_colour(supply: Supply) -> Color32 {
    match supply {
        Supply::Steady => PARCHMENT,
        Supply::Out => BAD,
        Supply::RunningLow(_) => WARN,
    }
}

/// A picture, a number and a trend: how a good looks in the top bar.
pub fn chip_width(p: &egui::Painter, text: &str) -> f32 {
    7.0 + 18.0 + 4.0 + kit::text_w(p, text, 14.0) + 4.0 + 8.0 + 6.0
}

pub fn draw_chip(
    ui: &mut egui::Ui,
    icons: &UiIconBank,
    icon: &str,
    text: &str,
    supply: Supply,
    flow: Option<(f32, f32)>,
    on: bool,
) -> egui::Response {
    let w = chip_width(ui.painter(), text);
    let (r, resp) = ui.allocate_exact_size(vec2(w, 28.0), Sense::click());
    let hot = resp.hovered();
    let p = ui.painter();
    let fill = if on {
        Color32::from_rgb(98, 72, 36)
    } else if hot {
        OAK_CARD_HOVER
    } else if supply == Supply::Out {
        Color32::from_rgb(72, 34, 28)
    } else {
        OAK_CARD
    };
    p.rect_filled(r, CornerRadius::same(4), fill);
    if on || hot {
        p.rect_stroke(r, CornerRadius::same(4), Stroke::new(1.0, BRASS_BRIGHT), egui::StrokeKind::Inside);
    }
    let ir = Rect::from_min_size(pos2(r.left() + 7.0, r.center().y - 9.0), vec2(18.0, 18.0));
    kit::image(p, icons.resources.get(icon), ir, Color32::WHITE);
    let t = p.text(
        pos2(ir.right() + 4.0, r.center().y),
        Align2::LEFT_CENTER,
        text,
        FontId::proportional(14.0),
        amount_colour(supply),
    );
    draw_trend(p, pos2(t.right() + 8.0, r.center().y), 8.0, flow, supply);
    if hot {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp
}

/// A small arrow: green for growing, red or amber for shrinking, nothing when it holds.
fn draw_trend(p: &egui::Painter, centre: egui::Pos2, size: f32, flow: Option<(f32, f32)>, supply: Supply) {
    let Some((came, went)) = flow else { return };
    let net = came - went;
    let r = Rect::from_center_size(centre, vec2(size, size));
    if net >= 0.5 {
        glyph(p, r, Glyph::Up, GOOD);
    } else if net <= -0.5 {
        let col = if matches!(supply, Supply::Steady) { PARCHMENT_DIM } else { WARN };
        glyph(p, r, Glyph::Down, col);
    }
}

fn minutes(m: f32) -> String {
    if m < 1.0 { "under a minute".into() } else { format!("about {:.0} min", m) }
}

/// The tip under a good, wherever it appears.
pub fn good_tip(ui: &mut egui::Ui, sim: &Simulation, book: &StoresBook, id: &str) {
    let name = sim.registry.resources.get(id).map(|r| r.name.as_str()).unwrap_or(id);
    let n = sim.stockpile.get(id).copied().unwrap_or(0);
    ui.set_max_width(320.0);
    ui.label(
        egui::RichText::new(format!("{} in the stores: {}", name, sim_core::group_thousands(n as i64)))
            .size(14.5)
            .strong()
            .color(BRASS_BRIGHT),
    );
    match book.per_minute(id) {
        Some((came, went)) if came >= 0.05 || went >= 0.05 => {
            ui.label(format!("Lately {:.1} came in and {:.1} went out each minute.", came, went));
        }
        Some(_) => {
            ui.label("Nothing has come in or gone out lately.");
        }
        None => {}
    }
    match book.supply(id) {
        Supply::Out => {
            ui.label(egui::RichText::new("There is none left, and the realm needs it.").color(BAD));
        }
        Supply::RunningLow(m) => {
            ui.label(egui::RichText::new(format!("At this rate it is gone in {}.", minutes(m))).color(WARN));
        }
        Supply::Steady => {}
    }
    let makers: Vec<&str> = sim
        .registry
        .producers_of(id)
        .iter()
        .filter(|b| sim.is_building_known(b))
        .map(|b| b.name.as_str())
        .collect();
    if !makers.is_empty() {
        ui.label(egui::RichText::new(format!("Made by: {}", makers.join(", "))).color(PARCHMENT_DIM));
    }
    ui.label(egui::RichText::new("Click for how it is made.").size(12.5).color(PARCHMENT_DIM));
}

/// The four shelves of the Stores.
fn shelves(sim: &Simulation) -> Vec<(&'static str, &'static str, Vec<String>)> {
    let builds: HashSet<&String> = sim.registry.buildings.values().flat_map(|b| b.resource_cost.keys()).collect();
    let mut out = vec![
        ("Food", "What the people eat", Vec::new()),
        ("For building", "What houses, workshops and monuments cost", Vec::new()),
        ("For the households", "What the people ask for", Vec::new()),
        ("For the workshops", "What other goods are made from", Vec::new()),
    ];
    let mut ids: Vec<(&String, &sim_core::ResourceDef)> = sim.registry.resources.iter().collect();
    ids.sort_by(|a, b| a.1.name.cmp(&b.1.name));
    for (id, r) in ids {
        if !sim.is_good_known(id) {
            continue;
        }
        let i = match r.category {
            ResourceCategory::Food => 0,
            ResourceCategory::Consumer => 2,
            _ if builds.contains(id) => 1,
            _ => 3,
        };
        out[i].2.push(id.clone());
    }
    out.retain(|(_, _, ids)| !ids.is_empty());
    out
}

/// The Stores window. Returns whether something was clicked, for the sound.
pub fn draw_stores(ctx: &egui::Context, sim: &Simulation, ui_state: &mut UiState, icons: &UiIconBank) -> bool {
    if !ui_state.show_full_stockpile {
        return false;
    }
    let mut open = true;
    let mut clicked = false;
    let desk = kit::desk(ctx);
    let cols = if desk.width() >= 760.0 { 3 } else { 2 };
    let (cw, ch) = (216.0, 38.0);
    let width = cols as f32 * (cw + 6.0) - 6.0;
    egui::Window::new("The Stores")
        .id(kit::panel_id("stores"))
        .open(&mut open)
        .frame(oak_frame())
        .collapsible(false)
        .resizable(false)
        .default_pos(desk.min + vec2(4.0, 4.0))
        .constrain_to(desk)
        .show(ctx, |ui| {
            ui.set_width(width);
            let pinned = pinned_goods(ui_state, sim);
            let room = (desk.height() - 90.0).max(200.0);
            egui::ScrollArea::vertical().max_height(room).min_scrolled_height(room).show(ui, |ui| {
                ui.set_width(width);
                for (title, sub, ids) in shelves(sim) {
                    ui.horizontal(|ui| {
                        kit::heading(ui, title);
                        kit::note(ui, sub);
                    });
                    for row in ids.chunks(cols) {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 6.0;
                            for id in row {
                                clicked |= draw_good(ui, sim, ui_state, icons, id, vec2(cw, ch), &pinned);
                            }
                        });
                    }
                    ui.add_space(6.0);
                }
            });
            ui.horizontal(|ui| {
                let later = sim.registry.resources.keys().filter(|id| !sim.is_good_known(id)).count();
                let mut line = "Pinned goods stand in the top bar.".to_string();
                if later > 0 {
                    line.push_str(&format!(" {} more goods belong to later ages.", later));
                }
                kit::note(ui, line);
                if ui_state.ui_settings.pinned_goods.is_some()
                    && ui
                        .small_button("Usual pins")
                        .on_hover_text("Pin the goods the realm builds with, as at the start")
                        .clicked()
                {
                    ui_state.ui_settings.pinned_goods = None;
                    ui_state.ui_settings.save();
                }
            });
        });
    ui_state.show_full_stockpile &= open;
    clicked
}

fn draw_good(
    ui: &mut egui::Ui,
    sim: &Simulation,
    ui_state: &mut UiState,
    icons: &UiIconBank,
    id: &str,
    size: egui::Vec2,
    pinned: &[String],
) -> bool {
    let (r, resp) = ui.allocate_exact_size(size, Sense::click());
    let supply = ui_state.stores_book.supply(id);
    let flow = ui_state.stores_book.per_minute(id);
    let open = ui_state.resource_guide_id.as_deref() == Some(id);
    let is_pinned = pinned.iter().any(|p| p == id);
    let pin_r = Rect::from_center_size(pos2(r.right() - 13.0, r.center().y), vec2(22.0, 28.0));
    let pin = ui.interact(pin_r, ui.id().with(("pin", id)), Sense::click());
    let hot = resp.hovered() || pin.hovered();

    let p = ui.painter();
    let edge = if open || resp.hovered() { BRASS_BRIGHT } else { OAK_EDGE };
    let fill = if hot { OAK_CARD_HOVER } else { OAK_CARD };
    p.rect(r, CornerRadius::same(4), fill, Stroke::new(1.0, edge), egui::StrokeKind::Inside);
    let ir = Rect::from_min_size(pos2(r.left() + 7.0, r.center().y - 12.0), vec2(24.0, 24.0));
    kit::image(p, icons.resources.get(id), ir, Color32::WHITE);
    let name = sim.registry.resources.get(id).map(|d| d.name.as_str()).unwrap_or(id);
    let x = ir.right() + 7.0;
    let (line, col) = match (supply, flow) {
        (Supply::Out, _) => ("none left".to_string(), BAD),
        (Supply::RunningLow(m), _) => (format!("gone in {}", minutes(m)), WARN),
        (_, Some((c, w))) if (c - w).abs() >= 0.5 => (format!("{:+.0} a minute", c - w), PARCHMENT_DIM),
        (_, Some((c, w))) if c >= 0.5 && w >= 0.5 => ("in balance".to_string(), PARCHMENT_DIM),
        _ => (String::new(), PARCHMENT_DIM),
    };
    // With nothing to say about the flow, the name stands in the middle.
    let name_y = if line.is_empty() { r.center().y } else { r.top() + 12.0 };
    kit::clipped(p, pos2(x, name_y - 8.5), name, 13.5, PARCHMENT, 100.0);
    kit::clipped(p, pos2(x, r.top() + 20.0), &line, 11.5, col, 120.0);
    let n = sim.stockpile.get(id).copied().unwrap_or(0) as i64;
    let t = p.text(
        pos2(r.right() - 40.0, name_y),
        Align2::RIGHT_CENTER,
        kit::short_number(n),
        FontId::proportional(15.0),
        amount_colour(supply),
    );
    draw_trend(p, pos2(r.right() - 32.0, t.center().y), 9.0, flow, supply);
    if is_pinned || hot {
        let c = if pin.hovered() {
            BRASS_BRIGHT
        } else if is_pinned {
            Color32::from_rgb(186, 146, 74)
        } else {
            OAK_EDGE
        };
        glyph(p, Rect::from_center_size(pin_r.center(), vec2(13.0, 13.0)), Glyph::Pin, c);
    }

    if pin.clicked() {
        let mut list = pinned.to_vec();
        if is_pinned {
            list.retain(|p| p != id);
        } else {
            list.push(id.to_string());
        }
        ui_state.ui_settings.pinned_goods = Some(list);
        ui_state.ui_settings.save();
        return true;
    }
    pin.on_hover_text(if is_pinned { "Take it off the top bar" } else { "Pin it to the top bar" });
    if resp.clicked() {
        ui_state.resource_guide_id = Some(id.to_string());
        return true;
    }
    resp.on_hover_ui(|ui| good_tip(ui, sim, &ui_state.stores_book, id));
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    fn realm() -> Simulation {
        let packs = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data/packs");
        Simulation::new(packs, None, 1503, true).unwrap()
    }

    #[test]
    fn the_book_sees_goods_come_and_go() {
        let mut sim = realm();
        sim.stockpile.insert("cloth".into(), 30);
        sim.stockpile.insert("wood".into(), 100);
        let mut book = StoresBook::default();
        book.observe(&sim);
        assert_eq!(book.per_minute("wood"), None, "nothing to say yet");
        for i in 1..=60 {
            sim.sim_time += 1.0;
            *sim.stockpile.get_mut("wood").unwrap() += 1;
            if i % 3 == 0 {
                *sim.stockpile.get_mut("cloth").unwrap() -= 1;
            }
            book.observe(&sim);
        }
        let (came, went) = book.per_minute("wood").unwrap();
        assert!((came - 60.0).abs() < 2.0 && went == 0.0, "{came} {went}");
        // Ten pieces of cloth left, twenty going each minute.
        assert!(matches!(book.supply("cloth"), Supply::RunningLow(m) if (0.4..0.6).contains(&m)));
        assert_eq!(book.supply("wood"), Supply::Steady);
        // A few minutes without change and the old figures have gone.
        for _ in 0..30 {
            sim.sim_time += 5.0;
            book.observe(&sim);
        }
        assert_eq!(book.per_minute("wood"), Some((0.0, 0.0)));
        // Another realm starts a new page.
        let mut other = realm();
        other.seed = 9;
        book.observe(&other);
        assert_eq!(book.per_minute("wood"), None);
    }

    #[test]
    fn the_top_bar_starts_with_what_the_founders_build_with() {
        let mut sim = realm();
        assert_eq!(building_goods(&sim), ["wood", "stone", "tools"]);
        sim.economy.highest_tier_order = 8;
        let late = building_goods(&sim);
        for id in ["bricks", "steel", "glass", "copper"] {
            assert!(late.iter().any(|g| g == id), "{id} is missing from {late:?}");
        }
    }

    #[test]
    fn every_known_good_has_a_shelf_and_later_goods_have_none() {
        let mut sim = realm();
        let on_shelves = |sim: &Simulation| shelves(sim).iter().map(|s| s.2.len()).sum::<usize>();
        assert!(on_shelves(&sim) < 12);
        sim.economy.highest_tier_order = 8;
        assert_eq!(on_shelves(&sim), sim.registry.resources.len());
    }
}
