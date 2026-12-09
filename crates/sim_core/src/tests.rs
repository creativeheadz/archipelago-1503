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

