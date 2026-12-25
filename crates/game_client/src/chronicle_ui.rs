//! The Chronicle on screen: the letter on the desk, the Chronicle window and the milestone
//! tracker in the corner panel.

use crate::ui_art::{BRASS, BRASS_BRIGHT, OAK_CARD, PARCHMENT, PARCHMENT_DIM, oak_frame};
use bevy_egui::egui;
use egui::{Color32, CornerRadius, Stroke};
use sim_core::chronicle::{self, Chronicle, ChronicleKind};
use sim_core::{CHARTER_KINDS, CharterKind, Simulation, StoryChoiceDef, group_thousands};

pub(crate) const PAPER: Color32 = Color32::from_rgb(234, 220, 188);
pub(crate) const PAPER_EDGE: Color32 = Color32::from_rgb(168, 128, 70);
pub(crate) const INK: Color32 = Color32::from_rgb(54, 36, 22);
pub(crate) const INK_DIM: Color32 = Color32::from_rgb(110, 84, 58);
pub(crate) const SEAL: Color32 = Color32::from_rgb(146, 34, 30);
pub(crate) const SEAL_DARK: Color32 = Color32::from_rgb(104, 20, 18);
pub(crate) const STAMP: Color32 = Color32::from_rgb(86, 54, 32);

/// "Summer 1484"
pub fn date_label(c: &Chronicle) -> String {
    format!("{} {}", Chronicle::season_name(c.season()), c.year)
}

/// The name of the age the realm lives in, from the highest tier it has housed.
pub fn current_age_name(sim: &Simulation) -> String {
    sim.registry
        .tier_order
        .iter()
        .rev()
        .filter(|id| sim.chronicle.tiers_reached.contains(*id))
        .find_map(|id| sim.registry.tiers.get(id).and_then(|t| t.age_name.clone()))
        .unwrap_or_else(|| "The Founding".to_string())
}

fn kind_label(kind: ChronicleKind) -> (&'static str, Color32) {
    match kind {
        ChronicleKind::Founding => ("Founding", BRASS_BRIGHT),
        ChronicleKind::Milestone => ("Milestone", Color32::from_rgb(152, 214, 140)),
        ChronicleKind::NewAge => ("New Age", Color32::from_rgb(236, 176, 92)),
        ChronicleKind::Letter => ("Letter", Color32::from_rgb(214, 186, 150)),
        ChronicleKind::War => ("War", Color32::from_rgb(232, 120, 104)),
        ChronicleKind::Discovery => ("Discovery", Color32::from_rgb(140, 200, 236)),
        ChronicleKind::Charter => ("Charter", Color32::from_rgb(226, 150, 210)),
        ChronicleKind::Weather => ("Weather", Color32::from_rgb(170, 190, 214)),
        ChronicleKind::Fire => ("Fire", Color32::from_rgb(236, 138, 92)),
        ChronicleKind::Fever => ("Fever", Color32::from_rgb(222, 200, 96)),
        ChronicleKind::Pirates => ("Pirates", Color32::from_rgb(196, 150, 150)),
        ChronicleKind::Monument => ("Monument", Color32::from_rgb(214, 200, 168)),
        ChronicleKind::Feast => ("Feast", Color32::from_rgb(242, 170, 130)),
        ChronicleKind::Neighbours => ("Neighbours", Color32::from_rgb(150, 206, 196)),
    }
}

/// What a choice costs and brings, in a single line.
pub fn choice_effects(sim: &Simulation, c: &StoryChoiceDef) -> String {
    let mut parts: Vec<String> = Vec::new();
    if !c.cost.is_empty() {
        parts.push(format!("Costs {}", chronicle::describe_goods(sim, &c.cost)));
    }
    if !c.gain.is_empty() {
        parts.push(format!("Brings {}", chronicle::describe_goods(sim, &c.gain)));
    }
    if !c.loss.is_empty() {
        parts.push(format!("Loses up to {}", chronicle::describe_goods(sim, &c.loss)));
    }
    if c.repair_ships {
        parts.push("Every ship mended".into());
    }
    if c.end_fires && sim.fires_burning() > 0 {
        parts.push("Puts out every fire".into());
    }
    if c.end_fever && sim.houses_with_fever() > 0 {
        parts.push("Every sick household well again".into());
    }
    if c.end_pirates && sim.pirates_lurking() {
        parts.push("The pirates sail away".into());
    }
    if c.end_weather && sim.weather.kind != sim_core::WeatherKind::Fair {
        parts.push(format!("Ends the {}", sim.weather.kind.label().to_lowercase()));
    }
    if c.tax_bonus > 0.0 && c.tax_bonus_seconds > 0.0 {
        parts.push(format!(
            "Taxes +{}% for {} min",
            (c.tax_bonus * 100.0).round() as i32,
            (c.tax_bonus_seconds / 60.0).round().max(1.0) as i32
        ));
    }
    if c.attitude > 0 {
        parts.push("Our neighbours think better of us".into());
    } else if c.attitude < 0 {
        parts.push("Our neighbours think less of us".into());
    }
    if parts.is_empty() {
        "Costs nothing".into()
    } else {
        parts.join(" · ")
    }
}

/// What the player did with the letter on the desk this frame.
pub enum LetterAction {
    Choose(String, usize),
    SetAside(String),
}

/// Draws the open letter as a sheet of paper with a wax seal. Returns the player's answer.
pub fn draw_letter(ctx: &egui::Context, sim: &Simulation) -> Option<LetterAction> {
    let story = sim.open_story()?;
    let mut action = None;
    let frame = egui::Frame::new()
        .fill(PAPER)
        .stroke(Stroke::new(2.0, PAPER_EDGE))
        .corner_radius(CornerRadius::same(3))
        .inner_margin(egui::Margin::symmetric(26, 20))
        .shadow(ctx.global_style().visuals.window_shadow);
    let max_h = (ctx.content_rect().height() - 220.0).max(220.0);
    egui::Window::new("letter_on_the_desk")
        .id(egui::Id::new(("letter", &story.id)))
        .title_bar(false)
        .anchor(egui::Align2::CENTER_CENTER, [0.0, -30.0])
        .collapsible(false)
        .resizable(false)
        .frame(frame)
        .default_width(500.0)
        .show(ctx, |ui| {
            ui.set_width(500.0);
            let top = ui.max_rect();
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(date_label(&sim.chronicle)).size(13.0).italics().color(INK_DIM));
            });
            ui.label(egui::RichText::new(&story.title).size(22.0).strong().color(INK));
            if !story.from.is_empty() {
                ui.label(egui::RichText::new(format!("From {}", story.from)).size(13.5).italics().color(INK_DIM));
            }
            ui.add_space(6.0);
            let (rule, _) = ui.allocate_exact_size(egui::vec2(500.0, 2.0), egui::Sense::hover());
            ui.painter().hline(rule.x_range(), rule.center().y, Stroke::new(1.0, PAPER_EDGE));
            ui.add_space(6.0);
            egui::ScrollArea::vertical().max_height(max_h).show(ui, |ui| {
                for para in story.text.trim().split("\n\n") {
                    let para = para.split_whitespace().collect::<Vec<_>>().join(" ");
                    ui.label(egui::RichText::new(para).size(15.5).color(INK));
                    ui.add_space(4.0);
                }
            });
            ui.add_space(8.0);
            for (i, c) in story.choices.iter().enumerate() {
                let afford = sim.can_afford_story_choice(i);
                let button = egui::Button::new(
                    egui::RichText::new(&c.label).size(15.0).strong().color(PARCHMENT),
                )
                .fill(STAMP)
                .stroke(Stroke::new(1.0, PAPER_EDGE))
                .min_size(egui::vec2(500.0, 30.0));
                let resp = ui.add_enabled(afford.is_ok(), button);
                let resp = match &afford {
                    Ok(()) => resp,
                    Err(why) => resp.on_disabled_hover_text(why),
                };
                if resp.clicked() {
                    action = Some(LetterAction::Choose(story.id.clone(), i));
                }
                let effects = choice_effects(sim, c);
                let col = if afford.is_ok() { INK_DIM } else { Color32::from_rgb(150, 52, 40) };
                let line = match &afford {
                    Ok(()) => effects,
                    Err(why) => format!("{} · {}", effects, why),
                };
                ui.label(egui::RichText::new(line).size(12.5).color(col));
                ui.add_space(4.0);
            }
            ui.add_space(2.0);
            ui.vertical_centered(|ui| {
                if ui
                    .add(egui::Button::new(egui::RichText::new("Set it aside for now").size(12.5).color(INK_DIM)).frame(false))
                    .on_hover_text("The letter waits under Letter in the top bar.")
                    .clicked()
                {
                    action = Some(LetterAction::SetAside(story.id.clone()));
                }
            });
            // A wax seal in the corner of the sheet
            let c = egui::pos2(top.right() - 22.0, top.top() + 14.0);
            let p = ui.painter();
            p.circle_filled(c, 17.0, SEAL_DARK);
            p.circle_filled(c, 15.0, SEAL);
            p.circle_stroke(c, 10.5, Stroke::new(1.2, SEAL_DARK));
            p.text(c, egui::Align2::CENTER_CENTER, "A", egui::FontId::proportional(15.0), Color32::from_rgb(222, 150, 130));
        });
    action
}

/// The Chronicle window: what the realm has done, year by year, and the milestone chain.
/// Returns a charter the player chose to take up.
pub fn draw_chronicle_window(ctx: &egui::Context, sim: &Simulation, open: &mut bool, tab: &mut u8) -> Option<CharterKind> {
    if !*open {
        return None;
    }
    let mut taken = None;
    let max_h = (ctx.content_rect().height() - 240.0).max(200.0);
    let title = match sim.realm_name.trim() {
        "" => "The Chronicle of the Isles".to_string(),
        name => format!("The Chronicle of {}", name),
    };
    egui::Window::new(title)
        .id(crate::kit::panel_id("chronicle"))
        .open(open)
        .frame(oak_frame())
        .default_width(520.0)
        .resizable(false)
        .collapsible(false)
        .anchor(egui::Align2::CENTER_TOP, [0.0, 90.0])
        .show(ctx, |ui| {
            ui.set_width(520.0);
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(date_label(&sim.chronicle)).size(18.0).strong().color(BRASS_BRIGHT));
                ui.label(egui::RichText::new(current_age_name(sim)).size(15.0).italics().color(PARCHMENT_DIM));
            });
            let founded = sim.chronicle.entries.first().map(|e| e.year).unwrap_or(sim.chronicle.year);
            let years = sim.chronicle.year - founded;
            let mut sub = if years == 0 {
                "The realm's first year".to_string()
            } else {
                format!("Year {} of the realm", years + 1)
            };
            let bonus = sim.chronicle.active_tax_bonus();
            if bonus > 0.0 {
                sub.push_str(&format!(
                    " · Taxes +{}% for {} min more",
                    (bonus * 100.0).round() as i32,
                    (sim.chronicle.tax_bonus_left / 60.0).ceil() as i32
                ));
            }
            ui.label(egui::RichText::new(sub).size(13.0).color(PARCHMENT_DIM));
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.selectable_value(tab, 0, egui::RichText::new("Chronicle").strong());
                ui.selectable_value(tab, 1, egui::RichText::new("Milestones").strong());
            });
            ui.separator();
            egui::ScrollArea::vertical().max_height(max_h).show(ui, |ui| {
                if *tab == 0 {
                    draw_entries(ui, sim);
                } else {
                    taken = draw_charter_section(ui, sim);
                    ui.add_space(6.0);
                    draw_milestone_list(ui, sim);
                }
            });
        });
    taken
}

/// "12,340 / 100,000"
fn progress_text(have: i64, need: i64) -> String {
    format!("{} / {}", group_thousands(have.min(need)), group_thousands(need))
}

/// The realm's charter at the head of the milestone list; a realm on a free charter may take
/// up terms here.
fn draw_charter_section(ui: &mut egui::Ui, sim: &Simulation) -> Option<CharterKind> {
    let mut taken = None;
    let c = &sim.chronicle;
    egui::Frame::new()
        .fill(OAK_CARD)
        .corner_radius(CornerRadius::same(4))
        .inner_margin(egui::Margin::symmetric(10, 8))
        .show(ui, |ui| {
            ui.set_width(496.0);
            ui.label(egui::RichText::new("The Charter").size(12.0).color(PARCHMENT_DIM));
            ui.label(egui::RichText::new(c.charter.title()).size(16.0).strong().color(BRASS_BRIGHT));
            ui.label(egui::RichText::new(sim.charter_goal(c.charter)).size(13.5).color(PARCHMENT));
            if let Some(year) = c.charter_met_year {
                ui.label(
                    egui::RichText::new(format!("Met in {}. The realm builds on as it pleases.", year))
                        .size(13.0)
                        .color(Color32::from_rgb(152, 214, 140)),
                );
            } else if let Some((have, need)) = sim.charter_progress() {
                let frac = if need > 0 { (have as f32 / need as f32).clamp(0.0, 1.0) } else { 0.0 };
                ui.horizontal(|ui| {
                    ui.add(egui::ProgressBar::new(frac).desired_width(300.0).desired_height(10.0).fill(BRASS));
                    ui.label(egui::RichText::new(progress_text(have, need)).size(13.0).strong().color(PARCHMENT));
                });
            }
            let open_to_terms = c.charter == CharterKind::Free || c.charter_met_year.is_some();
            if open_to_terms {
                ui.add_space(4.0);
                ui.label(egui::RichText::new("Take up new terms from the Crown:").size(12.5).color(PARCHMENT_DIM));
                ui.horizontal_wrapped(|ui| {
                    for kind in CHARTER_KINDS {
                        if kind == CharterKind::Free || kind == c.charter || !sim.charter_available(kind) {
                            continue;
                        }
                        if ui.button(kind.title()).on_hover_text(sim.charter_goal(kind)).clicked() {
                            taken = Some(kind);
                        }
                    }
                });
            }
        });
    taken
}

/// What the player does with the Crown's verdict.
pub enum VerdictAction {
    BuildOn,
    ToTitle,
}

/// The Crown's verdict, on the desk once the charter's terms are met.
pub fn draw_verdict(ctx: &egui::Context, sim: &Simulation) -> Option<VerdictAction> {
    let c = &sim.chronicle;
    let year = c.charter_met_year?;
    let mut action = None;
    let frame = egui::Frame::new()
        .fill(PAPER)
        .stroke(Stroke::new(2.0, PAPER_EDGE))
        .corner_radius(CornerRadius::same(3))
        .inner_margin(egui::Margin::symmetric(26, 20))
        .shadow(ctx.global_style().visuals.window_shadow);
    let years = (year - c.founding_year()).max(0);
    let deed = match c.charter {
        CharterKind::LongRoad => {
            let tier = sim
                .registry
                .tier_order
                .last()
                .and_then(|id| sim.registry.tiers.get(id))
                .map(|t| t.name.clone())
                .unwrap_or_default();
            format!("the isles have come through every age, and {} live in their own houses", tier)
        }
        CharterKind::MerchantRealm => format!(
            "the treasury of the isles holds {} Gold",
            group_thousands(sim.economy.gold.max(0.0) as i64)
        ),
        CharterKind::GreatLighthouse => "the Great Lighthouse stands on the shore, and every ship can steer by it".into(),
        CharterKind::LordOfTheIsles => "every rival culture of the archipelago has yielded to the realm".into(),
        CharterKind::Free => "the realm has kept faith with the Crown".into(),
    };
    let span = match years {
        0 => "in its first year".to_string(),
        1 => "one year after its founding".to_string(),
        n => format!("{} years after its founding", n),
    };
    let houses = sim
        .buildings
        .iter()
        .filter(|b| b.owner_culture_id.is_none() && b.house.is_some())
        .count();
    let tier_name = sim
        .registry
        .tiers
        .get(&sim.economy.highest_tier_id)
        .map(|t| t.name.clone())
        .unwrap_or_default();
    let ledger = [
        ("Population", group_thousands(sim.economy.total_population as i64)),
        ("Houses", houses.to_string()),
        ("Highest tier", tier_name),
        ("Buildings", sim.buildings.iter().filter(|b| b.owner_culture_id.is_none()).count().to_string()),
        ("Cultures met", sim.cultures.iter().filter(|x| x.discovered).count().to_string()),
        (
            "Milestones",
            format!("{} of {}", c.completed_milestones.len(), sim.registry.milestones.len()),
        ),
        ("Letters answered", c.seen_stories.len().to_string()),
    ];
    egui::Window::new("the_crowns_verdict")
        .title_bar(false)
        .anchor(egui::Align2::CENTER_CENTER, [0.0, -20.0])
        .collapsible(false)
        .resizable(false)
        .frame(frame)
        .default_width(500.0)
        .show(ctx, |ui| {
            ui.set_width(500.0);
            let top = ui.max_rect();
            ui.label(egui::RichText::new(date_label(c)).size(13.0).italics().color(INK_DIM));
            ui.label(egui::RichText::new("The Crown's Verdict").size(22.0).strong().color(INK));
            ui.label(egui::RichText::new(format!("{}: {}", c.charter.title(), sim.charter_goal(c.charter))).size(13.5).italics().color(INK_DIM));
            ui.add_space(6.0);
            let (rule, _) = ui.allocate_exact_size(egui::vec2(500.0, 2.0), egui::Sense::hover());
            ui.painter().hline(rule.x_range(), rule.center().y, Stroke::new(1.0, PAPER_EDGE));
            ui.add_space(6.0);
            for para in [
                "Governor,".to_string(),
                format!("In the year {}, {}, word reached the Crown that {}.", year, span, deed),
                "The terms of your charter are met, and the realm has the Crown's thanks. Rest on your honours, or build on as you please: the isles are yours.".to_string(),
            ] {
                ui.label(egui::RichText::new(para).size(15.5).color(INK));
                ui.add_space(4.0);
            }
            ui.add_space(4.0);
            egui::Frame::new()
                .stroke(Stroke::new(1.0, PAPER_EDGE))
                .corner_radius(CornerRadius::same(2))
                .inner_margin(egui::Margin::symmetric(12, 8))
                .show(ui, |ui| {
                    ui.set_width(474.0);
                    ui.label(egui::RichText::new("The realm at the verdict").size(13.0).strong().color(INK));
                    egui::Grid::new("verdict_ledger").num_columns(2).spacing([24.0, 2.0]).show(ui, |ui| {
                        for (k, v) in &ledger {
                            ui.label(egui::RichText::new(*k).size(13.5).color(INK_DIM));
                            ui.label(egui::RichText::new(v).size(13.5).strong().color(INK));
                            ui.end_row();
                        }
                    });
                });
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                let build_on = egui::Button::new(egui::RichText::new("Build on").size(15.0).strong().color(PARCHMENT))
                    .fill(STAMP)
                    .stroke(Stroke::new(1.0, PAPER_EDGE))
                    .min_size(egui::vec2(245.0, 30.0));
                if ui.add(build_on).clicked() {
                    action = Some(VerdictAction::BuildOn);
                }
                let to_title = egui::Button::new(egui::RichText::new("Return to the title").size(15.0).color(PARCHMENT))
                    .fill(STAMP)
                    .stroke(Stroke::new(1.0, PAPER_EDGE))
                    .min_size(egui::vec2(245.0, 30.0));
                if ui.add(to_title).clicked() {
                    action = Some(VerdictAction::ToTitle);
                }
            });
            let sc = egui::pos2(top.right() - 22.0, top.top() + 14.0);
            let p = ui.painter();
            p.circle_filled(sc, 17.0, SEAL_DARK);
            p.circle_filled(sc, 15.0, SEAL);
            p.circle_stroke(sc, 10.5, Stroke::new(1.2, SEAL_DARK));
            p.text(sc, egui::Align2::CENTER_CENTER, "C", egui::FontId::proportional(15.0), Color32::from_rgb(222, 150, 130));
        });
    action
}

fn draw_entries(ui: &mut egui::Ui, sim: &Simulation) {
    if sim.chronicle.entries.is_empty() {
        ui.label(egui::RichText::new("The clerk has not written anything yet.").color(PARCHMENT_DIM));
        return;
    }
    for e in sim.chronicle.entries.iter().rev() {
        let (kind, col) = kind_label(e.kind);
        egui::Frame::new()
            .fill(OAK_CARD)
            .corner_radius(CornerRadius::same(4))
            .inner_margin(egui::Margin::symmetric(10, 6))
            .show(ui, |ui| {
                ui.set_width(496.0);
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new(format!("{} {}", Chronicle::season_name(e.season), e.year))
                            .size(12.5)
                            .color(PARCHMENT_DIM),
                    );
                    ui.label(egui::RichText::new(kind).size(12.0).strong().color(col));
                });
                ui.label(egui::RichText::new(&e.title).size(15.0).strong().color(BRASS_BRIGHT));
                ui.label(egui::RichText::new(&e.text).size(14.0).color(PARCHMENT));
            });
        ui.add_space(3.0);
    }
}

fn tick_box(ui: &mut egui::Ui, done: bool) {
    let (r, _) = ui.allocate_exact_size(egui::vec2(16.0, 16.0), egui::Sense::hover());
    let p = ui.painter();
    p.circle_stroke(r.center(), 6.5, Stroke::new(1.5, BRASS));
    if done {
        p.circle_filled(r.center(), 4.5, Color32::from_rgb(152, 214, 140));
    }
}

fn draw_milestone_list(ui: &mut egui::Ui, sim: &Simulation) {
    let open: Vec<&str> = sim.open_milestones().iter().map(|m| m.id.as_str()).collect();
    let next = open.first().copied();
    for m in &sim.registry.milestones {
        let done = sim.chronicle.completed_milestones.contains(&m.id);
        if !done && !open.contains(&m.id.as_str()) {
            continue;
        }
        ui.horizontal(|ui| {
            tick_box(ui, done);
            let col = if done {
                PARCHMENT_DIM
            } else if Some(m.id.as_str()) == next {
                BRASS_BRIGHT
            } else {
                PARCHMENT
            };
            ui.label(egui::RichText::new(&m.title).size(14.5).strong().color(col));
            if !done {
                let (have, need) = chronicle::milestone_progress(sim, m);
                ui.label(egui::RichText::new(format!("{} / {}", have.min(need), need)).size(12.5).color(PARCHMENT_DIM));
            }
        });
        if !done {
            ui.indent(("ms", &m.id), |ui| {
                ui.label(egui::RichText::new(&m.hint).size(13.0).color(PARCHMENT));
                let reward = chronicle::describe_goods(sim, &m.reward);
                if !reward.is_empty() {
                    ui.label(egui::RichText::new(format!("Reward: {}", reward)).size(12.5).color(PARCHMENT_DIM));
                }
            });
        }
    }
}

/// The next milestone, for the corner panel when nothing is selected. Returns true when the
/// player asks to open the Chronicle.
pub fn draw_milestone_tracker(ui: &mut egui::Ui, sim: &Simulation) -> bool {
    let mut open_chronicle = false;
    ui.vertical(|ui| {
        ui.set_max_width(ui.available_width().min(300.0));
        let open = sim.open_milestones();
        ui.horizontal(|ui| {
            let head = if open.is_empty() { "The milestones" } else { "Next milestone" };
            ui.label(egui::RichText::new(head).size(13.0).color(BRASS_BRIGHT));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui
                    .small_button("Chronicle")
                    .on_hover_text("The realm's story so far, and every milestone (C)")
                    .clicked()
                {
                    open_chronicle = true;
                }
            });
        });
        let open = sim.open_milestones();
        match open.first() {
            Some(m) => {
                ui.label(egui::RichText::new(&m.title).size(16.0).strong().color(PARCHMENT));
                ui.label(egui::RichText::new(&m.hint).size(13.0).color(PARCHMENT));
                let (have, need) = chronicle::milestone_progress(sim, m);
                let frac = if need > 0 { (have as f32 / need as f32).clamp(0.0, 1.0) } else { 1.0 };
                ui.horizontal(|ui| {
                    ui.add(egui::ProgressBar::new(frac).desired_width(ui.available_width().min(270.0) - 60.0).desired_height(10.0).fill(BRASS));
                    ui.label(
                        egui::RichText::new(format!("{} / {}", have.min(need), need))
                            .size(13.0)
                            .strong()
                            .color(PARCHMENT),
                    );
                });
                let reward = chronicle::describe_goods(sim, &m.reward);
                if !reward.is_empty() {
                    ui.label(egui::RichText::new(format!("Reward: {}", reward)).size(12.5).color(PARCHMENT_DIM));
                }
            }
            None => {
                ui.label(
                    egui::RichText::new("Every milestone is met. The clerk keeps writing.")
                        .size(13.5)
                        .color(PARCHMENT),
                );
            }
        }
        let c = &sim.chronicle;
        if c.charter != CharterKind::Free {
            ui.add_space(2.0);
            match (c.charter_met_year, sim.charter_progress()) {
                (Some(year), _) => {
                    ui.label(
                        egui::RichText::new(format!("{}: met in {}", c.charter.title(), year))
                            .size(12.5)
                            .color(Color32::from_rgb(152, 214, 140)),
                    );
                }
                (None, Some((have, need))) => {
                    ui.label(
                        egui::RichText::new(format!("Charter · {} · {}", c.charter.title(), progress_text(have, need)))
                            .size(12.5)
                            .color(BRASS_BRIGHT),
                    )
                    .on_hover_text(sim.charter_goal(c.charter));
                }
                _ => {}
            }
        }
        ui.add_space(2.0);
        ui.label(
            egui::RichText::new("WASD pan · Q/E rotate · Wheel zoom · Esc menu")
                .size(11.5)
                .color(PARCHMENT_DIM),
        );
    });
    open_chronicle
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates_read_as_season_and_year() {
        let c = Chronicle {
            year: 1534,
            year_progress: chronicle::SECONDS_PER_YEAR * 0.6,
            ..Default::default()
        };
        assert_eq!(date_label(&c), "Autumn 1534");
    }
}
