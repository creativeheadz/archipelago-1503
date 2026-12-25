//! Photographs every menu and panel on the hidden display, for checking the interface before a
//! release (`MENUS_ONLY=1 ./scripts/capture-screenshots.sh /tmp/shots`). It uses the staged late
//! realm from the showcase, then a realm founded a moment ago, because the two crowd the
//! interface in different ways.

use crate::autosave::{AutosaveState, resolve_named_save, spawn_autosave, spawn_player_save};
use crate::entity_render::EntityVisualMap;
use crate::hud::clear_visual_caches;
use crate::npc_mind::NpcMindManager;
use crate::showcase::ShowcaseRunner;
use crate::sky::SkyState;
use crate::state::{CameraRig, GameSim, ToolMode, UiState};
use crate::world_render::WorldVisualCache;
use bevy::app::AppExit;
use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use bevy_egui::{EguiInput, PrimaryEguiContext, egui};
use sim_core::diplomacy::CULTURE_TEMPLATES;
use sim_core::{BuildingCategory, DiplomaticRelation, FeastKind, NeighbourRequest, SimCommand, Simulation};

/// Frames between setting a menu up and photographing it, and before moving on.
const SETTLE: u32 = 5;
const STEP: u32 = 8;
/// Frames the staged town gets to load before the first menu.
const WARM_UP: u32 = 24;

/// Every shot in order; the names are the file names. A name with an underscore is a step that is
/// not photographed: it sets something up, or gives it time to run.
const SHOTS: &[&str] = &[
    "late_01_town",
    "late_02_build_industry",
    "late_03_build_civic",
    "late_04_build_hover",
    "late_05_goods",
    "late_06_goods_guide",
    "late_07_trade",
    "late_08_techs",
    "late_09_diplomacy",
    "late_10_game_menu",
    "late_10b_settings_display",
    "late_10c_settings_realm",
    "late_11_saves",
    "late_12_packs",
    "late_13_sound",
    "late_14_chronicle",
    "late_15_house",
    "late_16_new_age",
    "late_17_whats_new",
    "late_18_large_interface",
    "late_19_large_stores",
    "late_20_feast_menu",
    "late_21_market_card",
    "_feast_begins",
    "_feast_runs",
    "late_22_feast_day",
    "_dusk",
    "_dusk_runs",
    "late_23_feast_night",
    "_race",
    "_race_runs",
    "late_24_regatta",
    "late_25_villager_minds",
    "late_26_minds_model",
    "late_27_stores_notices",
    "late_28_neighbour_asks",
    "late_29_villager_card",
    "late_30_large_notices",
    "title_1_main",
    "title_2_found",
    "title_3_load",
    "early_01_town",
    "early_02_build_industry",
    "early_03_build_civic",
    "early_04_goods",
    "early_05_new_age",
    "early_06_research",
    "early_07_trade",
];

/// The shots to take: all of them, or those whose names contain one of the words in
/// `ARCHIPELAGO_SCREENSHOT_MENUS_ONLY` ("saves,feast"). Setup steps always run.
fn wanted_shots() -> Vec<&'static str> {
    let asked = std::env::var("ARCHIPELAGO_SCREENSHOT_MENUS_ONLY").unwrap_or_default();
    let words: Vec<&str> = asked.split(',').map(str::trim).filter(|w| !w.is_empty() && *w != "1").collect();
    SHOTS
        .iter()
        .copied()
        // The early shots all stand in the realm that the first of them founds.
        .filter(|s| words.is_empty() || s.starts_with('_') || *s == "early_01_town" || words.iter().any(|w| s.contains(w)))
        .collect()
}

fn close_everything(ui: &mut UiState) {
    ui.show_title = false;
    ui.show_packs_modal = false;
    ui.show_updater_modal = false;
    ui.show_game_menu = false;
    ui.show_saves_modal = false;
    ui.show_feasts = false;
    ui.show_full_stockpile = false;
    ui.show_tech_panel = false;
    ui.show_trade_panel = false;
    ui.show_npc_panel = false;
    ui.new_ages.clear();
    ui.menu_page = crate::game_menu::PAGE_MAIN;
    ui.rename_target_path = None;
    ui.delete_confirm_path = None;
    ui.show_diplomacy_panel = false;
    ui.show_whats_new = false;
    ui.show_chronicle = false;
    ui.resource_guide_id = None;
    ui.selected_building_id = None;
    ui.selected_actor_id = None;
    ui.selected_unit_ids.clear();
    ui.status_banner = None;
    ui.tool = ToolMode::Select;
}

/// Saves of two realms, by the player and by the clock, so the lists have something to show.
fn stage_saves(sim: &mut Simulation, autosave: &mut AutosaveState) {
    sim.realm_name = "Copperhaven".into();
    let sim = &*sim;
    let mut other = sim.clone();
    other.seed = 4711;
    other.realm_name = "Harbour Trial".into();
    for (s, name) in [(&other, "Harbour Trial"), (sim, "Copperhaven"), (sim, "Before the war")] {
        if let Ok((path, display, _)) = resolve_named_save(name) {
            let _ = spawn_player_save(s, path, display, autosave.disk_revision.clone());
        }
    }
    for s in [sim, &other, sim] {
        spawn_autosave(s, None, autosave.disk_revision.clone());
    }
    autosave.saves_revision = autosave.saves_revision.wrapping_add(1);
}

/// Every people met, and one of them short of meat.
fn stage_request(sim: &mut Simulation) {
    for c in &mut sim.cultures {
        c.discovered = true;
    }
    let Some(culture_id) = sim.cultures.first().map(|c| c.id) else {
        return;
    };
    sim.stockpile.insert("meat".into(), 60);
    sim.requests.open = Some(NeighbourRequest {
        culture_id,
        good: "meat".into(),
        amount: 25,
        gold: 420,
        reason: "A wet autumn has spoiled our larders.".into(),
        left: 252.0,
    });
}

#[allow(clippy::too_many_arguments)]
pub fn tick_menu_shots(
    mut commands: Commands,
    runner: Option<Res<ShowcaseRunner>>,
    mut game: ResMut<GameSim>,
    mut ui: ResMut<UiState>,
    mut rig: ResMut<CameraRig>,
    mut autosave: ResMut<AutosaveState>,
    mut world_cache: ResMut<WorldVisualCache>,
    mut vis_map: ResMut<EntityVisualMap>,
    mut sky: ResMut<SkyState>,
    mut minds: ResMut<NpcMindManager>,
    mut input_q: Query<&mut EguiInput, With<PrimaryEguiContext>>,
    mut exit: MessageWriter<AppExit>,
    mut shots: Local<Vec<&'static str>>,
) {
    let Some(r) = runner.filter(|r| r.menus_only) else {
        return;
    };
    if r.frame == 2 {
        *shots = wanted_shots();
        autosave.enabled = false;
        stage_saves(&mut game.sim, &mut autosave);
        rig.focus = Vec3::new(r.center_x, 0.0, r.center_z);
        rig.target_focus = rig.focus;
        rig.distance = 17.5;
        rig.target_distance = 17.5;
    }
    if r.frame < WARM_UP {
        return;
    }
    let k = ((r.frame - WARM_UP) / STEP) as usize;
    let phase = (r.frame - WARM_UP) % STEP;
    let Some(name) = shots.get(k).copied() else {
        exit.write(AppExit::Success);
        return;
    };
    if phase == SETTLE && !name.starts_with('_') {
        let path = r.out_dir.join(format!("{}.png", name));
        commands.spawn(Screenshot::primary_window()).observe(save_to_disk(path));
        return;
    }
    if phase != 0 {
        return;
    }
    if name.starts_with('_') || name.contains("feast_") || name.contains("regatta") {
        sky.fixed_time = Some(if name.contains("dusk") || name.contains("night") { 0.93 } else { crate::sky::AFTERNOON });
    } else {
        sky.fixed_time = None;
    }

    close_everything(&mut ui);
    minds.config.enabled = false;
    ui.novelties.fresh.clear();
    ui.ui_settings.ui_scale = Some(1.0);
    // Out of the way, so nothing is lit up by the pointer unless a shot asks for it.
    let mut pointer = egui::pos2(4.0, 520.0);
    match name {
        "late_02_build_industry" | "early_02_build_industry" => ui.build_category = BuildingCategory::Processing,
        "late_03_build_civic" | "early_03_build_civic" => ui.build_category = BuildingCategory::Civic,
        "late_04_build_hover" => {
            ui.build_category = BuildingCategory::Processing;
            pointer = egui::pos2(830.0, 670.0);
        }
        "late_05_goods" | "early_04_goods" => ui.show_full_stockpile = true,
        "late_06_goods_guide" => ui.resource_guide_id = Some("tools".into()),
        "late_07_trade" => ui.show_trade_panel = true,
        "late_08_techs" => ui.show_tech_panel = true,
        "late_09_diplomacy" => {
            for c in &mut game.sim.cultures {
                c.discovered = true;
            }
            ui.show_diplomacy_panel = true;
        }
        "late_10_game_menu" => ui.show_game_menu = true,
        "late_10b_settings_display" | "late_10c_settings_realm" => {
            ui.settings_tab =
                if name.ends_with("realm") { crate::game_menu::TAB_REALM } else { crate::game_menu::TAB_DISPLAY };
            ui.open_game_menu(crate::game_menu::PAGE_SETTINGS);
        }
        "late_11_saves" => {
            ui.save_name_input = "Copperhaven".into();
            ui.show_saves_modal = true;
        }
        "late_16_new_age" => ui.new_ages.push_back("engineers".into()),
        "late_17_whats_new" => ui.show_whats_new = true,
        "late_18_large_interface" => ui.ui_settings.ui_scale = Some(1.5),
        "late_19_large_stores" => {
            ui.ui_settings.ui_scale = Some(1.5);
            ui.show_full_stockpile = true;
        }
        "early_05_new_age" => ui.new_ages.push_back("settlers".into()),
        "early_06_research" => ui.show_tech_panel = true,
        "early_07_trade" => ui.show_trade_panel = true,
        "late_12_packs" => {
            ui.pending_pack_selection = game.sim.registry.enabled_pack_ids.iter().cloned().collect();
            ui.show_packs_modal = true;
        }
        "late_13_sound" => {
            ui.settings_tab = crate::game_menu::TAB_SOUND;
            ui.open_game_menu(crate::game_menu::PAGE_SETTINGS);
        }
        "late_14_chronicle" => {
            ui.show_chronicle = true;
            ui.chronicle_tab = 1;
        }
        "late_15_house" => {
            ui.selected_building_id = game
                .sim
                .buildings
                .iter()
                .find(|b| b.house.as_ref().is_some_and(|h| h.tier_id == "merchants"))
                .map(|b| b.id);
        }
        "late_20_feast_menu" => ui.show_feasts = true,
        "late_25_villager_minds" => ui.show_npc_panel = true,
        "late_26_minds_model" => {
            minds.config.enabled = true;
            ui.show_npc_panel = true;
        }
        // Everything at once, beside an open panel.
        "late_27_stores_notices" => {
            stage_request(&mut game.sim);
            if let Some(b) = game.sim.buildings.iter_mut().find(|b| b.def_id == "tavern" && b.owner_culture_id.is_none()) {
                b.burning = 30.0;
            }
            ui.show_full_stockpile = true;
        }
        "late_29_villager_card" => {
            minds.config.enabled = true;
            ui.selected_actor_id = game.sim.actors.iter().find(|a| a.profile.is_some()).map(|a| a.id);
        }
        "late_30_large_notices" => {
            ui.ui_settings.ui_scale = Some(1.5);
            stage_request(&mut game.sim);
            ui.show_trade_panel = true;
        }
        "late_28_neighbour_asks" => {
            stage_request(&mut game.sim);
            // A small map has one people; the picture wants the others too.
            for t in CULTURE_TEMPLATES.iter().skip(1).take(3) {
                let Some(mut c) = game.sim.cultures.first().cloned() else {
                    break;
                };
                c.id = 100 + game.sim.cultures.len() as u32;
                (c.name, c.leader_name, c.motto) = (t.name.into(), t.leader.into(), t.motto.into());
                (c.color, c.specialty_export, c.desired_import) = (t.color, t.export.into(), t.import.into());
                c.population += 37 * game.sim.cultures.len() as i32;
                game.sim.cultures.push(c);
            }
            let ways = [
                (DiplomaticRelation::TradePact, 64),
                (DiplomaticRelation::Neutral, 52),
                (DiplomaticRelation::Alliance, 88),
                (DiplomaticRelation::Vassal, 34),
            ];
            for (c, (relation, attitude)) in game.sim.cultures.iter_mut().zip(ways) {
                (c.relation, c.attitude) = (relation, attitude);
                c.tribute_per_min = 88.0;
            }
            ui.show_diplomacy_panel = true;
        }
        "late_21_market_card" => {
            ui.selected_building_id = game.sim.buildings.iter().find(|b| b.def_id == "marketplace").map(|b| b.id);
        }
        "_feast_begins" | "_race" => {
            game.sim.paused = false;
            game.sim.feast.left = 0.0;
            game.sim.feast.rest = 0.0;
            for c in &mut game.sim.cultures {
                c.discovered = true;
            }
            let kind = if name == "_race" { FeastKind::Regatta } else { FeastKind::HarvestHome };
            if let Err(err) = game.sim.issue_command(SimCommand::HoldFeast(kind)) {
                error!("The feast could not be staged: {err}");
            }
            let square = crate::feast_render::squares(&game.sim, rig.focus).first().map(|b| b.center());
            let place = match (kind, square) {
                (FeastKind::Regatta, Some(at)) => crate::feast_render::open_ground(&game.sim, at, 6, 24, true),
                _ => square,
            };
            if let Some((x, z)) = place {
                rig.focus = Vec3::new(x, 0.0, z);
                rig.target_focus = rig.focus;
                rig.distance = 11.0;
                rig.target_distance = 11.0;
            }
        }
        "title_1_main" => {
            ui.show_title = true;
            ui.title_page = crate::title::PAGE_MAIN;
        }
        "title_2_found" => {
            ui.show_title = true;
            crate::title::open_found_page(&mut ui);
        }
        "title_3_load" => {
            ui.show_title = true;
            ui.title_page = crate::title::PAGE_LOAD;
        }
        "early_01_town" => {
            if let Ok(mut fresh) = Simulation::new(game.packs_dir.clone(), None, 1503, true) {
                for _ in 0..20 {
                    fresh.step(0.1);
                }
                game.sim = fresh;
                clear_visual_caches(&mut commands, &mut world_cache, &mut vis_map);
                let (hx, hy) = game.sim.map.starter_hub_tile;
                rig.focus = Vec3::new(hx as f32 + 2.5, 0.0, hy as f32 - 2.5);
                rig.target_focus = rig.focus;
            }
            ui.build_category = BuildingCategory::Infrastructure;
        }
        _ => {}
    }
    if let Ok(mut input) = input_q.single_mut() {
        input.events.push(egui::Event::PointerMoved(pointer));
    }
}
