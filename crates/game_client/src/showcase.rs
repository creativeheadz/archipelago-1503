use crate::state::{CameraRig, GameSim, UiState};
use bevy::app::AppExit;
use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use sim_core::{SimCommand, TerrainKind, UnitFaction};
use std::path::PathBuf;

#[derive(Resource)]
pub struct ShowcaseRunner {
    pub out_dir: PathBuf,
    pub verify_ui: bool,
    /// Skip the README shots and capture only the staged siege (quick visual check of war effects).
    pub siege_only: bool,
    /// Photograph the menus instead of the town (see `menu_shots`).
    pub menus_only: bool,
    pub frame: u32,
    pub initialized: bool,
    pub center_x: f32,
    pub center_z: f32,
    pub ind_x: f32,
    pub ind_z: f32,
    pub mod_x: f32,
    pub mod_z: f32,
    /// Centre of the staged Age of Manufactories quarter
    pub era_x: f32,
    pub era_z: f32,
    /// Capture only the era quarter (quick visual check of new-age buildings).
    pub era_only: bool,
    /// Close-up focus points for the era-only check shots (file stem, x, z)
    pub era_checks: Vec<(String, f32, f32)>,
    /// Centre of the staged Age of Steam quarter
    pub steam_x: f32,
    pub steam_z: f32,
    /// Centre of the staged Electric Age quarter
    pub elec_x: f32,
    pub elec_z: f32,
    /// Where the Fire Watch stands, and the houses set alight for the fire shot
    pub fire_watch_at: Option<(f32, f32)>,
    pub fire_houses: Vec<u32>,
    /// Where the physician lives, and the households down with fever for the fever shot
    pub physician_at: Option<(f32, f32)>,
    pub fever_houses: Vec<u32>,
    /// The fountain at the heart of the staged garden square
    pub square_at: Option<(f32, f32)>,
    /// The harbour battery for the pirates shot
    pub battery_at: Option<(f32, f32)>,
    /// The Cathedral, raised in full for the town shots and shown with its spire going up
    pub cathedral_id: Option<u32>,
}

impl ShowcaseRunner {
    pub fn from_env() -> Option<Self> {
        let dir = std::env::var_os("ARCHIPELAGO_SCREENSHOT_DIR")?;
        let out_dir = PathBuf::from(dir);
        let _ = std::fs::create_dir_all(&out_dir);
        let verify_ui = std::env::var("ARCHIPELAGO_SCREENSHOT_VERIFY_UI")
            .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
            .unwrap_or(false);
        let siege_only = std::env::var("ARCHIPELAGO_SCREENSHOT_SIEGE_ONLY")
            .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
            .unwrap_or(false);
        // "1" for every menu, or words from the names of the shots wanted (see `menu_shots`).
        let menus_only = std::env::var("ARCHIPELAGO_SCREENSHOT_MENUS_ONLY")
            .map(|v| !v.is_empty() && v != "0")
            .unwrap_or(false);
        let era_only = std::env::var("ARCHIPELAGO_SCREENSHOT_ERA_ONLY")
            .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
            .unwrap_or(false);
        Some(Self {
            out_dir,
            verify_ui,
            siege_only,
            menus_only,
            era_only,
            era_x: 20.0,
            era_z: 20.0,
            era_checks: Vec::new(),
            steam_x: 20.0,
            steam_z: 20.0,
            elec_x: 20.0,
            elec_z: 20.0,
            frame: 0,
            initialized: false,
            center_x: 24.0,
            center_z: 28.0,
            ind_x: 26.0,
            ind_z: 24.0,
            mod_x: 28.0,
            mod_z: 22.0,
            fire_watch_at: None,
            fire_houses: Vec::new(),
            physician_at: None,
            fever_houses: Vec::new(),
            square_at: None,
            battery_at: None,
            cathedral_id: None,
        })
    }
}

pub fn tick_showcase_screenshots(
    mut commands: Commands,
    runner: Option<ResMut<ShowcaseRunner>>,
    mut game: ResMut<GameSim>,
    mut rig: ResMut<CameraRig>,
    mut ui: ResMut<UiState>,
    mut sky: ResMut<crate::sky::SkyState>,
    beam_q: Query<&ChildOf, With<crate::sky::LighthouseBeam>>,
    parent_q: Query<&ChildOf>,
    global_q: Query<&GlobalTransform>,
    mut tf_q: Query<&mut Transform, Without<crate::sky::LighthouseBeam>>,
    dome_q: Query<Entity, With<crate::building_art::ObservatoryDome>>,
    mut exit: MessageWriter<AppExit>,
) {
    let Some(mut r) = runner else {
        return;
    };
    r.frame += 1;

    if !r.initialized {
        r.initialized = true;
        ui.status_banner = None;
        ui.show_whats_new = false;
        ui.suppress_letters = true;
        ui.show_title = false;
        game.sim.paused = false;
        sky.fixed_time = Some(crate::sky::AFTERNOON);
        // No chance fires in the staged shots; the fire shot lights its own.
        game.sim.fire.next_in = 99_999.0;
        game.sim.fever.next_in = 99_999.0;
        game.sim.pirates.next_in = 99_999.0;
        let (hx, hy) = game.sim.map.starter_hub_tile;
        game.sim.map.reveal_radius(hx as f32, hy as f32, 30.0);
        game.sim.economy.gold = 95_000.0;
        let res_ids: Vec<String> = game.sim.registry.resources.keys().cloned().collect();
        for rid in res_ids {
            *game.sim.stockpile.entry(rid).or_insert(0) += 300;
        }
        game.sim.strict_roads = false;

        // Place extra Marketplace inland to extend territory across the island
        let try_place_fn = |sim: &mut sim_core::Simulation, def_id: &str, ox: i32, oy: i32, radius: i32| -> Option<(f32, f32)> {
            let mut cands = Vec::new();
            for dy in -radius..=radius {
                for dx in -radius..=radius {
                    let tx = (hx as i32 + ox + dx).clamp(1, sim.map.width as i32 - 4) as u16;
                    let ty = (hy as i32 + oy + dy).clamp(1, sim.map.height as i32 - 4) as u16;
                    cands.push((dx * dx + dy * dy, tx, ty));
                }
            }
            cands.sort_by_key(|c| c.0);
            for (_, tx, ty) in cands {
                if sim.can_place_building(def_id, tx, ty) == sim_core::PlacementResult::Ok {
                    if sim
                        .issue_command(SimCommand::PlaceBuilding {
                            def_id: def_id.into(),
                            tile_x: tx,
                            tile_y: ty,
                        })
                        .is_ok()
                    {
                        return sim.buildings.last().map(|b| b.center());
                    }
                }
            }
            None
        };

        // Ensure houses reach highest tier by building 10 houses and upgrading tiers directly for visual variety
        for i in 0..10 {
            let ox = 2 + (i % 5) * 3;
            let oy = -1 - (i / 5) * 3;
            let _ = try_place_fn(&mut game.sim, "pioneer_house", ox, oy, 8);
        }
        // Upgrade houses into Settlers, Citizens, Merchants, and Digital Citizens (Innovators)
        let mut h_idx = 0usize;
        for b in &mut game.sim.buildings {
            if b.def_id == "pioneer_house" {
                if let Some(h) = &mut b.house {
                    h.tier_id = match h_idx % 8 {
                        0 => "pioneers",
                        1 => "settlers",
                        2 => "citizens",
                        3 => "merchants",
                        4 => "notables",
                        5 => "machinists",
                        6 => "engineers",
                        _ => "innovators",
                    }
                    .to_string();
                    h.residents = 18.0;
                    h_idx += 1;
                }
            }
        }
        game.sim.refresh_economy_summary();

        let _ = try_place_fn(&mut game.sim, "marketplace", 6, -9, 8);
        let harbour_at = try_place_fn(&mut game.sim, "harbor", -2, 2, 10);
        let _ = try_place_fn(&mut game.sim, "fisher", 2, 3, 10);
        let _ = try_place_fn(&mut game.sim, "chapel", 1, -6, 8);
        let _ = try_place_fn(&mut game.sim, "tavern", 5, -5, 8);
        let _ = try_place_fn(&mut game.sim, "cloth_stall", 3, -5, 8);
        let _ = try_place_fn(&mut game.sim, "salt_stall", 6, -3, 8);
        // The Fire Watch at the end of the street, and wells among the houses
        if let Some(pos) = try_place_fn(&mut game.sim, "fire_watch", 16, -2, 8) {
            r.era_checks.push(("check_fire_watch".into(), pos.0, pos.1));
            r.fire_watch_at = Some(pos);
        }
        for (k, (wx, wy)) in [(8, -3), (3, 1)].iter().enumerate() {
            if let Some(pos) = try_place_fn(&mut game.sim, "well", *wx, *wy, 6) {
                if k == 0 {
                    r.era_checks.push(("check_well".into(), pos.0, pos.1));
                }
            }
        }
        // The physician among the houses, a door the whole street can find
        if let Some(pos) = try_place_fn(&mut game.sim, "physician", 8, 2, 8) {
            r.era_checks.push(("check_physician".into(), pos.0, pos.1));
            r.physician_at = Some(pos);
        }

        let ind = try_place_fn(&mut game.sim, "sheep_farm", 9, -7, 10).unwrap_or((hx as f32 + 7.0, hy as f32 - 5.0));
        let _ = try_place_fn(&mut game.sim, "hop_farm", 11, -4, 10);
        let _ = try_place_fn(&mut game.sim, "brewery", 8, -4, 10);
        let _ = try_place_fn(&mut game.sim, "weaver", 8, -1, 10);
        let _ = try_place_fn(&mut game.sim, "charcoal_burner", 4, -9, 10);
        let _ = try_place_fn(&mut game.sim, "ore_mine", 9, -12, 12);
        let _ = try_place_fn(&mut game.sim, "salt_mine", 6, -13, 12);
        let _ = try_place_fn(&mut game.sim, "ore_smelter", 10, -10, 10);
        let _ = try_place_fn(&mut game.sim, "toolmaker", 7, -10, 10);
        let _ = try_place_fn(&mut game.sim, "salt_works", 4, -12, 10);
        let _ = try_place_fn(&mut game.sim, "metal_forge", 11, -8, 12);

        let mod_pt = try_place_fn(&mut game.sim, "academy", 3, -10, 10).unwrap_or((hx as f32 + 4.0, hy as f32 - 8.0));
        let _ = try_place_fn(&mut game.sim, "solar_plant", 1, -11, 12);
        let _ = try_place_fn(&mut game.sim, "data_tower", 5, -10, 12);
        let _ = try_place_fn(&mut game.sim, "silicon_foundry", 0, -9, 12);
        let _ = try_place_fn(&mut game.sim, "chip_fab", 2, -13, 12);
        let _ = try_place_fn(&mut game.sim, "aerodrome", 6, -13, 12);
        let _ = try_place_fn(&mut game.sim, "tech_stall", 4, -7, 10);
        let _ = try_place_fn(&mut game.sim, "barracks", 0, -5, 10);
        let _ = try_place_fn(&mut game.sim, "watchtower", -2, -6, 10);

        // An Age of Manufactories quarter: Notables' houses round a University, with the new
        // workshops on its edge.
        let era = try_place_fn(&mut game.sim, "university", -6, -9, 12)
            .unwrap_or((hx as f32 - 5.0, hy as f32 - 8.0));
        let era_tile = (era.0 as i32 - hx as i32, era.1 as i32 - hy as i32);
        let houses_before = game.sim.buildings.len();
        for (k, (dx, dy)) in [(-3, 3), (0, 4), (3, 3), (-4, 0)].iter().enumerate() {
            let _ = try_place_fn(&mut game.sim, "pioneer_house", era_tile.0 + dx, era_tile.1 + dy, 3 + k as i32);
        }
        for b in game.sim.buildings.iter_mut().skip(houses_before) {
            if let Some(h) = &mut b.house {
                h.tier_id = "notables".to_string();
                h.residents = 40.0;
            }
        }
        for (def, dx, dy) in [
            ("coffeehouse", 4, 0),
            ("emporium", -1, 6),
            ("clockmaker", 4, -3),
            ("glassworks", -5, -4),
            ("paper_mill", -7, -2),
            ("printing_house", -2, -5),
            ("coffee_roastery", 1, -6),
            ("coffee_plantation", 6, 5),
            ("sand_pit", -8, 3),
        ] {
            let _ = try_place_fn(&mut game.sim, def, era_tile.0 + dx, era_tile.1 + dy, 9);
        }

        // The bathhouse near the old houses, once the Townsfolk have come
        if let Some(pos) = [(4, 6), (-4, -8), (12, 6)]
            .iter()
            .find_map(|(dx, dy)| try_place_fn(&mut game.sim, "bathhouse", *dx, *dy, 8))
        {
            r.era_checks.push(("check_bathhouse".into(), pos.0, pos.1));
        } else {
            eprintln!("showcase: could not place bathhouse");
        }

        // A garden square: a fountain and a statue, with trees, hedges and flower beds round them
        if let Some(pos) = [(11, 7), (14, 3), (-5, 9), (6, 11)]
            .iter()
            .find_map(|(dx, dy)| try_place_fn(&mut game.sim, "fountain", *dx, *dy, 5))
        {
            r.era_checks.push(("check_fountain".into(), pos.0, pos.1));
            r.square_at = Some(pos);
            let (fx, fy) = (pos.0 as i32 - hx as i32 - 1, pos.1 as i32 - hy as i32 - 1);
            if let Some(sp) = try_place_fn(&mut game.sim, "statue", fx + 3, fy, 3) {
                r.era_checks.push(("check_statue".into(), sp.0, sp.1));
            }
            for (dx, dy, id) in [
                (-2, -2, "shade_tree"),
                (3, -2, "shade_tree"),
                (-2, 3, "shade_tree"),
                (-1, -2, "box_hedge"),
                (0, -2, "box_hedge"),
                (1, -2, "box_hedge"),
                (2, -2, "box_hedge"),
                (-2, 0, "flower_bed"),
                (-2, 1, "flower_bed"),
                (0, 3, "flower_bed"),
                (1, 3, "flower_bed"),
            ] {
                let _ = try_place_fn(&mut game.sim, id, fx + dx, fy + dy, 1);
            }
        } else {
            eprintln!("showcase: could not place the fountain");
        }

        // The Observatory at the quarter's edge, where its dome has a clear sky
        if let Some(pos) = [(-4, 7), (6, -6), (-8, -7), (7, 3)]
            .iter()
            .find_map(|(dx, dy)| try_place_fn(&mut game.sim, "observatory", era_tile.0 + dx, era_tile.1 + dy, 6))
        {
            r.era_checks.push(("check_observatory".into(), pos.0, pos.1));
        } else {
            eprintln!("showcase: could not place observatory");
        }

        // The Great Lighthouse on the nearest shore, a wonder for the Manufactories age
        if let Some(pos) = [(0, 0), (-8, 6), (8, -6)]
            .iter()
            .find_map(|(dx, dy)| try_place_fn(&mut game.sim, "great_lighthouse", era_tile.0 + dx, era_tile.1 + dy, 16))
        {
            r.era_checks.push(("check_great_lighthouse".into(), pos.0, pos.1));
        } else {
            eprintln!("showcase: could not place great_lighthouse");
        }

        // An Age of Steam quarter: Machinists' terraces round a Market Hall, with the works,
        // the gasworks and a coal mine at the foot of the hills.
        let steam = [(9, 7), (10, -8), (-12, 7), (4, 12)]
            .iter()
            .find_map(|(ox, oy)| try_place_fn(&mut game.sim, "market_hall", *ox, *oy, 5))
            .unwrap_or((hx as f32 + 8.0, hy as f32 + 6.0));
        let steam_tile = (steam.0 as i32 - hx as i32, steam.1 as i32 - hy as i32);
        let mut coal_at: Option<(f32, f32)> = None;
        let houses_before = game.sim.buildings.len();
        for (k, (dx, dy)) in [(-3, 3), (0, 3), (3, 3), (4, -1), (-4, -1)].iter().enumerate() {
            let _ = try_place_fn(&mut game.sim, "pioneer_house", steam_tile.0 + dx, steam_tile.1 + dy, 2 + k as i32);
        }
        for b in game.sim.buildings.iter_mut().skip(houses_before) {
            if let Some(h) = &mut b.house {
                h.tier_id = "machinists".to_string();
                h.residents = 50.0;
            }
        }
        for (def, dx, dy) in [
            ("gasworks", -3, -4),
            ("engine_works", 2, -5),
            ("textile_mill", 6, -3),
            ("cannery", 0, 7),
            ("coal_mine", 0, -9),
        ] {
            let placed = try_place_fn(&mut game.sim, def, steam_tile.0 + dx, steam_tile.1 + dy, if def == "coal_mine" { 26 } else { 8 });
            if def == "coal_mine" {
                coal_at = placed;
            }
        }
        // The copper mine shares the coal mine's hillside: the showcase island has few
        // mountain tiles, so stake it out before the newer quarters fill the ground.
        let mut copper_early = coal_at.and_then(|(cx, cy)| {
            try_place_fn(&mut game.sim, "copper_mine", cx as i32 - hx as i32, cy as i32 - hy as i32, 14)
        });
        if copper_early.is_none() {
            // Hillside just past the borders: a marketplace beside it brings it in.
            let (w, h) = (game.sim.map.width, game.sim.map.height);
            let outside = (1..h.saturating_sub(4))
                .flat_map(|ty| (1..w.saturating_sub(4)).map(move |tx| (tx, ty)))
                .find(|&(tx, ty)| {
                    game.sim.can_place_building("copper_mine", tx, ty) == sim_core::PlacementResult::OutOfMarketTerritory
                });
            if let Some((tx, ty)) = outside {
                let (ox, oy) = (tx as i32 - hx as i32, ty as i32 - hy as i32);
                if try_place_fn(&mut game.sim, "marketplace", ox, oy, 6).is_some() {
                    copper_early = try_place_fn(&mut game.sim, "copper_mine", ox, oy, 6);
                }
            }
        }

        // An Electric Age quarter: Engineers' streets round a Department Store, with the power
        // station, the tram depot, the picture house and an airship at its mast.
        let elec = [(-11, -3), (12, 2), (-5, 11), (11, -14), (-13, -13), (14, 10)]
            .iter()
            .find_map(|(ox, oy)| try_place_fn(&mut game.sim, "department_store", *ox, *oy, 5))
            .unwrap_or((hx as f32 - 9.0, hy as f32 - 2.0));
        r.era_checks.push(("check_department_store".into(), elec.0, elec.1));
        let elec_tile = (elec.0 as i32 - hx as i32, elec.1 as i32 - hy as i32);
        let houses_before = game.sim.buildings.len();
        for (k, (dx, dy)) in [(-3, 3), (0, 3), (3, 3), (4, -1), (-4, -1)].iter().enumerate() {
            let _ = try_place_fn(&mut game.sim, "pioneer_house", elec_tile.0 + dx, elec_tile.1 + dy, 2 + k as i32);
        }
        for b in game.sim.buildings.iter_mut().skip(houses_before) {
            if let Some(h) = &mut b.house {
                h.tier_id = "engineers".to_string();
                h.residents = 56.0;
            }
        }
        let mut mast_at = None;
        let mut quarter = vec![elec];
        for (def, spots) in [
            ("power_station", &[(-4, -5), (4, -6)][..]),
            ("tram_depot", &[(3, -5), (-3, -7)][..]),
            ("picture_house", &[(6, 2), (-6, 2)][..]),
            ("lamp_works", &[(-7, 2), (2, -9), (-2, -10), (8, -2)][..]),
            ("wireless_works", &[(0, -8), (5, -9)][..]),
            ("airship_mast", &[(7, -6), (-8, -6)][..]),
            ("copper_mine", &[(0, -10), (-10, -10), (10, -10), (0, -20)][..]),
        ] {
            let reach = if def == "copper_mine" { 30 } else { 7 };
            let placed = if def == "copper_mine" && copper_early.is_some() {
                copper_early
            } else {
                spots
                    .iter()
                    .find_map(|(dx, dy)| try_place_fn(&mut game.sim, def, elec_tile.0 + dx, elec_tile.1 + dy, reach))
            };
            if placed.is_none() {
                eprintln!("showcase: could not place {}", def);
            }
            if let Some(pos) = placed {
                r.era_checks.push((format!("check_{}", def), pos.0, pos.1));
                if def == "airship_mast" {
                    mast_at = Some(pos);
                }
                if def != "copper_mine" {
                    quarter.push(pos);
                }
            }
        }
        for v in 0..3 {
            if let Some(h) = game
                .sim
                .buildings
                .iter()
                .skip(houses_before)
                .find(|b| b.id % 3 == v && b.house.as_ref().is_some_and(|h| h.tier_id == "engineers"))
            {
                let (x, z) = h.center();
                r.era_checks.push((format!("check_engineers_house_{}", v), x, z));
            }
        }
        let (ax, az) = mast_at.unwrap_or((elec.0 + 4.0, elec.1 - 4.0));
        if game.sim.spawn_unit("airship", UnitFaction::Player, ax + 1.6, az + 1.2).is_some() {
            r.era_checks.push(("check_airship".into(), ax + 1.6, az + 1.2));
        }
        // Frame the middle of the quarter, not the store at its edge.
        let n = quarter.len() as f32;
        r.elec_x = quarter.iter().map(|p| p.0).sum::<f32>() / n;
        r.elec_z = quarter.iter().map(|p| p.1).sum::<f32>() / n;
        game.sim.refresh_economy_summary();

        // Spawn Naval ships & Flying craft for visual life!
        let (sx, sy) = game.sim.map.starter_ship_tile;
        let _ = game.sim.spawn_unit("fishing_boat", UnitFaction::Player, sx as f32 + 1.5, sy as f32 - 1.2);
        let _ = game.sim.spawn_unit("troop_transport", UnitFaction::Player, sx as f32 - 1.5, sy as f32 + 1.2);
        // The paddle steamer lies off the harbour in open water.
        // A harbour battery on the shore by the shipyard, for the pirates shot
        let (hox, hoy) = harbour_at
            .map(|(x, y)| (x as i32 - hx as i32, y as i32 - hy as i32))
            .unwrap_or((-2, 2));
        if let Some(pos) = [(3, 0), (-3, 0), (0, 3), (0, -3), (4, 3), (-4, 3)]
            .iter()
            .find_map(|(dx, dy)| try_place_fn(&mut game.sim, "harbour_battery", hox + dx, hoy + dy, 3))
            .or_else(|| try_place_fn(&mut game.sim, "harbour_battery", hox, hoy, 20))
        {
            r.era_checks.push(("check_harbour_battery".into(), pos.0, pos.1));
            r.battery_at = Some(pos);
        } else {
            let mut why: std::collections::BTreeMap<String, u32> = std::collections::BTreeMap::new();
            for dy in -12..=12 {
                for dx in -12..=12 {
                    let tx = (hx as i32 + hox + dx).clamp(1, game.sim.map.width as i32 - 4) as u16;
                    let ty = (hy as i32 + hoy + dy).clamp(1, game.sim.map.height as i32 - 4) as u16;
                    *why.entry(format!("{:?}", game.sim.can_place_building("harbour_battery", tx, ty))).or_insert(0) += 1;
                }
            }
            eprintln!("showcase: could not place the harbour battery: {:?}", why);
        }

        // The Cathedral, finished, beside the Guildfolk streets, and a Guildhall among the workshops
        for res in ["stone", "wood", "tools", "bricks"] {
            let have = game.sim.stockpile.entry(res.to_string()).or_insert(0);
            *have = (*have).max(120);
        }
        game.sim.economy.highest_tier_order = game.sim.economy.highest_tier_order.max(game.sim.registry.tier_rank("merchants"));
        if let Some(pos) = [(16, 8), (-10, 12), (8, 14), (18, -4)]
            .iter()
            .find_map(|(dx, dy)| try_place_fn(&mut game.sim, "cathedral", *dx, *dy, 6))
            .or_else(|| try_place_fn(&mut game.sim, "cathedral", 0, 0, 22))
        {
            r.era_checks.push(("check_cathedral".into(), pos.0, pos.1));
            if let Some(b) = game.sim.buildings.last_mut() {
                b.stage = 4;
                b.raising = 0.0;
                r.cathedral_id = Some(b.id);
            }
        } else {
            eprintln!("showcase: could not place the cathedral");
        }
        // The Guildhall beside it, so the two stand in one picture
        let cat_tile = r
            .cathedral_id
            .and_then(|id| game.sim.buildings.iter().find(|b| b.id == id))
            .map(|b| (b.tile_x as i32 - hx as i32, b.tile_y as i32 - hy as i32))
            .unwrap_or(era_tile);
        if let Some(pos) = [(-4, 1), (-4, -2), (4, 3), (0, 6)]
            .iter()
            .find_map(|(dx, dy)| try_place_fn(&mut game.sim, "guildhall", cat_tile.0 + dx, cat_tile.1 + dy, 3))
            .or_else(|| try_place_fn(&mut game.sim, "guildhall", era_tile.0, era_tile.1, 20))
        {
            r.era_checks.push(("check_guildhall".into(), pos.0, pos.1));
        } else {
            eprintln!("showcase: could not place the guildhall");
        }

        let open_water = |sim: &sim_core::Simulation, x: i32, y: i32| {
            (-1..=1).all(|oy| {
                (-1..=1).all(|ox| {
                    sim.map.in_bounds(x + ox, y + oy)
                        && matches!(
                            sim.map.get((x + ox) as u16, (y + oy) as u16).terrain,
                            TerrainKind::Water | TerrainKind::DeepWater
                        )
                })
            })
        };
        let steamer_at = (3..9)
            .flat_map(|rad: i32| {
                (0..16).map(move |k| {
                    let a = k as f32 * std::f32::consts::TAU / 16.0;
                    (sx as i32 + (a.cos() * rad as f32) as i32, sy as i32 + (a.sin() * rad as f32) as i32)
                })
            })
            .find(|&(x, y)| open_water(&game.sim, x, y))
            .map(|(x, y)| (x as f32 + 0.5, y as f32 + 0.5))
            .unwrap_or((sx as f32 + 3.0, sy as f32 + 2.2));
        let _ = game.sim.spawn_unit("steamship", UnitFaction::Player, steamer_at.0, steamer_at.1);
        // An East Indiaman a little further out
        if let Some((ix, iy)) = (5..12)
            .flat_map(|rad: i32| {
                (0..16).map(move |k| {
                    let a = (k as f32 + 0.5) * std::f32::consts::TAU / 16.0;
                    (sx as i32 + (a.cos() * rad as f32) as i32, sy as i32 + (a.sin() * rad as f32) as i32)
                })
            })
            .find(|&(x, y)| {
                open_water(&game.sim, x, y)
                    && (x as f32 + 0.5 - steamer_at.0).powi(2) + (y as f32 + 0.5 - steamer_at.1).powi(2) > 9.0
            })
            .map(|(x, y)| (x as f32 + 0.5, y as f32 + 0.5))
        {
            if game.sim.spawn_unit("indiaman", UnitFaction::Player, ix, iy).is_some() {
                r.era_checks.push(("check_indiaman".into(), ix, iy));
            }
        }
        let _ = game.sim.spawn_unit("scout_gyro", UnitFaction::Player, mod_pt.0 + 1.0, mod_pt.1 + 1.0);
        let _ = game.sim.spawn_unit("cargo_airship", UnitFaction::Player, hx as f32 + 5.5, hy as f32 - 4.0);

        // Connect roads along main axes & clear warnings for clean showcase
        for b in &mut game.sim.buildings {
            b.connectivity_warning = None;
        }
        // Place a few visible cobblestone roads around the marketplace
        for rx in (hx + 1)..=(hx + 9) {
            let ry = hy.saturating_sub(4);
            if game.sim.map.in_bounds(rx as i32, ry as i32) {
                let t = game.sim.map.get(rx, ry);
                if t.terrain == TerrainKind::Grass && t.building_id.is_none() {
                    let _ = game.sim.issue_command(SimCommand::PlaceBuilding {
                        def_id: "road".into(),
                        tile_x: rx,
                        tile_y: ry,
                    });
                }
            }
        }
        for b in &mut game.sim.buildings {
            b.connectivity_warning = None;
        }

        r.center_x = hx as f32 + 1.5;
        r.center_z = hy as f32 - 1.5;
        r.ind_x = ind.0 - 1.0;
        r.ind_z = ind.1;
        r.mod_x = mod_pt.0 + 1.5;
        r.mod_z = mod_pt.1 - 0.5;
        r.era_x = era.0;
        r.era_z = era.1 + 1.0;
        r.steam_x = steam.0;
        r.steam_z = steam.1 + 1.0;

        // Keep the staged town close to its opening state while the README shots are taken,
        // however slowly the frames render (software rendering runs at a few frames a second).
        if !r.siege_only {
            game.sim.speed_multiplier = 0.08;
        }
        // A musketeer company drilling in the quarter
        for k in 0..4 {
            let _ = game.sim.spawn_unit(
                "musketeer",
                UnitFaction::Player,
                era.0 + 1.6 + (k % 2) as f32 * 0.6,
                era.1 + 2.8 + (k / 2) as f32 * 0.6,
            );
        }

        // Cobble the roads nearest the Contor and pause one workshop, so both show in the shots
        for t in &mut game.sim.map.tiles {
            let near = (t.x as i32 - hx as i32).abs() + (t.y as i32 - hy as i32).abs() <= 7;
            if t.has_road && near {
                t.road_paved = true;
            }
        }
        if let Some(id) = game
            .sim
            .buildings
            .iter()
            .find(|b| b.owner_culture_id.is_none() && b.def_id == "woodcutter")
            .map(|b| b.id)
        {
            let _ = game
                .sim
                .issue_command(SimCommand::TogglePauseBuilding { building_id: id });
        }
    }

    // Staged towns have no full road net; keep the "no road" triangles out of the pictures.
    for b in &mut game.sim.buildings {
        b.connectivity_warning = None;
    }
    // The chronicle's own notices (letters, milestones, new ages) stay out of the staged shots.
    if ui.status_banner.as_ref().is_some_and(|(t, _)| {
        t.starts_with("A letter has arrived") || t.starts_with("Milestone met") || t.contains("have moved in")
    }) {
        ui.status_banner = None;
    }

    if r.menus_only {
        return;
    }

    // In siege-only and era-only mode the staging, capture and exit steps run straight away.
    let step = if r.siege_only {
        match r.frame {
            12 => 170,
            70 => 330,
            78 => 472,
            _ => 0,
        }
    } else if r.era_only {
        // Era shots, then one close-up per check point (camera at +0, capture at +30).
        let checks_end = 120 + 40 * r.era_checks.len() as u32;
        match r.frame {
            5 => 137,
            40 => 150,
            44 => 153,
            80 => 158,
            84 => 161,
            110 => 166,
            f if (120..checks_end).contains(&f) && (f - 120) % 40 == 0 => 151,
            f if (120..checks_end).contains(&f) && (f - 120) % 40 == 30 => 152,
            f if f == checks_end + 8 => 358,
            f if f == checks_end + 30 => 372,
            f if f == checks_end + 34 => 374,
            f if f == checks_end + 40 => 378,
            f if f == checks_end + 54 => 384,
            f if f == checks_end + 56 => 386,
            f if f == checks_end + 66 => 388,
            f if f == checks_end + 80 => 396,
            f if f == checks_end + 82 => 398,
            f if f == checks_end + 88 => 400,
            f if f == checks_end + 100 => 408,
            f if f == checks_end + 102 => 410,
            f if f == checks_end + 110 => 412,
            f if f == checks_end + 122 => 418,
            f if f == checks_end + 124 => 420,
            f if f == checks_end + 132 => 422,
            f if f == checks_end + 142 => 428,
            f if f == checks_end + 144 => 430,
            f if f == checks_end + 152 => 432,
            f if f == checks_end + 162 => 436,
            f if f == checks_end + 166 => 438,
            f if f == checks_end + 168 => 440,
            f if f == checks_end + 176 => 442,
            f if f == checks_end + 188 => 448,
            f if f == checks_end + 190 => 450,
            f if f == checks_end + 196 => 472,
            _ => 0,
        }
    } else {
        r.frame
    };
    match step {
        5 => {
            rig.focus = Vec3::new(r.center_x, 0.0, r.center_z);
            rig.target_focus = rig.focus;
            rig.distance = 17.5;
            rig.target_distance = 17.5;
            rig.yaw = 0.78;
            rig.target_yaw = 0.78;
            rig.pitch = 0.62;
            rig.target_pitch = 0.62;
        }
        75 => {
            let path = r.out_dir.join("settlement_overview.png");
            commands.spawn(Screenshot::primary_window()).observe(save_to_disk(path));
        }
        85 => {
            rig.focus = Vec3::new(r.ind_x, 0.0, r.ind_z);
            rig.target_focus = rig.focus;
            rig.distance = 16.5;
            rig.target_distance = 16.5;
            rig.yaw = 0.55;
            rig.target_yaw = 0.55;
            rig.pitch = 0.64;
            rig.target_pitch = 0.64;
        }
        105 => {
            let path = r.out_dir.join("industries_and_harbor.png");
            commands.spawn(Screenshot::primary_window()).observe(save_to_disk(path));
        }
        115 => {
            rig.focus = Vec3::new(r.mod_x, 0.0, r.mod_z);
            rig.target_focus = rig.focus;
            rig.distance = 16.0;
            rig.target_distance = 16.0;
            rig.yaw = -0.45;
            rig.target_yaw = -0.45;
            rig.pitch = 0.62;
            rig.target_pitch = 0.62;
        }
        135 => {
            let path = r.out_dir.join("guildfolk_and_digital_age.png");
            commands.spawn(Screenshot::primary_window()).observe(save_to_disk(path));
        }
        137 if !r.verify_ui => {
            rig.focus = Vec3::new(r.era_x, 0.0, r.era_z);
            rig.target_focus = rig.focus;
            rig.distance = 15.0;
            rig.target_distance = 15.0;
            rig.yaw = 0.70;
            rig.target_yaw = 0.70;
            rig.pitch = 0.60;
            rig.target_pitch = 0.60;
        }
        150 if !r.verify_ui => {
            let path = r.out_dir.join("age_of_manufactories.png");
            commands.spawn(Screenshot::primary_window()).observe(save_to_disk(path));
        }
        153 if !r.verify_ui => {
            rig.focus = Vec3::new(r.steam_x, 0.0, r.steam_z);
            rig.target_focus = rig.focus;
            rig.distance = 15.0;
            rig.target_distance = 15.0;
            rig.yaw = 2.35;
            rig.target_yaw = 2.35;
            rig.pitch = 0.62;
            rig.target_pitch = 0.62;
        }
        158 if !r.verify_ui => {
            let path = r.out_dir.join("age_of_steam.png");
            commands.spawn(Screenshot::primary_window()).observe(save_to_disk(path));
        }
        161 if !r.verify_ui => {
            rig.focus = Vec3::new(r.elec_x, 0.0, r.elec_z);
            rig.target_focus = rig.focus;
            rig.distance = 16.0;
            rig.target_distance = 16.0;
            rig.yaw = 1.30;
            rig.target_yaw = 1.30;
            rig.pitch = 0.62;
            rig.target_pitch = 0.62;
        }
        166 if !r.verify_ui => {
            let path = r.out_dir.join("electric_age.png");
            commands.spawn(Screenshot::primary_window()).observe(save_to_disk(path));
        }
        // Era-only check: the newest age's buildings from close in
        151 if r.era_only => {
            let i = ((r.frame - 120) / 40) as usize;
            let (name, cx, cz) = r.era_checks[i].clone();
            let (fy, dist, yaw) = match name.as_str() {
                "check_airship" => (2.6, 6.0, 0.2),
                "check_great_lighthouse" => (2.3, 8.5, 0.2),
                "check_observatory" => (1.2, 7.0, 0.2),
                "check_indiaman" => (1.0, 6.5, 0.2),
                "check_cathedral" => (2.2, 11.0, 0.7),
                "check_guildhall" => (1.0, 6.5, -0.9),
                _ => (0.6, 6.0, 0.2),
            };
            rig.focus = Vec3::new(cx, fy, cz);
            rig.target_focus = rig.focus;
            rig.distance = dist;
            rig.target_distance = dist;
            rig.yaw = yaw;
            rig.target_yaw = yaw;
            rig.pitch = 0.55;
            rig.target_pitch = 0.55;
        }
        152 if r.era_only => {
            let i = ((r.frame - 120) / 40) as usize;
            let path = r.out_dir.join(format!("{}.png", r.era_checks[i].0));
            commands.spawn(Screenshot::primary_window()).observe(save_to_disk(path));
        }
        142 if r.verify_ui => {
            // Select a townsfolk / unit with an NPC profile to verify readable Inspector & Build Palette
            ui.selected_building_id = None;
            ui.selected_unit_ids.clear();
            ui.selected_actor_id = game
                .sim
                .actors
                .iter()
                .find(|a| a.profile.is_some())
                .map(|a| a.id);
            if ui.selected_actor_id.is_none() {
                if let Some(u) = game.sim.units.iter().find(|u| u.profile.is_some()) {
                    ui.selected_unit_ids.insert(u.id);
                }
            }
            rig.focus = Vec3::new(r.center_x, 0.0, r.center_z);
            rig.target_focus = rig.focus;
            rig.distance = 17.5;
            rig.target_distance = 17.5;
        }
        155 if r.verify_ui => {
            let path = r.out_dir.join("verify_npc_inspector.png");
            commands.spawn(Screenshot::primary_window()).observe(save_to_disk(path));
        }
        162 if r.verify_ui => {
            // Select Barracks, set Meeting Point, queue 4 soldiers, and spawn 6 militiamen in formation
            ui.selected_actor_id = None;
            ui.selected_unit_ids.clear();
            if let Some(bid) = game
                .sim
                .buildings
                .iter()
                .find(|b| b.def_id == "barracks")
                .map(|b| b.id)
            {
                let (bx, by) = game.sim.buildings.iter().find(|b| b.id == bid).unwrap().center();
                let mut rally = None;
                for r_off in 3..=7_i32 {
                    for dy in -r_off..=r_off {
                        for dx in -r_off..=r_off {
                            let tx = (bx as i32 + dx).clamp(2, game.sim.map.width as i32 - 3) as u16;
                            let ty = (by as i32 + dy).clamp(2, game.sim.map.height as i32 - 3) as u16;
                            let t = game.sim.map.get(tx, ty);
                            if t.terrain.is_walkable_land() && t.building_id.is_none() {
                                rally = Some((tx as f32 + 0.5, ty as f32 + 0.5));
                                break;
                            }
                        }
                        if rally.is_some() {
                            break;
                        }
                    }
                    if rally.is_some() {
                        break;
                    }
                }
                if let Some((rx, ry)) = rally {
                    let _ = game.sim.issue_command(SimCommand::SetBuildingRallyPoint {
                        building_id: bid,
                        x: rx,
                        y: ry,
                    });
                    let mut ids = Vec::new();
                    for _ in 0..6 {
                        if let Some(uid) =
                            game.sim.spawn_unit("militiaman", UnitFaction::Player, rx, ry)
                        {
                            ids.push(uid);
                        }
                    }
                    let _ = game.sim.issue_command(SimCommand::ArrangeUnitsFormation {
                        unit_ids: ids,
                        formation: sim_core::FormationKind::Box,
                    });
                    for _ in 0..40 {
                        game.sim.step(0.1);
                    }
                    rig.focus = Vec3::new((bx + rx) * 0.5, 0.0, (by + ry) * 0.5);
                    rig.target_focus = rig.focus;
                }
                for _ in 0..4 {
                    let _ = game.sim.issue_command(SimCommand::TrainUnit {
                        building_id: bid,
                        profession_id: "militiaman".into(),
                    });
                }
                ui.selected_building_id = Some(bid);
            }
        }
        178 if r.verify_ui => {
            let path = r.out_dir.join("verify_barracks_rally_formation.png");
            commands.spawn(Screenshot::primary_window()).observe(save_to_disk(path));
        }
        185 if r.verify_ui => {
            ui.show_saves_modal = true;
        }
        198 if r.verify_ui => {
            let path = r.out_dir.join("verify_saves_modal.png");
            commands.spawn(Screenshot::primary_window()).observe(save_to_disk(path));
        }
        212 if r.verify_ui => {
            exit.write(AppExit::Success);
        }
        170 if !r.verify_ui => {
            // Stage a siege of the rival culture's town so the war visuals can be checked and shown.
            let Some((cid, hub)) = game.sim.cultures.first().map(|c| (c.id, c.hub_tile)) else {
                return;
            };
            game.sim.map.reveal_radius(hub.0 as f32, hub.1 as f32, 26.0);
            if let Some(c) = game.sim.cultures.iter_mut().find(|c| c.id == cid) {
                c.discovered = true;
            }
            let _ = game.sim.issue_command(SimCommand::DiplomacySetRelation {
                culture_id: cid,
                relation: sim_core::DiplomaticRelation::War,
            });

            let houses: Vec<u32> = game
                .sim
                .buildings
                .iter()
                .filter(|b| b.owner_culture_id == Some(cid) && b.house.is_some())
                .map(|b| b.id)
                .collect();
            let market = game
                .sim
                .buildings
                .iter()
                .find(|b| b.owner_culture_id == Some(cid) && b.def_id == "marketplace")
                .map(|b| b.id);
            // One house about to fall, one in flames, the Marketplace smoking
            for (k, ratio) in [(0usize, 0.12_f32), (1, 0.26)] {
                if let Some(b) = houses
                    .get(k)
                    .and_then(|id| game.sim.buildings.iter_mut().find(|b| b.id == *id))
                {
                    b.hp = (b.max_hp as f32 * ratio) as i32;
                }
            }
            if let Some(b) = market.and_then(|id| game.sim.buildings.iter_mut().find(|b| b.id == id)) {
                b.hp = (b.max_hp as f32 * 0.5) as i32;
            }

            let muster = |sim: &mut sim_core::Simulation, target: Option<u32>, prof: &str, n: usize| {
                let Some(bid) = target else {
                    return;
                };
                let Some(spots) = sim
                    .buildings
                    .iter()
                    .find(|b| b.id == bid)
                    .map(|b| b.adjacent_open_tiles(&sim.map))
                else {
                    return;
                };
                if spots.is_empty() {
                    return;
                }
                let ids: Vec<u32> = (0..n)
                    .filter_map(|k| {
                        let (tx, ty) = spots[k % spots.len()];
                        sim.spawn_unit(
                            prof,
                            UnitFaction::Player,
                            tx as f32 + 0.35 + 0.3 * (k / spots.len()) as f32,
                            ty as f32 + 0.5,
                        )
                    })
                    .collect();
                let _ = sim.issue_command(SimCommand::CommandUnitsAttackBuilding {
                    unit_ids: ids,
                    building_id: bid,
                });
            };
            muster(&mut game.sim, houses.first().copied(), "militiaman", 4);
            muster(&mut game.sim, houses.get(1).copied(), "militiaman", 3);
            muster(&mut game.sim, market, "crossbowman", 4);

            game.sim.speed_multiplier = 2.0;
            rig.focus = Vec3::new(hub.0 as f32 + 3.0, 0.0, hub.1 as f32 - 1.0);
            rig.target_focus = rig.focus;
            rig.distance = 15.5;
            rig.target_distance = 15.5;
            rig.yaw = 0.62;
            rig.target_yaw = 0.62;
            rig.pitch = 0.66;
            rig.target_pitch = 0.66;
        }
        330 if !r.verify_ui => {
            let path = r.out_dir.join("siege_at_war.png");
            commands.spawn(Screenshot::primary_window()).observe(save_to_disk(path));
        }
        332 if !r.verify_ui && !r.siege_only && !r.era_only => {
            // A letter on the desk over the home town, with the milestone tracker in the corner.
            ui.status_banner = None;
            ui.selected_building_id = None;
            ui.selected_unit_ids.clear();
            ui.selected_actor_id = None;
            ui.show_chronicle = false;
            ui.letter_set_aside = None;
            ui.suppress_letters = false;
            game.sim.chronicle.letter_queue.clear();
            let id = ["the_network", "a_voice_on_the_air", "charter_of_the_isles"]
                .into_iter()
                .find(|id| game.sim.registry.stories.iter().any(|s| s.id == *id));
            game.sim.chronicle.open_letter = id.map(str::to_string);
            rig.focus = Vec3::new(r.steam_x, 0.0, r.steam_z);
            rig.target_focus = rig.focus;
            rig.distance = 17.0;
            rig.target_distance = 17.0;
            rig.yaw = 2.1;
            rig.target_yaw = 2.1;
            rig.pitch = 0.60;
            rig.target_pitch = 0.60;
        }
        355 if !r.verify_ui && !r.siege_only && !r.era_only => {
            let path = r.out_dir.join("chronicle_letter.png");
            commands.spawn(Screenshot::primary_window()).observe(save_to_disk(path));
        }
        // A storm at sea, over the Great Lighthouse with ships in its light
        358 if !r.verify_ui && !r.siege_only => {
            ui.suppress_letters = true;
            ui.selected_building_id = None;
            ui.selected_unit_ids.clear();
            ui.show_chronicle = false;
            let (lx, lz) = r
                .era_checks
                .iter()
                .find(|c| c.0 == "check_great_lighthouse")
                .map(|c| (c.1, c.2))
                .unwrap_or((r.ind_x, r.ind_z));
            // Which way the sea lies from the tower.
            let (mut sx, mut sz) = (0.0_f32, 0.0_f32);
            for t in &game.sim.map.tiles {
                let (tx, tz) = (t.x as f32 + 0.5, t.y as f32 + 0.5);
                if t.terrain.is_water() && (tx - lx).powi(2) + (tz - lz).powi(2) < 100.0 {
                    sx += tx - lx;
                    sz += tz - lz;
                }
            }
            let d = Vec2::new(sx, sz).normalize_or(Vec2::new(0.0, 1.0));
            let perp = Vec2::new(-d.y, d.x);
            for (k, (ahead, side)) in [(8.0, 4.0), (12.0, -3.0), (6.0, -6.5)].into_iter().enumerate() {
                let want = Vec2::new(lx, lz) + d * ahead + perp * side;
                let spot = game
                    .sim
                    .map
                    .tiles
                    .iter()
                    .filter(|t| t.terrain.is_water())
                    .map(|t| Vec2::new(t.x as f32 + 0.5, t.y as f32 + 0.5))
                    .min_by(|a, b| a.distance_squared(want).total_cmp(&b.distance_squared(want)));
                if let Some(p) = spot {
                    // The nearest is an East Indiaman, the realm's great merchantman.
                    let kind = if k == 0 { "indiaman" } else { "trade_ship" };
                    game.sim.spawn_unit(kind, sim_core::UnitFaction::Player, p.x, p.y);
                }
            }
            game.sim.set_weather(sim_core::WeatherKind::Storm, 9_000.0);
            game.sim.chronicle.open_letter = None;
            game.sim.chronicle.letter_queue.clear();
            sky.settle_on(sim_core::WeatherKind::Storm);
            sky.hold_lightning(60.0);
            let focus = Vec2::new(lx, lz) + d * 5.5;
            let yaw = (-d.x).atan2(-d.y) + 0.55;
            rig.focus = Vec3::new(focus.x, 0.8, focus.y);
            rig.target_focus = rig.focus;
            rig.distance = 19.0;
            rig.target_distance = 19.0;
            rig.yaw = yaw;
            rig.target_yaw = yaw;
            rig.pitch = 0.36;
            rig.target_pitch = 0.36;
        }
        362 if !r.verify_ui && !r.siege_only => {
            ui.status_banner = Some((
                "A storm comes in off the sea. Fishers stay ashore; ships out at sea will be battered unless they lie at a quay or in a lighthouse's light."
                    .to_string(),
                30.0,
            ));
        }
        372 if !r.verify_ui && !r.siege_only => {
            ui.popups.clear();
            let path = r.out_dir.join("storm_at_sea.png");
            commands.spawn(Screenshot::primary_window()).observe(save_to_disk(path));
        }
        // Night over the harbour: lit windows and the lighthouse's beams over the sea
        374 if !r.verify_ui && !r.siege_only => {
            ui.status_banner = None;
            game.sim.set_weather(sim_core::WeatherKind::Fair, 0.0);
            sky.settle_on(sim_core::WeatherKind::Fair);
            sky.fixed_time = Some(0.95);
            rig.yaw += 0.9;
            rig.target_yaw = rig.yaw;
            rig.distance = 17.0;
            rig.target_distance = 17.0;
            rig.pitch = 0.40;
            rig.target_pitch = 0.40;
        }
        378 if !r.verify_ui && !r.siege_only => {
            ui.status_banner = None;
        }
        384 | 386 if !r.verify_ui && !r.siege_only => {
            // Turn the lighthouse's lens so its beams cross the view, one of them out to sea.
            let mut pivots: Vec<Entity> = beam_q.iter().map(|c| c.parent()).collect();
            pivots.dedup();
            for pivot in pivots {
                let parent_rot = parent_q
                    .get(pivot)
                    .ok()
                    .and_then(|c| global_q.get(c.parent()).ok())
                    .map(|g| g.compute_transform().rotation)
                    .unwrap_or(Quat::IDENTITY);
                if let Ok(mut tf) = tf_q.get_mut(pivot) {
                    tf.rotation = parent_rot.inverse() * Quat::from_rotation_y(rig.yaw + 0.25);
                }
            }
            ui.popups.clear();
            ui.status_banner = None;
            if step == 386 {
                let path = r.out_dir.join("night_harbour.png");
                commands.spawn(Screenshot::primary_window()).observe(save_to_disk(path));
            }
        }
        // The Observatory at dusk, its astronomers forecasting a storm in the top bar
        388 if !r.verify_ui && !r.siege_only => {
            ui.status_banner = None;
            ui.popups.clear();
            sky.fixed_time = Some(0.70);
            let (ox, oz) = r
                .era_checks
                .iter()
                .find(|c| c.0 == "check_observatory")
                .map(|c| (c.1, c.2))
                .unwrap_or((r.ind_x, r.ind_z));
            game.sim.weather.next_kind = Some(sim_core::WeatherKind::Storm);
            game.sim.weather.next_in = 38.0;
            game.sim.weather.forecast_given = true;
            rig.focus = Vec3::new(ox, 1.1, oz);
            rig.target_focus = rig.focus;
            rig.distance = 8.5;
            rig.target_distance = 8.5;
            rig.yaw = 0.15;
            rig.target_yaw = 0.15;
            rig.pitch = 0.40;
            rig.target_pitch = 0.40;
        }
        396 | 398 if !r.verify_ui && !r.siege_only => {
            // Turn the dome so the telescope looks out past the camera's shoulder.
            for dome in dome_q.iter() {
                let parent_rot = parent_q
                    .get(dome)
                    .ok()
                    .and_then(|c| global_q.get(c.parent()).ok())
                    .map(|g| g.compute_transform().rotation)
                    .unwrap_or(Quat::IDENTITY);
                if let Ok(mut tf) = tf_q.get_mut(dome) {
                    tf.rotation = parent_rot.inverse() * Quat::from_rotation_y(rig.yaw - 1.05);
                }
            }
            ui.popups.clear();
            ui.status_banner = None;
            game.sim.weather.next_in = 38.0;
            if step == 398 {
                let path = r.out_dir.join("observatory_forecast.png");
                commands.spawn(Screenshot::primary_window()).observe(save_to_disk(path));
            }
        }
        // Fire in the town at dusk: three houses alight and the Fire Watch's bell
        400 | 408 | 410 if !r.verify_ui && !r.siege_only => {
            ui.popups.clear();
            if step == 400 {
                sky.fixed_time = Some(0.79);
                game.sim.fire.next_in = 9_999.0;
                // Clear the Observatory's staged forecast from the top bar
                game.sim.weather.next_kind = None;
                game.sim.weather.next_in = 900.0;
                // The timber house nearest the Fire Watch, and its two nearest neighbours
                let anchor = r.fire_watch_at.unwrap_or((r.center_x, r.center_z));
                let mut houses: Vec<(u32, f32, f32)> = game
                    .sim
                    .buildings
                    .iter()
                    .filter(|b| b.house.is_some() && game.sim.fire_risk(b) >= 0.8)
                    .map(|b| {
                        let (x, z) = b.center();
                        (b.id, x, z)
                    })
                    .collect();
                houses.sort_by(|a, b| {
                    let da = (a.1 - anchor.0).powi(2) + (a.2 - anchor.1).powi(2);
                    let db = (b.1 - anchor.0).powi(2) + (b.2 - anchor.1).powi(2);
                    da.total_cmp(&db)
                });
                if let Some(&(first, fx, fz)) = houses.first() {
                    houses.sort_by(|a, b| {
                        let da = (a.1 - fx).powi(2) + (a.2 - fz).powi(2);
                        let db = (b.1 - fx).powi(2) + (b.2 - fz).powi(2);
                        da.total_cmp(&db)
                    });
                    r.fire_houses = houses.iter().take(3).map(|h| h.0).collect();
                    debug_assert!(r.fire_houses.contains(&first));
                    let (sx, sz) = houses
                        .iter()
                        .take(3)
                        .fold((0.0, 0.0), |acc, h| (acc.0 + h.1, acc.1 + h.2));
                    let n = houses.len().min(3).max(1) as f32;
                    let mid = Vec2::new(sx / n, sz / n);
                    let toward = Vec2::new(anchor.0, anchor.1) - mid;
                    rig.focus = Vec3::new(mid.x + toward.x * 0.3, 0.6, mid.y + toward.y * 0.3);
                    rig.target_focus = rig.focus;
                }
                rig.distance = 11.0;
                rig.target_distance = 11.0;
                rig.yaw = 0.35;
                rig.target_yaw = 0.35;
                rig.pitch = 0.52;
                rig.target_pitch = 0.52;
            }
            let ids = r.fire_houses.clone();
            for b in &mut game.sim.buildings {
                if ids.contains(&b.id) {
                    b.burning = 500.0;
                }
            }
            let covered = r
                .fire_houses
                .first()
                .and_then(|id| game.sim.buildings.iter().find(|b| b.id == *id))
                .is_some_and(|b| game.sim.fire_cover(b, "fire_watch"));
            ui.status_banner = Some((
                if covered {
                    "Fire in a Founders' house. The Fire Watch is on its way.".to_string()
                } else {
                    "Fire in a Founders' house, out of the Fire Watch's reach.".to_string()
                },
                30.0,
            ));
            if step == 410 {
                let path = r.out_dir.join("fire_in_the_town.png");
                commands.spawn(Screenshot::primary_window()).observe(save_to_disk(path));
            }
        }
        // Fever on a street of houses by day: yellow flags at the doors, the physician near by
        412 | 418 | 420 if !r.verify_ui && !r.siege_only => {
            ui.popups.clear();
            if step == 412 {
                game.sim.douse_all_fires();
                sky.fixed_time = Some(0.42);
                let anchor = r.physician_at.unwrap_or((r.center_x, r.center_z));
                let mut houses: Vec<(u32, f32, f32)> = game
                    .sim
                    .buildings
                    .iter()
                    .filter(|b| {
                        b.burning <= 0.0
                            && !r.fire_houses.contains(&b.id)
                            && b.house.as_ref().is_some_and(|h| {
                                game.sim.registry.tiers.get(&h.tier_id).is_some_and(|t| t.fever_risk >= 0.9)
                            })
                    })
                    .map(|b| {
                        let (x, z) = b.center();
                        (b.id, x, z)
                    })
                    .collect();
                houses.sort_by(|a, b| {
                    let da = (a.1 - anchor.0).powi(2) + (a.2 - anchor.1).powi(2);
                    let db = (b.1 - anchor.0).powi(2) + (b.2 - anchor.1).powi(2);
                    da.total_cmp(&db)
                });
                // The household nearest the physician, and its two nearest neighbours
                if let Some(&(_, fx, fz)) = houses.first() {
                    houses.sort_by(|a, b| {
                        let da = (a.1 - fx).powi(2) + (a.2 - fz).powi(2);
                        let db = (b.1 - fx).powi(2) + (b.2 - fz).powi(2);
                        da.total_cmp(&db)
                    });
                }
                r.fever_houses = houses.iter().take(3).map(|h| h.0).collect();
                let (sx, sz) = houses.iter().take(3).fold((0.0, 0.0), |acc, h| (acc.0 + h.1, acc.1 + h.2));
                let n = houses.len().min(3).max(1) as f32;
                let mid = Vec2::new(sx / n, sz / n);
                let toward = Vec2::new(anchor.0, anchor.1) - mid;
                rig.focus = Vec3::new(mid.x + toward.x * 0.5, 0.6, mid.y + toward.y * 0.5);
                rig.target_focus = rig.focus;
                rig.distance = 10.0;
                rig.target_distance = 10.0;
                rig.yaw = 0.30;
                rig.target_yaw = 0.30;
                rig.pitch = 0.66;
                rig.target_pitch = 0.66;
                ui.selected_building_id = None;
            }
            let ids = r.fever_houses.clone();
            for b in &mut game.sim.buildings {
                if ids.contains(&b.id) {
                    b.fever = 500.0;
                }
            }
            // The notice names the first household's tier, as the game's own would
            let first = r.fever_houses.first().and_then(|id| game.sim.buildings.iter().find(|b| b.id == *id));
            let tier = first
                .and_then(|b| b.house.as_ref())
                .and_then(|h| game.sim.registry.tiers.get(&h.tier_id))
                .map(|t| t.name.clone())
                .unwrap_or_else(|| "Townsfolk".into());
            let tended = first.is_some_and(|b| game.sim.fire_cover(b, "physician"));
            let place = if tier.ends_with('s') { format!("a {}' household", tier) } else { format!("a {}'s household", tier) };
            ui.status_banner = Some((
                if tended {
                    format!("Fever in {}. The physician is on the way.", place)
                } else {
                    format!("Fever in {}, out of the physician's reach.", place)
                },
                30.0,
            ));
            if step == 420 {
                let path = r.out_dir.join("fever_and_the_physician.png");
                commands.spawn(Screenshot::primary_window()).observe(save_to_disk(path));
            }
        }
        // The garden square on a bright morning: fountain, statue, trees, hedges and flowers
        422 | 428 | 430 if !r.verify_ui && !r.siege_only => {
            ui.popups.clear();
            if step == 422 {
                game.sim.douse_all_fires();
                game.sim.cure_all_fevers();
                ui.status_banner = None;
                sky.fixed_time = Some(0.36);
                let (sx, sz) = r.square_at.unwrap_or((r.center_x, r.center_z));
                rig.focus = Vec3::new(sx + 0.8, 0.4, sz + 0.4);
                rig.target_focus = rig.focus;
                rig.distance = 9.0;
                rig.target_distance = 9.0;
                rig.yaw = 0.55;
                rig.target_yaw = 0.55;
                rig.pitch = 0.56;
                rig.target_pitch = 0.56;
            }
            if step == 430 {
                let path = r.out_dir.join("a_fountain_in_the_square.png");
                commands.spawn(Screenshot::primary_window()).observe(save_to_disk(path));
            }
        }
        // A pirate sloop off the point, under the guns of the harbour battery
        432 | 436 | 438 | 440 if !r.verify_ui && !r.siege_only => {
            ui.popups.clear();
            if step == 432 {
                game.sim.douse_all_fires();
                game.sim.cure_all_fevers();
                sky.fixed_time = Some(0.58);
                if let Some((bx, bz)) = r.battery_at {
                    let water = |sim: &sim_core::Simulation, x: i32, y: i32| {
                        (-1..=1).all(|oy| {
                            (-1..=1).all(|ox| {
                                sim.map.in_bounds(x + ox, y + oy)
                                    && matches!(
                                        sim.map.get((x + ox) as u16, (y + oy) as u16).terrain,
                                        TerrainKind::Water | TerrainKind::DeepWater
                                    )
                            })
                        })
                    };
                    let spot = (5..9)
                        .flat_map(|rad: i32| {
                            (0..24).map(move |k| {
                                let a = k as f32 * std::f32::consts::TAU / 24.0;
                                (bx as i32 + (a.cos() * rad as f32) as i32, bz as i32 + (a.sin() * rad as f32) as i32)
                            })
                        })
                        .find(|&(x, y)| water(&game.sim, x, y))
                        .map(|(x, y)| (x as f32 + 0.5, y as f32 + 0.5));
                    if let Some((sx, sz)) = spot {
                        if let Some(id) = game.sim.spawn_unit("pirate_sloop", UnitFaction::Raider, sx, sz) {
                            if let Some(u) = game.sim.units.iter_mut().find(|u| u.id == id) {
                                u.name = "Pirate Sloop".into();
                                u.order = sim_core::UnitOrder::Patrol { ax: sx, ay: sz, bx: sx, by: sz, to_b: false };
                            }
                            game.sim.pirates.ship_id = Some(id);
                            game.sim.pirates.fleeing = false;
                            game.sim.pirates.remaining = 99_999.0;
                            game.sim.pirates.toll_in = 99_999.0;
                        }
                        // From the land side, the battery in front and the sloop beyond it
                        let yaw = (bx - sx).atan2(bz - sz) + 0.45;
                        rig.focus = Vec3::new(bx + (sx - bx) * 0.52, 0.3, bz + (sz - bz) * 0.52);
                        rig.target_focus = rig.focus;
                        rig.distance = 8.4;
                        rig.target_distance = 8.4;
                        rig.yaw = yaw;
                        rig.target_yaw = yaw;
                        rig.pitch = 0.50;
                        rig.target_pitch = 0.50;
                    } else {
                        eprintln!("showcase: no open water before the battery");
                    }
                }
            }
            // The gunners fire a few frames before the picture, so their smoke is in it
            if step == 436 {
                if let Some((bx, bz)) = r.battery_at {
                    if let Some(b) = game.sim.buildings.iter_mut().find(|b| {
                        b.def_id == "harbour_battery" && (b.center().0 - bx).abs() < 0.1 && (b.center().1 - bz).abs() < 0.1
                    }) {
                        b.behavior_cooldown = 0.0;
                    }
                }
            }
            // She stays to be painted: the gunners' hits do not drive her off yet
            if let Some(id) = game.sim.pirates.ship_id {
                if let Some(u) = game.sim.units.iter_mut().find(|u| u.id == id) {
                    u.hp = u.max_hp;
                }
            }
            ui.status_banner = Some((
                "A pirate sloop stands in toward the harbour, under the battery's guns.".to_string(),
                30.0,
            ));
            if step == 440 {
                let path = r.out_dir.join("pirates_off_the_point.png");
                commands.spawn(Screenshot::primary_window()).observe(save_to_disk(path));
            }
        }
        // The Cathedral with its spire going up in scaffolding, and its stages in the inspector
        442 | 448 | 450 if !r.verify_ui && !r.siege_only => {
            ui.popups.clear();
            if step == 442 {
                if let Some(id) = game.sim.pirates.ship_id.take() {
                    game.sim.units.retain(|u| u.id != id);
                }
                ui.status_banner = None;
                sky.fixed_time = Some(0.40);
                if let Some(cid) = r.cathedral_id {
                    if let Some(b) = game.sim.buildings.iter_mut().find(|b| b.id == cid) {
                        b.stage = 3;
                        b.raising = 52.0;
                        let (cx, cz) = b.center();
                        rig.focus = Vec3::new(cx - 1.2, 1.7, cz + 0.6);
                        rig.target_focus = rig.focus;
                        rig.distance = 9.4;
                        rig.target_distance = 9.4;
                        rig.yaw = 0.62;
                        rig.target_yaw = 0.62;
                        rig.pitch = 0.36;
                        rig.target_pitch = 0.36;
                    }
                    ui.selected_building_id = Some(cid);
                }
            }
            // The masons keep at it while the picture is taken
            if let Some(cid) = r.cathedral_id {
                if let Some(b) = game.sim.buildings.iter_mut().find(|b| b.id == cid) {
                    b.raising = b.raising.max(30.0);
                }
            }
            ui.status_banner = Some((
                "The masons begin work on the Cathedral: the spire and its bells.".to_string(),
                30.0,
            ));
            if step == 450 {
                let path = r.out_dir.join("the_cathedral_rising.png");
                commands.spawn(Screenshot::primary_window()).observe(save_to_disk(path));
            }
        }
        // The title screen, on its page for founding a new realm under a charter
        452 if !r.verify_ui && !r.siege_only && !r.era_only => {
            if let Some(id) = game.sim.pirates.ship_id.take() {
                game.sim.units.retain(|u| u.id != id);
            }
            if let Some(cid) = r.cathedral_id {
                if let Some(b) = game.sim.buildings.iter_mut().find(|b| b.id == cid) {
                    b.stage = 4;
                    b.raising = 0.0;
                }
            }
            game.sim.douse_all_fires();
            game.sim.cure_all_fevers();
            ui.selected_building_id = None;
            ui.status_banner = None;
            ui.status_banner = None;
            sky.fixed_time = Some(crate::sky::AFTERNOON);
            ui.show_title = true;
            ui.title_from_game = false;
            ui.title_page = crate::title::PAGE_FOUND;
            ui.new_charter = sim_core::CharterKind::LongRoad;
            ui.new_seed = 1503;
            rig.focus = Vec3::new(r.center_x + 1.0, 0.0, r.center_z - 1.0);
            rig.target_focus = rig.focus;
            rig.distance = 21.0;
            rig.target_distance = 21.0;
            rig.yaw = 2.6;
            rig.target_yaw = 2.6;
            rig.pitch = 0.50;
            rig.target_pitch = 0.50;
        }
        467 if !r.verify_ui && !r.siege_only && !r.era_only => {
            let path = r.out_dir.join("title_screen.png");
            commands.spawn(Screenshot::primary_window()).observe(save_to_disk(path));
        }
        472 if !r.verify_ui => {
            exit.write(AppExit::Success);
        }
        _ => {}
    }
}
