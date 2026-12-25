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

    // Load only the base pack
    let base_only = ContentRegistry::load_from_dir(&dir, Some(&["dawn".into()])).unwrap();
    assert!(base_only.buildings.contains_key("woodcutter"));
    assert!(base_only.buildings.contains_key("stonemason"));
    assert!(!base_only.buildings.contains_key("metal_forge"));
    assert!(!base_only.buildings.contains_key("academy"));
    assert!(!base_only.tiers.contains_key("merchants"));
    assert!(base_only.tiers["settlers"].required_buildings.is_empty());

    // Load base + Forge & Academy expansion + Digital Age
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
fn test_woodcutter_harvest_and_cart_delivery() {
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

#[test]
fn test_grand_map_ai_cultures_diplomacy_and_naval_transport() {
    let (w, h) = crate::world::MapSizePreset::Grand.dimensions();
    assert_eq!((w, h), (256, 192));
    let mut sim = Simulation::new_with_size(packs_path(), None, 31415, true, w, h).unwrap();

    // 1. Multiple autonomous AI cultures generated on outer islands
    assert!(
        sim.cultures.len() >= 3,
        "Grand map should spawn at least 3 autonomous AI cultures, got {}",
        sim.cultures.len()
    );
    let first_cid = sim.cultures[0].id;
    let first_hub = sim.cultures[0].hub_tile;
    assert!(!sim.cultures[0].discovered);

    // Explore around the first AI culture's hub and step once -> should discover!
    sim.map.reveal_radius(first_hub.0 as f32, first_hub.1 as f32, 8.0);
    sim.step(0.2);
    assert!(
        sim.cultures[0].discovered,
        "Revealing an AI island should discover that culture"
    );

    // Diplomatic gift + Trade Pact + Specialty trade
    sim.economy.gold = 1500.0;
    sim.issue_command(SimCommand::DiplomacyOfferGift {
        culture_id: first_cid,
        gold: 100,
    })
    .unwrap();
    sim.issue_command(SimCommand::DiplomacySetRelation {
        culture_id: first_cid,
        relation: crate::diplomacy::DiplomaticRelation::TradePact,
    })
    .unwrap();
    let export_id = sim.cultures[0].specialty_export.clone();
    let before_exp = *sim.stockpile.get(&export_id).unwrap_or(&0);
    sim.issue_command(SimCommand::DiplomacyTrade {
        culture_id: first_cid,
        buy_export: true,
        amount: 5,
    })
    .unwrap();
    assert_eq!(*sim.stockpile.get(&export_id).unwrap_or(&0), before_exp + 5);

    // 2. Naval Fishing Boat & Troop Transport embark/disembark
    let (wx, wy) = sim.map.starter_ship_tile;
    let fb_id = sim
        .spawn_unit(
            "fishing_boat",
            crate::units::UnitFaction::Player,
            wx as f32 + 0.5,
            wy as f32 + 0.5,
        )
        .unwrap();
    let water_tile = sim
        .map
        .tiles
        .iter()
        .filter(|t| t.terrain == TerrainKind::Water && t.explored)
        .min_by_key(|t| (t.x as i32 - wx as i32).pow(2) + (t.y as i32 - wy as i32).pow(2))
        .unwrap();
    let (fx, fy) = (water_tile.x as f32 + 0.5, water_tile.y as f32 + 0.5);
    // Clear food_stall temporarily so starter houses don't consume fish before we check stockpile
    sim.buildings.retain(|b| b.def_id != "food_stall");
    let fish_before = *sim.stockpile.get("fish").unwrap_or(&0);
    sim.issue_command(SimCommand::CommandShipFish {
        ship_ids: vec![fb_id],
        x: fx,
        y: fy,
    })
    .unwrap();
    for _ in 0..240 {
        sim.step(0.1);
    }
    assert!(
        *sim.stockpile.get("fish").unwrap_or(&0) > fish_before,
        "Fishing Boat should catch and deliver fish into stockpile"
    );

    // Troop Transport embark & disembark onto a distant tile
    let tr_id = sim
        .spawn_unit(
            "troop_transport",
            crate::units::UnitFaction::Player,
            wx as f32 + 0.5,
            wy as f32 + 0.5,
        )
        .unwrap();
    let scout_id = sim
        .units
        .iter()
        .find(|u| u.profession_id == "scout")
        .unwrap()
        .id;
    sim.issue_command(SimCommand::CommandUnitsBoard {
        unit_ids: vec![scout_id],
        ship_id: tr_id,
    })
    .unwrap();
    for _ in 0..160 {
        sim.step(0.1);
    }
    let tr = sim.units.iter().find(|u| u.id == tr_id).unwrap();
    assert_eq!(tr.embarked_units.len(), 1, "Scout should embark onto Troop Transport");

    // Disembark back onto starter shoreline
    let (hx, hy) = sim.map.starter_hub_tile;
    let starter_isl = sim.map.get(hx, hy).island_id;
    let land_tile = sim
        .map
        .tiles
        .iter()
        .filter(|t| t.island_id == starter_isl && t.terrain.is_walkable_land() && t.building_id.is_none())
        .min_by_key(|t| (t.x as i32 - wx as i32).pow(2) + (t.y as i32 - wy as i32).pow(2))
        .unwrap();
    let (lx, ly) = (land_tile.x, land_tile.y);
    sim.issue_command(SimCommand::CommandShipDisembark {
        ship_id: tr_id,
        land_x: lx,
        land_y: ly,
    })
    .unwrap();
    for _ in 0..240 {
        sim.step(0.1);
    }
    let tr_after = sim.units.iter().find(|u| u.id == tr_id).unwrap();
    assert!(tr_after.embarked_units.is_empty(), "Troops should disembark onto target shore");
    assert!(sim.units.iter().any(|u| u.id == scout_id));
}

#[test]
fn test_digital_age_epoch_tier5_and_flying_craft() {
    let mut sim = Simulation::new(packs_path(), None, 2026, true).unwrap();

    // The Digital Age pack crowns the ladder with 'innovators' and adds aerospace units
    assert!(sim.registry.tiers.contains_key("innovators"));
    assert_eq!(
        sim.registry.tier_order.last().map(|s| s.as_str()),
        Some("innovators")
    );
    assert!(sim.registry.buildings.contains_key("solar_plant"));
    assert!(sim.registry.buildings.contains_key("chip_fab"));
    assert!(sim.registry.buildings.contains_key("data_tower"));
    assert!(sim.registry.buildings.contains_key("aerodrome"));

    // Spawn a Recon Gyrocopter and order it directly across open water/distant corner
    let (hx, hy) = sim.map.starter_hub_tile;
    let gyro_id = sim
        .spawn_unit(
            "scout_gyro",
            crate::units::UnitFaction::Player,
            hx as f32 + 0.5,
            hy as f32 + 0.5,
        )
        .unwrap();
    let target_x = (sim.map.width - 6) as f32 + 0.5;
    let target_y = 6.5_f32;
    sim.issue_command(SimCommand::CommandUnitsMove {
        unit_ids: vec![gyro_id],
        x: target_x,
        y: target_y,
    })
    .unwrap();
    for _ in 0..200 {
        sim.step(0.1);
    }
    let gyro = sim.units.iter().find(|u| u.id == gyro_id).unwrap();
    let dist = ((gyro.x - target_x).powi(2) + (gyro.y - target_y).powi(2)).sqrt();
    assert!(
        dist < 1.5,
        "Flying craft should glide directly across ocean & islands to destination (dist={})",
        dist
    );
}


#[test]
fn test_training_backlog_rally_point_and_neat_formations() {
    let mut sim = Simulation::new(packs_path(), None, 1503, true).unwrap();
    sim.economy.gold = 25_000.0;
    sim.economy.total_population = 24;
    let all_res: Vec<String> = sim.registry.resources.keys().cloned().collect();
    for res in all_res {
        *sim.stockpile.entry(res).or_insert(0) += 200;
    }

    // Place a Barracks on open land near the starter hub
    let (hx, hy) = sim.map.starter_hub_tile;
    let mut barracks_id = None;
    'outer: for r in 2..=14_i32 {
        for dy in -r..=r {
            for dx in -r..=r {
                let tx = (hx as i32 + dx).clamp(1, sim.map.width as i32 - 3) as u16;
                let ty = (hy as i32 + dy).clamp(1, sim.map.height as i32 - 3) as u16;
                if sim.can_place_building("barracks", tx, ty) == PlacementResult::Ok {
                    sim.issue_command(SimCommand::PlaceBuilding {
                        def_id: "barracks".into(),
                        tile_x: tx,
                        tile_y: ty,
                    })
                    .unwrap();
                    barracks_id = sim.buildings.last().map(|b| b.id);
                    break 'outer;
                }
            }
        }
    }
    let bid = barracks_id.expect("Should place a Barracks on starter island");

    // Pick a walkable open-land Meeting Point several tiles away from the Barracks
    let (bx, by) = sim.buildings.iter().find(|b| b.id == bid).unwrap().center();
    let mut rally_pos = None;
    for r in 3..=10_i32 {
        for dy in -r..=r {
            for dx in -r..=r {
                let tx = (bx as i32 + dx).clamp(2, sim.map.width as i32 - 3) as u16;
                let ty = (by as i32 + dy).clamp(2, sim.map.height as i32 - 3) as u16;
                let t = sim.map.get(tx, ty);
                if t.terrain.is_walkable_land() && t.building_id.is_none() {
                    rally_pos = Some((tx as f32 + 0.5, ty as f32 + 0.5));
                    break;
                }
            }
            if rally_pos.is_some() {
                break;
            }
        }
        if rally_pos.is_some() {
            break;
        }
    }
    let (rx, ry) = rally_pos.expect("Should find walkable land for rally point");

    // Reject water as a Barracks rally point
    assert!(
        sim.issue_command(SimCommand::SetBuildingRallyPoint {
            building_id: bid,
            x: 1.5,
            y: 1.5,
        })
        .is_err(),
        "Barracks rally point should reject water tiles"
    );

    // Set valid walkable land Meeting Point
    sim.issue_command(SimCommand::SetBuildingRallyPoint {
        building_id: bid,
        x: rx,
        y: ry,
    })
    .unwrap();
    assert_eq!(
        sim.buildings.iter().find(|b| b.id == bid).unwrap().rally_point,
        Some((rx, ry))
    );

    // Rapidly click Train 6 times to build a backlog, then cancel item #2 and verify full refund
    let gold_before_cancel_test = sim.economy.gold;
    for _ in 0..6 {
        sim.issue_command(SimCommand::TrainUnit {
            building_id: bid,
            profession_id: "militiaman".into(),
        })
        .unwrap();
    }
    assert_eq!(
        sim.buildings
            .iter()
            .find(|b| b.id == bid)
            .unwrap()
            .train_queue
            .len(),
        6
    );
    let gold_after_6 = sim.economy.gold;
    let one_cost = (gold_before_cancel_test - gold_after_6) / 6.0;
    sim.issue_command(SimCommand::CancelQueuedUnit {
        building_id: bid,
        queue_index: 2,
    })
    .unwrap();
    assert_eq!(
        sim.buildings
            .iter()
            .find(|b| b.id == bid)
            .unwrap()
            .train_queue
            .len(),
        5
    );
    assert!(
        (sim.economy.gold - (gold_after_6 + one_cost)).abs() < 0.01,
        "Cancelling a queued unit should refund 100% of its gold cost"
    );

    // Step simulation long enough for all 5 militiamen to train and march to the Meeting Point
    for _ in 0..700 {
        sim.step(0.1);
    }
    assert!(
        sim.buildings
            .iter()
            .find(|b| b.id == bid)
            .unwrap()
            .train_queue
            .is_empty(),
        "All 5 queued militiamen should finish training without blocking each other"
    );

    let militia: Vec<&crate::units::UnitEntity> = sim
        .units
        .iter()
        .filter(|u| u.profession_id == "militiaman")
        .collect();
    assert_eq!(militia.len(), 5, "All 5 militiamen should spawn");

    // Verify they arrived near the Meeting Point AND stand in distinct non-overlapping slots
    for u in &militia {
        let d = ((u.x - rx).powi(2) + (u.y - ry).powi(2)).sqrt();
        assert!(
            d < 5.5,
            "Unit {} should rally near meeting point (dist={:.2})",
            u.id,
            d
        );
    }
    for i in 0..militia.len() {
        for j in (i + 1)..militia.len() {
            let d = ((militia[i].x - militia[j].x).powi(2)
                + (militia[i].y - militia[j].y).powi(2))
            .sqrt();
            assert!(
                d >= 0.45,
                "Militiamen {} and {} must not stack on the same spot (dist={:.2})",
                militia[i].id,
                militia[j].id,
                d
            );
        }
    }

    // Command them into Line formation and verify they re-arrange cleanly without stacking
    let militia_ids: Vec<u32> = militia.iter().map(|u| u.id).collect();
    sim.issue_command(SimCommand::ArrangeUnitsFormation {
        unit_ids: militia_ids.clone(),
        formation: crate::units::FormationKind::Line,
    })
    .unwrap();
    assert_eq!(sim.unit_formation, crate::units::FormationKind::Line);
    for _ in 0..120 {
        sim.step(0.1);
    }
    let militia_after: Vec<&crate::units::UnitEntity> = sim
        .units
        .iter()
        .filter(|u| militia_ids.contains(&u.id))
        .collect();
    for i in 0..militia_after.len() {
        for j in (i + 1)..militia_after.len() {
            let d = ((militia_after[i].x - militia_after[j].x).powi(2)
                + (militia_after[i].y - militia_after[j].y).powi(2))
            .sqrt();
            assert!(
                d >= 0.45,
                "Line formation units must keep neat separation (dist={:.2})",
                d
            );
        }
    }

    // Verify rally_point & unit_formation survive save/load roundtrip
    let json = sim.save_json().unwrap();
    let loaded = Simulation::load_json(&json).unwrap();
    assert_eq!(loaded.unit_formation, crate::units::FormationKind::Line);
    assert_eq!(
        loaded
            .buildings
            .iter()
            .find(|b| b.id == bid)
            .unwrap()
            .rally_point,
        Some((rx, ry))
    );
}

#[test]
fn test_old_save_rebinds_to_renamed_packs_and_tiers() {
    let sim = Simulation::new(packs_path(), None, 7, true).unwrap();
    let json = sim.save_json().unwrap();

    // Recreate what a save written before v0.2.9 embeds: the old pack ids and tier name.
    let legacy = json
        .replace("\"dawn\"", "\"anno1503_pilot\"")
        .replace("\"forge_academy\"", "\"aoe_forge_academy\"")
        .replace("\"Founders\"", "\"Pioneers\"");
    let mut loaded = Simulation::load_json(&legacy).unwrap();
    assert!(loaded
        .registry
        .enabled_pack_ids
        .contains(&"anno1503_pilot".to_string()));
    assert_eq!(loaded.registry.tiers["pioneers"].name, "Pioneers");

    loaded.rebind_registry(&packs_path()).unwrap();
    for id in ["dawn", "forge_academy", "digital_age"] {
        assert!(
            loaded.registry.enabled_pack_ids.contains(&id.to_string()),
            "pack '{}' should stay enabled after rebinding",
            id
        );
    }
    assert_eq!(loaded.registry.tiers["pioneers"].name, "Founders");
    assert_eq!(loaded.registry.tiers["merchants"].name, "Guildfolk");
    assert_eq!(loaded.buildings.len(), sim.buildings.len());
    assert_eq!(loaded.packs_dir, packs_path());

    // A world created with only the base pack must not gain the other packs on rebind.
    let base_only = Simulation::new(packs_path(), Some(&["dawn".to_string()]), 7, true).unwrap();
    let mut reloaded = Simulation::load_json(&base_only.save_json().unwrap()).unwrap();
    reloaded.rebind_registry(&packs_path()).unwrap();
    assert_eq!(reloaded.registry.enabled_pack_ids, vec!["dawn".to_string()]);
    assert!(!reloaded.registry.tiers.contains_key("merchants"));
    assert_eq!(reloaded.registry.base_pack_id(), Some("dawn"));
}

#[test]
fn test_population_tier_ladder_display_names() {
    let reg = ContentRegistry::load_from_dir(&packs_path(), None).unwrap();
    let names: Vec<&str> = reg
        .tier_order
        .iter()
        .map(|id| reg.tiers[id].name.as_str())
        .collect();
    assert_eq!(
        names,
        ["Founders", "Homesteaders", "Townsfolk", "Guildfolk", "Notables", "Machinists", "Engineers", "Digital Citizens"]
    );
    // Ids stay stable so existing saves and custom packs keep working.
    assert_eq!(
        reg.tier_order,
        ["pioneers", "settlers", "citizens", "merchants", "notables", "machinists", "engineers", "innovators"]
    );
    // Every tier advances into the next one up; the top tier goes nowhere.
    for pair in reg.tier_order.windows(2) {
        assert_eq!(reg.tiers[&pair[0]].next_tier_id.as_deref(), Some(pair[1].as_str()));
    }
    assert_eq!(reg.tiers["innovators"].next_tier_id, None);
    assert_eq!(reg.buildings["pioneer_house"].name, "House");
}

// ---------------------------------------------------------------------------------------------
// War: sieges, garrisons, surrender
// ---------------------------------------------------------------------------------------------

/// A Large world with every tile charted so the first rival culture is already discovered.
fn war_ready_sim(peaceful: bool) -> (Simulation, u32) {
    let mut sim = Simulation::new_with_size(packs_path(), None, 11, peaceful, 128, 96).unwrap();
    for t in &mut sim.map.tiles {
        t.explored = true;
    }
    sim.step(0.1);
    let cid = sim.cultures[0].id;
    assert!(sim.cultures[0].discovered, "culture should be discovered once charted");
    (sim, cid)
}

fn declare_war(sim: &mut Simulation, cid: u32) {
    sim.issue_command(SimCommand::DiplomacySetRelation {
        culture_id: cid,
        relation: crate::DiplomaticRelation::War,
    })
    .unwrap();
}

/// Spawns `count` player militia on open ground beside the building and returns their ids.
fn muster_beside(sim: &mut Simulation, building_id: u32, count: usize) -> Vec<u32> {
    let b = sim.buildings.iter().find(|b| b.id == building_id).unwrap().clone();
    let spots = b.adjacent_open_tiles(&sim.map);
    assert!(!spots.is_empty(), "building needs open ground beside it");
    (0..count)
        .map(|k| {
            let (tx, ty) = spots[k % spots.len()];
            sim.spawn_unit(
                "militiaman",
                crate::UnitFaction::Player,
                tx as f32 + 0.5,
                ty as f32 + 0.5,
            )
            .unwrap()
        })
        .collect()
}

fn step_secs(sim: &mut Simulation, secs: f32) {
    let mut left = secs;
    while left > 0.0 {
        sim.step(0.2);
        left -= 0.2;
    }
}

#[test]
fn test_war_lets_soldiers_destroy_enemy_buildings() {
    let (mut sim, cid) = war_ready_sim(true);
    let house = sim
        .buildings
        .iter()
        .find(|b| b.owner_culture_id == Some(cid) && b.house.is_some())
        .unwrap()
        .clone();
    let soldiers = muster_beside(&mut sim, house.id, 8);

    // In peacetime the order is refused and nothing is harmed.
    assert!(sim
        .issue_command(SimCommand::CommandUnitsAttackBuilding {
            unit_ids: soldiers.clone(),
            building_id: house.id,
        })
        .is_err());

    declare_war(&mut sim, cid);
    let gold_before = sim.economy.gold;
    sim.drain_events();
    sim.issue_command(SimCommand::CommandUnitsAttackBuilding {
        unit_ids: soldiers,
        building_id: house.id,
    })
    .unwrap();

    let mut destroyed = false;
    for _ in 0..300 {
        sim.step(0.2);
        if !sim.buildings.iter().any(|b| b.id == house.id) {
            destroyed = true;
            break;
        }
    }
    assert!(destroyed, "eight militia should bring a house down within a minute");
    assert!(sim.map.get(house.tile_x, house.tile_y).building_id.is_none());
    assert!(sim.economy.gold > gold_before, "plunder should reach the treasury");
    assert!(sim.combat_heat > 0.0);
    let culture = sim.cultures.iter().find(|c| c.id == cid).unwrap();
    assert!(culture.war_damage_taken >= house.max_hp);
    let events = sim.drain_events();
    assert!(events.iter().any(|e| matches!(
        e,
        crate::SimEvent::BuildingDestroyed { player_owned: false, .. }
    )));
}

#[test]
fn test_garrison_musters_only_at_war_and_towers_fire_on_enemies() {
    let (mut sim, cid) = war_ready_sim(true);
    let defenders = |sim: &Simulation| {
        sim.units
            .iter()
            .filter(|u| u.faction == crate::UnitFaction::Culture(cid) && !u.is_ship)
            .count()
    };

    step_secs(&mut sim, 30.0);
    assert_eq!(defenders(&sim), 0, "no garrison in peacetime");

    // A player scout beside the culture's Watchtower is left alone until war is declared.
    let tower = sim
        .buildings
        .iter()
        .find(|b| b.owner_culture_id == Some(cid) && b.def_id == "watchtower")
        .cloned();
    let scout = tower.as_ref().map(|t| {
        let (tx, ty) = t.access_tile(&sim.map);
        sim.spawn_unit("scout", crate::UnitFaction::Player, tx as f32 + 0.5, ty as f32 + 0.5)
            .unwrap()
    });
    step_secs(&mut sim, 3.0);
    if let Some(sid) = scout {
        let u = sim.units.iter().find(|u| u.id == sid).unwrap();
        assert_eq!(u.hp, u.max_hp, "towers hold fire in peacetime");
    }

    declare_war(&mut sim, cid);
    step_secs(&mut sim, 3.0);
    if let (Some(sid), Some(t)) = (scout, tower.as_ref()) {
        let hurt = sim
            .units
            .iter()
            .find(|u| u.id == sid)
            .map_or(true, |u| u.hp < u.max_hp);
        assert!(hurt, "the culture's Watchtower should fire on the scout at war");
        // The cooldown must be stored on the tower itself, not on a neighbouring building.
        let tower_now = sim.buildings.iter().find(|b| b.id == t.id).unwrap();
        assert!(tower_now.behavior_cooldown > 0.0);
    }

    step_secs(&mut sim, 40.0);
    assert!(defenders(&sim) >= 2, "defenders should muster at the Contor");
    assert!(defenders(&sim) <= 10);
}

#[test]
fn test_fallen_contor_forces_surrender_then_tribute_or_annexation() {
    for annex in [false, true] {
        let (mut sim, cid) = war_ready_sim(true);
        let seat_tile = sim.cultures.iter().find(|c| c.id == cid).unwrap().hub_tile;
        let contor_id = sim
            .buildings
            .iter()
            .find(|b| b.owner_culture_id == Some(cid) && (b.tile_x, b.tile_y) == seat_tile)
            .unwrap()
            .id;
        declare_war(&mut sim, cid);
        let soldiers = muster_beside(&mut sim, contor_id, 6);
        sim.buildings.iter_mut().find(|b| b.id == contor_id).unwrap().hp = 20;
        sim.drain_events();
        sim.issue_command(SimCommand::CommandUnitsAttackBuilding {
            unit_ids: soldiers,
            building_id: contor_id,
        })
        .unwrap();
        step_secs(&mut sim, 6.0);

        let culture = sim.cultures.iter().find(|c| c.id == cid).unwrap();
        assert!(culture.capitulated, "a fallen Contor means surrender");
        assert!(sim.buildings.iter().any(|b| b.id == contor_id), "the Contor stays as a ruin");
        assert!(sim.hostile_culture_ids().is_empty(), "fighting stops on surrender");
        assert!(sim.drain_events().iter().any(|e| matches!(
            e,
            crate::SimEvent::WarOutcome { victory: true, .. }
        )));
        // No ordinary peace while terms are outstanding.
        assert!(sim
            .issue_command(SimCommand::DiplomacySetRelation {
                culture_id: cid,
                relation: crate::DiplomaticRelation::Neutral,
            })
            .is_err());

        let owned_before = sim.buildings.iter().filter(|b| b.owner_culture_id.is_none()).count();
        let enemy_buildings = sim
            .buildings
            .iter()
            .filter(|b| b.owner_culture_id == Some(cid))
            .count();
        sim.issue_command(SimCommand::DiplomacyResolveCapitulation { culture_id: cid, annex })
            .unwrap();
        let culture = sim.cultures.iter().find(|c| c.id == cid).unwrap().clone();
        assert!(!culture.capitulated);

        if annex {
            assert!(culture.defeated);
            assert_eq!(
                sim.buildings.iter().filter(|b| b.owner_culture_id.is_none()).count(),
                owned_before + enemy_buildings,
                "every building of the annexed culture becomes the player's"
            );
            assert!(!sim
                .units
                .iter()
                .any(|u| u.faction == crate::UnitFaction::Culture(cid)));
            // An annexed culture can no longer be dealt with.
            assert!(sim
                .issue_command(SimCommand::DiplomacyOfferGift { culture_id: cid, gold: 50 })
                .is_err());
            step_secs(&mut sim, 5.0);
        } else {
            assert_eq!(culture.relation, crate::DiplomaticRelation::Vassal);
            assert!(culture.tribute_per_min >= 60.0);
            let gold = sim.economy.gold;
            let net = sim.economy.net_gold_per_min;
            step_secs(&mut sim, 16.0);
            let expected_floor = gold + net * (16.0 / 60.0) + culture.tribute_per_min / 4.0 - 25.0;
            assert!(
                sim.economy.gold >= expected_floor,
                "tribute should arrive: gold {} < {}",
                sim.economy.gold,
                expected_floor
            );
        }
    }
}

#[test]
fn test_raiders_only_threaten_buildings_in_skirmish_worlds() {
    // Peaceful worlds have no camp raiders at all.
    let peaceful = Simulation::new(packs_path(), None, 5, true).unwrap();
    assert!(!peaceful
        .units
        .iter()
        .any(|u| u.faction == crate::UnitFaction::Raider));

    let mut sim = Simulation::new(packs_path(), None, 5, false).unwrap();
    assert_eq!(
        sim.units
            .iter()
            .filter(|u| u.faction == crate::UnitFaction::Raider)
            .count(),
        2
    );
    let house = sim
        .buildings
        .iter()
        .find(|b| b.owner_culture_id.is_none() && b.house.is_some())
        .unwrap()
        .clone();
    let (tx, ty) = house.access_tile(&sim.map);
    // Clear the player's own fighters away so the raider goes for the house.
    sim.units.retain(|u| u.faction != crate::UnitFaction::Player);
    sim.spawn_unit("raider", crate::UnitFaction::Raider, tx as f32 + 0.5, ty as f32 + 0.5)
        .unwrap();
    step_secs(&mut sim, 6.0);
    // The raider picks whichever of the player's buildings is nearest to where it stands.
    let victim = sim
        .buildings
        .iter()
        .find(|b| b.owner_culture_id.is_none() && b.hp < b.max_hp)
        .map(|b| (b.id, b.hp));
    let (victim_id, damaged_hp) =
        victim.expect("a raider standing in the hamlet should start breaking a building");

    // Left in peace, the building is patched up again.
    sim.units.retain(|u| u.faction != crate::UnitFaction::Raider);
    step_secs(&mut sim, 30.0);
    assert!(sim.buildings.iter().find(|b| b.id == victim_id).unwrap().hp > damaged_hp);
}

#[test]
fn test_saves_from_before_the_war_update_still_load() {
    fn strip(v: &mut serde_json::Value, keys: &[&str]) {
        match v {
            serde_json::Value::Object(map) => {
                for k in keys {
                    map.remove(*k);
                }
                for child in map.values_mut() {
                    strip(child, keys);
                }
            }
            serde_json::Value::Array(items) => {
                for child in items {
                    strip(child, keys);
                }
            }
            _ => {}
        }
    }

    let sim = Simulation::new(packs_path(), None, 9, true).unwrap();
    let mut value: serde_json::Value = serde_json::from_str(&sim.save_json().unwrap()).unwrap();
    strip(
        &mut value,
        &[
            "last_damage_time",
            "burning",
            "fever",
            "fever_since",
            "fire",
            "garrison_timer",
            "capitulated",
            "defeated",
            "tribute_per_min",
            "war_damage_taken",
            "combat_heat",
            "repair_timer",
            "defeat_notice_cooldown",
            "building_damage_mult",
        ],
    );
    // Older saves gave every building 250 hit points and had no per-definition value.
    if let Some(defs) = value["registry"]["buildings"].as_object_mut() {
        for def in defs.values_mut() {
            def.as_object_mut().unwrap().remove("max_hp");
        }
    }
    for b in value["buildings"].as_array_mut().unwrap() {
        b["hp"] = serde_json::json!(125);
        b["max_hp"] = serde_json::json!(250);
    }

    let mut loaded = Simulation::load_json(&value.to_string()).unwrap();
    loaded.rebind_registry(&packs_path()).unwrap();
    let contor = loaded.buildings.iter().find(|b| b.def_id == "warehouse").unwrap();
    assert_eq!(contor.max_hp, 2400);
    assert_eq!(contor.hp, 1200, "state of repair carries over to the new hit points");
    assert!(loaded.cultures.iter().all(|c| !c.capitulated && !c.defeated));
    step_secs(&mut loaded, 2.0);
}

#[test]
fn test_cobbled_road_paves_over_dirt_and_costs_stone() {
    let mut sim = Simulation::new(packs_path(), None, 3, true).unwrap();
    sim.economy.total_population = 40; // past the Cobbled Road's population gate
    sim.stockpile.insert("stone".into(), 10);
    let (hx, hy) = sim.map.starter_hub_tile;
    let island = sim.map.get(hx, hy).island_id;

    // Any free, buildable tile on the home island will do.
    let (tx, ty) = sim
        .map
        .tiles
        .iter()
        .find(|t| {
            t.island_id == island
                && t.terrain == TerrainKind::Grass
                && t.building_id.is_none()
                && !t.has_road
        })
        .map(|t| (t.x, t.y))
        .unwrap();
    let place = |sim: &mut Simulation, def: &str| {
        // Commands refresh the population summary, so keep it past the gate for each attempt.
        sim.economy.total_population = 40;
        sim.issue_command(SimCommand::PlaceBuilding {
            def_id: def.into(),
            tile_x: tx,
            tile_y: ty,
        })
    };

    place(&mut sim, "road").unwrap();
    assert!(sim.map.get(tx, ty).has_road && !sim.map.get(tx, ty).road_paved);
    assert!(place(&mut sim, "road").is_err(), "dirt cannot be laid twice");

    let gold = sim.economy.gold;
    place(&mut sim, "paved_road").unwrap();
    assert!(sim.map.get(tx, ty).road_paved, "cobbles go over the dirt road");
    assert_eq!(sim.stockpile["stone"], 9);
    assert!((gold - sim.economy.gold - 3.0).abs() < 0.01);
    assert!(place(&mut sim, "paved_road").is_err(), "already paved");
    assert!(place(&mut sim, "road").is_err());

    sim.issue_command(SimCommand::DemolishBuilding { tile_x: tx, tile_y: ty }).unwrap();
    assert!(!sim.map.get(tx, ty).has_road && !sim.map.get(tx, ty).road_paved);
}

// ---------------------------------------------------------------------------------------------
// Age of Manufactories: the age between Guildfolk and Digital Citizens
// ---------------------------------------------------------------------------------------------

/// Places `def_id` on the free spot closest to `(cx, cy)` and returns its building id.
fn place_closest(sim: &mut Simulation, def_id: &str, cx: u16, cy: u16, reach: i32) -> Option<u32> {
    let mut candidates = Vec::new();
    for dy in -reach..=reach {
        for dx in -reach..=reach {
            let tx = (cx as i32 + dx).clamp(1, sim.map.width as i32 - 4) as u16;
            let ty = (cy as i32 + dy).clamp(1, sim.map.height as i32 - 4) as u16;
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
            .ok()?;
            return sim.map.get(tx, ty).building_id;
        }
    }
    None
}

#[test]
fn test_manufactories_slot_notables_between_guildfolk_and_digital_citizens() {
    let reg = ContentRegistry::load_from_dir(&packs_path(), None).unwrap();
    assert_eq!(reg.tiers["merchants"].next_tier_id.as_deref(), Some("notables"));
    assert_eq!(reg.tiers["notables"].next_tier_id.as_deref(), Some("machinists"));

    // Guildfolk now need the new age's goods and buildings, not the Digital Age's.
    let guild = &reg.tiers["merchants"];
    for req in ["glassworks", "printing_house"] {
        assert!(guild.required_buildings.contains(&req.to_string()), "Guildfolk need {}", req);
    }
    assert!(!guild.required_buildings.contains(&"solar_plant".to_string()));
    assert!(guild.needs.iter().any(|n| n.resource_or_tag == "books"));
    assert!(guild.needs.iter().any(|n| n.resource_or_tag == "coffee"));
    assert!(!guild.needs.iter().any(|n| n.resource_or_tag == "electronics"));
    assert!(guild.service_needs.iter().any(|s| s.service_tag == "coffeehouse"));

    // Notables now face the Age of Steam's gate; the Digital Age gate moved further up.
    let notables = &reg.tiers["notables"];
    assert!(notables.required_buildings.contains(&"engine_works".to_string()));
    assert!(!notables.required_buildings.contains(&"solar_plant".to_string()));
    assert!(notables.service_needs.iter().any(|s| s.service_tag == "university"));

    // The musketeer joins the Town Barracks through a building patch.
    assert!(reg.buildings["barracks"].trainable_units.contains(&"musketeer".to_string()));
    for id in ["glassworks", "paper_mill", "printing_house", "clockmaker", "coffeehouse", "emporium", "university"] {
        assert!(reg.buildings.contains_key(id), "missing {}", id);
    }
}

#[test]
fn test_pack_that_requires_a_disabled_pack_is_skipped() {
    let dir = packs_path();
    let ids: Vec<String> = ["dawn", "forge_academy", "steam", "electric", "digital_age"].iter().map(|s| s.to_string()).collect();
    let reg = ContentRegistry::load_from_dir(&dir, Some(&ids)).unwrap();
    // Steam needs the Manufactories, the Electric Age needs Steam and the Digital Age needs the
    // Electric Age: all three drop out together.
    assert!(!reg.tiers.contains_key("innovators"), "Digital Age needs the Electric Age");
    assert!(!reg.tiers.contains_key("engineers"), "Electric Age needs the Age of Steam");
    assert!(!reg.tiers.contains_key("machinists"), "Age of Steam needs the Manufactories");
    assert!(!reg.enabled_pack_ids.contains(&"digital_age".to_string()));
    assert!(reg
        .skipped_packs
        .iter()
        .any(|(p, missing)| p == "steam" && missing == "manufactories"));
    assert!(reg
        .skipped_packs
        .iter()
        .any(|(p, missing)| p == "electric" && missing == "steam"));
    assert!(reg
        .skipped_packs
        .iter()
        .any(|(p, missing)| p == "digital_age" && missing == "electric"));
    assert_eq!(reg.tier_order.last().map(|s| s.as_str()), Some("merchants"));
    assert_eq!(reg.tiers["merchants"].next_tier_id, None);
}

#[test]
fn test_save_from_before_manufactories_gains_the_new_age_on_load() {
    let mut sim = Simulation::new(packs_path(), None, 21, true).unwrap();
    // A Digital Citizens house written before the new age existed must survive the reload.
    let house = sim.buildings.iter_mut().find(|b| b.house.is_some()).unwrap();
    house.house.as_mut().unwrap().tier_id = "innovators".into();
    let mut value: serde_json::Value = serde_json::from_str(&sim.save_json().unwrap()).unwrap();
    // Recreate the registry an older build wrote: no manufactories pack, no notables tier.
    let reg = &mut value["registry"];
    reg["discovered_packs"]
        .as_array_mut()
        .unwrap()
        .retain(|p| p["id"] != "manufactories");
    reg["enabled_pack_ids"]
        .as_array_mut()
        .unwrap()
        .retain(|p| p != "manufactories");
    reg["tiers"].as_object_mut().unwrap().remove("notables");

    let mut loaded = Simulation::load_json(&value.to_string()).unwrap();
    loaded.rebind_registry(&packs_path()).unwrap();
    assert!(loaded.registry.enabled_pack_ids.contains(&"manufactories".to_string()));
    assert!(loaded.registry.enabled_pack_ids.contains(&"digital_age".to_string()));
    assert!(loaded.registry.tiers.contains_key("notables"));
    assert!(loaded
        .buildings
        .iter()
        .any(|b| b.house.as_ref().is_some_and(|h| h.tier_id == "innovators")));

    // A world where the player switched the new pack off keeps that choice.
    let ids: Vec<String> = ["dawn", "forge_academy"].iter().map(|s| s.to_string()).collect();
    let off = Simulation::new(packs_path(), Some(&ids), 21, true).unwrap();
    let mut reloaded = Simulation::load_json(&off.save_json().unwrap()).unwrap();
    reloaded.rebind_registry(&packs_path()).unwrap();
    assert!(!reloaded.registry.enabled_pack_ids.contains(&"manufactories".to_string()));
}

#[test]
fn test_guildfolk_grow_into_notables_with_books_coffee_and_a_coffee_house() {
    let mut sim = Simulation::new(packs_path(), None, 99, true).unwrap();
    let (hx, hy) = sim.map.starter_hub_tile;
    sim.economy.gold = 200_000.0;
    for (res, amt) in [
        ("wood", 400), ("stone", 300), ("tools", 300), ("bricks", 400), ("steel", 200),
        ("glass", 200), ("fish", 500), ("cloth", 500), ("alcohol", 500), ("salt", 500),
        ("manuscripts", 500), ("books", 500), ("coffee", 500), ("clocks", 200),
    ] {
        sim.stockpile.insert(res.into(), amt);
    }
    // One house is enough when the island population gate is lifted for the test.
    sim.registry.tiers.get_mut("merchants").unwrap().min_island_pop_for_upgrade = 0;

    let market = place_closest(&mut sim, "marketplace", hx, hy, 10).expect("marketplace");
    let (mx, my) = {
        let m = sim.buildings.iter().find(|b| b.id == market).unwrap();
        (m.tile_x + 1, m.tile_y + 1)
    };
    let house = place_closest(&mut sim, "pioneer_house", mx, my, 8).expect("house");
    {
        let h = sim.buildings.iter_mut().find(|b| b.id == house).unwrap();
        let hs = h.house.as_mut().unwrap();
        hs.tier_id = "merchants".into();
        hs.residents = 42.0;
    }
    sim.refresh_economy_summary();

    for def in [
        "food_stall", "cloth_stall", "salt_stall", "chapel", "tavern", "academy", "coffeehouse",
        "emporium", "glassworks", "paper_mill", "printing_house", "metal_forge",
    ] {
        assert!(place_closest(&mut sim, def, mx, my, 16).is_some(), "could not place {}", def);
    }

    let mut grew = false;
    for _ in 0..1500 {
        sim.step(0.1);
        // Keep the shelves full while the household settles.
        for res in ["fish", "cloth", "alcohol", "salt", "manuscripts", "books", "coffee"] {
            sim.stockpile.insert(res.into(), 500);
        }
        let tier = &sim.buildings.iter().find(|b| b.id == house).unwrap().house.as_ref().unwrap().tier_id;
        if tier == "notables" {
            grew = true;
            break;
        }
    }
    let h = sim.buildings.iter().find(|b| b.id == house).unwrap().house.clone().unwrap();
    assert!(grew, "Guildfolk should become Notables; still missing {:?}", h.missing_for_upgrade);
    sim.refresh_economy_summary();
    assert_eq!(sim.economy.highest_tier_id, "notables");

    // With Notables in town the Barracks may drill Musketeers.
    let musketeer = sim.registry.professions["musketeer"].clone();
    assert!(sim.is_unit_unlocked(&musketeer).is_ok());
}

#[test]
fn test_musketeers_stay_locked_until_the_realm_has_notables() {
    let sim = Simulation::new(packs_path(), None, 5, true).unwrap();
    let musketeer = sim.registry.professions["musketeer"].clone();
    assert!(sim.is_unit_unlocked(&musketeer).is_err());
    // The sand pit digs on beaches, so a coastal start can always place one somewhere near.
    assert_eq!(sim.registry.buildings["sand_pit"].required_nearby_terrain.as_deref(), Some("sand"));
}

#[test]
fn test_age_of_steam_slots_machinists_between_notables_and_digital_citizens() {
    let reg = ContentRegistry::load_from_dir(&packs_path(), None).unwrap();
    assert_eq!(reg.tiers["notables"].next_tier_id.as_deref(), Some("machinists"));
    assert_eq!(reg.tiers["machinists"].next_tier_id.as_deref(), Some("engineers"));
    assert_eq!(reg.tiers["machinists"].name, "Machinists");

    let notables = &reg.tiers["notables"];
    for req in ["engine_works", "gasworks"] {
        assert!(notables.required_buildings.contains(&req.to_string()), "Notables need {}", req);
    }
    assert!(notables.service_needs.iter().any(|s| s.service_tag == "gaslight" && s.required_for_upgrade));
    assert!(notables.needs.iter().any(|n| n.resource_or_tag == "canned_food" && n.required_for_upgrade));

    // Machinists now grow into Engineers; the Digital Age gate sits on the Engineers.
    let machinists = &reg.tiers["machinists"];
    assert!(machinists.required_buildings.contains(&"power_station".to_string()));
    assert!(!machinists.required_buildings.contains(&"solar_plant".to_string()));
    assert!(machinists.needs.iter().any(|n| n.resource_or_tag == "coal"));
    let engineers = &reg.tiers["engineers"];
    assert!(engineers.required_buildings.contains(&"solar_plant".to_string()));
    assert!(engineers.needs.iter().any(|n| n.resource_or_tag == "electronics"));
    assert_eq!(reg.buildings["solar_plant"].unlock_tier.as_deref(), Some("engineers"));
    assert!(reg.buildings["market_hall"].sells_resources.contains(&"coal".to_string()));
    assert!(reg.buildings["harbor"].trainable_units.contains(&"steamship".to_string()));
    assert_eq!(reg.buildings["coal_mine"].required_nearby_terrain.as_deref(), Some("mountain"));
}

#[test]
fn test_save_from_before_steam_gains_the_age_of_steam_on_load() {
    let mut sim = Simulation::new(packs_path(), None, 23, true).unwrap();
    let house = sim.buildings.iter_mut().find(|b| b.house.is_some()).unwrap();
    house.house.as_mut().unwrap().tier_id = "notables".into();
    let mut value: serde_json::Value = serde_json::from_str(&sim.save_json().unwrap()).unwrap();
    // Recreate the registry a v0.2.12 build wrote: no steam pack, no machinists tier.
    let reg = &mut value["registry"];
    reg["enabled_pack_ids"] = serde_json::json!(["dawn", "forge_academy", "manufactories", "digital_age"]);
    let packs = reg["discovered_packs"].as_array_mut().unwrap();
    packs.retain(|p| p["id"] != "steam" && p["id"] != "electric");
    reg["tiers"].as_object_mut().unwrap().remove("machinists");
    reg["tiers"].as_object_mut().unwrap().remove("engineers");
    let mut old = Simulation::load_json(&value.to_string()).unwrap();
    old.rebind_registry(&packs_path()).unwrap();
    assert!(old.registry.enabled_pack_ids.contains(&"steam".to_string()));
    assert!(old.registry.enabled_pack_ids.contains(&"digital_age".to_string()));
    assert_eq!(old.registry.tiers["notables"].next_tier_id.as_deref(), Some("machinists"));
    assert!(old.buildings.iter().any(|b| b.house.as_ref().is_some_and(|h| h.tier_id == "notables")));
}

#[test]
fn test_notables_grow_into_machinists_with_gas_light_and_tinned_food() {
    let mut sim = Simulation::new(packs_path(), None, 99, true).unwrap();
    let (hx, hy) = sim.map.starter_hub_tile;
    sim.economy.gold = 400_000.0;
    let goods = [
        "fish", "cloth", "alcohol", "salt", "manuscripts", "books", "coffee", "glass", "clocks",
        "canned_food", "coal",
    ];
    for (res, amt) in [("wood", 600), ("stone", 400), ("tools", 400), ("bricks", 600), ("steel", 400), ("steam_engines", 20)] {
        sim.stockpile.insert(res.into(), amt);
    }
    for res in goods {
        sim.stockpile.insert(res.into(), 500);
    }
    sim.registry.tiers.get_mut("notables").unwrap().min_island_pop_for_upgrade = 0;

    let market = place_closest(&mut sim, "marketplace", hx, hy, 10).expect("marketplace");
    let (mx, my) = {
        let m = sim.buildings.iter().find(|b| b.id == market).unwrap();
        (m.tile_x + 1, m.tile_y + 1)
    };
    let house = place_closest(&mut sim, "pioneer_house", mx, my, 8).expect("house");
    {
        let h = sim.buildings.iter_mut().find(|b| b.id == house).unwrap();
        let hs = h.house.as_mut().unwrap();
        hs.tier_id = "notables".into();
        hs.residents = 52.0;
    }
    sim.refresh_economy_summary();

    for def in [
        "food_stall", "cloth_stall", "salt_stall", "chapel", "tavern", "academy", "coffeehouse",
        "emporium", "university", "market_hall", "gasworks", "engine_works", "glassworks",
        "paper_mill", "printing_house", "metal_forge",
    ] {
        assert!(place_closest(&mut sim, def, mx, my, 18).is_some(), "could not place {}", def);
    }

    // Paddle steamers wait for Machinists.
    let steamer = sim.registry.professions["steamship"].clone();
    assert!(sim.is_unit_unlocked(&steamer).is_err());

    let mut grew = false;
    for _ in 0..1500 {
        sim.step(0.1);
        for res in goods {
            sim.stockpile.insert(res.into(), 500);
        }
        let tier = &sim.buildings.iter().find(|b| b.id == house).unwrap().house.as_ref().unwrap().tier_id;
        if tier == "machinists" {
            grew = true;
            break;
        }
    }
    let h = sim.buildings.iter().find(|b| b.id == house).unwrap().house.clone().unwrap();
    assert!(grew, "Notables should become Machinists; still missing {:?}", h.missing_for_upgrade);
    sim.refresh_economy_summary();
    assert_eq!(sim.economy.highest_tier_id, "machinists");
    assert!(sim.is_unit_unlocked(&steamer).is_ok());
}

#[test]
fn test_new_game_opens_the_charter_and_a_choice_pays_out() {
    let mut sim = Simulation::new(packs_path(), None, 7, true).unwrap();
    sim.step(0.1);
    assert_eq!(sim.chronicle.year, 1480, "founding year comes from the Founders tier");
    assert_eq!(sim.chronicle.open_letter.as_deref(), Some("charter_of_the_isles"));
    assert!(sim.chronicle.entries.iter().any(|e| e.kind == crate::chronicle::ChronicleKind::Founding));
    // The starting settlement's Marketplace and stall earn nothing: no milestone is met at once.
    assert!(!sim.chronicle.entries.iter().any(|e| e.kind == crate::chronicle::ChronicleKind::Milestone));

    let gold = sim.economy.gold;
    let wood = *sim.stockpile.get("wood").unwrap_or(&0);
    sim.issue_command(SimCommand::ChooseStoryOption {
        story_id: "charter_of_the_isles".into(),
        choice: 1,
    })
    .unwrap();
    assert!((sim.economy.gold - (gold - 150.0)).abs() < 0.01);
    assert_eq!(*sim.stockpile.get("wood").unwrap(), wood + 25);
    assert!(sim.chronicle.open_letter.is_none());
    assert!(sim.chronicle.seen_stories.contains("charter_of_the_isles"));
    let last = sim.chronicle.entries.last().unwrap();
    assert_eq!(last.kind, crate::chronicle::ChronicleKind::Letter);
    assert!(last.text.contains("Carpenters"));
    // A letter is answered once.
    assert!(
        sim.issue_command(SimCommand::ChooseStoryOption {
            story_id: "charter_of_the_isles".into(),
            choice: 0,
        })
        .is_err()
    );
}

#[test]
fn test_letter_choice_is_refused_when_the_realm_cannot_pay() {
    let mut sim = Simulation::new(packs_path(), None, 8, true).unwrap();
    sim.step(0.1);
    sim.economy.gold = 10.0;
    let err = sim
        .issue_command(SimCommand::ChooseStoryOption {
            story_id: "charter_of_the_isles".into(),
            choice: 1,
        })
        .unwrap_err();
    assert!(err.contains("Gold"), "{err}");
    assert_eq!(sim.chronicle.open_letter.as_deref(), Some("charter_of_the_isles"));
    // The free choice always works.
    sim.issue_command(SimCommand::ChooseStoryOption {
        story_id: "charter_of_the_isles".into(),
        choice: 0,
    })
    .unwrap();
    assert!(sim.chronicle.open_letter.is_none());
}

#[test]
fn test_calendar_waits_for_the_next_age_then_jumps_to_it() {
    let mut sim = Simulation::new(packs_path(), None, 9, true).unwrap();
    sim.step(0.1);
    for _ in 0..60 {
        sim.step_chronicle(crate::chronicle::SECONDS_PER_YEAR);
    }
    assert_eq!(sim.chronicle.year, 1493, "the Founders' age ends the year before the Homesteaders'");

    let house = sim
        .buildings
        .iter_mut()
        .find(|b| b.house.is_some() && b.owner_culture_id.is_none())
        .unwrap();
    let h = house.house.as_mut().unwrap();
    h.tier_id = "settlers".into();
    h.residents = h.residents.max(2.0);
    sim.chronicle.milestone_timer = 0.0;
    sim.step_chronicle(0.05);
    assert_eq!(sim.chronicle.year, 1494);
    assert!(
        sim.chronicle
            .entries
            .iter()
            .any(|e| e.kind == crate::chronicle::ChronicleKind::NewAge && e.title == "The Homesteads")
    );
    // The charter is still on the desk, so the age's letter waits behind it.
    assert_eq!(sim.chronicle.letter_queue, vec!["the_chapel_bell".to_string()]);
    sim.issue_command(SimCommand::ChooseStoryOption {
        story_id: "charter_of_the_isles".into(),
        choice: 0,
    })
    .unwrap();
    assert_eq!(sim.chronicle.open_letter.as_deref(), Some("the_chapel_bell"));
    sim.issue_command(SimCommand::ChooseStoryOption {
        story_id: "the_chapel_bell".into(),
        choice: 0,
    })
    .unwrap();
    assert!(sim.chronicle.active_tax_bonus() > 0.0, "the bell lifts taxes for a while");
}

#[test]
fn test_milestone_pays_its_reward_once() {
    let mut sim = Simulation::new(packs_path(), None, 7, true).unwrap();
    sim.step(0.1);
    let (hx, hy) = sim.map.starter_hub_tile;
    place_closest(&mut sim, "fisher", hx, hy, 30).expect("a Fisher's Hut on the shore");
    let gold = sim.economy.gold;
    let wood = *sim.stockpile.get("wood").unwrap_or(&0);
    sim.chronicle.milestone_timer = 0.0;
    sim.step_chronicle(0.05);
    assert!(sim.chronicle.completed_milestones.contains("fish_for_the_stall"));
    assert!((sim.economy.gold - (gold + 120.0)).abs() < 0.01);
    assert_eq!(*sim.stockpile.get("wood").unwrap(), wood + 8);
    let gold = sim.economy.gold;
    sim.chronicle.milestone_timer = 0.0;
    sim.step_chronicle(0.05);
    assert!((sim.economy.gold - gold).abs() < 0.01, "a milestone pays once");
    assert_eq!(sim.open_milestones()[0].id, "roofs_before_winter");
}

#[test]
fn test_save_from_before_the_chronicle_begins_one_quietly() {
    let mut sim = Simulation::new(packs_path(), None, 23, true).unwrap();
    let house = sim
        .buildings
        .iter_mut()
        .find(|b| b.house.is_some() && b.owner_culture_id.is_none())
        .unwrap();
    house.house.as_mut().unwrap().tier_id = "merchants".into();
    sim.sim_time = 4000.0;
    let mut value: serde_json::Value = serde_json::from_str(&sim.save_json().unwrap()).unwrap();
    value.as_object_mut().unwrap().remove("chronicle");
    let mut old = Simulation::load_json(&value.to_string()).unwrap();
    old.rebind_registry(&packs_path()).unwrap();
    let gold = old.economy.gold;
    old.step_chronicle(0.05);
    assert_eq!(old.chronicle.year, 1545, "an old save joins the calendar in its current age");
    assert!(old.chronicle.open_letter.is_none(), "no charter for a realm already founded");
    assert!(old.chronicle.tiers_reached.contains("merchants"));
    assert!(old.chronicle.completed_milestones.contains("fish_for_the_stall") == false);
    assert!(
        !old.chronicle.entries.iter().any(|e| e.kind == crate::chronicle::ChronicleKind::Milestone),
        "milestones already met are closed without rewards"
    );
    assert!((old.economy.gold - gold).abs() < 0.01);
}

#[test]
fn test_every_milestone_and_letter_names_loaded_content() {
    let reg = ContentRegistry::load_from_dir(&packs_path(), None).unwrap();
    assert!(reg.milestones.len() >= 20, "milestones: {}", reg.milestones.len());
    assert!(reg.stories.len() >= 15, "stories: {}", reg.stories.len());
    let good = |id: &str| id == "gold" || reg.resources.contains_key(id);
    for m in &reg.milestones {
        for id in m.reward.keys() {
            assert!(good(id), "milestone {} rewards unknown '{}'", m.id, id);
        }
        match &m.goal {
            crate::registry::MilestoneGoal::Buildings { building, .. } => {
                assert!(reg.buildings.contains_key(building), "milestone {} wants '{}'", m.id, building)
            }
            crate::registry::MilestoneGoal::HousesAtTier { tier, .. } => {
                assert!(reg.tiers.contains_key(tier), "milestone {} wants '{}'", m.id, tier)
            }
            crate::registry::MilestoneGoal::Stock { resource, .. } => {
                assert!(reg.resources.contains_key(resource), "milestone {} wants '{}'", m.id, resource)
            }
            crate::registry::MilestoneGoal::Units { profession, .. } => {
                assert!(reg.professions.contains_key(profession), "milestone {} wants '{}'", m.id, profession)
            }
            crate::registry::MilestoneGoal::Monument { building } => {
                assert!(
                    reg.buildings.get(building).is_some_and(|d| !d.stages.is_empty()),
                    "milestone {} wants the monument '{}'",
                    m.id,
                    building
                )
            }
            _ => {}
        }
    }
    let mut orders: Vec<i32> = reg.milestones.iter().map(|m| m.order).collect();
    orders.dedup();
    assert_eq!(orders.len(), reg.milestones.len(), "milestone orders are unique");
    for s in &reg.stories {
        assert!(
            s.choices.iter().any(|c| c.cost.is_empty()),
            "letter {} needs a choice that costs nothing",
            s.id
        );
        for c in &s.choices {
            for id in c.cost.keys().chain(c.gain.keys()).chain(c.loss.keys()) {
                assert!(good(id), "letter {} trades unknown '{}'", s.id, id);
            }
            assert!(!c.outcome.is_empty(), "letter {} choice '{}' has no outcome", s.id, c.label);
        }
        match &s.trigger {
            crate::registry::StoryTrigger::TierReached { tier } => {
                assert!(reg.tiers.contains_key(tier), "letter {} waits for '{}'", s.id, tier)
            }
            crate::registry::StoryTrigger::Random {
                min_tier,
                max_tier,
                requires_building,
            } => {
                for t in min_tier.iter().chain(max_tier.iter()) {
                    assert!(reg.tiers.contains_key(t), "letter {} names '{}'", s.id, t);
                }
                if let Some(b) = requires_building {
                    assert!(reg.buildings.contains_key(b), "letter {} needs '{}'", s.id, b);
                }
            }
            crate::registry::StoryTrigger::Weather {
                weather,
                min_tier,
                max_tier,
            } => {
                assert!(
                    ["rain", "storm", "drought"].contains(&weather.as_str()),
                    "letter {} waits for unknown weather '{}'",
                    s.id,
                    weather
                );
                for t in min_tier.iter().chain(max_tier.iter()) {
                    assert!(reg.tiers.contains_key(t), "letter {} names '{}'", s.id, t);
                }
            }
            crate::registry::StoryTrigger::Fire { min_tier, max_tier }
            | crate::registry::StoryTrigger::Fever { min_tier, max_tier }
            | crate::registry::StoryTrigger::Pirates { min_tier, max_tier } => {
                for t in min_tier.iter().chain(max_tier.iter()) {
                    assert!(reg.tiers.contains_key(t), "letter {} names '{}'", s.id, t);
                }
            }
            _ => {}
        }
        assert!(s.text.matches('!').count() <= 1, "letter {} shouts", s.id);
    }
    for id in &reg.tier_order {
        assert!(reg.tiers[id].era_year.is_some(), "tier {} has no era year", id);
    }
    let years: Vec<i32> = reg.tier_order.iter().map(|id| reg.tiers[id].era_year.unwrap()).collect();
    assert!(years.windows(2).all(|w| w[0] < w[1]), "era years rise with the ladder: {years:?}");
}

#[test]
fn test_letter_from_a_missing_pack_does_not_block_the_deck() {
    let mut sim = Simulation::new(packs_path(), None, 11, true).unwrap();
    sim.step(0.1);
    sim.chronicle.open_letter = Some("a_letter_from_a_pack_since_removed".into());
    sim.chronicle.letter_queue = vec!["also_gone".into(), "the_chapel_bell".into()];
    sim.chronicle.milestone_timer = 0.0;
    sim.step_chronicle(0.05);
    assert!(sim.chronicle.open_letter.is_none());
    sim.chronicle.milestone_timer = 0.0;
    sim.step_chronicle(0.05);
    sim.chronicle.milestone_timer = 0.0;
    sim.step_chronicle(0.05);
    assert_eq!(sim.chronicle.open_letter.as_deref(), Some("the_chapel_bell"));
}

#[test]
fn test_electric_age_slots_engineers_between_machinists_and_digital_citizens() {
    let reg = ContentRegistry::load_from_dir(&packs_path(), None).unwrap();
    assert_eq!(reg.tiers["machinists"].next_tier_id.as_deref(), Some("engineers"));
    assert_eq!(reg.tiers["engineers"].next_tier_id.as_deref(), Some("innovators"));
    assert_eq!(reg.tiers["engineers"].name, "Engineers");
    assert_eq!(reg.tiers["engineers"].era_year, Some(1905));
    let machinists = &reg.tiers["machinists"];
    for req in ["power_station", "tram_depot"] {
        assert!(machinists.required_buildings.contains(&req.to_string()), "Machinists need {}", req);
    }
    for tag in ["electricity", "tram"] {
        assert!(machinists.service_needs.iter().any(|s| s.service_tag == tag && s.required_for_upgrade));
    }
    assert!(machinists.needs.iter().any(|n| n.resource_or_tag == "light_bulbs" && n.required_for_upgrade));
    // The airship belongs to the Electric Age and flies from its own mast.
    assert_eq!(reg.professions["airship"].unlock_tier.as_deref(), Some("engineers"));
    assert!(reg.buildings["airship_mast"].trainable_units.contains(&"airship".to_string()));
    assert!(reg.buildings["department_store"].sells_resources.contains(&"light_bulbs".to_string()));
    // Each age houses more people and pays more tax than the one below it.
    for pair in reg.tier_order.windows(2) {
        let (lo, hi) = (&reg.tiers[&pair[0]], &reg.tiers[&pair[1]]);
        assert!(hi.max_residents_per_house >= lo.max_residents_per_house, "{} houses fewer than {}", hi.id, lo.id);
        assert!(hi.base_tax_per_pop_per_min >= lo.base_tax_per_pop_per_min, "{} pays less than {}", hi.id, lo.id);
    }
}

#[test]
fn test_save_from_before_electric_gains_the_electric_age_on_load() {
    let mut sim = Simulation::new(packs_path(), None, 29, true).unwrap();
    let house = sim.buildings.iter_mut().find(|b| b.house.is_some()).unwrap();
    house.house.as_mut().unwrap().tier_id = "machinists".into();
    let mut value: serde_json::Value = serde_json::from_str(&sim.save_json().unwrap()).unwrap();
    // Recreate the registry a v0.2.14 build wrote: no electric pack, no engineers tier.
    let reg = &mut value["registry"];
    reg["enabled_pack_ids"] = serde_json::json!(["dawn", "forge_academy", "manufactories", "steam", "digital_age"]);
    let packs = reg["discovered_packs"].as_array_mut().unwrap();
    packs.retain(|p| p["id"] != "electric");
    reg["tiers"].as_object_mut().unwrap().remove("engineers");
    let mut old = Simulation::load_json(&value.to_string()).unwrap();
    old.rebind_registry(&packs_path()).unwrap();
    assert!(old.registry.enabled_pack_ids.contains(&"electric".to_string()));
    assert!(old.registry.enabled_pack_ids.contains(&"digital_age".to_string()));
    assert_eq!(old.registry.tiers["machinists"].next_tier_id.as_deref(), Some("engineers"));
    assert!(old.buildings.iter().any(|b| b.house.as_ref().is_some_and(|h| h.tier_id == "machinists")));
}

#[test]
fn test_machinists_grow_into_engineers_with_electric_light_trams_and_bulbs() {
    let mut sim = Simulation::new(packs_path(), None, 99, true).unwrap();
    let (hx, hy) = sim.map.starter_hub_tile;
    sim.economy.gold = 400_000.0;
    let goods = [
        "fish", "cloth", "alcohol", "salt", "manuscripts", "books", "coffee", "glass", "clocks",
        "canned_food", "coal", "light_bulbs",
    ];
    for (res, amt) in [
        ("wood", 600), ("stone", 400), ("tools", 400), ("bricks", 800), ("steel", 400),
        ("steam_engines", 20), ("copper", 60),
    ] {
        sim.stockpile.insert(res.into(), amt);
    }
    for res in goods {
        sim.stockpile.insert(res.into(), 500);
    }
    sim.registry.tiers.get_mut("machinists").unwrap().min_island_pop_for_upgrade = 0;

    let market = place_closest(&mut sim, "marketplace", hx, hy, 10).expect("marketplace");
    let (mx, my) = {
        let m = sim.buildings.iter().find(|b| b.id == market).unwrap();
        (m.tile_x + 1, m.tile_y + 1)
    };
    let house = place_closest(&mut sim, "pioneer_house", mx, my, 8).expect("house");
    {
        let h = sim.buildings.iter_mut().find(|b| b.id == house).unwrap();
        let hs = h.house.as_mut().unwrap();
        hs.tier_id = "machinists".into();
        hs.residents = 60.0;
    }
    sim.refresh_economy_summary();

    for def in [
        "food_stall", "cloth_stall", "salt_stall", "chapel", "tavern", "academy", "coffeehouse",
        "emporium", "university", "market_hall", "gasworks", "power_station", "tram_depot",
        "department_store", "engine_works", "glassworks", "paper_mill", "printing_house", "metal_forge",
    ] {
        assert!(place_closest(&mut sim, def, mx, my, 20).is_some(), "could not place {}", def);
    }

    // Airships wait for Engineers.
    let airship = sim.registry.professions["airship"].clone();
    assert!(sim.is_unit_unlocked(&airship).is_err());

    let mut grew = false;
    for _ in 0..1500 {
        sim.step(0.1);
        for res in goods {
            sim.stockpile.insert(res.into(), 500);
        }
        let tier = &sim.buildings.iter().find(|b| b.id == house).unwrap().house.as_ref().unwrap().tier_id;
        if tier == "engineers" {
            grew = true;
            break;
        }
    }
    let h = sim.buildings.iter().find(|b| b.id == house).unwrap().house.clone().unwrap();
    assert!(grew, "Machinists should become Engineers; still missing {:?}", h.missing_for_upgrade);
    sim.refresh_economy_summary();
    assert_eq!(sim.economy.highest_tier_id, "engineers");
    assert!(sim.is_unit_unlocked(&airship).is_ok());
}

#[test]
fn test_merchant_realm_charter_is_met_once_the_treasury_fills() {
    use crate::chronicle::{CharterKind, ChronicleKind, MERCHANT_REALM_GOLD};
    let mut sim = Simulation::new(packs_path(), None, 7, true).unwrap();
    sim.step(0.1);
    assert_eq!(sim.chronicle.charter, CharterKind::Free, "a new world starts on a free charter");
    assert_eq!(sim.charter_progress(), None);
    sim.take_charter(CharterKind::MerchantRealm);
    assert!(sim.chronicle.entries.iter().any(|e| e.kind == ChronicleKind::Charter));
    let (have, need) = sim.charter_progress().unwrap();
    assert!(have < need && need == MERCHANT_REALM_GOLD);
    sim.chronicle.milestone_timer = 0.0;
    sim.step_chronicle(0.05);
    assert!(sim.chronicle.charter_met_year.is_none());

    sim.economy.gold = MERCHANT_REALM_GOLD as f32 + 10.0;
    sim.drain_events();
    sim.chronicle.milestone_timer = 0.0;
    sim.step_chronicle(0.05);
    assert_eq!(sim.chronicle.charter_met_year, Some(sim.chronicle.year));
    assert!(sim.chronicle.verdict_pending);
    assert!(sim.chronicle.entries.iter().any(|e| e.title == "The Charter Is Met"));
    let banner = sim.drain_events().into_iter().any(|e| {
        matches!(e, crate::plugin::SimEvent::BannerNotice { ref text } if text.starts_with("The charter is met"))
    });
    assert!(banner, "the realm hears the news");

    // Met once: the verdict does not come back.
    sim.chronicle.verdict_pending = false;
    sim.chronicle.milestone_timer = 0.0;
    sim.step_chronicle(0.05);
    assert!(!sim.chronicle.verdict_pending);
}

#[test]
fn test_every_charter_names_its_terms_and_the_lighthouse_stands_on_the_shore() {
    use crate::chronicle::{CHARTER_KINDS, CharterKind, MONUMENT_BUILDING};
    let mut sim = Simulation::new(packs_path(), None, 11, true).unwrap();
    for kind in CHARTER_KINDS {
        assert!(sim.charter_available(kind), "{:?} is offered with the default packs", kind);
        let goal = sim.charter_goal(kind);
        assert!(goal.ends_with('.') && !goal.contains('!'), "{:?}: {}", kind, goal);
        assert!(!kind.summary().is_empty());
    }
    assert!(sim.charter_goal(CharterKind::LongRoad).contains("Digital Citizens"));

    // The monument: Notables may raise it, on a coastline only.
    let def = sim.registry.buildings.get(MONUMENT_BUILDING).expect("the Great Lighthouse").clone();
    assert_eq!(def.placement, crate::registry::PlacementRule::Coast);
    assert_eq!(def.unlock_tier.as_deref(), Some("notables"));
    sim.take_charter(CharterKind::GreatLighthouse);
    assert_eq!(sim.charter_progress(), Some((0, 1)));
    let house = sim
        .buildings
        .iter_mut()
        .find(|b| b.house.is_some() && b.owner_culture_id.is_none())
        .unwrap();
    house.house.as_mut().unwrap().tier_id = "notables".into();
    sim.refresh_economy_summary();
    sim.economy.gold = 20_000.0;
    for (id, amt) in &def.resource_cost {
        sim.stockpile.insert(id.clone(), amt + 5);
    }
    let (hx, hy) = sim.map.starter_hub_tile;
    place_closest(&mut sim, MONUMENT_BUILDING, hx, hy, 30).expect("a place on the shore");
    assert_eq!(sim.charter_progress(), Some((1, 1)));
    sim.chronicle.milestone_timer = 0.0;
    sim.step_chronicle(0.05);
    assert!(sim.chronicle.charter_met_year.is_some());
}

#[test]
fn test_lord_of_the_isles_counts_vassals_and_annexed_islands() {
    use crate::chronicle::CharterKind;
    use crate::diplomacy::DiplomaticRelation;
    let mut sim = Simulation::new_with_size(packs_path(), None, 5, true, 192, 144).unwrap();
    assert!(sim.cultures.len() >= 2, "a Huge map has rivals");
    sim.step(0.1);
    sim.take_charter(CharterKind::LordOfTheIsles);
    let total = sim.cultures.len() as i64;
    assert_eq!(sim.charter_progress(), Some((0, total)));
    sim.cultures[0].relation = DiplomaticRelation::Vassal;
    sim.cultures[1].defeated = true;
    assert_eq!(sim.charter_progress(), Some((2, total)));
    sim.chronicle.milestone_timer = 0.0;
    sim.step_chronicle(0.05);
    assert_eq!(sim.chronicle.charter_met_year.is_some(), total == 2);
    for c in sim.cultures.iter_mut() {
        c.relation = DiplomaticRelation::Vassal;
    }
    sim.chronicle.milestone_timer = 0.0;
    sim.step_chronicle(0.05);
    assert!(sim.chronicle.charter_met_year.is_some());

    // An older save has no charter field and keeps a free charter.
    let mut value: serde_json::Value = serde_json::from_str(&sim.save_json().unwrap()).unwrap();
    let chron = value.get_mut("chronicle").unwrap().as_object_mut().unwrap();
    chron.remove("charter");
    chron.remove("charter_met_year");
    chron.remove("verdict_pending");
    let old = Simulation::load_json(&value.to_string()).unwrap();
    assert_eq!(old.chronicle.charter, CharterKind::Free);
    assert!(!old.chronicle.verdict_pending);
}

/// A water tile at least `min_dist` from every building of the realm.
fn open_water_far_from_buildings(sim: &Simulation, min_dist: f32) -> (f32, f32) {
    for t in &sim.map.tiles {
        if !t.terrain.is_water() {
            continue;
        }
        let (x, y) = (t.x as f32 + 0.5, t.y as f32 + 0.5);
        if sim
            .buildings
            .iter()
            .all(|b| b.distance_to_footprint(x, y) >= min_dist)
        {
            return (x, y);
        }
    }
    panic!("no open water on this map");
}

#[test]
fn test_drought_slows_the_fields_rain_helps_and_storms_keep_fishers_ashore() {
    use crate::weather::WeatherKind;
    let mut sim = Simulation::new(packs_path(), None, 11, true).unwrap();
    assert_eq!(sim.weather.kind, WeatherKind::Fair);
    assert!(sim.weather.next_in >= 200.0, "a new realm has a calm start");
    let (hx, hy) = sim.map.starter_hub_tile;
    sim.economy.gold = 5_000.0;
    for (id, amt) in [("wood", 200), ("tools", 60), ("stone", 100)] {
        sim.stockpile.insert(id.into(), amt);
    }
    sim.economy.total_population = 40;
    let farm = place_closest(&mut sim, "sheep_farm", hx, hy, 18).expect("a sheep farm");
    let fisher = sim
        .buildings
        .iter()
        .find(|b| b.def_id == "fisher")
        .map(|b| b.id)
        .or_else(|| place_closest(&mut sim, "fisher", hx, hy, 18))
        .expect("a fisher's hut");
    let speed = |sim: &Simulation, id: u32| sim.buildings.iter().find(|b| b.id == id).unwrap().speed_multiplier;

    sim.step(0.1);
    let (farm0, fish0) = (speed(&sim, farm), speed(&sim, fisher));
    assert!(farm0 > 0.0 && fish0 > 0.0);

    sim.set_weather(WeatherKind::Drought, 100.0);
    sim.step(0.1);
    assert!((speed(&sim, farm) - farm0 * 0.5).abs() < 1e-4, "drought halves the pasture");
    assert!((speed(&sim, fisher) - fish0).abs() < 1e-4, "the sea does not mind a drought");
    assert!(sim.chronicle.entries.iter().any(|e| e.kind == crate::chronicle::ChronicleKind::Weather));

    sim.set_weather(WeatherKind::Rain, 60.0);
    sim.step(0.1);
    assert!((speed(&sim, farm) - farm0 * 1.25).abs() < 1e-4, "rain helps the pasture");

    sim.set_weather(WeatherKind::Storm, 60.0);
    sim.step(0.1);
    assert!((speed(&sim, fisher) - fish0 * 0.35).abs() < 1e-4, "fishers stay ashore in a storm");

    sim.set_weather(WeatherKind::Fair, 0.0);
    sim.step(0.1);
    assert_eq!(sim.weather.kind, WeatherKind::Fair);
    assert!((speed(&sim, farm) - farm0).abs() < 1e-4);
    assert!(sim.weather.next_in > 100.0, "fair weather holds a while after a spell");

    // Spells come and go on their own; a realm's first spell is a storm.
    let mut fresh = Simulation::new(packs_path(), None, 12, true).unwrap();
    fresh.weather.next_in = 0.1;
    fresh.step_weather(0.5);
    assert_eq!(fresh.weather.kind, WeatherKind::Storm);
    let mut kinds = std::collections::BTreeSet::new();
    for _ in 0..4000 {
        sim.sim_time += 0.5;
        sim.step_weather(0.5);
        kinds.insert(sim.weather.kind.id());
    }
    assert!(kinds.len() >= 3, "fair weather and at least two kinds of spell: {kinds:?}");
}

#[test]
fn test_storm_batters_ships_at_sea_but_spares_the_quay_and_the_lighthouse() {
    use crate::weather::{STORM_SHIP_FLOOR, WeatherKind};
    let mut sim = Simulation::new(packs_path(), None, 11, true).unwrap();
    let at_quay = sim.units.iter().position(|u| u.is_ship).expect("the starter trade ship");
    let (qx, qy) = (sim.units[at_quay].x, sim.units[at_quay].y);
    assert!(sim.ship_is_sheltered(qx, qy), "the starter ship lies at the Contor's quay");
    let (ox, oy) = open_water_far_from_buildings(&sim, 30.0);
    assert!(!sim.ship_is_sheltered(ox, oy));
    let at_sea = sim.units.len();
    sim.spawn_unit("trade_ship", crate::units::UnitFaction::Player, ox, oy);
    let max = sim.units[at_sea].max_hp;

    sim.set_weather(WeatherKind::Storm, 400.0);
    for _ in 0..20 {
        sim.step_weather(0.5);
    }
    assert!(sim.units[at_sea].hp < max, "a ship at sea is battered");
    assert_eq!(sim.units[at_quay].hp, sim.units[at_quay].max_hp, "a ship at the quay rides it out");
    for _ in 0..400 {
        sim.step_weather(0.5);
    }
    let floor = (max as f32 * STORM_SHIP_FLOOR).ceil() as i32;
    assert_eq!(sim.units[at_sea].hp, floor, "a storm never sinks a ship");
    assert!(sim.weather.battered.contains(&sim.units[at_sea].id));

    // Bring her into the quay: she is mended there once the storm passes.
    sim.set_weather(WeatherKind::Fair, 0.0);
    sim.units[at_sea].x = qx;
    sim.units[at_sea].y = qy;
    for _ in 0..200 {
        sim.step_weather(0.5);
    }
    assert_eq!(sim.units[at_sea].hp, max, "the quay mends her");

    // The Great Lighthouse's light shelters ships well out from the shore.
    let def = sim.registry.buildings.get("great_lighthouse").unwrap();
    assert!(def.influence_radius > 20.0 && def.haven_radius == 0.0);
}

#[test]
fn test_a_storm_brings_bad_news_and_the_shipwrights_mend_the_fleet() {
    use crate::weather::WeatherKind;
    let mut sim = Simulation::new(packs_path(), None, 11, true).unwrap();
    sim.step(0.1);
    sim.chronicle.open_letter = None;
    sim.chronicle.letter_queue.clear();
    let ship = sim.units.iter().position(|u| u.is_ship).unwrap();
    sim.units[ship].hp = sim.units[ship].max_hp / 3;

    sim.set_weather(WeatherKind::Storm, 60.0);
    assert_eq!(sim.chronicle.open_letter.as_deref(), Some("storm_on_the_bar"));
    let story = sim.open_story().unwrap().clone();
    let refit = story.choices.iter().position(|c| c.repair_ships).expect("a refit choice");
    let free = story.choices.iter().position(|c| c.cost.is_empty()).expect("a free choice");
    assert_ne!(refit, free);
    sim.economy.gold = 1_000.0;
    sim.stockpile.insert("wood".into(), 50);
    sim.issue_command(SimCommand::ChooseStoryOption {
        story_id: story.id.clone(),
        choice: refit,
    })
    .unwrap();
    assert_eq!(sim.units[ship].hp, sim.units[ship].max_hp, "the shipwrights refit her");
    assert!(sim.chronicle.seen_stories.contains("storm_on_the_bar"));

    // A second storm finds no unread letter for a Founders' realm, and opens none.
    sim.set_weather(WeatherKind::Fair, 0.0);
    sim.set_weather(WeatherKind::Storm, 60.0);
    assert!(sim.chronicle.open_letter.is_none());

    // A drought letter can end the drought; a loss takes what the stores hold, and no more.
    sim.set_weather(WeatherKind::Fair, 0.0);
    sim.set_weather(WeatherKind::Drought, 120.0);
    assert_eq!(sim.chronicle.open_letter.as_deref(), Some("drought_low_wells"));
    let story = sim.open_story().unwrap().clone();
    let dig = story.choices.iter().position(|c| c.end_weather).unwrap();
    sim.stockpile.insert("tools".into(), 50);
    sim.issue_command(SimCommand::ChooseStoryOption {
        story_id: story.id.clone(),
        choice: dig,
    })
    .unwrap();
    assert_eq!(sim.weather.kind, WeatherKind::Fair, "the well-diggers end the drought");

    // An older save has no weather and sees its first spell soon after loading.
    let mut value: serde_json::Value = serde_json::from_str(&sim.save_json().unwrap()).unwrap();
    value.as_object_mut().unwrap().remove("weather");
    let old = Simulation::load_json(&value.to_string()).unwrap();
    assert_eq!(old.weather.kind, WeatherKind::Fair);
    assert!(old.weather.next_in <= crate::weather::OLD_SAVE_SPELL_DELAY);
}

#[test]
fn test_a_letter_loss_never_takes_more_than_the_stores_hold() {
    let mut sim = Simulation::new(packs_path(), None, 11, true).unwrap();
    sim.step(0.1);
    sim.chronicle.open_letter = None;
    sim.chronicle.letter_queue.clear();
    sim.chronicle.open_letter = Some("rats_in_the_stores".into());
    let story = sim.open_story().unwrap().clone();
    let cats = story.choices.iter().position(|c| !c.loss.is_empty()).unwrap();
    sim.stockpile.insert("fish".into(), 5);
    sim.stockpile.insert("meat".into(), 0);
    sim.issue_command(SimCommand::ChooseStoryOption {
        story_id: story.id.clone(),
        choice: cats,
    })
    .unwrap();
    assert_eq!(sim.stockpile.get("fish").copied(), Some(0));
    assert_eq!(sim.stockpile.get("meat").copied(), Some(0));
}

#[test]
fn test_observatory_forecasts_the_weather_and_indiamen_raise_trade_income() {
    use crate::weather::{FORECAST_SECS, WeatherKind};
    let mut sim = Simulation::new(packs_path(), None, 11, true).unwrap();
    // Notables may raise the Observatory and launch an East Indiaman.
    let obs = sim.registry.buildings.get("observatory").expect("the Observatory").clone();
    assert_eq!(obs.unlock_tier.as_deref(), Some("notables"));
    assert!(obs.service_tags.iter().any(|t| t == "observatory"));
    let harbor = sim.registry.buildings.get("harbor").unwrap();
    assert!(harbor.trainable_units.iter().any(|u| u == "indiaman"), "the Shipyard builds Indiamen");
    let ship = sim.registry.professions.get("indiaman").expect("the East Indiaman");
    let cog = sim.registry.professions.get("trade_ship").unwrap();
    assert!(ship.carry_capacity > cog.carry_capacity * 2 && ship.max_hp > cog.max_hp * 2);
    assert_eq!(ship.unlock_tier.as_deref(), Some("notables"));

    // Without an observatory there is no forecast.
    sim.weather.next_in = FORECAST_SECS + 5.0;
    sim.step_weather(0.1);
    assert!(sim.weather.next_kind.is_some(), "the next spell is decided ahead of time");
    assert!(sim.weather_forecast().is_none());

    let house = sim
        .buildings
        .iter_mut()
        .find(|b| b.house.is_some() && b.owner_culture_id.is_none())
        .unwrap();
    house.house.as_mut().unwrap().tier_id = "notables".into();
    sim.refresh_economy_summary();
    sim.economy.gold = 20_000.0;
    for (id, amt) in &obs.resource_cost {
        sim.stockpile.insert(id.clone(), amt + 5);
    }
    let (hx, hy) = sim.map.starter_hub_tile;
    place_closest(&mut sim, "observatory", hx, hy, 20).expect("room for an Observatory");
    let (kind, secs) = sim.weather_forecast().expect("the astronomers read the sky");
    assert_eq!(kind, WeatherKind::Storm, "a realm's first spell is a storm");
    assert!(secs > FORECAST_SECS);
    sim.pending_events.clear();
    sim.step_weather(6.0);
    assert!(sim.weather.forecast_given);
    let warned = sim.pending_events.iter().any(|e| {
        matches!(e, crate::plugin::SimEvent::BannerNotice { text } if text.contains("observatory") && text.contains("storm"))
    });
    assert!(warned, "the observatory warns of the storm");
    for _ in 0..200 {
        if sim.weather.kind != WeatherKind::Fair {
            break;
        }
        sim.step_weather(0.5);
    }
    assert_eq!(sim.weather.kind, WeatherKind::Storm, "the storm it foresaw has come");

    // Each Indiaman raises trade-pact income by half, up to two and a half times.
    assert_eq!(sim.fleet_trade_multiplier(), 1.0);
    let (wx, wy) = sim.map.find_water_near(hx, hy);
    for _ in 0..5 {
        sim.spawn_unit("indiaman", crate::units::UnitFaction::Player, wx as f32 + 0.5, wy as f32 + 0.5);
    }
    assert!((sim.fleet_trade_multiplier() - 2.5).abs() < 1e-5);
}

/// Houses for the fire tests: a tight row of Founders' homes next to the starting Contor.
fn fire_row(sim: &mut Simulation, n: usize) -> Vec<u32> {
    sim.economy.gold = 50_000.0;
    let (hx, hy) = sim.map.starter_hub_tile;
    let mut ids = Vec::new();
    for _ in 0..n {
        ids.push(place_closest(sim, "pioneer_house", hx + 4, hy + 4, 14).expect("room for a house"));
    }
    ids
}

#[test]
fn test_fire_spreads_along_a_timber_row_but_never_burns_a_house_down() {
    let mut sim = Simulation::new(packs_path(), None, 21, true).unwrap();
    let row = fire_row(&mut sim, 6);
    sim.economy.total_population = 60;
    sim.fire.next_in = 9_999.0;
    let first = row[0];
    assert!(sim.ignite(first), "a Founders' house burns");
    assert!(!sim.ignite(first), "a burning house cannot be lit twice");
    // A burning building does no work.
    sim.step(0.05);
    assert_eq!(sim.buildings.iter().find(|b| b.id == first).unwrap().speed_multiplier, 0.0);
    let max_hp = sim.buildings.iter().find(|b| b.id == first).unwrap().max_hp;
    let mut spread = false;
    for _ in 0..(38 * 10) {
        sim.sim_time += 0.1;
        sim.step_fire(0.1);
        spread |= sim.fires_burning() > 1;
        let b = sim.buildings.iter().find(|b| b.id == first).unwrap();
        assert!(b.hp as f32 >= max_hp as f32 * crate::fire::FIRE_HP_FLOOR - 1.0, "fire never burns a house down");
    }
    assert!(spread, "with no Fire Watch the fire leaps to the neighbours");
    let b = sim.buildings.iter().find(|b| b.id == first).unwrap();
    assert!(b.hp < max_hp, "the fire did damage");
    // Everything burns out in the end: what has burnt cannot catch again for a while.
    for _ in 0..(400 * 10) {
        sim.sim_time += 0.1;
        sim.step_fire(0.1);
    }
    assert_eq!(sim.fires_burning(), 0, "every fire burns itself out");
}

#[test]
fn test_the_fire_watch_puts_fires_out_and_rain_does_too() {
    let mut sim = Simulation::new(packs_path(), None, 22, true).unwrap();
    let row = fire_row(&mut sim, 5);
    sim.fire.next_in = 9_999.0;
    let def = sim.registry.buildings.get("fire_watch").expect("the Fire Watch").clone();
    assert!(def.service_tags.iter().any(|t| t == "fire_watch"));
    sim.economy.total_population = 60;
    sim.refresh_economy_summary();
    sim.economy.total_population = sim.economy.total_population.max(60);
    for (id, amt) in &def.resource_cost {
        sim.stockpile.insert(id.clone(), amt + 5);
    }
    let (hx, hy) = {
        let b = sim.buildings.iter().find(|b| b.id == row[0]).unwrap();
        (b.tile_x, b.tile_y)
    };
    place_closest(&mut sim, "fire_watch", hx, hy, 10).expect("room for a Fire Watch");
    let watched = sim.buildings.iter().find(|b| b.id == row[0]).unwrap().clone();
    assert!(sim.fire_cover(&watched, "fire_watch"));
    sim.ignite(row[0]);
    for _ in 0..(8 * 10) {
        sim.sim_time += 0.1;
        sim.step_fire(0.1);
    }
    assert_eq!(sim.fires_burning(), 0, "the Fire Watch has it out within moments");

    // Rain puts a fire out far sooner than it would burn on its own.
    let mut sim = Simulation::new(packs_path(), None, 23, true).unwrap();
    let row = fire_row(&mut sim, 2);
    sim.fire.next_in = 9_999.0;
    sim.ignite(row[0]);
    sim.set_weather(crate::weather::WeatherKind::Rain, 500.0);
    for _ in 0..(8 * 10) {
        sim.sim_time += 0.1;
        sim.step_fire(0.1);
    }
    assert_eq!(sim.fires_burning(), 0, "rain puts the fire out");
}

#[test]
fn test_a_fire_breaks_out_in_time_rings_the_bell_and_brings_a_letter() {
    let mut sim = Simulation::new(packs_path(), None, 24, true).unwrap();
    assert_eq!(sim.fire.next_in, crate::fire::FIRST_FIRE_DELAY, "a new realm waits for its first fire");
    fire_row(&mut sim, 6);
    sim.economy.total_population = 60;
    sim.chronicle.open_letter = None;
    sim.chronicle.letter_queue.clear();
    sim.fire.next_in = 0.5;
    sim.pending_events.clear();
    for _ in 0..10 {
        sim.sim_time += 0.1;
        sim.step_fire(0.1);
    }
    assert_eq!(sim.fires_burning(), 1, "a fire broke out");
    assert_eq!(sim.fire.fires, 1);
    assert!(sim.pending_events.iter().any(|e| matches!(e, crate::plugin::SimEvent::FireBell { .. })));
    assert!(sim.pending_events.iter().any(|e| matches!(e, crate::plugin::SimEvent::BannerNotice { text } if text.starts_with("Fire in "))));
    let letter = sim.chronicle.open_letter.clone().or_else(|| sim.chronicle.letter_queue.first().cloned());
    assert_eq!(letter.as_deref(), Some("fire_on_the_row"), "the row writes about its fire");
    assert!(sim.fire.next_in >= 300.0, "the next fire is minutes away");

    // A letter's brigade puts every fire out.
    sim.douse_all_fires();
    assert_eq!(sim.fires_burning(), 0);

    // An old save sees its first fire soon after loading.
    let mut value: serde_json::Value = serde_json::from_str(&sim.save_json().unwrap()).unwrap();
    value.as_object_mut().unwrap().remove("fire");
    let old: crate::fire::FireState = serde_json::from_value(serde_json::json!({})).unwrap();
    assert_eq!(old.next_in, crate::fire::OLD_SAVE_FIRE_DELAY);
}

/// A street of lived-in Founders' houses for the fever tests.
fn fever_street(sim: &mut Simulation, n: usize) -> Vec<u32> {
    let ids = fire_row(sim, n);
    for b in &mut sim.buildings {
        if let Some(h) = &mut b.house {
            h.residents = h.residents.max(3.0);
        }
    }
    sim.fire.next_in = 9_999.0;
    sim.fever.next_in = 9_999.0;
    ids
}

#[test]
fn test_fever_passes_along_the_street_and_a_sick_household_pays_no_taxes() {
    let mut sim = Simulation::new(packs_path(), None, 31, true).unwrap();
    let street = fever_street(&mut sim, 8);
    sim.economy.total_population = 90;
    let first = street[0];
    sim.step(0.05);
    let healthy_tax = sim.economy.tax_gold_per_min;
    assert!(healthy_tax > 0.0, "the street pays its taxes");
    assert!(sim.fall_ill(first), "a Founders' household falls ill");
    assert!(!sim.fall_ill(first), "a sick household cannot fall ill twice");
    sim.step(0.05);
    assert!(sim.economy.tax_gold_per_min < healthy_tax, "a sick household pays no taxes");
    let mut spread = false;
    for _ in 0..(70 * 10) {
        sim.sim_time += 0.1;
        sim.step_fever(0.1);
        spread |= sim.houses_with_fever() > 1;
    }
    assert!(spread, "with no physician the fever passes along the street");
    // Every fever runs its course, and a household just recovered stays well a while.
    for _ in 0..(600 * 10) {
        sim.sim_time += 0.1;
        sim.step_fever(0.1);
    }
    assert_eq!(sim.houses_with_fever(), 0, "every fever runs its course");
    assert!(sim.buildings.iter().all(|b| b.house.is_none() || b.hp > 0), "nobody's home is harmed");
}

#[test]
fn test_the_physician_cures_and_the_bathhouse_guards() {
    let mut sim = Simulation::new(packs_path(), None, 32, true).unwrap();
    let street = fever_street(&mut sim, 5);
    sim.economy.total_population = 90;
    let (hx, hy) = {
        let b = sim.buildings.iter().find(|b| b.id == street[0]).unwrap();
        (b.tile_x, b.tile_y)
    };
    for id in ["physician", "bathhouse"] {
        let def = sim.registry.buildings.get(id).unwrap_or_else(|| panic!("{id} in the packs")).clone();
        assert!(def.service_tags.iter().any(|t| t == id), "{id} offers its service");
    }
    let unguarded = sim.fever_risk(&sim.buildings.iter().find(|b| b.id == street[0]).unwrap().clone());
    // The physician comes with the Homesteaders and the bathhouse with the Townsfolk.
    sim.economy.highest_tier_order = sim.registry.tier_rank("citizens");
    for id in ["physician", "bathhouse"] {
        for (res, amt) in sim.registry.buildings[id].resource_cost.clone() {
            *sim.stockpile.entry(res).or_insert(0) += amt + 5;
        }
    }
    place_closest(&mut sim, "physician", hx, hy, 10).expect("room for a physician");
    let tended = sim.buildings.iter().find(|b| b.id == street[0]).unwrap().clone();
    assert!(sim.fire_cover(&tended, "physician"));
    sim.fall_ill(street[0]);
    for _ in 0..(12 * 10) {
        sim.sim_time += 0.1;
        sim.step_fever(0.1);
    }
    assert_eq!(sim.houses_with_fever(), 0, "the physician has the household well in moments");

    sim.economy.highest_tier_order = sim.registry.tier_rank("citizens");
    place_closest(&mut sim, "bathhouse", hx, hy, 12).expect("room for a bathhouse");
    let guarded = sim.buildings.iter().find(|b| b.id == street[0]).unwrap().clone();
    assert!(sim.fire_cover(&guarded, "bathhouse"));
    let risk = sim.fever_risk(&guarded);
    assert!(risk < unguarded * 0.5, "a bathhouse keeps most fevers away ({risk} vs {unguarded})");

    // Workshops and empty houses never fall ill.
    let workshop = sim.buildings.iter().find(|b| b.house.is_none()).unwrap().clone();
    assert_eq!(sim.fever_risk(&workshop), 0.0);
}

#[test]
fn test_a_fever_breaks_out_in_time_and_brings_a_letter() {
    let mut sim = Simulation::new(packs_path(), None, 33, true).unwrap();
    assert_eq!(sim.fever.next_in, crate::fever::FIRST_FEVER_DELAY, "a new realm waits for its first fever");
    fever_street(&mut sim, 8);
    sim.economy.total_population = 90;
    sim.chronicle.open_letter = None;
    sim.chronicle.letter_queue.clear();
    sim.fever.next_in = 0.5;
    sim.pending_events.clear();
    for _ in 0..10 {
        sim.sim_time += 0.1;
        sim.step_fever(0.1);
    }
    assert!(sim.houses_with_fever() >= 1, "a fever broke out");
    assert_eq!(sim.fever.outbreaks, 1);
    assert!(sim.pending_events.iter().any(|e| matches!(e, crate::plugin::SimEvent::FeverNotice { .. })));
    assert!(sim.pending_events.iter().any(|e| matches!(e, crate::plugin::SimEvent::BannerNotice { text } if text.starts_with("Fever in "))));
    let letter = sim.chronicle.open_letter.clone().or_else(|| sim.chronicle.letter_queue.first().cloned());
    assert_eq!(letter.as_deref(), Some("the_sweating_sickness"), "the midwife writes about the fever");
    assert!(sim.fever.next_in >= 420.0, "the next fever is minutes away");

    // A letter's physician cures every household.
    sim.cure_all_fevers();
    assert_eq!(sim.houses_with_fever(), 0);

    // An old save sees its first fever a little after loading.
    let old: crate::fever::FeverState = serde_json::from_value(serde_json::json!({})).unwrap();
    assert_eq!(old.next_in, crate::fever::OLD_SAVE_FEVER_DELAY);
}

#[test]
fn test_ornaments_make_a_street_pleasant_and_raise_its_taxes() {
    let mut sim = Simulation::new(packs_path(), None, 41, true).unwrap();
    let street = fever_street(&mut sim, 4);
    sim.economy.total_population = 90;
    sim.step(0.05);
    let plain_tax = sim.economy.tax_gold_per_min;
    let house = sim.buildings.iter().find(|b| b.id == street[0]).unwrap().clone();
    assert_eq!(house.house.as_ref().unwrap().beauty, 0.0, "a bare street has no charm");

    for id in ["shade_tree", "box_hedge", "flower_bed", "fountain", "statue"] {
        let def = sim.registry.buildings.get(id).unwrap_or_else(|| panic!("{id} in the packs")).clone();
        assert!(def.beauty > 0.0, "{id} adds beauty");
        assert_eq!(def.category, crate::registry::BuildingCategory::Ornament, "{id} is an ornament");
        assert!(def.outputs.is_empty(), "{id} makes nothing, so it never asks for a road");
    }
    assert!(sim.registry.buildings["fountain"].service_tags.iter().any(|t| t == "well"), "a fountain serves as a well");

    sim.economy.highest_tier_order = sim.registry.tier_rank("merchants");
    for id in ["fountain", "statue"] {
        for (res, amt) in sim.registry.buildings[id].resource_cost.clone() {
            *sim.stockpile.entry(res).or_insert(0) += amt + 5;
        }
    }
    for id in ["shade_tree", "shade_tree", "flower_bed", "fountain"] {
        sim.economy.highest_tier_order = sim.registry.tier_rank("merchants");
        place_closest(&mut sim, id, house.tile_x, house.tile_y, 6).unwrap_or_else(|| panic!("room for {id}"));
    }
    sim.step(0.05);
    let charmed = sim.buildings.iter().find(|b| b.id == street[0]).unwrap().house.as_ref().unwrap().beauty;
    assert!(charmed > 0.5, "trees, flowers and a fountain make the street pleasant ({charmed})");
    assert!(sim.economy.tax_gold_per_min > plain_tax * 1.02, "a pleasant street pays more");

    // However many ornaments crowd in, the charm has a ceiling.
    sim.economy.highest_tier_order = sim.registry.tier_rank("merchants");
    place_closest(&mut sim, "statue", house.tile_x, house.tile_y, 8).expect("room for a statue");
    for _ in 0..6 {
        place_closest(&mut sim, "box_hedge", house.tile_x, house.tile_y, 6);
    }
    sim.step(0.05);
    let full = sim.buildings.iter().find(|b| b.id == street[0]).unwrap().house.as_ref().unwrap().beauty;
    assert!(full <= crate::economy::MAX_BEAUTY + 1e-6, "beauty is capped ({full})");
    let ornament_warnings = sim
        .buildings
        .iter()
        .filter(|b| sim.registry.buildings.get(&b.def_id).is_some_and(|d| d.beauty > 0.0))
        .filter(|b| b.connectivity_warning.is_some())
        .count();
    assert_eq!(ornament_warnings, 0, "ornaments never warn about roads");
}

#[test]
fn test_pirates_take_a_toll_off_the_point_until_a_battery_drives_them_off() {
    use crate::pirates::{PIRATE_BOUNTY, PIRATE_SHIP, PIRATE_TRADE_SHARE, TOLL_SECS};
    let mut sim = Simulation::new(packs_path(), None, 11, true).unwrap();
    let battery = sim.registry.buildings.get("harbour_battery").expect("the Harbour Battery").clone();
    assert_eq!(battery.behavior_id.as_deref(), Some("battery_defense"));
    assert_eq!(battery.unlock_tier.as_deref(), Some("citizens"));
    assert!(battery.influence_radius >= 8.0);
    let sloop = sim.registry.professions.get(PIRATE_SHIP).expect("the pirate sloop").clone();
    assert_eq!(sloop.attack_damage, 0, "she never fires on the town");

    // A small realm is not worth a pirate's while.
    assert!(sim.economy.total_population < crate::pirates::PIRATES_MIN_POPULATION);
    sim.pirates.next_in = 0.0;
    sim.step_pirates(0.1);
    assert!(sim.pirates.ship_id.is_none());

    sim.economy.gold = 50_000.0;
    for (id, amt) in [("wood", 80), ("tools", 30), ("stone", 80), ("bricks", 40)] {
        sim.stockpile.insert(id.into(), amt);
    }
    let (hx, hy) = sim.map.starter_hub_tile;
    sim.pending_events.clear();
    assert!(sim.start_pirates(), "a pirate sloop comes to lie off the harbour");
    assert!(sim.pirates_lurking());
    let ship = sim.pirate_ship().unwrap().clone();
    assert!(ship.is_ship && ship.faction == crate::UnitFaction::Raider);
    assert!(sim
        .pending_events
        .iter()
        .any(|e| matches!(e, crate::plugin::SimEvent::PirateNotice { .. })));
    assert!(sim.chronicle.entries.iter().any(|e| e.title == "Pirates Off the Point"));
    // Trade pacts pay half while she lies there.
    assert!((sim.fleet_trade_multiplier() - PIRATE_TRADE_SHARE).abs() < 1e-5);

    // She takes a toll of the coasting trade from the treasury.
    let before = sim.economy.gold;
    for _ in 0..((TOLL_SECS / 0.5) as i32 + 2) {
        sim.step_pirates(0.5);
    }
    assert!(sim.economy.gold < before, "she takes a toll");
    assert!(sim.pirates.taken > 0);

    // A harbour battery with her under its guns drives her off, and the harbour pays a bounty.
    sim.economy.highest_tier_order = sim.registry.tier_rank("citizens");
    let bid = place_closest(&mut sim, "harbour_battery", hx, hy, 24).expect("room for a battery on the coast");
    let b = sim.buildings.iter().find(|b| b.id == bid).unwrap().clone();
    let (wx, wy) = sim.map.find_water_near(b.tile_x, b.tile_y);
    let (bx, by) = b.center();
    assert!(((wx as f32 + 0.5 - bx).powi(2) + (wy as f32 + 0.5 - by).powi(2)).sqrt() < battery.influence_radius);
    let sid = ship.id;
    if let Some(u) = sim.units.iter_mut().find(|u| u.id == sid) {
        u.x = wx as f32 + 0.5;
        u.y = wy as f32 + 0.5;
        u.path.clear();
        u.order = crate::UnitOrder::Patrol { ax: u.x, ay: u.y, bx: u.x, by: u.y, to_b: false };
    }
    assert!(sim.battery_covers(wx as f32 + 0.5, wy as f32 + 0.5));
    let mut steps = 0;
    while sim.pirates_lurking() && steps < 1200 {
        sim.step(0.1);
        steps += 1;
    }
    assert!(!sim.pirates_lurking(), "the battery drives her off");
    assert_eq!(sim.pirates.driven_off, 1);
    assert!(sim.chronicle.entries.iter().any(|e| e.title == "The Pirates Driven Off"));
    assert!(PIRATE_BOUNTY > 0);
    assert!((sim.fleet_trade_multiplier() - 1.0).abs() < 1e-5, "trade pays in full again");
    // She runs for the open sea and is gone.
    for _ in 0..400 {
        sim.step(0.1);
    }
    assert!(sim.pirates.ship_id.is_none());
    assert!(!sim.units.iter().any(|u| u.id == sid));
    assert!(sim.pirates.next_in > 300.0, "pirates do not come straight back");

    // A letter can pay the next one to go.
    sim.pirates.next_in = 0.0;
    sim.economy.total_population = 500;
    sim.step_pirates(0.1);
    assert!(sim.pirates_lurking(), "the next sloop comes");
    sim.end_pirates_now();
    assert!(!sim.pirates_lurking());
    assert_eq!(sim.pirates.driven_off, 1, "no bounty for one paid to go");
}

#[test]
fn test_a_cathedral_rises_stage_by_stage_and_a_guildhall_speeds_its_workshops() {
    let mut sim = Simulation::new(packs_path(), None, 43, true).unwrap();
    let street = fever_street(&mut sim, 4);
    sim.economy.total_population = 220;
    sim.economy.highest_tier_order = sim.registry.tier_rank("merchants");
    sim.economy.gold = 20_000.0;
    for res in ["stone", "wood", "tools", "bricks", "glass", "steel"] {
        sim.stockpile.insert(res.into(), 400);
    }
    let def = sim.registry.buildings.get("cathedral").expect("the cathedral is in the packs").clone();
    assert_eq!(def.stages.len(), 4, "foundations, walls, roof, spire");
    assert!(def.unique);
    let house = sim.buildings.iter().find(|b| b.id == street[0]).unwrap().clone();
    let cid = place_closest(&mut sim, "cathedral", house.tile_x, house.tile_y, 12).expect("room for a cathedral");
    let cat = |sim: &Simulation| sim.buildings.iter().find(|b| b.id == cid).unwrap().clone();
    assert_eq!(cat(&sim).stage, 0);
    assert!(cat(&sim).raising > 40.0, "the masons start on the foundations at once");
    assert!(sim.next_stage(cid).is_err(), "no second stage while the first is in hand");

    // Only one may stand in the realm.
    let mut second = false;
    for dy in -20..=20_i32 {
        for dx in -20..=20_i32 {
            let tx = (house.tile_x as i32 + dx).clamp(1, sim.map.width as i32 - 5) as u16;
            let ty = (house.tile_y as i32 + dy).clamp(1, sim.map.height as i32 - 5) as u16;
            second |= sim.can_place_building("cathedral", tx, ty) == PlacementResult::Ok;
        }
    }
    assert!(!second, "a second cathedral cannot be laid out");

    // A building site is not yet a chapel, nor a pleasure to live beside.
    sim.step(0.05);
    let h = sim.buildings.iter().find(|b| b.id == street[0]).unwrap().house.clone().unwrap();
    let in_reach = cat(&sim).distance_to_footprint(house.center().0, house.center().1) <= def.influence_radius;
    assert!(in_reach, "the street is within the cathedral's reach");
    assert_eq!(h.beauty, 0.0, "the building site adds no beauty yet");

    // The foundations are finished; then each stage is paid for in turn.
    sim.pending_events.clear();
    for _ in 0..50 {
        sim.step_stages(1.0);
    }
    assert_eq!(cat(&sim).stage, 1);
    assert_eq!(cat(&sim).raising, 0.0);
    assert!(sim.pending_events.iter().any(|e| matches!(e, crate::plugin::SimEvent::StageRaised { finished: false, .. })));
    let gold = sim.economy.gold;
    let stone = sim.stockpile["stone"];
    sim.issue_command(SimCommand::RaiseStage { building_id: cid }).expect("the walls can be begun");
    assert_eq!(sim.economy.gold, gold - def.stages[1].gold_cost as f32, "the walls are paid for");
    assert_eq!(sim.stockpile["stone"], stone - def.stages[1].resource_cost["stone"]);
    assert!(sim.issue_command(SimCommand::RaiseStage { building_id: cid }).is_err(), "one stage at a time");
    for _ in 0..70 {
        sim.step_stages(1.0);
    }
    assert_eq!(cat(&sim).stage, 2);
    sim.step(0.05);
    let half = sim.buildings.iter().find(|b| b.id == street[0]).unwrap().house.clone().unwrap().beauty;
    assert!(half > 0.0, "each stage makes the streets around it pleasanter ({half})");

    // A stage the treasury cannot pay for waits.
    sim.economy.gold = 10.0;
    assert!(sim.next_stage(cid).unwrap_err().contains("Gold"));
    sim.economy.gold = 20_000.0;
    for _ in 0..2 {
        sim.issue_command(SimCommand::RaiseStage { building_id: cid }).expect("the next stage can be begun");
        for _ in 0..80 {
            sim.step_stages(1.0);
        }
    }
    assert_eq!(cat(&sim).stage, 4, "the spire is raised");
    assert!(sim.next_stage(cid).is_err(), "nothing left to build");
    assert!(sim.pending_events.iter().any(|e| matches!(e, crate::plugin::SimEvent::StageRaised { finished: true, .. })));
    assert!(sim.chronicle.entries.iter().any(|e| e.kind == crate::chronicle::ChronicleKind::Monument));
    assert_eq!(sim.monument_stages("cathedral"), (4, 4));
    sim.step(0.05);
    let h = sim.buildings.iter().find(|b| b.id == street[0]).unwrap().house.clone().unwrap();
    assert!(h.services_in_range.iter().any(|t| t == "chapel"), "the finished cathedral serves as a chapel");
    assert!(h.beauty > half, "the finished cathedral is a pleasure to live beside");

    // A guildhall makes the workshops in its reach work faster.
    assert_eq!(sim.registry.buildings["guildhall"].behavior_id.as_deref(), Some("guild_aura"));
    sim.economy.total_population = 220;
    sim.economy.highest_tier_order = sim.registry.tier_rank("merchants");
    let tm = place_closest(&mut sim, "toolmaker", house.tile_x, house.tile_y, 14).expect("room for a toolmaker");
    sim.step(0.05);
    let before = sim.buildings.iter().find(|b| b.id == tm).unwrap().speed_multiplier;
    let tmb = sim.buildings.iter().find(|b| b.id == tm).unwrap().clone();
    sim.economy.total_population = 220;
    sim.economy.highest_tier_order = sim.registry.tier_rank("merchants");
    place_closest(&mut sim, "guildhall", tmb.tile_x, tmb.tile_y, 8).expect("room for a guildhall");
    sim.step(0.05);
    let after = sim.buildings.iter().find(|b| b.id == tm).unwrap().speed_multiplier;
    assert!(
        (after - before - crate::plugin::GUILD_SPEED_BONUS).abs() < 1e-4,
        "the guild speeds its workshops ({before} -> {after})"
    );
}

#[test]
fn buildings_and_goods_of_later_ages_stay_unknown_until_the_realm_gets_there() {
    let mut sim = Simulation::new(packs_path(), None, 1503, true).unwrap();
    for _ in 0..20 {
        sim.step(0.1);
    }
    let known = |sim: &Simulation, id: &str| sim.is_building_known(&sim.registry.buildings[id]);
    assert_eq!(sim.reached_tier_order(), 1);
    assert_eq!(sim.next_tier().map(|t| t.id.as_str()), Some("settlers"));
    // The founders' own buildings are known even while they wait for more people.
    assert!(known(&sim, "fisher") && known(&sim, "fire_watch"));
    assert!(sim.is_building_unlocked(&sim.registry.buildings["fire_watch"]).is_err());
    assert!(!known(&sim, "brewery") && !known(&sim, "glassworks") && !known(&sim, "chip_fab"));
    assert!(sim.is_good_known("wood") && sim.is_good_known("cloth") && sim.is_good_known("wool"));
    assert!(!sim.is_good_known("hops") && !sim.is_good_known("glass") && !sim.is_good_known("microchips"));
    // A good traded in early is known from then on for as long as any is held.
    sim.stockpile.insert("glass".into(), 3);
    assert!(sim.is_good_known("glass"));

    // The first Homesteaders move in: the age is proclaimed once and its buildings appear.
    sim.pending_events.clear();
    let house = sim.buildings.iter_mut().find(|b| b.house.is_some()).unwrap();
    let h = house.house.as_mut().unwrap();
    h.tier_id = "settlers".into();
    h.residents = 9.0;
    for _ in 0..80 {
        sim.step(0.1);
    }
    let proclaimed = sim
        .pending_events
        .iter()
        .filter(|e| matches!(e, crate::plugin::SimEvent::NewAge { tier_id } if tier_id == "settlers"))
        .count();
    assert_eq!(proclaimed, 1, "one proclamation for one age");
    assert!(known(&sim, "brewery") && !known(&sim, "guildhall"));
    assert_eq!(sim.next_tier().map(|t| t.id.as_str()), Some("citizens"));

    // Should the Homesteaders leave again, what they brought stays on show.
    sim.economy.highest_tier_order = 1;
    assert!(known(&sim, "brewery"));
}

#[test]
fn a_realm_keeps_its_name_and_older_saves_load_without_one() {
    let mut sim = Simulation::new(packs_path(), None, 1503, true).unwrap();
    sim.realm_name = "Ashmere".into();
    let json = sim.save_json().unwrap();
    assert!(!json.contains("\n  "), "saves are written compactly");
    assert_eq!(Simulation::load_json(&json).unwrap().realm_name, "Ashmere");
    let mut value: serde_json::Value = serde_json::from_str(&json).unwrap();
    value.as_object_mut().unwrap().remove("realm_name");
    assert_eq!(Simulation::load_json(&value.to_string()).unwrap().realm_name, "");
}

#[test]
fn test_a_feast_costs_the_town_and_lifts_it_for_a_while() {
    let mut sim = Simulation::new(packs_path(), None, 1503, true).unwrap();
    let hold = |sim: &mut Simulation, kind| sim.issue_command(SimCommand::HoldFeast(kind));
    assert!(hold(&mut sim, crate::feast::FeastKind::HarvestHome).is_err(), "founders have no time for feasts");

    sim.chronicle.tiers_reached.insert("settlers".into());
    sim.economy.gold = 10_000.0;
    sim.stockpile.insert("fish".into(), 30);
    sim.stockpile.insert("meat".into(), 10);
    sim.stockpile.insert("alcohol".into(), 20);
    assert!(hold(&mut sim, crate::feast::FeastKind::Regatta).unwrap_err().contains("met no one"));

    let cost = sim.feast_cost();
    hold(&mut sim, crate::feast::FeastKind::CraftsmensFair).unwrap();
    assert_eq!(sim.economy.gold, 10_000.0 - cost.gold as f32);
    assert_eq!(sim.stockpile["fish"] + sim.stockpile["meat"], 40 - cost.food);
    assert_eq!(sim.stockpile["fish"], 30 - cost.food, "the fullest larder is emptied first");
    assert_eq!(sim.stockpile["alcohol"], 20 - cost.ale);
    assert!(hold(&mut sim, crate::feast::FeastKind::HarvestHome).unwrap_err().contains("still going on"));

    sim.peaceful_mode = true;
    sim.step(0.05);
    let work = |sim: &Simulation| {
        sim.buildings.iter().find(|b| b.def_id == "woodcutter").map(|b| b.speed_multiplier).unwrap()
    };
    let during = work(&sim);
    for _ in 0..(crate::feast::FEAST_SECS / 0.25) as u32 + 4 {
        sim.step(0.25);
    }
    assert!(sim.feast_on().is_none());
    assert!(during > work(&sim) * 1.1, "the fair hurried the woodcutter: {} against {}", during, work(&sim));
    let why = hold(&mut sim, crate::feast::FeastKind::HarvestHome).unwrap_err();
    assert!(why.contains("resting"), "{why}");
    assert_eq!(sim.feast.held, 1);
    assert!(sim.chronicle.completed_milestones.contains("a_reason_to_dance"));
    assert!(sim.chronicle.entries.iter().any(|e| e.kind == crate::chronicle::ChronicleKind::Feast));

    // A saved feast goes on after loading, and saves from before feasts load without one.
    let mut save: serde_json::Value = serde_json::from_str(&sim.save_json().unwrap()).unwrap();
    save.as_object_mut().unwrap().remove("feast");
    let old = Simulation::load_json(&save.to_string()).unwrap();
    assert!(old.feast_on().is_none() && old.feast.held == 0);
}

#[test]
fn test_the_harvest_home_fills_houses_and_the_regatta_wins_friends() {
    let mut base = Simulation::new(packs_path(), None, 1503, true).unwrap();
    base.chronicle.tiers_reached.insert("settlers".into());
    base.economy.gold = 50_000.0;
    for id in ["fish", "meat", "cloth", "alcohol"] {
        base.stockpile.insert(id.into(), 300);
    }
    let grown = |mut sim: Simulation, feast: Option<crate::feast::FeastKind>| {
        if let Some(kind) = feast {
            sim.issue_command(SimCommand::HoldFeast(kind)).unwrap();
        }
        let before = sim.economy.total_population;
        for _ in 0..24 {
            sim.step(0.25);
        }
        sim.economy.total_population - before
    };
    let plain = grown(base.clone(), None);
    let feasting = grown(base.clone(), Some(crate::feast::FeastKind::HarvestHome));
    assert!(feasting > plain, "{feasting} newcomers with a feast, {plain} without");

    base.cultures[0].discovered = true;
    let before = base.cultures[0].attitude;
    base.issue_command(SimCommand::HoldFeast(crate::feast::FeastKind::Regatta)).unwrap();
    assert!(base.cultures[0].attitude > before);
}

#[test]
fn test_a_neighbour_asks_for_goods_and_thanks_the_realm() {
    let mut sim = Simulation::new(packs_path(), None, 1503, true).unwrap();
    sim.peaceful_mode = true;
    let run = |sim: &mut Simulation, secs: f32| (0..(secs / 0.25) as u32).for_each(|_| sim.step(0.25));
    for c in &mut sim.cultures {
        c.discovered = false;
    }
    sim.requests.wait = 0.0;
    sim.step_requests(1.0);
    assert!(sim.open_request().is_none(), "nobody asks before we have met");
    assert!(sim.issue_command(SimCommand::AnswerRequest).is_err());

    sim.cultures[0].discovered = true;
    let before = sim.cultures[0].attitude;
    run(&mut sim, 60.0);
    let r = sim.open_request().cloned().expect("the people we met asks for something");
    assert_eq!(r.culture_id, sim.cultures[0].id);
    assert_ne!(r.good, sim.cultures[0].specialty_export, "nobody asks for what they sell");
    assert!(sim.buildings.iter().any(|b| b.owner_culture_id.is_none()
        && sim.registry.buildings[&b.def_id].outputs.contains_key(&r.good)), "they ask for what we make");
    assert!(r.gold > sim.registry.resource_sell_price(&r.good) * r.amount, "better than the quay pays");
    assert!(r.gold < sim.registry.resource_buy_price(&r.good) * r.amount, "no profit in buying it at the quay");

    // Too little in the stores: nothing is taken.
    sim.stockpile.insert(r.good.clone(), r.amount - 1);
    assert!(sim.issue_command(SimCommand::AnswerRequest).unwrap_err().contains("We have"));
    assert_eq!(sim.stockpile[&r.good], r.amount - 1);

    // A request outlives a save.
    let mut loaded = Simulation::load_json(&sim.save_json().unwrap()).unwrap();
    assert_eq!(loaded.open_request().map(|q| (&q.good, q.amount)), Some((&r.good, r.amount)));

    loaded.stockpile.insert(r.good.clone(), r.amount + 3);
    let gold = loaded.economy.gold;
    loaded.issue_command(SimCommand::AnswerRequest).unwrap();
    assert_eq!(loaded.stockpile[&r.good], 3);
    assert_eq!(loaded.economy.gold, gold + r.gold as f32);
    assert_eq!(loaded.cultures[0].attitude, (before + crate::requests::REQUEST_ATTITUDE).min(100));
    assert!(loaded.open_request().is_none());
    loaded.step_chronicle(5.0);
    assert!(loaded.chronicle.entries.iter().any(|e| e.kind == crate::chronicle::ChronicleKind::Neighbours));

    // Left alone, the request passes and nobody minds.
    let before = sim.cultures[0].attitude;
    sim.step_requests(crate::requests::REQUEST_SECS + 1.0);
    assert!(sim.open_request().is_none());
    assert_eq!((sim.cultures[0].attitude, sim.requests.answered), (before, 0));

    // War ends the asking.
    sim.requests.wait = 0.0;
    sim.step_requests(1.0);
    assert!(sim.open_request().is_some());
    sim.cultures[0].relation = crate::DiplomaticRelation::War;
    sim.step_requests(0.1);
    assert!(sim.open_request().is_none());

    // Saves from before there were requests load with none.
    let mut save: serde_json::Value = serde_json::from_str(&sim.save_json().unwrap()).unwrap();
    save.as_object_mut().unwrap().remove("requests");
    let old = Simulation::load_json(&save.to_string()).unwrap();
    assert!(old.open_request().is_none() && old.requests.answered == 0);
}

#[test]
fn test_the_villagers_talk_about_what_is_going_on() {
    let mut sim = Simulation::new(packs_path(), None, 1503, true).unwrap();
    sim.peaceful_mode = true;
    let run = |sim: &mut Simulation| (0..160).for_each(|_| sim.step(0.25));
    run(&mut sim);
    let said = |sim: &Simulation| -> Vec<String> {
        sim.actors.iter().filter_map(|a| a.profile.as_ref()).map(|p| p.thought.clone()).collect()
    };
    assert!(!said(&sim).is_empty());

    // The Regatta gives them something to talk about; when it is over, they stop.
    sim.weather.kind = crate::WeatherKind::Fair;
    assert!(!sim.town_news().iter().any(|(mood, _)| *mood == "merry"));
    sim.feast.kind = Some(crate::FeastKind::Regatta);
    sim.feast.left = 60.0;
    let news = sim.town_news();
    let (_, lines) = news.iter().find(|(mood, _)| *mood == "merry").unwrap();
    let mut heard = false;
    let mut different = std::collections::HashSet::new();
    for id in 0..60 {
        let (_, thought) = crate::thoughts::easy_thought(&news, "fisher", crate::thoughts::Bound::Work, crate::thoughts::dice(id, 3));
        heard |= lines.contains(&thought);
        different.insert(thought);
    }
    assert!(heard, "somebody mentions the race");
    assert!(different.len() >= 5, "they do not all say the same: {:?}", different);
    // Every trade, sold and unknown alike, has something to say.
    for id in sim.registry.professions.keys().map(String::as_str).chain(["no such trade"]) {
        assert!(!crate::thoughts::first_thought(id, false, 12345).is_empty());
    }
}
