use crate::registry::ContentRegistry;
use crate::sim::{PlacementResult, SimCommand, Simulation};
use crate::world::TerrainKind;
use std::path::PathBuf;

fn packs_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .join("data")
        .join("packs")
}

#[test]
fn test_plug_and_play_pack_loading_base_only_vs_expansion() {
    let dir = packs_path();

    // Load only the Anno 1503 pilot pack
    let base_only = ContentRegistry::load_from_dir(&dir, Some(&["anno1503_pilot".into()])).unwrap();
    assert!(base_only.buildings.contains_key("woodcutter"));
    assert!(base_only.buildings.contains_key("stonemason"));
    assert!(!base_only.buildings.contains_key("metal_forge"));
    assert!(!base_only.buildings.contains_key("academy"));
    assert!(!base_only.tiers.contains_key("merchants"));
    assert!(base_only.tiers["settlers"].required_buildings.is_empty());

    // Load both base + AoE Forge/Academy expansion pack
    let expanded = ContentRegistry::load_from_dir(&dir, None).unwrap();
    assert!(expanded.buildings.contains_key("metal_forge"));
    assert!(expanded.buildings.contains_key("academy"));
    assert!(expanded.buildings.contains_key("archery_range"));
    assert!(expanded.resources.contains_key("steel"));
    assert!(expanded.resources.contains_key("manuscripts"));
    assert!(expanded.professions.contains_key("crossbowman"));
    assert!(expanded.tiers.contains_key("merchants"));

    // Verify tier_patches injected Metal Forge & Royal Academy into Settlers -> Citizens progression!
    let settlers = &expanded.tiers["settlers"];
    assert!(settlers.required_buildings.contains(&"metal_forge".to_string()));
    assert!(settlers.required_buildings.contains(&"academy".to_string()));
    assert!(settlers
        .service_needs
        .iter()
        .any(|s| s.service_tag == "academy"));
}

#[test]
fn test_anno1503_wuselfaktor_woodcutter_and_cart_delivery() {
    let mut sim = Simulation::new(packs_path(), None, 42, true).unwrap();
    let initial_wood = *sim.stockpile.get("wood").unwrap();

    // Find a valid woodcutter spot near forest within Contor radius
    let mut placed = false;
    let (hx, hy) = sim.map.starter_hub_tile;
    'outer: for dy in -9_i32..=9 {
        for dx in -9_i32..=9 {
            let tx = (hx as i32 + dx).max(1) as u16;
            let ty = (hy as i32 + dy).max(1) as u16;
            if sim.can_place_building("woodcutter", tx, ty) == PlacementResult::Ok {
                sim.issue_command(SimCommand::PlaceBuilding {
                    def_id: "woodcutter".into(),
                    tile_x: tx,
                    tile_y: ty,
                })
                .unwrap();
                placed = true;
                break 'outer;
            }
        }
    }
    assert!(placed, "Should find a valid spot for Woodcutter near starter hub");

    let wood_cost = sim.registry.buildings["woodcutter"].resource_cost["wood"];
    let after_place_wood = *sim.stockpile.get("wood").unwrap();
    assert_eq!(after_place_wood, initial_wood - wood_cost);

    // Step 45 seconds of game time: Woodcutter harvests -> Cart hauls -> Stockpile increases!
    for _ in 0..450 {
        sim.step(0.1);
    }
    let after_sim_wood = *sim.stockpile.get("wood").unwrap();
    assert!(
        after_sim_wood > after_place_wood,
        "Woodcutter + Market Cart should deliver wood into stockpile ({} -> {})",
        after_place_wood,
        after_sim_wood
    );
}

#[test]
fn test_houses_food_stall_and_save_load_roundtrip() {
    let mut sim = Simulation::new(packs_path(), None, 7, true).unwrap();
    let (hx, hy) = sim.map.starter_hub_tile;

    // Place a Marketplace or Food Stall + 2 Pioneer Houses
    let mut house_placed = 0;
    for dy in -8_i32..=8 {
        for dx in -8_i32..=8 {
            if house_placed >= 2 {
                break;
            }
            let tx = (hx as i32 + dx).max(1) as u16;
            let ty = (hy as i32 + dy).max(1) as u16;
            if sim.can_place_building("pioneer_house", tx, ty) == PlacementResult::Ok {
                sim.issue_command(SimCommand::PlaceBuilding {
                    def_id: "pioneer_house".into(),
                    tile_x: tx,
                    tile_y: ty,
                })
                .unwrap();
                house_placed += 1;
            }
        }
    }
    assert_eq!(house_placed, 2);

    // Place a Food Stall nearby
    let mut stall_placed = false;
    'stall: for dy in -8_i32..=8 {
        for dx in -8_i32..=8 {
            let tx = (hx as i32 + dx).max(1) as u16;
            let ty = (hy as i32 + dy).max(1) as u16;
            if sim.can_place_building("food_stall", tx, ty) == PlacementResult::Ok {
                sim.issue_command(SimCommand::PlaceBuilding {
                    def_id: "food_stall".into(),
                    tile_x: tx,
                    tile_y: ty,
                })
                .unwrap();
                stall_placed = true;
                break 'stall;
            }
        }
    }
    assert!(stall_placed);

    // Run 20s and verify population grows & save/load preserves state
    for _ in 0..200 {
        sim.step(0.1);
    }
    assert!(sim.economy.total_population >= 4);

    let json = sim.save_json().unwrap();
    let loaded = Simulation::load_json(&json).unwrap();
    assert_eq!(loaded.buildings.len(), sim.buildings.len());
    assert_eq!(loaded.economy.total_population, sim.economy.total_population);

    // Ensure map has all key deposit types generated on Island 1
    let has_stone = loaded
        .map
        .tiles
        .iter()
        .any(|t| t.island_id == 1 && t.terrain == TerrainKind::StoneDeposit);
    let has_iron = loaded
        .map
        .tiles
        .iter()
        .any(|t| t.island_id == 1 && t.terrain == TerrainKind::IronDeposit);
    assert!(has_stone && has_iron);
}

#[test]
fn test_pioneer_to_settler_upgrade_and_forge_aura_plugin() {
    let mut sim = Simulation::new(packs_path(), None, 99, true).unwrap();
    let (hx, hy) = sim.map.starter_hub_tile;

    let place_near = |sim: &mut Simulation, def_id: &str| -> bool {
        let mut candidates = Vec::new();
        for dy in -11_i32..=11 {
            for dx in -11_i32..=11 {
                let tx = (hx as i32 + dx).clamp(1, sim.map.width as i32 - 4) as u16;
                let ty = (hy as i32 + dy).clamp(1, sim.map.height as i32 - 4) as u16;
                candidates.push((dx * dx + dy * dy, tx, ty));
            }
        }
        candidates.sort_by_key(|c| c.0);
        for (_, tx, ty) in candidates {
            if sim.can_place_building(def_id, tx, ty) == PlacementResult::Ok {
                sim.issue_command(SimCommand::PlaceBuilding {
                    def_id: def_id.into(),
                    tile_x: tx,
                    tile_y: ty,
                })
                .unwrap();
                return true;
            }
        }
        false
    };

    assert!(place_near(&mut sim, "marketplace"));
    // Build 3 Pioneer Houses + Food Stall to reach 12+ pop and unlock Chapel & Cloth
    for _ in 0..3 {
        assert!(place_near(&mut sim, "pioneer_house"));
    }
    assert!(place_near(&mut sim, "food_stall"));
    *sim.stockpile.entry("fish".into()).or_insert(0) += 40;
    *sim.stockpile.entry("cloth".into()).or_insert(0) += 40;
    *sim.stockpile.entry("wood".into()).or_insert(0) += 40;
    *sim.stockpile.entry("tools".into()).or_insert(0) += 20;

    for _ in 0..250 {
        sim.step(0.1);
    }
    assert!(sim.economy.total_population >= 12);

    // Place Chapel + Cloth Stall so houses can upgrade to Settlers
    assert!(place_near(&mut sim, "chapel"));
    assert!(place_near(&mut sim, "cloth_stall"));

    for _ in 0..400 {
        sim.step(0.1);
    }
    assert!(
        sim.economy.highest_tier_order >= 2,
        "Houses should evolve from Pioneers to Settlers! (pop={}, tier={})",
        sim.economy.total_population,
        sim.economy.highest_tier_id
    );

    // Verify plug-and-play Metal Forge + Toolmaker aura boost
    assert!(place_near(&mut sim, "toolmaker"));
    let (tm_x, tm_y) = sim
        .buildings
        .iter()
        .find(|b| b.def_id == "toolmaker")
        .map(|b| (b.tile_x as i32, b.tile_y as i32))
        .unwrap();
    let mut forge_placed = false;
    let mut fcands = Vec::new();
    for dy in -6_i32..=6 {
        for dx in -6_i32..=6 {
            let tx = (tm_x + dx).clamp(1, sim.map.width as i32 - 4) as u16;
            let ty = (tm_y + dy).clamp(1, sim.map.height as i32 - 4) as u16;
            fcands.push((dx * dx + dy * dy, tx, ty));
        }
    }
    fcands.sort_by_key(|c| c.0);
    for (_, tx, ty) in fcands {
        if sim.can_place_building("metal_forge", tx, ty) == PlacementResult::Ok {
            sim.issue_command(SimCommand::PlaceBuilding {
                def_id: "metal_forge".into(),
                tile_x: tx,
                tile_y: ty,
            })
            .unwrap();
            forge_placed = true;
            break;
        }
    }
    assert!(forge_placed, "Should place Metal Forge near Toolmaker");
    sim.step(0.1);
    let tm = sim.buildings.iter().find(|b| b.def_id == "toolmaker").unwrap();
    assert!(
        tm.speed_multiplier >= 1.19,
        "Metal Forge plug-in aura should boost Toolmaker speed (got {})",
        tm.speed_multiplier
    );
}

#[test]
fn test_production_chain_lookup_for_tools_and_all_resources() {
    let reg = ContentRegistry::load_from_dir(&packs_path(), None).unwrap();

    let tools_chain: Vec<String> = reg
        .production_chain_for_resource("tools")
        .into_iter()
        .map(|s| s.building_id)
        .collect();
    assert_eq!(
        tools_chain,
        vec![
            "woodcutter",
            "charcoal_burner",
            "ore_mine",
            "ore_smelter",
            "toolmaker"
        ]
    );

    let steel_chain: Vec<String> = reg
        .production_chain_for_resource("steel")
        .into_iter()
        .map(|s| s.building_id)
        .collect();
    assert_eq!(
        steel_chain,
        vec![
            "woodcutter",
            "charcoal_burner",
            "ore_mine",
            "ore_smelter",
            "metal_forge"
        ]
    );

    let bricks_chain: Vec<String> = reg
        .production_chain_for_resource("bricks")
        .into_iter()
        .map(|s| s.building_id)
        .collect();
    assert_eq!(bricks_chain, vec!["stonemason", "brickworks"]);
}

#[test]
fn test_tool_pipeline_stalls_without_charcoal_burner_then_works_with_it() {
    let mut sim = Simulation::new(packs_path(), None, 99, true).unwrap();
    let (hx, hy) = sim.map.starter_hub_tile;

    // Unlock Settlers tier by upgrading pioneer houses
    let place_near = |sim: &mut Simulation, def_id: &str, cx: i32, cy: i32, radius: i32| -> Option<u32> {
        let mut candidates = Vec::new();
        for dy in -radius..=radius {
            for dx in -radius..=radius {
                let tx = (cx + dx).clamp(1, sim.map.width as i32 - 4) as u16;
                let ty = (cy + dy).clamp(1, sim.map.height as i32 - 4) as u16;
                candidates.push((dx * dx + dy * dy, tx, ty));
            }
        }
        candidates.sort_by_key(|c| c.0);
        for (_, tx, ty) in candidates {
            if sim.can_place_building(def_id, tx, ty) == PlacementResult::Ok {
                sim.issue_command(SimCommand::PlaceBuilding {
                    def_id: def_id.into(),
                    tile_x: tx,
                    tile_y: ty,
                })
                .unwrap();
                return sim.buildings.last().map(|b| b.id);
            }
        }
        None
    };

    *sim.stockpile.entry("fish".into()).or_insert(0) += 60;
    *sim.stockpile.entry("cloth".into()).or_insert(0) += 60;
    *sim.stockpile.entry("wood".into()).or_insert(0) += 100;
    *sim.stockpile.entry("stone".into()).or_insert(0) += 60;
    *sim.stockpile.entry("tools".into()).or_insert(0) += 40;
    sim.economy.gold = 3000.0;

    for _ in 0..3 {
        place_near(&mut sim, "pioneer_house", hx as i32 + 5, hy as i32 - 4, 8).unwrap();
    }
    for _ in 0..250 {
        sim.step(0.1);
    }
    place_near(&mut sim, "chapel", hx as i32 + 5, hy as i32 - 4, 9).unwrap();
    place_near(&mut sim, "cloth_stall", hx as i32 + 5, hy as i32 - 4, 9).unwrap();
    for _ in 0..400 {
        sim.step(0.1);
    }
    assert!(sim.economy.highest_tier_order >= 2);

    // Find iron deposit on Island 1 and ensure a Marketplace covers it
    let (ix, iy) = sim
        .map
        .tiles
        .iter()
        .find(|t| t.island_id == 1 && t.terrain == TerrainKind::IronDeposit)
        .map(|t| (t.x as i32, t.y as i32))
        .unwrap();
    let market_id = place_near(&mut sim, "marketplace", ix, iy, 6).unwrap();

    // Helper to connect a building to the Marketplace with Dirt Roads (strict_roads = true)
    let connect_roads = |sim: &mut Simulation, hub_id: u32, target_id: u32| {
        let hub = sim.buildings.iter().find(|b| b.id == hub_id).unwrap().clone();
        let target = sim.buildings.iter().find(|b| b.id == target_id).unwrap().clone();
        if hub.is_adjacent_to(&target) {
            return;
        }
        let starts = hub.adjacent_open_tiles(&sim.map);
        let goals = target.adjacent_open_tiles(&sim.map);
        if let Some(&s) = starts.first() {
            if let Some(path) = crate::logistics::find_land_path_to_any(&sim.map, s, &goals) {
                for (px, py) in path
                    .into_iter()
                    .chain(std::iter::once((s.0 as f32 + 0.5, s.1 as f32 + 0.5)))
                {
                    let rx = px as u16;
                    let ry = py as u16;
                    if sim.can_place_building("road", rx, ry) == PlacementResult::Ok {
                        let _ = sim.issue_command(SimCommand::PlaceBuilding {
                            def_id: "road".into(),
                            tile_x: rx,
                            tile_y: ry,
                        });
                    }
                }
            }
        }
    };

    // Build what the player assumed was enough: Iron Ore Mine + Ore Smelter + Toolmaker (no Charcoal Burner!)
    let mine_id = place_near(&mut sim, "ore_mine", ix, iy, 3).unwrap();
    let smelter_id = place_near(&mut sim, "ore_smelter", ix, iy, 8).unwrap();
    let tm_id = place_near(&mut sim, "toolmaker", ix, iy, 8).unwrap();
    connect_roads(&mut sim, market_id, mine_id);
    connect_roads(&mut sim, market_id, smelter_id);
    connect_roads(&mut sim, market_id, tm_id);

    // Drain tools & charcoal to 0 to simulate running out
    sim.stockpile.insert("tools".into(), 0);
    sim.stockpile.insert("charcoal".into(), 0);
    sim.stockpile.insert("iron".into(), 0);

    for _ in 0..250 {
        sim.step(0.1);
    }
    assert_eq!(
        *sim.stockpile.get("tools").unwrap_or(&0),
        0,
        "Without Charcoal Burner, Toolmaker should produce 0 tools"
    );
    let smelter = sim.buildings.iter().find(|b| b.id == smelter_id).unwrap();
    let (diag, is_warn) = sim.building_diagnostic(smelter).unwrap();
    assert!(is_warn && diag.contains("Charcoal"), "Expected Charcoal stall diagnostic, got: {}", diag);

    // Buy 1 Tool at Coastal Contor to unstick the town and build the missing Charcoal Burner!
    sim.issue_command(SimCommand::TradeResource {
        resource_id: "tools".into(),
        delta: 1,
    })
    .unwrap();
    let cb_id = place_near(&mut sim, "charcoal_burner", ix, iy, 8).unwrap();
    connect_roads(&mut sim, market_id, cb_id);

    for _ in 0..800 {
        sim.step(0.1);
    }
    assert!(
        *sim.stockpile.get("tools").unwrap_or(&0) > 0,
        "With Charcoal Burner added, full chain should deliver tools to stockpile! stockpile={:?}",
        sim.stockpile
    );
}

#[test]
fn test_demolish_refunds_partial_gold_and_goods() {
    let mut sim = Simulation::new(packs_path(), None, 42, true).unwrap();
    let (hx, hy) = sim.map.starter_hub_tile;

    // Place a Woodcutter (costs 40g, 2 wood, 1 tool)
    let mut placed_pos = None;
    'find: for dy in -9_i32..=9 {
        for dx in -9_i32..=9 {
            let tx = (hx as i32 + dx).max(1) as u16;
            let ty = (hy as i32 + dy).max(1) as u16;
            if sim.can_place_building("woodcutter", tx, ty) == PlacementResult::Ok {
                sim.issue_command(SimCommand::PlaceBuilding {
                    def_id: "woodcutter".into(),
                    tile_x: tx,
                    tile_y: ty,
                })
                .unwrap();
                placed_pos = Some((tx, ty));
                break 'find;
            }
        }
    }
    let (tx, ty) = placed_pos.unwrap();
    let gold_after_build = sim.economy.gold;
    let wood_after_build = sim.stockpile["wood"];
    let tools_after_build = sim.stockpile["tools"];

    sim.issue_command(SimCommand::DemolishBuilding {
        tile_x: tx,
        tile_y: ty,
    })
    .unwrap();

    assert_eq!(sim.economy.gold, gold_after_build + 20.0);
    assert_eq!(sim.stockpile["wood"], wood_after_build + 1);
    assert_eq!(sim.stockpile["tools"], tools_after_build + 1);

    // Last Coastal Contor cannot be demolished
    assert!(sim
        .issue_command(SimCommand::DemolishBuilding {
            tile_x: hx,
            tile_y: hy
        })
        .is_err());
}

#[test]
fn test_contor_trade_and_no_arbitrage() {
    let mut sim = Simulation::new(packs_path(), None, 42, true).unwrap();
    let start_gold = sim.economy.gold;
    let start_tools = sim.stockpile["tools"];
    let buy_p = sim.registry.resource_buy_price("tools");
    let sell_p = sim.registry.resource_sell_price("tools");

    sim.issue_command(SimCommand::TradeResource {
        resource_id: "tools".into(),
        delta: 2,
    })
    .unwrap();
    assert_eq!(sim.stockpile["tools"], start_tools + 2);
    assert_eq!(sim.economy.gold, start_gold - (buy_p * 2) as f32);

    sim.issue_command(SimCommand::TradeResource {
        resource_id: "tools".into(),
        delta: -1,
    })
    .unwrap();
    assert_eq!(sim.stockpile["tools"], start_tools + 1);
    assert_eq!(
        sim.economy.gold,
        start_gold - (buy_p * 2) as f32 + sell_p as f32
    );

    // Ensure no recipe allows buying inputs at Contor, crafting, and selling output at a profit
    for def in sim.registry.buildings.values() {
        if def.inputs.is_empty() || def.outputs.is_empty() {
            continue;
        }
        let input_buy: i32 = def
            .inputs
            .iter()
            .map(|(r, &amt)| sim.registry.resource_buy_price(r) * amt)
            .sum();
        let output_sell: i32 = def
            .outputs
            .iter()
            .map(|(r, &amt)| sim.registry.resource_sell_price(r) * amt)
            .sum();
        assert!(
            output_sell < input_buy,
            "Building '{}' has trade arbitrage: buy inputs={}g, sell outputs={}g",
            def.id,
            input_buy,
            output_sell
        );
    }
}

#[test]
fn test_npc_micro_profiles_and_partial_freewill() {
    let mut sim = Simulation::new(packs_path(), None, 42, true).unwrap();

    // Every spawned Shopper, Harvester, and non-ship Unit should have a styled NpcProfile
    let shopper = sim
        .actors
        .iter()
        .find(|a| a.kind == crate::logistics::ActorKind::Shopper)
        .expect("Starter hamlet should have a shopper");
    let prof = shopper.profile.as_ref().expect("Shopper should have NpcProfile");
    assert!(!prof.name.is_empty());
    assert_eq!(prof.traits.len(), 2);

    let villager = sim
        .units
        .iter()
        .find(|u| u.profession_id == "villager")
        .expect("Starter hamlet should have a villager");
    assert!(villager.profile.is_some());

    // Apply external Mini-LLM partial freewill command
    let sid = shopper.id;
    sim.issue_command(SimCommand::ApplyNpcFreewill {
        is_unit: false,
        entity_id: sid,
        intent: crate::npc::FreewillIntent::StrollCoast,
        mood: "curious".into(),
        thought: "Checking the incoming supply ships at the Contor.".into(),
    })
    .unwrap();

    let updated = sim.actors.iter().find(|a| a.id == sid).unwrap();
    let up = updated.profile.as_ref().unwrap();
    assert_eq!(up.intent, crate::npc::FreewillIntent::StrollCoast);
    assert_eq!(up.mood, "curious");
    assert!(up.llm_driven);
    assert!(up.memories.iter().any(|m| m.contains("supply ships")));
}

#[test]
fn test_huge_archipelago_and_secret_discovery() {
    let (w, h) = crate::world::MapSizePreset::Huge.dimensions();
    let mut sim = Simulation::new_with_size(packs_path(), None, 777, true, w, h).unwrap();

    assert_eq!(sim.map.width, 192);
    assert_eq!(sim.map.height, 144);
    assert!(
        sim.map.secrets.len() >= 12,
        "Huge archipelago should spawn many hidden secrets, got {}",
        sim.map.secrets.len()
    );

    // Distinct islands across the huge archipelago
    let unique_islands: std::collections::HashSet<u16> = sim
        .map
        .tiles
        .iter()
        .filter(|t| t.island_id > 0)
        .map(|t| t.island_id)
        .collect();
    assert!(
        unique_islands.len() >= 6,
        "Huge map should generate many islands, got {}",
        unique_islands.len()
    );

    // Move a player unit right next to the first unclaimed secret and step once
    let sec = sim.map.secrets[0].clone();
    assert!(!sec.claimed);
    let gold_before = sim.economy.gold;
    let unit = sim
        .units
        .iter_mut()
        .find(|u| u.faction == crate::units::UnitFaction::Player)
        .unwrap();
    unit.x = sec.x as f32 + 0.5;
    unit.y = sec.y as f32 + 0.5;

    sim.step(0.5);

    assert!(sim.map.secrets[0].claimed, "Player unit should claim nearby secret");
    assert!(
        sim.economy.gold >= gold_before + sec.gold_reward as f32 - 20.0,
        "Claiming secret should grant gold reward"
    );
    assert!(
        sim.map.get(sec.x, sec.y).explored,
        "Claiming secret should reveal surrounding area"
    );
}

#[test]
fn test_strict_roads_no_underwater_walking_and_balanced_food() {
    let mut sim = Simulation::new(packs_path(), None, 42, true).unwrap();
    assert!(sim.strict_roads, "Strict Dirt Roads should default ON");

    // 1. Land unit ordered straight into DeepWater must NOT walk underwater!
    let scout = sim
        .units
        .iter()
        .find(|u| u.profession_id == "scout")
        .unwrap()
        .clone();
    let deep_water = sim
        .map
        .tiles
        .iter()
        .find(|t| t.terrain == TerrainKind::DeepWater)
        .unwrap();
    let (wx, wy) = (deep_water.x, deep_water.y);
    sim.issue_command(SimCommand::CommandUnitsMove {
        unit_ids: vec![scout.id],
        x: wx as f32 + 0.5,
        y: wy as f32 + 0.5,
    })
    .unwrap();
    for _ in 0..80 {
        sim.step(0.1);
    }
    let scout_after = sim.units.iter().find(|u| u.id == scout.id).unwrap();
    let t_after = sim.map.get(scout_after.x as u16, scout_after.y as u16);
    assert!(
        t_after.terrain.is_walkable_land(),
        "Land unit must NEVER walk into water or mountains! Found {:?}",
        t_after.terrain
    );

    // 2. Unconnected workshop (no Dirt Road) shows 'No Dirt Road' diagnostic under strict_roads
    let (hx, hy) = sim.map.starter_hub_tile;
    let mut isolated_id = None;
    for dy in -10_i32..=10 {
        for dx in -10_i32..=10 {
            let tx = (hx as i32 + dx).clamp(1, sim.map.width as i32 - 4) as u16;
            let ty = (hy as i32 + dy).clamp(1, sim.map.height as i32 - 4) as u16;
            if sim.can_place_building("charcoal_burner", tx, ty) == PlacementResult::Ok {
                // Pick a tile not touching any road or hub
                let near_road_or_hub = (-1..=2).any(|oy| {
                    (-1..=2).any(|ox| {
                        let nx = (tx as i32 + ox).clamp(0, sim.map.width as i32 - 1) as u16;
                        let ny = (ty as i32 + oy).clamp(0, sim.map.height as i32 - 1) as u16;
                        let tt = sim.map.get(nx, ny);
                        tt.has_road || tt.building_id.is_some()
                    })
                });
                if !near_road_or_hub {
                    sim.issue_command(SimCommand::PlaceBuilding {
                        def_id: "charcoal_burner".into(),
                        tile_x: tx,
                        tile_y: ty,
                    })
                    .unwrap();
                    isolated_id = sim.buildings.last().map(|b| b.id);
                    break;
                }
            }
        }
        if isolated_id.is_some() {
            break;
        }
    }
    if let Some(bid) = isolated_id {
        sim.step(0.1);
        let b = sim.buildings.iter().find(|b| b.id == bid).unwrap();
        let (diag, is_warn) = sim.building_diagnostic(b).unwrap();
        assert!(
            is_warn && diag.contains("No Dirt Road"),
            "Expected No Dirt Road warning on isolated workshop, got: {}",
            diag
        );
    }

    // 3. Balanced food consumption: when Meat >> Fish, houses draw from Meat first instead of draining Fish to 0
    for b in &mut sim.buildings {
        if let Some(h) = &mut b.house {
            h.residents = 8.0;
        }
    }
    sim.stockpile.insert("fish".into(), 10);
    sim.stockpile.insert("meat".into(), 200);
    for _ in 0..450 {
        sim.step(0.1);
    }
    let fish_after = *sim.stockpile.get("fish").unwrap_or(&0);
    let meat_after = *sim.stockpile.get("meat").unwrap_or(&0);
    assert!(
        meat_after < 200 && fish_after >= 10,
        "Houses should consume larger Meat reserve before draining Fish! fish={fish_after}, meat={meat_after}"
    );
}

#[test]
fn test_starter_settlement_has_no_connectivity_warnings_across_seeds() {
    for &seed in &[1503_u64, 42, 7, 99, 777] {
        let sim = Simulation::new(packs_path(), None, seed, true).unwrap();
        for b in &sim.buildings {
            assert_eq!(
                b.connectivity_warning, None,
                "Starter building '{}' (id={}, seed={}) should be road-connected from Frame 1, got {:?}",
                b.def_id, b.id, seed, b.connectivity_warning
            );
        }
    }
}

#[test]
fn test_house_and_industry_connectivity_warnings_update_live() {
    use crate::economy::ConnectivityWarning;

    let mut sim = Simulation::new(packs_path(), None, 1503, true).unwrap();
    sim.economy.gold = 2000.0;
    *sim.stockpile.entry("wood".into()).or_insert(0) += 100;
    *sim.stockpile.entry("tools".into()).or_insert(0) += 20;
    // Pause simulation to verify connectivity warnings update immediately even while paused!
    sim.paused = true;

    let market = sim
        .buildings
        .iter()
        .find(|b| b.def_id == "marketplace")
        .expect("Starter marketplace should exist")
        .clone();
    let (mx, my) = market.center();

    // 1. Place an isolated Citizen House inside Marketplace range without touching roads/buildings
    let mut house_id = None;
    'find_house: for dy in -9_i32..=9 {
        for dx in -9_i32..=9 {
            let tx = (mx as i32 + dx).clamp(1, sim.map.width as i32 - 4) as u16;
            let ty = (my as i32 + dy).clamp(1, sim.map.height as i32 - 4) as u16;
            if sim.can_place_building("pioneer_house", tx, ty) != PlacementResult::Ok {
                continue;
            }
            let dist2 = (tx as f32 + 1.0 - mx).powi(2) + (ty as f32 + 1.0 - my).powi(2);
            if dist2 > 11.0 * 11.0 {
                continue;
            }
            let touches_road_or_bld = (-1..=2).any(|oy| {
                (-1..=2).any(|ox| {
                    let nx = (tx as i32 + ox).clamp(0, sim.map.width as i32 - 1) as u16;
                    let ny = (ty as i32 + oy).clamp(0, sim.map.height as i32 - 1) as u16;
                    let tt = sim.map.get(nx, ny);
                    tt.has_road || tt.building_id.is_some()
                })
            });
            if !touches_road_or_bld {
                sim.issue_command(SimCommand::PlaceBuilding {
                    def_id: "pioneer_house".into(),
                    tile_x: tx,
                    tile_y: ty,
                })
                .unwrap();
                house_id = sim.buildings.last().map(|b| b.id);
                break 'find_house;
            }
        }
    }
    let house_id = house_id.expect("Should find isolated house spot within Marketplace range");

    let h = sim.buildings.iter().find(|b| b.id == house_id).unwrap();
    assert_eq!(
        h.connectivity_warning,
        Some(ConnectivityWarning::NoRoadToMarketplace),
        "Isolated house inside Marketplace range must warn NoRoadToMarketplace"
    );
    let (h_diag, h_warn) = sim.building_diagnostic(h).unwrap();
    assert!(h_warn && h_diag.contains("No Dirt Road to Marketplace"));

    // 2. Connect the isolated house to the Marketplace with Dirt Roads (while still paused!)
    let house_clone = h.clone();
    let starts = market.adjacent_open_tiles(&sim.map);
    let goals = house_clone.adjacent_open_tiles(&sim.map);
    let path = crate::logistics::find_land_path_to_any(&sim.map, starts[0], &goals)
        .expect("Should find land path from Marketplace to isolated house");
    let mut laid_roads = Vec::new();
    for (px, py) in path
        .into_iter()
        .chain(std::iter::once((starts[0].0 as f32 + 0.5, starts[0].1 as f32 + 0.5)))
    {
        let rx = px as u16;
        let ry = py as u16;
        if sim.can_place_building("road", rx, ry) == PlacementResult::Ok {
            sim.issue_command(SimCommand::PlaceBuilding {
                def_id: "road".into(),
                tile_x: rx,
                tile_y: ry,
            })
            .unwrap();
            laid_roads.push((rx, ry));
        }
    }
    assert!(!laid_roads.is_empty(), "Should have laid at least one road tile");
    let h_conn = sim.buildings.iter().find(|b| b.id == house_id).unwrap();
    assert_eq!(
        h_conn.connectivity_warning, None,
        "House connected by Dirt Road to Marketplace should clear warning immediately"
    );

    // 3. Demolishing the road tile adjacent to the house restores the warning immediately
    let adj_road = h_conn.adjacent_road_tiles(&sim.map)[0];
    sim.issue_command(SimCommand::DemolishBuilding {
        tile_x: adj_road.0,
        tile_y: adj_road.1,
    })
    .unwrap();
    let h_broken = sim.buildings.iter().find(|b| b.id == house_id).unwrap();
    assert_eq!(
        h_broken.connectivity_warning,
        Some(ConnectivityWarning::NoRoadToMarketplace),
        "Breaking the house's Dirt Road should re-trigger NoRoadToMarketplace"
    );

    // 4. Isolated industry warns NoRoadToHub under strict_roads, clears when paused or relaxed off-road
    let mut ind_id = None;
    'find_ind: for dy in -10_i32..=10 {
        for dx in -10_i32..=10 {
            let tx = (mx as i32 + dx).clamp(1, sim.map.width as i32 - 4) as u16;
            let ty = (my as i32 + dy).clamp(1, sim.map.height as i32 - 4) as u16;
            if sim.can_place_building("woodcutter", tx, ty) != PlacementResult::Ok {
                continue;
            }
            let touches = (-1..=2).any(|oy| {
                (-1..=2).any(|ox| {
                    let nx = (tx as i32 + ox).clamp(0, sim.map.width as i32 - 1) as u16;
                    let ny = (ty as i32 + oy).clamp(0, sim.map.height as i32 - 1) as u16;
                    let tt = sim.map.get(nx, ny);
                    tt.has_road || tt.building_id.is_some()
                })
            });
            if !touches {
                sim.issue_command(SimCommand::PlaceBuilding {
                    def_id: "woodcutter".into(),
                    tile_x: tx,
                    tile_y: ty,
                })
                .unwrap();
                ind_id = sim.buildings.last().map(|b| b.id);
                break 'find_ind;
            }
        }
    }
    let ind_id = ind_id.expect("Should find isolated woodcutter spot");
    assert_eq!(
        sim.buildings.iter().find(|b| b.id == ind_id).unwrap().connectivity_warning,
        Some(ConnectivityWarning::NoRoadToHub)
    );

    // Pausing industry clears active failure warning
    sim.issue_command(SimCommand::TogglePauseBuilding {
        building_id: ind_id,
    })
    .unwrap();
    assert_eq!(
        sim.buildings.iter().find(|b| b.id == ind_id).unwrap().connectivity_warning,
        None
    );

    // Unpausing restores warning
    sim.issue_command(SimCommand::TogglePauseBuilding {
        building_id: ind_id,
    })
    .unwrap();
    assert_eq!(
        sim.buildings.iter().find(|b| b.id == ind_id).unwrap().connectivity_warning,
        Some(ConnectivityWarning::NoRoadToHub)
    );

    // Turning off strict roads clears industry road warning, while house STILL warns for no road to Marketplace
    sim.issue_command(SimCommand::SetStrictRoads(false)).unwrap();
    assert_eq!(
        sim.buildings.iter().find(|b| b.id == ind_id).unwrap().connectivity_warning,
        None
    );
    assert_eq!(
        sim.buildings.iter().find(|b| b.id == house_id).unwrap().connectivity_warning,
        Some(ConnectivityWarning::NoRoadToMarketplace)
    );

    // Turning strict roads back on restores industry warning, and save/load roundtrip keeps warnings intact
    sim.issue_command(SimCommand::SetStrictRoads(true)).unwrap();
    let json = sim.save_json().unwrap();
    let loaded = Simulation::load_json(&json).unwrap();
    assert_eq!(
        loaded.buildings.iter().find(|b| b.id == ind_id).unwrap().connectivity_warning,
        Some(ConnectivityWarning::NoRoadToHub)
    );
    assert_eq!(
        loaded.buildings.iter().find(|b| b.id == house_id).unwrap().connectivity_warning,
        Some(ConnectivityWarning::NoRoadToMarketplace)
    );

    // 5. Demolishing the Marketplace triggers NoMarketplaceInRange on houses still inside Contor territory
    sim.issue_command(SimCommand::DemolishBuilding {
        tile_x: market.tile_x,
        tile_y: market.tile_y,
    })
    .unwrap();
    let h_no_mkt = sim.buildings.iter().find(|b| b.id == house_id).unwrap();
    assert!(
        matches!(
            h_no_mkt.connectivity_warning,
            Some(ConnectivityWarning::NoMarketplaceInRange)
                | Some(ConnectivityWarning::OutsideTerritory)
        ),
        "Without a Marketplace in range, house should warn NoMarketplaceInRange or OutsideTerritory, got {:?}",
        h_no_mkt.connectivity_warning
    );
}

#[test]
fn test_npc_loneliness_complaints_and_llm_thought_persistence() {
    let mut sim = Simulation::new(packs_path(), None, 1337, true).unwrap();
    let shopper_idx = sim
        .actors
        .iter()
        .position(|a| a.kind == crate::logistics::ActorKind::Shopper && a.profile.is_some())
        .expect("Starter hamlet should have a shopper");
    let sid = sim.actors[shopper_idx].id;

    // 1. Apply an LLM thought and verify stepping 25s does NOT clobber it (120s TTL)
    sim.issue_command(SimCommand::ApplyNpcFreewill {
        is_unit: false,
        entity_id: sid,
        intent: crate::npc::FreewillIntent::Socialize,
        mood: "lonely".into(),
        thought: "Nobody to share a story with near the square.".into(),
    })
    .unwrap();

    for _ in 0..100 {
        sim.step(0.25); // 25.0 sim seconds
    }
    let after_25s = sim
        .actors
        .iter()
        .find(|a| a.id == sid)
        .unwrap()
        .profile
        .as_ref()
        .unwrap();
    assert!(
        after_25s.llm_driven,
        "LLM-driven thought should persist past 25s (120s TTL)"
    );
    assert_eq!(
        after_25s.thought,
        "Nobody to share a story with near the square."
    );

    // 2. Drain food & make shopper isolated -> complaints should reflect both food shortage and loneliness
    sim.stockpile.insert("fish".into(), 0);
    sim.stockpile.insert("meat".into(), 0);
    let rev_before = after_25s.state_revision;
    if let Some(a) = sim.actors.iter_mut().find(|a| a.id == sid) {
        a.x = 1.0;
        a.y = 1.0;
        if let Some(p) = &mut a.profile {
            p.loneliness = 0.72;
        }
    }
    sim.step(0.25);
    let updated = sim
        .actors
        .iter()
        .find(|a| a.id == sid)
        .unwrap()
        .profile
        .as_ref()
        .unwrap();
    assert!(
        updated.complaints.iter().any(|c| c.contains("food")),
        "Expected food complaint, got {:?}",
        updated.complaints
    );
    assert!(
        updated.complaints.iter().any(|c| c.contains("lonely")),
        "Expected loneliness complaint, got {:?}",
        updated.complaints
    );
    assert_ne!(
        updated.state_revision, rev_before,
        "state_revision should change when complaints appear"
    );

    // 3. Relieving loneliness via VisitTavern drops loneliness substantially
    let mut prof_clone = updated.clone();
    prof_clone.relieve_loneliness_for_intent(crate::npc::FreewillIntent::VisitTavern);
    assert!(
        prof_clone.loneliness < updated.loneliness - 0.35,
        "VisitTavern should strongly relieve loneliness"
    );
}
