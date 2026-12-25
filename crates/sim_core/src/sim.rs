use crate::chronicle::{Chronicle, ChronicleKind};
use crate::diplomacy::{AiCulture, CULTURE_TEMPLATES, DiplomaticRelation};
use crate::economy::{
    ActiveResearch, BuildingEntity, ConnectivityWarning, EconomyStats, HouseState,
};
use crate::logistics::{
    ActorKind, ActorTask, WuselActor, find_land_path, find_land_path_to_any, find_road_path_multi,
    find_water_path,
};
use crate::npc::{FreewillIntent, NpcProfile};
use crate::plugin::{
    BehaviorRegistry, BuildingBehaviorView, SimEvent, WorldSnapshotForBehavior,
};
use crate::registry::{
    BuildingDef, ContentRegistry, PlacementRule, ProfessionDef, ProfessionRole, RegistryError,
    TechEffect, CitizenTierDef, canonical_pack_id,
};
use crate::units::{FormationKind, UnitEntity, UnitFaction, UnitOrder};
use crate::weather::Weather;
use crate::world::{MapSecret, SecretKind, TerrainKind, WorldMap};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
use std::path::{Path, PathBuf};

pub const MAX_TRAIN_QUEUE: usize = 20;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SimCommand {
    PlaceBuilding {
        def_id: String,
        tile_x: u16,
        tile_y: u16,
    },
    DemolishBuilding {
        tile_x: u16,
        tile_y: u16,
    },
    TogglePauseBuilding {
        building_id: u32,
    },
    TrainUnit {
        building_id: u32,
        profession_id: String,
    },
    CancelQueuedUnit {
        building_id: u32,
        queue_index: usize,
    },
    SetBuildingRallyPoint {
        building_id: u32,
        x: f32,
        y: f32,
    },
    ClearBuildingRallyPoint {
        building_id: u32,
    },
    StartResearch {
        tech_id: String,
    },
    CommandUnitsMove {
        unit_ids: Vec<u32>,
        x: f32,
        y: f32,
    },
    ArrangeUnitsFormation {
        unit_ids: Vec<u32>,
        formation: FormationKind,
    },
    CommandUnitsGather {
        unit_ids: Vec<u32>,
        tile_x: u16,
        tile_y: u16,
    },
    CommandUnitsAttack {
        unit_ids: Vec<u32>,
        target_unit_id: u32,
    },
    /// Orders units to besiege a building of a culture the player is at war with.
    CommandUnitsAttackBuilding {
        unit_ids: Vec<u32>,
        building_id: u32,
    },
    CommandShipFish {
        ship_ids: Vec<u32>,
        x: f32,
        y: f32,
    },
    CommandUnitsBoard {
        unit_ids: Vec<u32>,
        ship_id: u32,
    },
    CommandShipDisembark {
        ship_id: u32,
        land_x: u16,
        land_y: u16,
    },
    DiplomacyOfferGift {
        culture_id: u32,
        gold: i32,
    },
    DiplomacySetRelation {
        culture_id: u32,
        relation: DiplomaticRelation,
    },
    /// Answer the letter on the desk with one of its choices.
    ChooseStoryOption {
        story_id: String,
        choice: usize,
    },
    DiplomacyTrade {
        culture_id: u32,
        buy_export: bool,
        amount: i32,
    },
    /// Settles a war after a culture's Contor has fallen: annex its island or take tribute.
    DiplomacyResolveCapitulation {
        culture_id: u32,
        annex: bool,
    },
    SpawnRaiderWave,
    SetPeacefulMode(bool),
    SetStrictRoads(bool),
    /// Pay for the next stage of a monument and set the masons to work on it.
    RaiseStage {
        building_id: u32,
    },
    /// Pay for a feast at the Marketplace and begin it.
    HoldFeast(crate::feast::FeastKind),
    TradeResource {
        resource_id: String,
        /// Positive = buy from visiting trader, negative = sell from stockpile
        delta: i32,
    },
    ApplyNpcFreewill {
        is_unit: bool,
        entity_id: u32,
        intent: FreewillIntent,
        mood: String,
        thought: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlacementResult {
    Ok,
    Locked(String),
    InsufficientGold(i32),
    InsufficientResource(String, i32),
    InvalidTerrain(String),
    OutOfBounds,
    OutOfMarketTerritory,
}

fn default_random_event_timer() -> f32 {
    110.0
}

fn default_true() -> bool {
    true
}

fn default_wind_angle() -> f32 {
    0.55 // Steady NE maritime breeze
}

fn default_wind_strength() -> f32 {
    0.65
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Simulation {
    pub packs_dir: PathBuf,
    /// What the player calls this realm. Empty in saves from before v0.2.28.
    #[serde(default)]
    pub realm_name: String,
    pub seed: u64,
    pub sim_time: f32,
    pub speed_multiplier: f32,
    pub paused: bool,
    pub peaceful_mode: bool,
    #[serde(default = "default_true")]
    pub strict_roads: bool,
    #[serde(default = "default_wind_angle")]
    pub wind_angle_rad: f32,
    #[serde(default = "default_wind_strength")]
    pub wind_strength: f32,
    #[serde(default)]
    pub wind_shift_timer: f32,
    pub registry: ContentRegistry,
    pub map: WorldMap,
    pub buildings: Vec<BuildingEntity>,
    pub actors: Vec<WuselActor>,
    pub units: Vec<UnitEntity>,
    pub stockpile: BTreeMap<String, i32>,
    pub economy: EconomyStats,
    pub consumption_accum: BTreeMap<String, f32>,
    pub next_entity_id: u32,
    pub raider_wave_timer: f32,
    #[serde(default = "default_random_event_timer")]
    pub random_event_timer: f32,
    /// Calendar, milestones and letters (older saves begin a chronicle on load).
    #[serde(default)]
    pub chronicle: Chronicle,
    /// Rain, storms and drought (older saves start in fair weather).
    #[serde(default)]
    pub weather: Weather,
    /// Fires in the town (older saves see their first one soon after loading).
    #[serde(default)]
    pub fire: crate::fire::FireState,
    /// The feast going on at the Marketplace, and the rest after the last one.
    #[serde(default)]
    pub feast: crate::feast::FeastState,
    /// Fevers in the town (older saves see their first one a little after loading).
    #[serde(default)]
    pub fever: crate::fever::FeverState,
    /// Pirates off the point (older saves may see them a few minutes after loading).
    #[serde(default)]
    pub pirates: crate::pirates::PirateState,
    #[serde(default)]
    pub cultures: Vec<AiCulture>,
    #[serde(default)]
    pub unit_formation: FormationKind,
    pub pending_events: Vec<SimEvent>,
    /// Seconds of recent fighting that involved the player (drives battle music); decays to 0.
    #[serde(default)]
    pub combat_heat: f32,
    #[serde(default)]
    repair_timer: f32,
    #[serde(default)]
    defeat_notice_cooldown: f32,
    #[serde(skip)]
    pub behaviors: BehaviorRegistry,
    #[serde(skip)]
    connectivity_valid: bool,
    #[serde(skip)]
    last_connectivity_strict_roads: bool,
    #[serde(skip)]
    last_connectivity_building_count: usize,
}

impl Simulation {
    pub fn new(
        packs_dir: PathBuf,
        enabled_packs: Option<&[String]>,
        seed: u64,
        peaceful_mode: bool,
    ) -> Result<Self, RegistryError> {
        Self::new_with_size(packs_dir, enabled_packs, seed, peaceful_mode, 72, 56)
    }

    pub fn new_with_size(
        packs_dir: PathBuf,
        enabled_packs: Option<&[String]>,
        seed: u64,
        peaceful_mode: bool,
        width: u16,
        height: u16,
    ) -> Result<Self, RegistryError> {
        let registry = ContentRegistry::load_from_dir(&packs_dir, enabled_packs)?;
        let map = WorldMap::generate(width, height, seed);

        let mut stockpile = BTreeMap::new();
        for (id, res) in &registry.resources {
            stockpile.insert(id.clone(), res.starting_amount);
        }

        let mut sim = Self {
            packs_dir,
            realm_name: String::new(),
            seed,
            sim_time: 0.0,
            speed_multiplier: 1.0,
            paused: false,
            peaceful_mode,
            strict_roads: true,
            wind_angle_rad: default_wind_angle(),
            wind_strength: default_wind_strength(),
            wind_shift_timer: 85.0,
            registry,
            map,
            buildings: Vec::new(),
            actors: Vec::new(),
            units: Vec::new(),
            stockpile,
            economy: EconomyStats {
                gold: 680.0,
                highest_tier_order: 1,
                highest_tier_id: "pioneers".to_string(),
                ..Default::default()
            },
            consumption_accum: BTreeMap::new(),
            next_entity_id: 1,
            raider_wave_timer: 140.0,
            random_event_timer: 110.0,
            chronicle: Chronicle::default(),
            weather: Weather::new_realm(),
            fire: crate::fire::FireState::new_realm(),
            feast: crate::feast::FeastState::default(),
            fever: crate::fever::FeverState::new_realm(),
            pirates: crate::pirates::PirateState::new_realm(),
            cultures: Vec::new(),
            unit_formation: FormationKind::Box,
            pending_events: Vec::new(),
            combat_heat: 0.0,
            repair_timer: 0.0,
            defeat_notice_cooldown: 0.0,
            behaviors: BehaviorRegistry::with_defaults(),
            connectivity_valid: false,
            last_connectivity_strict_roads: true,
            last_connectivity_building_count: 0,
        };

        sim.setup_starter_settlement();
        sim.setup_ai_cultures();
        sim.refresh_connectivity();
        sim.refresh_economy_summary();
        Ok(sim)
    }

    fn alloc_id(&mut self) -> u32 {
        let id = self.next_entity_id;
        self.next_entity_id += 1;
        id
    }

    fn setup_starter_settlement(&mut self) {
        let (hx, hy) = self.map.starter_hub_tile;
        // Place free starter Coastal Contor (Warehouse)
        let _ = self.force_place_building("warehouse", hx, hy);

        // Lay starter Dirt Road spine leading inland from the Contor
        for dy in 1..=6 {
            let rx = hx + 2;
            let ry = hy.saturating_sub(dy);
            if self.map.in_bounds(rx as i32, ry as i32) {
                let t = self.map.get(rx, ry);
                if t.terrain.is_buildable_land() && t.building_id.is_none() {
                    let _ = self.force_place_building("road", rx, ry);
                }
            }
        }
        for dx in 3..=7 {
            let rx = hx + dx;
            let ry = hy.saturating_sub(4);
            if self.map.in_bounds(rx as i32, ry as i32) {
                let t = self.map.get(rx, ry);
                if t.terrain.is_buildable_land() && t.building_id.is_none() {
                    let _ = self.force_place_building("road", rx, ry);
                }
            }
        }

        // Helper to place a starter hamlet building cleanly near a preferred offset
        let mut try_starter = |def_id: &str, ox: i32, oy: i32| {
            let mut cands = Vec::new();
            for dy in -6_i32..=6 {
                for dx in -6_i32..=6 {
                    let tx = (hx as i32 + ox + dx).clamp(1, self.map.width as i32 - 4) as u16;
                    let ty = (hy as i32 + oy + dy).clamp(1, self.map.height as i32 - 4) as u16;
                    cands.push((dx * dx + dy * dy, tx, ty));
                }
            }
            cands.sort_by_key(|c| c.0);
            for (_, tx, ty) in cands {
                if self.check_geometry_for_building(&self.registry.buildings[def_id], tx, ty)
                    == PlacementResult::Ok
                {
                    let _ = self.force_place_building(def_id, tx, ty);
                    break;
                }
            }
        };

        // Start with a lively founding hamlet so the town is busy from the first frame
        try_starter("marketplace", 4, -5);
        try_starter("pioneer_house", 4, -2);
        try_starter("pioneer_house", 7, -2);
        try_starter("food_stall", 3, -4);
        try_starter("woodcutter", 7, -6);

        // Automatically lay Dirt Road connectors from the starter Contor & Marketplace to every starter building
        // so strict-road Market Carts and Citizen Houses are cleanly connected from Frame 1!
        let hub_id = self
            .buildings
            .iter()
            .find(|b| b.def_id == "warehouse")
            .map(|b| b.id);
        let market_id = self
            .buildings
            .iter()
            .find(|b| b.def_id == "marketplace")
            .map(|b| b.id);
        let starter_other_ids: Vec<u32> = self
            .buildings
            .iter()
            .filter(|b| b.def_id != "warehouse")
            .map(|b| b.id)
            .collect();
        if let Some(hid) = hub_id {
            for bid in &starter_other_ids {
                self.lay_starter_road_between(hid, *bid);
            }
        }
        // Guarantee every starter house & building is road-connected directly to the starter Marketplace
        if let Some(mid) = market_id {
            self.refresh_connectivity();
            let disconnected: Vec<u32> = self
                .buildings
                .iter()
                .filter(|b| b.id != mid && b.connectivity_warning.is_some())
                .map(|b| b.id)
                .collect();
            for bid in disconnected {
                self.lay_starter_road_between(mid, bid);
            }
        }

        // Starter directable units: 2 Villagers + 1 Island Scout + 1 Trade Ship
        let vx = (hx + 2) as f32 + 0.5;
        let vy = hy.saturating_sub(1) as f32 + 0.5;
        self.spawn_unit("villager", UnitFaction::Player, vx, vy);
        self.spawn_unit("villager", UnitFaction::Player, vx + 1.0, vy);
        self.spawn_unit("scout", UnitFaction::Player, vx + 0.5, vy - 1.2);

        let (sx, sy) = self.map.starter_ship_tile;
        self.spawn_unit(
            "trade_ship",
            UnitFaction::Player,
            sx as f32 + 0.5,
            sy as f32 + 0.5,
        );

        // Outlying Corsair raiders guard their camp, but only in Skirmish worlds
        if !self.peaceful_mode {
            let (rx, ry) = self.map.raider_camp_tile;
            self.spawn_unit("raider", UnitFaction::Raider, rx as f32 + 0.5, ry as f32 + 0.5);
            self.spawn_unit(
                "raider",
                UnitFaction::Raider,
                rx as f32 + 1.5,
                ry as f32 + 0.8,
            );
        }
    }

    pub fn spawn_unit(
        &mut self,
        profession_id: &str,
        faction: UnitFaction,
        x: f32,
        y: f32,
    ) -> Option<u32> {
        let prof = self.registry.professions.get(profession_id)?.clone();
        let id = self.alloc_id();
        let is_ship = prof.role == ProfessionRole::Ship;
        let is_flying = prof.role == ProfessionRole::Aircraft;
        let profile = if is_ship || is_flying {
            None
        } else {
            Some(NpcProfile::generate(
                id,
                &prof.id,
                &prof.name,
                prof.color,
                false,
            ))
        };
        self.units.push(UnitEntity {
            id,
            profession_id: prof.id,
            name: prof.name,
            faction,
            is_ship,
            is_flying,
            x,
            y,
            speed: prof.move_speed,
            hp: prof.max_hp,
            max_hp: prof.max_hp,
            attack_damage: prof.attack_damage,
            attack_range: prof.attack_range,
            attack_cooldown: prof.attack_cooldown,
            cooldown_timer: 0.0,
            color: prof.color,
            path: Vec::new(),
            order: UnitOrder::Idle,
            ship_cargo: None,
            transport_capacity: prof.transport_capacity,
            embarked_units: Vec::new(),
            profile,
        });
        Some(id)
    }

    pub fn is_building_unlocked(&self, def: &BuildingDef) -> Result<(), String> {
        if self.economy.total_population < def.unlock_min_pop {
            return Err(format!("Needs {} people", def.unlock_min_pop));
        }
        if let Some(req_tier) = &def.unlock_tier {
            let req_rank = self.registry.tier_rank(req_tier);
            if self.economy.highest_tier_order < req_rank {
                let tier_name = self
                    .registry
                    .tiers
                    .get(req_tier)
                    .map(|t| t.name.as_str())
                    .unwrap_or(req_tier);
                return Err(format!("Needs {} in the realm", tier_name));
            }
        }
        for req_b in &def.unlock_required_buildings {
            if !self
                .buildings
                .iter()
                .any(|b| b.owner_culture_id.is_none() && &b.def_id == req_b)
            {
                let b_name = self
                    .registry
                    .buildings
                    .get(req_b)
                    .map(|b| b.name.as_str())
                    .unwrap_or(req_b);
                return Err(format!("Needs a {} first", b_name));
            }
        }
        Ok(())
    }

    /// The rank of the highest tier the realm has ever housed. Unlike
    /// `economy.highest_tier_order` it never falls, so what the player has once been shown
    /// stays on show.
    pub fn reached_tier_order(&self) -> u32 {
        self.chronicle
            .tiers_reached
            .iter()
            .map(|id| self.registry.tier_rank(id))
            .max()
            .unwrap_or(0)
            .max(self.economy.highest_tier_order)
            .max(1)
    }

    /// The next tier up the ladder from the highest the realm has ever housed.
    pub fn next_tier(&self) -> Option<&CitizenTierDef> {
        let reached = self.reached_tier_order();
        self.registry
            .tiers
            .values()
            .filter(|t| t.order > reached)
            .min_by_key(|t| t.order)
    }

    /// The rank of the tier a building arrives with: the founders' own if it names none.
    pub fn building_tier_order(&self, def: &BuildingDef) -> u32 {
        def.unlock_tier
            .as_deref()
            .map(|t| self.registry.tier_rank(t))
            .unwrap_or(1)
            .max(1)
    }

    /// Whether the realm has reached the age this building belongs to. A known building may
    /// still be locked for want of people or of another building.
    pub fn is_building_known(&self, def: &BuildingDef) -> bool {
        self.building_tier_order(def) <= self.reached_tier_order()
            || self.buildings.iter().any(|b| b.owner_culture_id.is_none() && b.def_id == def.id)
    }

    /// Whether the realm knows of a good yet: it holds some, can make it, or its people ask
    /// for it.
    pub fn is_good_known(&self, resource_id: &str) -> bool {
        let Some(res) = self.registry.resources.get(resource_id) else {
            return false;
        };
        if res.starting_amount > 0 || self.stockpile.get(resource_id).copied().unwrap_or(0) > 0 {
            return true;
        }
        let reached = self.reached_tier_order();
        self.registry
            .producers_of(resource_id)
            .iter()
            .any(|b| self.building_tier_order(b) <= reached)
            || self
                .registry
                .tiers
                .values()
                .filter(|t| t.order <= reached)
                .any(|t| t.needs.iter().any(|n| n.resource_or_tag == resource_id))
    }

    /// Units with an `unlock_tier` can only be trained once the realm has reached that tier.
    pub fn is_unit_unlocked(&self, prof: &ProfessionDef) -> Result<(), String> {
        if let Some(req_tier) = &prof.unlock_tier {
            if let Some(tier) = self.registry.tiers.get(req_tier) {
                if self.economy.highest_tier_order < tier.order {
                    return Err(format!("{} needs {} homes", prof.name, tier.name));
                }
            }
        }
        Ok(())
    }

    pub fn can_place_building(&self, def_id: &str, tile_x: u16, tile_y: u16) -> PlacementResult {
        let Some(def) = self.registry.buildings.get(def_id).cloned() else {
            return PlacementResult::InvalidTerrain("Unknown building".into());
        };
        if let Err(reason) = self.is_building_unlocked(&def) {
            return PlacementResult::Locked(reason);
        }
        if def.unique
            && self
                .buildings
                .iter()
                .any(|b| b.owner_culture_id.is_none() && b.def_id == def.id)
        {
            return PlacementResult::Locked(format!("The realm already has its {}", def.name));
        }
        if self.economy.gold < def.gold_cost as f32 {
            return PlacementResult::InsufficientGold(def.gold_cost);
        }
        for (res_id, &need) in &def.resource_cost {
            let have = *self.stockpile.get(res_id).unwrap_or(&0);
            if have < need {
                return PlacementResult::InsufficientResource(res_id.clone(), need);
            }
        }
        self.check_geometry_for_building(&def, tile_x, tile_y)
    }

    fn check_geometry_for_building(
        &self,
        def: &BuildingDef,
        tile_x: u16,
        tile_y: u16,
    ) -> PlacementResult {
        let w = def.footprint[0] as u16;
        let h = def.footprint[1] as u16;
        if tile_x + w > self.map.width || tile_y + h > self.map.height {
            return PlacementResult::OutOfBounds;
        }

        let mut touches_coast = false;
        let mut island_id = 0u16;
        for dy in 0..h {
            for dx in 0..w {
                let t = self.map.get(tile_x + dx, tile_y + dy);
                if !t.terrain.is_buildable_land() {
                    return PlacementResult::InvalidTerrain("Must place on buildable land".into());
                }
                // Cobbles may be laid over an existing Dirt Road; nothing else may share a tile.
                let paving_over = def.archetype == "road"
                    && def.paved
                    && t.has_road
                    && !t.road_paved
                    && t.building_id.is_none();
                if (t.building_id.is_some() || t.has_road) && !paving_over {
                    return PlacementResult::InvalidTerrain("Tile is already occupied".into());
                }
                if self.map.is_coastal_land(tile_x + dx, tile_y + dy) {
                    touches_coast = true;
                }
                island_id = t.island_id;
            }
        }

        if def.placement == PlacementRule::Coast && !touches_coast {
            return PlacementResult::InvalidTerrain("Must be built along a coastline".into());
        }

        let cx = tile_x as f32 + w as f32 * 0.5;
        let cy = tile_y as f32 + h as f32 * 0.5;

        // Nearby terrain/deposit check (forest, stone_deposit, iron_deposit, salt_deposit)
        if let Some(req_terrain) = &def.required_nearby_terrain {
            let r = def.nearby_radius;
            let r2 = r * r;
            let mut found = false;
            let min_x = (cx - r).floor().max(0.0) as u16;
            let max_x = (cx + r).ceil().min((self.map.width - 1) as f32) as u16;
            let min_y = (cy - r).floor().max(0.0) as u16;
            let max_y = (cy + r).ceil().min((self.map.height - 1) as f32) as u16;
            'search: for ty in min_y..=max_y {
                for tx in min_x..=max_x {
                    let tile = self.map.get(tx, ty);
                    if tile.terrain.as_tag() == req_terrain {
                        let d2 = (tx as f32 + 0.5 - cx).powi(2) + (ty as f32 + 0.5 - cy).powi(2);
                        if d2 <= r2 {
                            found = true;
                            break 'search;
                        }
                    }
                }
            }
            if !found {
                return PlacementResult::InvalidTerrain(format!(
                    "Needs {} within {:.0} tiles",
                    req_terrain.replace('_', " "),
                    r
                ));
            }
        }

        // Territory check: non-hub buildings must lie within a Warehouse/Marketplace catchment
        let is_hub = matches!(def.id.as_str(), "warehouse" | "marketplace" | "harbor")
            || def.archetype == "road";
        if !is_hub {
            let in_territory = self.buildings.iter().any(|b| {
                if b.owner_culture_id.is_some() || b.island_id != island_id {
                    return false;
                }
                if let Some(bdef) = self.registry.buildings.get(&b.def_id) {
                    if bdef.id == "warehouse" || bdef.id == "marketplace" {
                        let (bx, by) = b.center();
                        let d2 = (bx - cx).powi(2) + (by - cy).powi(2);
                        return d2 <= (bdef.influence_radius + 1.5).powi(2);
                    }
                }
                false
            });
            if !in_territory {
                return PlacementResult::OutOfMarketTerritory;
            }
        }

        PlacementResult::Ok
    }

    fn force_place_building(&mut self, def_id: &str, tile_x: u16, tile_y: u16) -> Option<u32> {
        let def = self.registry.buildings.get(def_id)?.clone();
        let w = def.footprint[0] as u16;
        let h = def.footprint[1] as u16;
        if tile_x + w > self.map.width || tile_y + h > self.map.height {
            return None;
        }
        let id = self.alloc_id();
        let island_id = self.map.get(tile_x, tile_y).island_id;

        if def.archetype == "road" {
            let t = self.map.get_mut(tile_x, tile_y);
            t.has_road = true;
            if def.paved {
                t.road_paved = true;
            }
            if t.terrain == TerrainKind::Forest {
                t.terrain = TerrainKind::Grass;
                t.resource_remaining = 0;
            }
            self.connectivity_valid = false;
            return Some(id);
        }

        for dy in 0..h {
            for dx in 0..w {
                let t = self.map.get_mut(tile_x + dx, tile_y + dy);
                t.building_id = Some(id);
                if t.terrain == TerrainKind::Forest {
                    t.terrain = TerrainKind::Grass;
                    t.resource_remaining = 0;
                }
            }
        }

        let house = if def.is_housing {
            let start_tier = def
                .starting_tier
                .clone()
                .unwrap_or_else(|| "pioneers".to_string());
            Some(HouseState {
                tier_id: start_tier,
                residents: 2.0,
                need_satisfaction: BTreeMap::new(),
                services_in_range: Vec::new(),
                stalls_in_range: Vec::new(),
                missing_for_upgrade: Vec::new(),
                market_buy_timer: 1.0,
                beauty: 0.0,
            })
        } else {
            None
        };

        let entity = BuildingEntity {
            id,
            def_id: def.id.clone(),
            tile_x,
            tile_y,
            width: def.footprint[0],
            height: def.footprint[1],
            island_id,
            hp: def.max_hp,
            max_hp: def.max_hp,
            paused: false,
            connected_to_market: true,
            road_connected_to_marketplace: true,
            road_connected_to_hub: true,
            connectivity_warning: None,
            work_progress: 0.0,
            speed_multiplier: 1.0,
            output_buffer: BTreeMap::new(),
            behavior_cooldown: 0.0,
            house,
            train_queue: Vec::new(),
            rally_point: None,
            owner_culture_id: None,
            last_damage_time: 0.0,
            burning: 0.0,
            fever: 0.0,
            fever_since: 0.0,
            stage: 0,
            raising: def.stages.first().map(|st| st.seconds).unwrap_or(0.0),
        };

        let (cx, cy) = entity.center();
        let (ex, ey) = entity.access_tile(&self.map);
        self.map.reveal_radius(cx, cy, 9.0);
        self.buildings.push(entity);
        self.connectivity_valid = false;

        // Relocate any actors/units caught inside the newly placed footprint so they never get trapped
        let footprint_contains = |px: f32, py: f32| -> bool {
            let tx = px.floor() as i32;
            let ty = py.floor() as i32;
            tx >= tile_x as i32
                && tx < (tile_x + w) as i32
                && ty >= tile_y as i32
                && ty < (tile_y + h) as i32
        };
        for actor in &mut self.actors {
            if footprint_contains(actor.x, actor.y) {
                actor.x = ex as f32 + 0.5;
                actor.y = ey as f32 + 0.5;
                actor.path.retain(|&(px, py)| !footprint_contains(px, py));
            }
        }
        for unit in &mut self.units {
            if !unit.is_ship && footprint_contains(unit.x, unit.y) {
                unit.x = ex as f32 + 0.5;
                unit.y = ey as f32 + 0.5;
                unit.path.retain(|&(px, py)| !footprint_contains(px, py));
            }
        }

        // Spawn Market Carts for hubs
        if def.spawns_carriers > 0 {
            let prof_id = def
                .carrier_profession
                .clone()
                .unwrap_or_else(|| "market_carrier".to_string());
            let (speed, color) = self
                .registry
                .professions
                .get(&prof_id)
                .map(|p| (p.move_speed, p.color))
                .unwrap_or((2.6, [0.8, 0.6, 0.35]));
            for _ in 0..def.spawns_carriers {
                let aid = self.alloc_id();
                self.actors.push(WuselActor {
                    id: aid,
                    kind: ActorKind::MarketCart,
                    profession_id: prof_id.clone(),
                    home_building_id: id,
                    x: ex as f32 + 0.5,
                    y: ey as f32 + 0.5,
                    speed,
                    color,
                    carrying_resource: None,
                    carrying_amount: 0,
                    path: Vec::new(),
                    task: ActorTask::Idle,
                    idle_timer: 0.3,
                    profile: None,
                });
            }
        }

        // Spawn Harvester actor for gathering huts (Woodcutter, Stonemason, Fisher, Hunter, Miners)
        if let Some(prof_id) = &def.profession {
            if let Some(prof) = self.registry.professions.get(prof_id).cloned() {
                if prof.role == ProfessionRole::Harvester {
                    let aid = self.alloc_id();
                    let profile = Some(NpcProfile::generate(
                        aid,
                        &prof.id,
                        &prof.name,
                        prof.color,
                        false,
                    ));
                    self.actors.push(WuselActor {
                        id: aid,
                        kind: ActorKind::Harvester,
                        profession_id: prof.id,
                        home_building_id: id,
                        x: ex as f32 + 0.5,
                        y: ey as f32 + 0.5,
                        speed: prof.move_speed,
                        color: prof.color,
                        carrying_resource: None,
                        carrying_amount: 0,
                        path: Vec::new(),
                        task: ActorTask::Idle,
                        idle_timer: 0.2,
                        profile,
                    });
                }
            }
        }

        // Ensure shoppers exist when houses are placed
        if def.is_housing {
            let shopper_count = self
                .actors
                .iter()
                .filter(|a| a.kind == ActorKind::Shopper)
                .count();
            let house_count = self.buildings.iter().filter(|b| b.house.is_some()).count();
            if shopper_count < house_count.min(12) {
                let aid = self.alloc_id();
                let profile = Some(NpcProfile::generate(
                    aid,
                    "shopper",
                    "Town Resident",
                    [0.85, 0.72, 0.45],
                    true,
                ));
                let color = profile
                    .as_ref()
                    .map(|p| p.appearance.tunic_tint)
                    .unwrap_or([0.85, 0.72, 0.45]);
                self.actors.push(WuselActor {
                    id: aid,
                    kind: ActorKind::Shopper,
                    profession_id: "villager".to_string(),
                    home_building_id: id,
                    x: ex as f32 + 0.5,
                    y: ey as f32 + 0.5,
                    speed: 1.7,
                    color,
                    carrying_resource: None,
                    carrying_amount: 0,
                    path: Vec::new(),
                    task: ActorTask::Idle,
                    idle_timer: 0.6,
                    profile,
                });
            }
        }

        Some(id)
    }

    pub fn issue_command(&mut self, cmd: SimCommand) -> Result<(), String> {
        match cmd {
            SimCommand::PlaceBuilding {
                def_id,
                tile_x,
                tile_y,
            } => {
                match self.can_place_building(&def_id, tile_x, tile_y) {
                    PlacementResult::Ok => {}
                    PlacementResult::Locked(r) => return Err(r),
                    PlacementResult::InsufficientGold(g) => {
                        return Err(format!("Need {} Gold", g));
                    }
                    PlacementResult::InsufficientResource(r, amt) => {
                        return Err(format!("Need {} {}", amt, r));
                    }
                    PlacementResult::InvalidTerrain(msg) => return Err(msg),
                    PlacementResult::OutOfBounds => return Err("Out of map bounds".into()),
                    PlacementResult::OutOfMarketTerritory => {
                        return Err("Outside Marketplace/Contor territory!".into());
                    }
                }
                let def = self.registry.buildings.get(&def_id).unwrap().clone();
                self.economy.gold -= def.gold_cost as f32;
                for (res, amt) in &def.resource_cost {
                    *self.stockpile.entry(res.clone()).or_insert(0) -= *amt;
                }
                self.force_place_building(&def_id, tile_x, tile_y);
                self.refresh_connectivity();
                self.refresh_economy_summary();
                Ok(())
            }
            SimCommand::DemolishBuilding { tile_x, tile_y } => {
                if !self.map.in_bounds(tile_x as i32, tile_y as i32) {
                    return Err("Out of bounds".into());
                }
                let t = self.map.get(tile_x, tile_y).clone();
                if t.has_road && t.building_id.is_none() {
                    let tile = self.map.get_mut(tile_x, tile_y);
                    tile.has_road = false;
                    tile.road_paved = false;
                    let road_def = self
                        .registry
                        .buildings
                        .values()
                        .find(|d| d.archetype == "road" && d.paved == t.road_paved);
                    if let Some(road_def) = road_def {
                        let gold_back = road_def.gold_cost / 2;
                        if gold_back > 0 {
                            self.economy.gold += gold_back as f32;
                        }
                    }
                    self.refresh_connectivity();
                    return Ok(());
                }
                if let Some(bid) = t.building_id {
                    if let Some(pos) = self.buildings.iter().position(|b| b.id == bid) {
                        let b = self.buildings[pos].clone();
                        if b.owner_culture_id.is_some() {
                            return Err("Cannot demolish another culture's buildings".into());
                        }
                        // Prevent deleting the very last player warehouse
                        if b.def_id == "warehouse"
                            && self
                                .buildings
                                .iter()
                                .filter(|x| x.owner_culture_id.is_none() && x.def_id == "warehouse")
                                .count()
                                <= 1
                        {
                            return Err("Cannot demolish your last Coastal Contor".into());
                        }
                        let (cx, cy) = b.center();
                        let mut refund_parts = Vec::new();
                        if let Some(def) = self.registry.buildings.get(&b.def_id).cloned() {
                            let gold_back = def.gold_cost / 2;
                            if gold_back > 0 {
                                self.economy.gold += gold_back as f32;
                                refund_parts.push(format!("+{}g", gold_back));
                            }
                            for (res, &amt) in &def.resource_cost {
                                let back = if amt > 0 { (amt + 1) / 2 } else { 0 };
                                if back > 0 {
                                    *self.stockpile.entry(res.clone()).or_insert(0) += back;
                                    let rname = self
                                        .registry
                                        .resources
                                        .get(res)
                                        .map(|r| r.name.as_str())
                                        .unwrap_or(res);
                                    refund_parts.push(format!("+{} {}", back, rname));
                                }
                            }
                        }
                        for dy in 0..b.height as u16 {
                            for dx in 0..b.width as u16 {
                                self.map
                                    .get_mut(b.tile_x + dx, b.tile_y + dy)
                                    .building_id = None;
                            }
                        }
                        self.buildings.remove(pos);
                        self.actors.retain(|a| a.home_building_id != bid);
                        if !refund_parts.is_empty() {
                            self.pending_events.push(SimEvent::FloatingText {
                                x: cx,
                                y: cy,
                                text: refund_parts.join(" "),
                                color: [0.95, 0.88, 0.45],
                            });
                        }
                        self.refresh_connectivity();
                        self.refresh_economy_summary();
                    }
                }
                Ok(())
            }
            SimCommand::TogglePauseBuilding { building_id } => {
                if let Some(b) = self.buildings.iter_mut().find(|b| b.id == building_id) {
                    b.paused = !b.paused;
                }
                self.refresh_connectivity();
                Ok(())
            }
            SimCommand::TrainUnit {
                building_id,
                profession_id,
            } => {
                let prof = self
                    .registry
                    .professions
                    .get(&profession_id)
                    .ok_or_else(|| "Unknown unit".to_string())?
                    .clone();
                let b_info = self
                    .buildings
                    .iter()
                    .find(|b| b.id == building_id && b.owner_culture_id.is_none())
                    .map(|b| (b.def_id.clone(), b.train_queue.len()));
                let Some((b_def_id, queue_len)) = b_info else {
                    return Err("Building not found".into());
                };
                if let Some(def) = self.registry.buildings.get(&b_def_id) {
                    if !def.trainable_units.contains(&profession_id) {
                        return Err(format!("{} cannot train {}", def.name, prof.name));
                    }
                }
                self.is_unit_unlocked(&prof)?;
                if queue_len >= MAX_TRAIN_QUEUE {
                    return Err(format!(
                        "Training queue is full (max {} units).",
                        MAX_TRAIN_QUEUE
                    ));
                }
                for (k, &cost) in &prof.train_cost {
                    if k == "gold" {
                        if self.economy.gold < cost as f32 {
                            return Err(format!("Need {} Gold", cost));
                        }
                    } else if *self.stockpile.get(k).unwrap_or(&0) < cost {
                        return Err(format!("Need {} {}", cost, k));
                    }
                }
                for (k, &cost) in &prof.train_cost {
                    if k == "gold" {
                        self.economy.gold -= cost as f32;
                    } else {
                        *self.stockpile.entry(k.clone()).or_insert(0) -= cost;
                    }
                }
                if let Some(b) = self.buildings.iter_mut().find(|b| b.id == building_id) {
                    b.train_queue.push((profession_id, prof.train_time));
                }
                Ok(())
            }
            SimCommand::CancelQueuedUnit {
                building_id,
                queue_index,
            } => {
                let removed_pid = {
                    let Some(b) = self
                        .buildings
                        .iter_mut()
                        .find(|b| b.id == building_id && b.owner_culture_id.is_none())
                    else {
                        return Err("Building not found".into());
                    };
                    if queue_index >= b.train_queue.len() {
                        return Err("Queued unit no longer in backlog".into());
                    }
                    b.train_queue.remove(queue_index).0
                };
                // Full 100% refund when cancelling a queued unit
                if let Some(prof) = self.registry.professions.get(&removed_pid).cloned() {
                    for (k, &cost) in &prof.train_cost {
                        if k == "gold" {
                            self.economy.gold += cost as f32;
                        } else {
                            *self.stockpile.entry(k.clone()).or_insert(0) += cost;
                        }
                    }
                }
                Ok(())
            }
            SimCommand::SetBuildingRallyPoint { building_id, x, y } => {
                let def_id = self
                    .buildings
                    .iter()
                    .find(|b| b.id == building_id && b.owner_culture_id.is_none())
                    .map(|b| b.def_id.clone())
                    .ok_or_else(|| "Building not found".to_string())?;
                let Some(def) = self.registry.buildings.get(&def_id).cloned() else {
                    return Err("Unknown building type".into());
                };
                if def.trainable_units.is_empty() {
                    return Err("This building does not train units.".into());
                }
                let rx = x.clamp(0.5, self.map.width as f32 - 0.5);
                let ry = y.clamp(0.5, self.map.height as f32 - 0.5);
                let tx = rx.floor() as u16;
                let ty = ry.floor() as u16;
                let tile = self.map.get(tx, ty);

                let mut has_land = false;
                let mut has_ship = false;
                let mut has_air = false;
                for pid in &def.trainable_units {
                    if let Some(p) = self.registry.professions.get(pid) {
                        match p.role {
                            ProfessionRole::Ship => has_ship = true,
                            ProfessionRole::Aircraft => has_air = true,
                            _ => has_land = true,
                        }
                    }
                }
                if !has_air {
                    if has_ship && !has_land && !tile.terrain.is_water() {
                        return Err("Shipyard meeting point must be on open water!".into());
                    }
                    if has_land && !has_ship {
                        if !tile.terrain.is_walkable_land() || tile.building_id.is_some() {
                            return Err("Meeting point must be on open walkable land!".into());
                        }
                    }
                }
                if let Some(b) = self.buildings.iter_mut().find(|b| b.id == building_id) {
                    b.rally_point = Some((rx, ry));
                }
                self.pending_events.push(SimEvent::FloatingText {
                    x: rx,
                    y: ry,
                    text: "Meeting point set!".into(),
                    color: [0.98, 0.85, 0.35],
                });
                Ok(())
            }
            SimCommand::ClearBuildingRallyPoint { building_id } => {
                if let Some(b) = self
                    .buildings
                    .iter_mut()
                    .find(|b| b.id == building_id && b.owner_culture_id.is_none())
                {
                    b.rally_point = None;
                }
                Ok(())
            }
            SimCommand::StartResearch { tech_id } => {
                if self.economy.active_research.is_some() {
                    return Err("Research already in progress".into());
                }
                if self.economy.researched_techs.contains(&tech_id) {
                    return Err("Already researched".into());
                }
                let tech = self
                    .registry
                    .techs
                    .get(&tech_id)
                    .ok_or_else(|| "Unknown technology".to_string())?
                    .clone();
                if !self
                    .buildings
                    .iter()
                    .any(|b| b.def_id == tech.required_building)
                {
                    let b_name = self
                        .registry
                        .buildings
                        .get(&tech.required_building)
                        .map(|b| b.name.clone())
                        .unwrap_or_else(|| tech.required_building.clone());
                    return Err(format!("Needs a {} first", b_name));
                }
                if self.economy.gold < tech.gold_cost as f32 {
                    return Err(format!("Need {} Gold", tech.gold_cost));
                }
                for (r, &amt) in &tech.resource_cost {
                    if *self.stockpile.get(r).unwrap_or(&0) < amt {
                        return Err(format!("Need {} {}", amt, r));
                    }
                }
                self.economy.gold -= tech.gold_cost as f32;
                for (r, &amt) in &tech.resource_cost {
                    *self.stockpile.entry(r.clone()).or_insert(0) -= amt;
                }
                self.economy.active_research = Some(ActiveResearch {
                    tech_id,
                    progress_seconds: 0.0,
                    total_seconds: tech.research_seconds,
                });
                Ok(())
            }
            SimCommand::CommandUnitsMove { unit_ids, x, y } => {
                let formation = self.unit_formation;
                self.command_units_move_in_formation(&unit_ids, x, y, formation);
                Ok(())
            }
            SimCommand::ArrangeUnitsFormation {
                unit_ids,
                formation,
            } => {
                self.unit_formation = formation;
                let selected: Vec<(f32, f32)> = self
                    .units
                    .iter()
                    .filter(|u| u.faction == UnitFaction::Player && unit_ids.contains(&u.id))
                    .map(|u| (u.x, u.y))
                    .collect();
                if !selected.is_empty() {
                    let n = selected.len() as f32;
                    let cx = selected.iter().map(|p| p.0).sum::<f32>() / n;
                    let cy = selected.iter().map(|p| p.1).sum::<f32>() / n;
                    self.command_units_move_in_formation(&unit_ids, cx, cy, formation);
                }
                Ok(())
            }
            SimCommand::CommandUnitsGather {
                unit_ids,
                tile_x,
                tile_y,
            } => {
                if !self.map.in_bounds(tile_x as i32, tile_y as i32) {
                    return Err("Out of bounds".into());
                }
                let mut unreachable = false;
                for uid in unit_ids {
                    if let Some(u) = self.units.iter_mut().find(|u| {
                        u.id == uid
                            && u.faction == UnitFaction::Player
                            && u.profession_id == "villager"
                    }) {
                        let sx = u.x as u16;
                        let sy = u.y as u16;
                        if let Some(path) =
                            find_land_path(&self.map, (sx, sy), (tile_x, tile_y), false)
                        {
                            u.path = path;
                            u.order = UnitOrder::GatherTile {
                                tile_x,
                                tile_y,
                                timer: 0.0,
                                returning: false,
                                carried_resource: None,
                                carried_amount: 0,
                            };
                        } else {
                            unreachable = true;
                        }
                    }
                }
                if unreachable {
                    self.pending_events.push(SimEvent::BannerNotice {
                        text: "Villager cannot reach that tile across open water or mountains!".into(),
                    });
                }
                Ok(())
            }
            SimCommand::CommandUnitsAttack {
                unit_ids,
                target_unit_id,
            } => {
                for uid in unit_ids {
                    if let Some(u) = self
                        .units
                        .iter_mut()
                        .find(|u| u.id == uid && u.faction == UnitFaction::Player)
                    {
                        u.order = UnitOrder::AttackTarget { target_unit_id };
                    }
                }
                Ok(())
            }
            SimCommand::CommandUnitsAttackBuilding {
                unit_ids,
                building_id,
            } => {
                let Some(target) = self.buildings.iter().find(|b| b.id == building_id) else {
                    return Err("That building no longer stands".into());
                };
                if !self.is_building_hostile_to_player(target) {
                    return Err("You are not at war with the owner of that building".into());
                }
                let mut any = false;
                for uid in unit_ids {
                    if let Some(u) = self
                        .units
                        .iter_mut()
                        .find(|u| u.id == uid && u.faction == UnitFaction::Player)
                    {
                        if u.attack_damage <= 0 {
                            continue;
                        }
                        u.path.clear();
                        u.order = UnitOrder::AttackBuilding { building_id };
                        any = true;
                    }
                }
                if any {
                    Ok(())
                } else {
                    Err("The selected units cannot attack buildings".into())
                }
            }
            SimCommand::CommandShipFish { ship_ids, x, y } => {
                let tx = x.clamp(0.0, (self.map.width - 1) as f32) as u16;
                let ty = y.clamp(0.0, (self.map.height - 1) as f32) as u16;
                if !self.map.get(tx, ty).terrain.is_water() {
                    return Err("Fishing Boats can only fish on water tiles".into());
                }
                for uid in ship_ids {
                    if let Some(u) = self.units.iter_mut().find(|u| {
                        u.id == uid
                            && u.faction == UnitFaction::Player
                            && u.profession_id == "fishing_boat"
                    }) {
                        let sx = u.x.clamp(0.0, (self.map.width - 1) as f32) as u16;
                        let sy = u.y.clamp(0.0, (self.map.height - 1) as f32) as u16;
                        if let Some(path) = find_water_path(&self.map, (sx, sy), (tx, ty)) {
                            u.path = path;
                            u.order = UnitOrder::FishAt {
                                x: tx as f32 + 0.5,
                                y: ty as f32 + 0.5,
                                timer: 0.0,
                                returning: false,
                                caught: 0,
                            };
                        }
                    }
                }
                Ok(())
            }
            SimCommand::CommandUnitsBoard { unit_ids, ship_id } => {
                let Some(ship) = self.units.iter().find(|u| {
                    u.id == ship_id
                        && u.faction == UnitFaction::Player
                        && u.transport_capacity > 0
                }) else {
                    return Err("Target vessel is not a friendly Troop Transport".into());
                };
                if ship.embarked_units.len() >= ship.transport_capacity as usize {
                    return Err("Troop Transport is full".into());
                }
                let (ship_x, ship_y) = (ship.x as u16, ship.y as u16);
                let shore = self.find_nearest_walkable_land(ship_x, ship_y);
                for uid in unit_ids {
                    if let Some(u) = self.units.iter_mut().find(|u| {
                        u.id == uid
                            && u.faction == UnitFaction::Player
                            && !u.is_ship
                            && !u.is_flying
                    }) {
                        if let Some((lx, ly)) = shore {
                            let sx = u.x.clamp(0.0, (self.map.width - 1) as f32) as u16;
                            let sy = u.y.clamp(0.0, (self.map.height - 1) as f32) as u16;
                            if let Some(path) = find_land_path(&self.map, (sx, sy), (lx, ly), false) {
                                u.path = path;
                                u.order = UnitOrder::BoardShip { ship_id };
                            }
                        }
                    }
                }
                Ok(())
            }
            SimCommand::CommandShipDisembark {
                ship_id,
                land_x,
                land_y,
            } => {
                if !self.map.in_bounds(land_x as i32, land_y as i32)
                    || !self.map.get(land_x, land_y).terrain.is_walkable_land()
                {
                    return Err("Select a walkable shoreline tile to disembark".into());
                }
                let (wx, wy) = self
                    .map
                    .neighbors4(land_x, land_y)
                    .into_iter()
                    .find(|&(nx, ny)| self.map.get(nx, ny).terrain.is_water())
                    .unwrap_or_else(|| self.map.find_water_near(land_x, land_y));
                let beach_tile = if self
                    .map
                    .neighbors4(wx, wy)
                    .iter()
                    .any(|&(nx, ny)| (nx, ny) == (land_x, land_y))
                {
                    (land_x, land_y)
                } else {
                    self.find_nearest_walkable_land(wx, wy)
                        .unwrap_or((land_x, land_y))
                };
                let Some(ship) = self.units.iter_mut().find(|u| {
                    u.id == ship_id
                        && u.faction == UnitFaction::Player
                        && u.transport_capacity > 0
                }) else {
                    return Err("Troop Transport not found".into());
                };
                if ship.embarked_units.is_empty() {
                    return Err("No troops embarked on this vessel".into());
                }
                let sx = ship.x.clamp(0.0, (self.map.width - 1) as f32) as u16;
                let sy = ship.y.clamp(0.0, (self.map.height - 1) as f32) as u16;
                if let Some(path) = find_water_path(&self.map, (sx, sy), (wx, wy)) {
                    ship.path = path;
                    ship.order = UnitOrder::DisembarkAt {
                        land_x: beach_tile.0,
                        land_y: beach_tile.1,
                    };
                    Ok(())
                } else {
                    Err("Troop Transport cannot sail to that shoreline".into())
                }
            }
            SimCommand::DiplomacyOfferGift { culture_id, gold } => {
                if gold <= 0 {
                    return Err("Gift must be positive".into());
                }
                if self.economy.gold < gold as f32 {
                    return Err(format!("Need {} Gold", gold));
                }
                let c = self
                    .cultures
                    .iter_mut()
                    .find(|c| c.id == culture_id && c.discovered && !c.defeated)
                    .ok_or_else(|| "Culture not yet discovered".to_string())?;
                self.economy.gold -= gold as f32;
                c.treasury += gold as f32;
                let gain = (gold / 10).clamp(5, 25);
                c.attitude = (c.attitude + gain).min(100);
                if c.relation == DiplomaticRelation::War && c.attitude >= 45 && !c.capitulated {
                    c.relation = DiplomaticRelation::Neutral;
                }
                let cname = c.name.clone();
                let att = c.attitude;
                self.pending_events.push(SimEvent::BannerNotice {
                    text: format!(
                        "{} received your {}g gift (Attitude: {}/100)!",
                        cname, gold, att
                    ),
                });
                Ok(())
            }
            SimCommand::ChooseStoryOption { story_id, choice } => {
                self.choose_story_option(&story_id, choice)
            }
            SimCommand::DiplomacySetRelation {
                culture_id,
                relation,
            } => {
                let ci = self
                    .cultures
                    .iter()
                    .position(|c| c.id == culture_id && c.discovered && !c.defeated)
                    .ok_or_else(|| "Culture not yet discovered".to_string())?;
                let cname = self.cultures[ci].name.clone();
                let current = self.cultures[ci].relation;
                if self.cultures[ci].capitulated {
                    return Err(format!(
                        "{} has surrendered — demand tribute or annex the island first",
                        cname
                    ));
                }
                match relation {
                    DiplomaticRelation::TradePact => {
                        if current == DiplomaticRelation::Vassal {
                            return Err("A vassal already trades with you and pays tribute".into());
                        }
                        if self.cultures[ci].attitude < 50 {
                            return Err("Requires Attitude 50+ to sign a Trade Pact".into());
                        }
                        self.cultures[ci].relation = DiplomaticRelation::TradePact;
                    }
                    DiplomaticRelation::Alliance => {
                        if current == DiplomaticRelation::Vassal {
                            return Err("A vassal already trades with you and pays tribute".into());
                        }
                        if self.cultures[ci].attitude < 75 {
                            return Err("Requires Attitude 75+ to form an Alliance".into());
                        }
                        self.cultures[ci].relation = DiplomaticRelation::Alliance;
                        let (hx, hy) = self.cultures[ci].hub_tile;
                        self.map.reveal_radius(hx as f32, hy as f32, 18.0);
                        self.pending_events.push(SimEvent::BannerNotice {
                            text: format!("Formal Alliance forged with {}! Charts shared.", cname),
                        });
                        return Ok(());
                    }
                    DiplomaticRelation::War => {
                        if current == DiplomaticRelation::War {
                            return Ok(());
                        }
                        // Turning on a partner or a neutral neighbour alarms everyone else.
                        let unprovoked = self.cultures[ci].attitude >= 30;
                        let c = &mut self.cultures[ci];
                        c.relation = DiplomaticRelation::War;
                        c.attitude = (c.attitude - 40).max(0);
                        c.garrison_timer = 4.0;
                        c.war_damage_taken = 0;
                        c.tribute_per_min = 0.0;
                        if unprovoked {
                            for other in &mut self.cultures {
                                if other.id != culture_id && !other.defeated {
                                    other.attitude = (other.attitude - 8).max(0);
                                }
                            }
                        }
                        self.pending_events.push(SimEvent::BannerNotice {
                            text: format!(
                                "War declared on {}. Select soldiers and right-click their buildings to attack; their garrison will defend. Take the Contor to force a surrender.",
                                cname
                            ),
                        });
                        self.chronicle_note(
                            ChronicleKind::War,
                            format!("War with {}", cname),
                            format!("The realm declared war on {}.", cname),
                        );
                        return Ok(());
                    }
                    DiplomaticRelation::Neutral => {
                        if current == DiplomaticRelation::War {
                            let reparations =
                                (120 + self.cultures[ci].war_damage_taken / 8).min(3000);
                            if self.economy.gold < reparations as f32 {
                                return Err(format!(
                                    "Peace Treaty requires {}g reparations",
                                    reparations
                                ));
                            }
                            self.economy.gold -= reparations as f32;
                            self.cultures[ci].treasury += reparations as f32;
                            self.cultures[ci].attitude = 40;
                            self.cultures[ci].war_damage_taken = 0;
                        }
                        self.cultures[ci].tribute_per_min = 0.0;
                        self.cultures[ci].relation = DiplomaticRelation::Neutral;
                    }
                    DiplomaticRelation::Vassal => {
                        return Err("A culture only becomes a vassal by surrendering".into());
                    }
                }
                self.pending_events.push(SimEvent::BannerNotice {
                    text: format!("Diplomatic status with {}: {}", cname, relation.label()),
                });
                Ok(())
            }
            SimCommand::DiplomacyResolveCapitulation { culture_id, annex } => {
                let ci = self
                    .cultures
                    .iter()
                    .position(|c| c.id == culture_id && c.capitulated && !c.defeated)
                    .ok_or_else(|| "That culture has not surrendered".to_string())?;
                let cname = self.cultures[ci].name.clone();
                if annex {
                    let spoils = self.cultures[ci].treasury.max(0.0);
                    {
                        let c = &mut self.cultures[ci];
                        c.capitulated = false;
                        c.defeated = true;
                        c.relation = DiplomaticRelation::Neutral;
                        c.tribute_per_min = 0.0;
                        c.treasury = 0.0;
                        c.population = 0;
                    }
                    let mut taken = 0usize;
                    for b in &mut self.buildings {
                        if b.owner_culture_id == Some(culture_id) {
                            b.owner_culture_id = None;
                            taken += 1;
                        }
                    }
                    self.units
                        .retain(|u| u.faction != UnitFaction::Culture(culture_id));
                    self.economy.gold += spoils;
                    for other in &mut self.cultures {
                        if other.id != culture_id && !other.defeated {
                            other.attitude = (other.attitude - 10).max(0);
                        }
                    }
                    self.connectivity_valid = false;
                    self.refresh_connectivity();
                    self.refresh_economy_summary();
                    self.pending_events.push(SimEvent::BannerNotice {
                        text: format!(
                            "{} annexed: {} buildings and {}g are yours. Lay Dirt Roads to bind the town to its Marketplace.",
                            cname, taken, spoils as i32
                        ),
                    });
                } else {
                    let seat = self.cultures[ci].hub_tile;
                    let c = &mut self.cultures[ci];
                    c.capitulated = false;
                    c.relation = DiplomaticRelation::Vassal;
                    c.tribute_per_min = (60.0 + c.population as f32 * 0.2).min(200.0);
                    c.attitude = 30;
                    c.war_damage_taken = 0;
                    c.trade_income_timer = 15.0;
                    let tribute = c.tribute_per_min;
                    for b in &mut self.buildings {
                        if b.owner_culture_id == Some(culture_id)
                            && b.def_id == "warehouse"
                            && (b.tile_x, b.tile_y) == seat
                        {
                            b.hp = b.hp.max(b.max_hp / 2);
                        }
                    }
                    self.pending_events.push(SimEvent::BannerNotice {
                        text: format!(
                            "{} is now your vassal and pays {}g tribute per minute.",
                            cname, tribute as i32
                        ),
                    });
                }
                Ok(())
            }
            SimCommand::DiplomacyTrade {
                culture_id,
                buy_export,
                amount,
            } => {
                if amount <= 0 {
                    return Ok(());
                }
                let c = self
                    .cultures
                    .iter()
                    .find(|c| c.id == culture_id && c.discovered && !c.defeated)
                    .cloned()
                    .ok_or_else(|| "Culture not discovered".to_string())?;
                if !matches!(
                    c.relation,
                    DiplomaticRelation::TradePact
                        | DiplomaticRelation::Alliance
                        | DiplomaticRelation::Vassal
                ) {
                    return Err("Requires an active Trade Pact, Alliance or Vassal".into());
                }
                if buy_export {
                    let res_id = &c.specialty_export;
                    let base = self.registry.resource_buy_price(res_id);
                    let unit_price = ((base as f32) * 0.78).round().max(2.0) as i32;
                    let total = unit_price * amount;
                    if self.economy.gold < total as f32 {
                        return Err(format!("Need {} Gold", total));
                    }
                    self.economy.gold -= total as f32;
                    *self.stockpile.entry(res_id.clone()).or_insert(0) += amount;
                    self.pending_events.push(SimEvent::BannerNotice {
                        text: format!(
                            "Imported {} {} from {} (-{}g)",
                            amount, res_id, c.name, total
                        ),
                    });
                } else {
                    let res_id = &c.desired_import;
                    let have = *self.stockpile.get(res_id).unwrap_or(&0);
                    if have < amount {
                        return Err(format!("Need {} {} in stockpile", amount, res_id));
                    }
                    let base = self.registry.resource_sell_price(res_id);
                    let unit_price = ((base as f32) * 1.30).round().max(3.0) as i32;
                    let total = unit_price * amount;
                    *self.stockpile.entry(res_id.clone()).or_insert(0) -= amount;
                    self.economy.gold += total as f32;
                    self.pending_events.push(SimEvent::BannerNotice {
                        text: format!(
                            "Exported {} {} to {} (+{}g)",
                            amount, res_id, c.name, total
                        ),
                    });
                }
                Ok(())
            }
            SimCommand::SpawnRaiderWave => {
                self.spawn_raider_skirmish();
                Ok(())
            }
            SimCommand::SetPeacefulMode(p) => {
                self.peaceful_mode = p;
                Ok(())
            }
            SimCommand::SetStrictRoads(s) => {
                self.strict_roads = s;
                self.refresh_connectivity();
                Ok(())
            }
            SimCommand::RaiseStage { building_id } => {
                self.raise_stage(building_id)?;
                self.refresh_economy_summary();
                Ok(())
            }
            SimCommand::HoldFeast(kind) => self.hold_feast(kind),
            SimCommand::TradeResource { resource_id, delta } => {
                if delta == 0 {
                    return Ok(());
                }
                let contor = self
                    .buildings
                    .iter()
                    .find(|b| b.def_id == "warehouse")
                    .ok_or_else(|| "Requires a Coastal Contor to trade".to_string())?;
                let (cx, cy) = contor.center();
                let res = self
                    .registry
                    .resources
                    .get(&resource_id)
                    .ok_or_else(|| "Unknown resource".to_string())?
                    .clone();

                if delta > 0 {
                    let price = self.registry.resource_buy_price(&resource_id);
                    let total_cost = price * delta;
                    if self.economy.gold < total_cost as f32 {
                        return Err(format!("Need {} Gold to buy {} {}", total_cost, delta, res.name));
                    }
                    self.economy.gold -= total_cost as f32;
                    *self.stockpile.entry(resource_id).or_insert(0) += delta;
                    self.pending_events.push(SimEvent::FloatingText {
                        x: cx,
                        y: cy,
                        text: format!("+{} {} (-{}g)", delta, res.name, total_cost),
                        color: [0.45, 0.90, 0.65],
                    });
                } else {
                    let qty = -delta;
                    let have = *self.stockpile.get(&resource_id).unwrap_or(&0);
                    if have < qty {
                        return Err(format!("Need {} {} in stockpile", qty, res.name));
                    }
                    let price = self.registry.resource_sell_price(&resource_id);
                    let revenue = price * qty;
                    *self.stockpile.entry(resource_id).or_insert(0) -= qty;
                    self.economy.gold += revenue as f32;
                    self.pending_events.push(SimEvent::FloatingText {
                        x: cx,
                        y: cy,
                        text: format!("+{}g (-{} {})", revenue, qty, res.name),
                        color: [0.98, 0.84, 0.25],
                    });
                }
                Ok(())
            }
            SimCommand::ApplyNpcFreewill {
                is_unit,
                entity_id,
                intent,
                mood,
                thought,
            } => {
                let clean_thought = thought.trim().chars().take(120).collect::<String>();
                let clean_mood = mood.trim().chars().take(24).collect::<String>();
                if is_unit {
                    let u = self
                        .units
                        .iter_mut()
                        .find(|u| u.id == entity_id)
                        .ok_or_else(|| "Unit not found".to_string())?;
                    if let Some(prof) = &mut u.profile {
                        prof.intent = intent;
                        if !clean_mood.is_empty() {
                            prof.mood = clean_mood;
                        }
                        if !clean_thought.is_empty() {
                            prof.thought = clean_thought.clone();
                            prof.push_memory(clean_thought);
                        }
                        prof.llm_driven = true;
                        prof.last_thought_sim_time = self.sim_time;
                    }
                } else {
                    let a = self
                        .actors
                        .iter_mut()
                        .find(|a| a.id == entity_id)
                        .ok_or_else(|| "NPC not found".to_string())?;
                    if let Some(prof) = &mut a.profile {
                        prof.intent = intent;
                        if !clean_mood.is_empty() {
                            prof.mood = clean_mood;
                        }
                        if !clean_thought.is_empty() {
                            prof.thought = clean_thought.clone();
                            prof.push_memory(clean_thought);
                        }
                        prof.llm_driven = true;
                        prof.last_thought_sim_time = self.sim_time;
                    }
                }
                Ok(())
            }
        }
    }

    pub fn step(&mut self, real_dt: f32) {
        if self.paused {
            return;
        }
        let scaled_dt = (real_dt * self.speed_multiplier).min(0.25);
        let sub_dt = 0.05_f32;
        let mut remaining = scaled_dt;
        while remaining > 0.0001 {
            let dt = remaining.min(sub_dt);
            self.step_fixed(dt);
            remaining -= dt;
        }
    }

    fn step_fixed(&mut self, dt: f32) {
        self.sim_time += dt;

        // 1. Refresh market connections, services, and behavior plugins
        let research_bonus = self.evaluate_services_and_behaviors(dt);

        // 2. Step production & harvesters & market carts & shoppers
        self.step_production(dt);
        self.step_actors(dt);

        // 3. Step house market sales, population growth, upgrades & tax/upkeep
        self.step_houses_and_economy(dt);

        // 4. Step building unit training queues & research
        self.step_training_and_research(dt, research_bonus);

        // 5. Step directable units, combat, fog reveal & optional raider waves
        self.step_units_and_combat(dt);

        // 5b. Step NPC micro character moods & partial freewill intentions
        self.step_npc_minds(dt);

        // 5c. Check map secret discoveries & periodic randomised world events
        self.step_secrets_and_world_events(dt);

        // 5d. Step autonomous AI island cultures & diplomatic trade dividends
        self.step_ai_cultures(dt);

        // 5e. The chronicle: calendar, milestones and letters
        self.step_chronicle(dt);

        // 5f. Weather: rain, storms and drought
        self.step_weather(dt);

        // 5f2. A feast runs its course
        self.step_feast(dt);

        // 5g. Fires break out, spread and are put out
        self.step_fire(dt);

        // 5h. Fevers break out, pass along the street and are cured
        self.step_fever(dt);

        // 5i. Pirates come to lie off the point, and are driven off or sail away
        self.step_pirates(dt);
        self.step_stages(dt);

        // 5d. Gradually shift maritime wind direction & strength across the archipelago
        self.wind_shift_timer -= dt;
        if self.wind_shift_timer <= 0.0 {
            let h = self
                .seed
                .wrapping_mul(2862933555777941757)
                .wrapping_add((self.sim_time as u64).wrapping_mul(3037000493));
            self.wind_shift_timer = 75.0 + (h % 65) as f32;
            let delta = (((h >> 8) % 100) as f32 / 100.0 - 0.5) * 1.15;
            self.wind_angle_rad = (self.wind_angle_rad + delta).rem_euclid(std::f32::consts::TAU);
            self.wind_strength = 0.40 + (((h >> 16) % 60) as f32 / 100.0);
        }

        // 5e. Fighting cools down; buildings left alone for a while are patched up again
        self.combat_heat = (self.combat_heat - dt).max(0.0);
        self.defeat_notice_cooldown = (self.defeat_notice_cooldown - dt).max(0.0);
        self.repair_timer += dt;
        if self.repair_timer >= 1.0 {
            self.repair_timer -= 1.0;
            let now = self.sim_time;
            for b in &mut self.buildings {
                if b.hp < b.max_hp && now - b.last_damage_time > 20.0 {
                    b.hp = (b.hp + (b.max_hp / 100).max(3)).min(b.max_hp);
                }
            }
        }

        // 6. Regrow harvested forest tiles slowly
        for tile in &mut self.map.tiles {
            if tile.tree_regrow_timer > 0.0 {
                tile.tree_regrow_timer -= dt;
                if tile.tree_regrow_timer <= 0.0 && tile.building_id.is_none() && !tile.has_road {
                    tile.terrain = TerrainKind::Forest;
                    tile.resource_remaining = 80;
                }
            }
        }

        // 7. Periodic raider skirmish if non-peaceful and population >= 25
        if !self.peaceful_mode && self.economy.total_population >= 25 {
            self.raider_wave_timer -= dt;
            if self.raider_wave_timer <= 0.0 {
                self.raider_wave_timer = 135.0;
                self.spawn_raider_skirmish();
            }
        }

        self.refresh_economy_summary();
    }

    fn evaluate_services_and_behaviors(&mut self, dt: f32) -> f32 {
        if !self.connectivity_valid
            || self.last_connectivity_strict_roads != self.strict_roads
            || self.last_connectivity_building_count != self.buildings.len()
        {
            self.refresh_connectivity();
        }

        // Collect service providers
        let service_providers: Vec<(u16, f32, f32, f32, Vec<String>, Vec<String>, f32)> = self
            .buildings
            .iter()
            .filter_map(|b| {
                if b.paused || b.owner_culture_id.is_some() {
                    return None;
                }
                let def = self.registry.buildings.get(&b.def_id)?;
                if def.service_tags.is_empty() && def.sells_resources.is_empty() && def.beauty <= 0.0 {
                    return None;
                }
                let (cx, cy) = b.center();
                // A monument serves only once it is whole; its beauty grows stage by stage.
                let (done, total) = crate::monuments::stage_progress(b, def);
                let whole = total == 0 || done >= total;
                let beauty = if total == 0 { def.beauty } else { def.beauty * done as f32 / total as f32 };
                Some((
                    b.island_id,
                    cx,
                    cy,
                    def.influence_radius,
                    if whole { def.service_tags.clone() } else { Vec::new() },
                    if whole { def.sells_resources.clone() } else { Vec::new() },
                    beauty,
                ))
            })
            .collect();

        // Update house services & reset speed multipliers
        for b in &mut self.buildings {
            if b.owner_culture_id.is_some() {
                continue;
            }
            let (cx, cy) = b.center();
            b.speed_multiplier = 1.0;

            if let Some(house) = &mut b.house {
                let mut services = HashSet::new();
                let mut sells = HashSet::new();
                let mut beauty = 0.0_f32;
                for (isl, sx, sy, rad, tags, goods, charm) in &service_providers {
                    let pad = if tags.iter().any(|t| t == "market") {
                        1.5
                    } else {
                        1.0
                    };
                    if *isl == b.island_id
                        && (sx - cx).powi(2) + (sy - cy).powi(2) <= (rad + pad).powi(2)
                    {
                        for t in tags {
                            services.insert(t.clone());
                        }
                        for g in goods {
                            sells.insert(g.clone());
                        }
                        beauty += *charm;
                    }
                }
                house.services_in_range = services.into_iter().collect();
                house.stalls_in_range = sells.into_iter().collect();
                house.beauty = beauty.min(crate::economy::MAX_BEAUTY);
            }
        }

        // Tech production bonuses
        for tech_id in &self.economy.researched_techs {
            if let Some(tech) = self.registry.techs.get(tech_id) {
                if let TechEffect::ProductionSpeed {
                    target_building,
                    multiplier,
                } = &tech.effect
                {
                    for b in &mut self.buildings {
                        if &b.def_id == target_building {
                            b.speed_multiplier *= *multiplier;
                        }
                    }
                }
            }
        }

        // Weather: drought, rain and storms speed or slow the trades that work outdoors.
        if self.weather.kind != crate::weather::WeatherKind::Fair {
            for b in &mut self.buildings {
                if b.owner_culture_id.is_some() {
                    continue;
                }
                if let Some(def) = self.registry.buildings.get(&b.def_id) {
                    b.speed_multiplier *= self.weather.kind.work_factor(def.exposure);
                }
            }
        }

        // The Craftsmen's Fair: every trade shows what it can do.
        let fair = self.feast_work();
        if fair != 1.0 {
            for b in self.buildings.iter_mut().filter(|b| b.owner_culture_id.is_none()) {
                b.speed_multiplier *= fair;
            }
        }

        // Plug-and-play BehaviorRegistry evaluation, for the player's and every culture's buildings.
        let war = self.hostile_culture_ids();
        let live_units: Vec<(u32, f32, f32, UnitFaction)> = self
            .units
            .iter()
            .filter(|u| u.hp > 0)
            .map(|u| (u.id, u.x, u.y, u.faction))
            .collect();

        // (index into self.buildings, def id, centre, island, radius, active, behaviour id, owner, workshop)
        let b_views: Vec<(usize, u32, String, f32, f32, u16, f32, bool, Option<String>, Option<u32>, bool)> =
            self.buildings
                .iter()
                .enumerate()
                .filter_map(|(idx, b)| {
                    let def = self.registry.buildings.get(&b.def_id)?;
                    let (cx, cy) = b.center();
                    Some((
                        idx,
                        b.id,
                        b.def_id.clone(),
                        cx,
                        cy,
                        b.island_id,
                        def.influence_radius,
                        !b.paused && b.connected_to_market,
                        def.behavior_id.clone(),
                        b.owner_culture_id,
                        !def.inputs.is_empty() && !def.outputs.is_empty(),
                    ))
                })
                .collect();

        let view_refs: Vec<BuildingBehaviorView<'_>> = b_views
            .iter()
            .map(
                |(_, id, def_id, cx, cy, isl, rad, active, _, owner, workshop)| BuildingBehaviorView {
                    building_id: *id,
                    def_id: def_id.as_str(),
                    center_x: *cx,
                    center_y: *cy,
                    island_id: *isl,
                    influence_radius: *rad,
                    active: *active,
                    owner_culture_id: *owner,
                    is_workshop: *workshop,
                },
            )
            .collect();

        // Each owner sees the same units, but judges hostility from its own side.
        let mut unit_snaps: HashMap<Option<u32>, Vec<(u32, f32, f32, bool)>> = HashMap::new();

        let mut research_bonus = 0.0_f32;
        let mut speed_bonuses: HashMap<u32, f32> = HashMap::new();
        // (from, target, damage, a cannon rather than a bow)
        let mut tower_shots: Vec<(f32, f32, u32, i32, bool)> = Vec::new();

        for (view_idx, (b_idx, _, _, cx, cy, _, _, _, beh_id, owner, _)) in b_views.iter().enumerate() {
            let Some(bid_str) = beh_id else {
                continue;
            };
            let Some(beh) = self.behaviors.get(bid_str) else {
                continue;
            };
            let owner_faction = match owner {
                Some(cid) => UnitFaction::Culture(*cid),
                None => UnitFaction::Player,
            };
            let units_for_owner = unit_snaps.entry(*owner).or_insert_with(|| {
                live_units
                    .iter()
                    .map(|(id, x, y, fac)| {
                        (*id, *x, *y, Self::factions_hostile(owner_faction, *fac, &war))
                    })
                    .collect()
            });
            let snap = WorldSnapshotForBehavior {
                dt,
                buildings: &view_refs,
                units: units_for_owner,
            };
            let mut cd = self.buildings[*b_idx].behavior_cooldown;
            let out = beh.evaluate(&view_refs[view_idx], &snap, &mut cd);
            self.buildings[*b_idx].behavior_cooldown = cd;
            // Only the player's academies speed up the player's research.
            if owner.is_none() {
                research_bonus += out.research_speed_bonus;
            }
            for (target_b, bonus) in out.building_speed_bonuses {
                *speed_bonuses.entry(target_b).or_insert(0.0) += bonus;
            }
            for (target_u, dmg) in out.tower_shots {
                tower_shots.push((*cx, *cy, target_u, dmg, bid_str == "battery_defense"));
            }
        }

        for b in &mut self.buildings {
            if let Some(bonus) = speed_bonuses.get(&b.id) {
                b.speed_multiplier += *bonus;
            }
            // A building on fire does no work until the fire is out.
            if b.burning > 0.0 {
                b.speed_multiplier = 0.0;
            }
        }

        for (fx, fy, target_uid, dmg, cannon) in tower_shots {
            let mut player_involved = false;
            if let Some(target) = self.units.iter_mut().find(|u| u.id == target_uid && u.hp > 0) {
                target.hp -= dmg;
                player_involved = true;
                self.pending_events.push(SimEvent::Projectile {
                    from_x: fx,
                    from_y: fy,
                    to_x: target.x,
                    to_y: target.y,
                    // A cannon ball is dark iron; the client puffs smoke at the gun
                    color: if cannon { [0.16, 0.16, 0.17] } else { [0.95, 0.85, 0.35] },
                });
                if target.hp <= 0 {
                    let (text, color) = match target.faction {
                        UnitFaction::Raider => ("Raider felled!".to_string(), [0.95, 0.65, 0.25]),
                        UnitFaction::Culture(_) => {
                            ("Defender felled!".to_string(), [0.95, 0.65, 0.25])
                        }
                        UnitFaction::Player => {
                            (format!("{} has fallen", target.name), [0.95, 0.40, 0.35])
                        }
                    };
                    self.pending_events.push(SimEvent::FloatingText {
                        x: target.x,
                        y: target.y,
                        text,
                        color,
                    });
                }
            }
            if player_involved {
                self.combat_heat = 10.0;
            }
        }

        research_bonus
    }

    fn step_production(&mut self, dt: f32) {
        let len = self.buildings.len();
        for i in 0..len {
            let b = &self.buildings[i];
            if b.paused || b.owner_culture_id.is_some() || !b.connected_to_market || b.total_buffered_output() >= 8 {
                continue;
            }
            let Some(def) = self.registry.buildings.get(&b.def_id).cloned() else {
                continue;
            };
            if def.outputs.is_empty() || def.cycle_seconds <= 0.0 {
                continue;
            }
            // Harvesters rely on their physical Harvester actor (except if somehow missing)
            let is_harvester = def
                .profession
                .as_ref()
                .and_then(|p| self.registry.professions.get(p))
                .map_or(false, |p| p.role == ProfessionRole::Harvester);
            if is_harvester {
                continue;
            }

            // Check inputs in stockpile
            let has_inputs = def
                .inputs
                .iter()
                .all(|(res, &need)| *self.stockpile.get(res).unwrap_or(&0) >= need);
            if !has_inputs {
                continue;
            }

            let speed = self.buildings[i].speed_multiplier;
            self.buildings[i].work_progress += dt * speed;
            if self.buildings[i].work_progress >= def.cycle_seconds {
                self.buildings[i].work_progress -= def.cycle_seconds;
                for (res, &need) in &def.inputs {
                    *self.stockpile.entry(res.clone()).or_insert(0) -= need;
                }
                for (res, &amt) in &def.outputs {
                    *self.buildings[i]
                        .output_buffer
                        .entry(res.clone())
                        .or_insert(0) += amt;
                }
            }
        }
    }

    fn step_actors(&mut self, dt: f32) {
        let mut carrier_speed_mult = 1.0_f32;
        for tech_id in &self.economy.researched_techs {
            if let Some(TechEffect::CarrierSpeed { multiplier }) =
                self.registry.techs.get(tech_id).map(|t| &t.effect)
            {
                carrier_speed_mult *= *multiplier;
            }
        }

        let actor_count = self.actors.len();
        for i in 0..actor_count {
            let kind = self.actors[i].kind;
            let cur_tile = if self
                .map
                .in_bounds(self.actors[i].x as i32, self.actors[i].y as i32)
            {
                Some(self.map.get(self.actors[i].x as u16, self.actors[i].y as u16))
            } else {
                None
            };
            let terrain_mult = if let Some(t) = cur_tile {
                if t.road_paved {
                    2.05
                } else if t.has_road {
                    1.65
                } else {
                    match t.terrain {
                        TerrainKind::Forest => 0.62,
                        TerrainKind::Sand => 0.78,
                        _ => 0.95,
                    }
                }
            } else {
                0.95
            };
            let mult = if kind == ActorKind::MarketCart {
                carrier_speed_mult * terrain_mult
            } else {
                terrain_mult
            };

            // Follow path if any (applying slope physics & strictly refusing water/mountains!)
            if let Some(&(nx, ny)) = self.actors[i].path.first() {
                let slope_mult = if let (Some(ct), true) = (
                    cur_tile,
                    self.map.in_bounds(nx as i32, ny as i32),
                ) {
                    let nt = self.map.get(nx as u16, ny as u16);
                    if !nt.terrain.is_walkable_land() {
                        // Never step underwater or into a mountain!
                        self.actors[i].path.clear();
                        continue;
                    }
                    (1.0 - (nt.elevation - ct.elevation) * 2.2).clamp(0.62, 1.15)
                } else {
                    1.0
                };
                let step_dist = self.actors[i].speed * mult * slope_mult * dt;
                let dx = nx - self.actors[i].x;
                let dy = ny - self.actors[i].y;
                let dist = (dx * dx + dy * dy).sqrt();
                if dist <= step_dist || dist < 0.05 {
                    self.actors[i].x = nx;
                    self.actors[i].y = ny;
                    self.actors[i].path.remove(0);
                } else {
                    let cand_x = self.actors[i].x + (dx / dist) * step_dist;
                    let cand_y = self.actors[i].y + (dy / dist) * step_dist;
                    if self.map.in_bounds(cand_x as i32, cand_y as i32)
                        && self
                            .map
                            .get(cand_x as u16, cand_y as u16)
                            .terrain
                            .is_walkable_land()
                    {
                        self.actors[i].x = cand_x;
                        self.actors[i].y = cand_y;
                    } else {
                        self.actors[i].path.clear();
                    }
                }
                continue;
            }

            // Arrived at destination (or idle) -> advance state machine!
            match kind {
                ActorKind::MarketCart => self.advance_cart_actor(i, dt),
                ActorKind::Harvester => self.advance_harvester_actor(i, dt),
                ActorKind::Shopper => self.advance_shopper_actor(i, dt),
            }
        }
    }

    fn advance_cart_actor(&mut self, i: usize, dt: f32) {
        let task = self.actors[i].task.clone();
        match task {
            ActorTask::Idle => {
                self.actors[i].idle_timer -= dt;
                if self.actors[i].idle_timer > 0.0 {
                    return;
                }
                let home_id = self.actors[i].home_building_id;
                let Some(home) = self.buildings.iter().find(|b| b.id == home_id).cloned() else {
                    return;
                };
                let (hx, hy) = home.center();
                let rad = self
                    .registry
                    .buildings
                    .get(&home.def_id)
                    .map(|d| d.influence_radius + 3.0)
                    .unwrap_or(14.0);

                // Find best producer on same island with unclaimed buffered output (avoid cart dogpiling)
                let claimed_counts: HashMap<u32, i32> = self
                    .actors
                    .iter()
                    .enumerate()
                    .filter(|&(idx, _)| idx != i)
                    .filter_map(|(_, a)| match a.task {
                        ActorTask::CartToProducer { producer_id } => Some(producer_id),
                        _ => None,
                    })
                    .fold(HashMap::new(), |mut acc, pid| {
                        *acc.entry(pid).or_insert(0) += 3;
                        acc
                    });

                // Collect ALL candidate producers on same island sorted by (unclaimed DESC, dist ASC)
                // so a single blocked/unroaded building can NEVER stall the entire island!
                let mut candidates: Vec<(u32, i32, f32)> = self
                    .buildings
                    .iter()
                    .filter(|b| {
                        b.island_id == home.island_id
                            && b.id != home_id
                            && b.total_buffered_output() > 0
                    })
                    .filter_map(|b| {
                        let (bx, by) = b.center();
                        let d2 = (bx - hx).powi(2) + (by - hy).powi(2);
                        if d2 <= rad * rad {
                            let unclaimed =
                                b.total_buffered_output() - *claimed_counts.get(&b.id).unwrap_or(&0);
                            if unclaimed > 0 {
                                Some((b.id, unclaimed, d2))
                            } else {
                                None
                            }
                        } else {
                            None
                        }
                    })
                    .collect();
                candidates.sort_by(|a, b| {
                    b.1.cmp(&a.1)
                        .then_with(|| a.2.partial_cmp(&b.2).unwrap_or(std::cmp::Ordering::Equal))
                });

                let start_tile = (self.actors[i].x as u16, self.actors[i].y as u16);
                let home_roads = home.adjacent_road_tiles(&self.map);
                let mut dispatched = false;
                for (prod_id, _, _) in candidates {
                    let Some(prod) = self.buildings.iter().find(|b| b.id == prod_id) else {
                        continue;
                    };
                    let path_opt = if self.strict_roads {
                        if home.is_adjacent_to(prod) {
                            let open = prod.adjacent_open_tiles(&self.map);
                            open.first()
                                .map(|&(gx, gy)| vec![(gx as f32 + 0.5, gy as f32 + 0.5)])
                        } else {
                            let prod_roads = prod.adjacent_road_tiles(&self.map);
                            let mut starts = home_roads.clone();
                            if self.map.in_bounds(start_tile.0 as i32, start_tile.1 as i32)
                                && self.map.get(start_tile.0, start_tile.1).has_road
                            {
                                starts.push(start_tile);
                            }
                            find_road_path_multi(&self.map, &starts, &prod_roads)
                        }
                    } else {
                        let goals = prod.adjacent_open_tiles(&self.map);
                        find_land_path_to_any(&self.map, start_tile, &goals)
                    };
                    if let Some(path) = path_opt {
                        self.actors[i].path = path;
                        self.actors[i].task = ActorTask::CartToProducer {
                            producer_id: prod_id,
                        };
                        dispatched = true;
                        break;
                    }
                }
                if !dispatched {
                    self.actors[i].idle_timer = 0.85;
                }
            }
            ActorTask::CartToProducer { producer_id } => {
                let home_id = self.actors[i].home_building_id;
                let mut picked: Option<(String, i32)> = None;
                if let Some(prod) = self.buildings.iter_mut().find(|b| b.id == producer_id) {
                    if let Some((res, amt)) = prod
                        .output_buffer
                        .iter()
                        .find(|&(_, &v)| v > 0)
                        .map(|(k, v)| (k.clone(), *v))
                    {
                        let take = amt.min(3);
                        *prod.output_buffer.get_mut(&res).unwrap() -= take;
                        picked = Some((res, take));
                    }
                }
                if let Some((res, take)) = picked {
                    self.actors[i].carrying_resource = Some(res.clone());
                    self.actors[i].carrying_amount = take;
                    if let Some(home) = self.buildings.iter().find(|b| b.id == home_id) {
                        let start = (self.actors[i].x as u16, self.actors[i].y as u16);
                        let return_path = if self.strict_roads {
                            let home_roads = home.adjacent_road_tiles(&self.map);
                            let mut starts = vec![start];
                            if let Some(prod) = self.buildings.iter().find(|b| b.id == producer_id)
                            {
                                starts.extend(prod.adjacent_road_tiles(&self.map));
                            }
                            find_road_path_multi(&self.map, &starts, &home_roads).or_else(|| {
                                let open = home.adjacent_open_tiles(&self.map);
                                find_land_path_to_any(&self.map, start, &open)
                            })
                        } else {
                            let open = home.adjacent_open_tiles(&self.map);
                            find_land_path_to_any(&self.map, start, &open)
                        };
                        if let Some(path) = return_path {
                            self.actors[i].path = path;
                        }
                    }
                    self.actors[i].task = ActorTask::CartReturnHome {
                        home_id,
                        resource: res,
                        amount: take,
                    };
                } else {
                    self.actors[i].task = ActorTask::Idle;
                    self.actors[i].idle_timer = 0.4;
                }
            }
            ActorTask::CartReturnHome {
                resource, amount, ..
            } => {
                *self.stockpile.entry(resource.clone()).or_insert(0) += amount;
                let color = self
                    .registry
                    .resources
                    .get(&resource)
                    .map(|r| r.color)
                    .unwrap_or([0.9, 0.9, 0.9]);
                let name = self
                    .registry
                    .resources
                    .get(&resource)
                    .map(|r| r.name.as_str())
                    .unwrap_or(&resource);
                self.pending_events.push(SimEvent::FloatingText {
                    x: self.actors[i].x,
                    y: self.actors[i].y,
                    text: format!("+{} {}", amount, name),
                    color,
                });
                self.actors[i].carrying_resource = None;
                self.actors[i].carrying_amount = 0;
                self.actors[i].task = ActorTask::Idle;
                self.actors[i].idle_timer = 0.4;
            }
            _ => {}
        }
    }

    fn advance_harvester_actor(&mut self, i: usize, dt: f32) {
        let task = self.actors[i].task.clone();
        if let ActorTask::FreewillStroll {
            target_x,
            target_y,
            mut linger_timer,
            arriving,
        } = task
        {
            if arriving {
                linger_timer -= dt;
                if linger_timer > 0.0 {
                    self.actors[i].task = ActorTask::FreewillStroll {
                        target_x,
                        target_y,
                        linger_timer,
                        arriving: true,
                    };
                    return;
                }
                if let Some(prof) = &mut self.actors[i].profile {
                    prof.energy = (prof.energy + 0.45).min(1.0);
                    let intent = prof.intent;
                    prof.relieve_loneliness_for_intent(intent);
                }
                let home_id = self.actors[i].home_building_id;
                if let Some(home) = self.buildings.iter().find(|b| b.id == home_id) {
                    let goal = home.access_tile(&self.map);
                    let start = (self.actors[i].x as u16, self.actors[i].y as u16);
                    self.actors[i].path = find_land_path(&self.map, start, goal, true)
                        .unwrap_or_default();
                }
                self.actors[i].task = ActorTask::FreewillStroll {
                    target_x,
                    target_y,
                    linger_timer: 0.0,
                    arriving: false,
                };
            } else {
                self.actors[i].task = ActorTask::Idle;
                self.actors[i].idle_timer = 0.25;
            }
            return;
        }

        let home_id = self.actors[i].home_building_id;
        let Some(home) = self.buildings.iter().find(|b| b.id == home_id).cloned() else {
            return;
        };
        if home.paused || !home.connected_to_market || home.total_buffered_output() >= 8 {
            return;
        }

        match task {
            ActorTask::Idle => {
                self.actors[i].idle_timer -= dt;
                if self.actors[i].idle_timer > 0.0 {
                    return;
                }
                // Partial freewill: when tired or lonely between shifts and buffer isn't backed up, take a brief break
                let wants_break = self
                    .actors[i]
                    .profile
                    .as_ref()
                    .is_some_and(|p| (p.energy < 0.40 || p.loneliness > 0.68) && p.intent != FreewillIntent::DutyFirst);
                if wants_break && home.total_buffered_output() < 4 {
                    if let Some((gx, gy)) = self.pick_freewill_destination(
                        home.island_id,
                        self.actors[i]
                            .profile
                            .as_ref()
                            .map(|p| p.intent)
                            .unwrap_or(FreewillIntent::BrowseMarket),
                        self.actors[i].id,
                    ) {
                        let start = (self.actors[i].x as u16, self.actors[i].y as u16);
                        if let Some(path) = find_land_path(&self.map, start, (gx, gy), true) {
                            self.actors[i].path = path;
                            self.actors[i].task = ActorTask::FreewillStroll {
                                target_x: gx,
                                target_y: gy,
                                linger_timer: 2.2,
                                arriving: true,
                            };
                            return;
                        }
                    }
                }
                let Some(def) = self.registry.buildings.get(&home.def_id).cloned() else {
                    return;
                };
                let Some(prof) = self
                    .registry
                    .professions
                    .get(&self.actors[i].profession_id)
                    .cloned()
                else {
                    return;
                };
                let target_tag = prof
                    .target_terrain
                    .unwrap_or_else(|| "forest".to_string());
                let res_id = def
                    .outputs
                    .keys()
                    .next()
                    .cloned()
                    .unwrap_or_else(|| "wood".to_string());
                let (hx, hy) = home.center();
                let rad = def.nearby_radius.max(5.5);

                // Find nearest matching resource tile (or adjacent shore tile for water)
                let mut best: Option<(f32, u16, u16)> = None;
                for y in 0..self.map.height {
                    for x in 0..self.map.width {
                        let t = self.map.get(x, y);
                        let matches = if target_tag == "water" {
                            self.map.is_coastal_land(x, y)
                        } else {
                            t.terrain.as_tag() == target_tag
                        };
                        if matches {
                            let d2 = (x as f32 + 0.5 - hx).powi(2) + (y as f32 + 0.5 - hy).powi(2);
                            if d2 <= rad * rad && best.map_or(true, |(bd, _, _)| d2 < bd) {
                                best = Some((d2, x, y));
                            }
                        }
                    }
                }

                if let Some((_, nx, ny)) = best {
                    let start = (self.actors[i].x as u16, self.actors[i].y as u16);
                    if let Some(mut path) = find_land_path(&self.map, start, (nx, ny), false) {
                        // Work at the edge of the deposit or tree, not from inside it.
                        if target_tag != "water" {
                            if let Some(&(lx, ly)) = path.last() {
                                let (px, py) = if path.len() >= 2 {
                                    path[path.len() - 2]
                                } else {
                                    (self.actors[i].x, self.actors[i].y)
                                };
                                let (dx, dy) = (px - lx, py - ly);
                                let len = (dx * dx + dy * dy).sqrt();
                                if len > 0.01 {
                                    if let Some(last) = path.last_mut() {
                                        *last = (lx + dx / len * 0.47, ly + dy / len * 0.47);
                                    }
                                }
                            }
                        }
                        self.actors[i].path = path;
                        self.actors[i].task = ActorTask::HarvesterGoToNode {
                            node_x: nx,
                            node_y: ny,
                            resource: res_id,
                        };
                    } else {
                        self.actors[i].idle_timer = 1.5;
                    }
                } else {
                    self.actors[i].idle_timer = 1.5;
                }
            }
            ActorTask::HarvesterGoToNode {
                node_x,
                node_y,
                resource,
            } => {
                let dur = self
                    .registry
                    .professions
                    .get(&self.actors[i].profession_id)
                    .map(|p| p.work_duration)
                    .unwrap_or(3.0)
                    / home.speed_multiplier.max(0.2);
                self.actors[i].task = ActorTask::HarvesterWorking {
                    node_x,
                    node_y,
                    resource,
                    timer: dur,
                };
            }
            ActorTask::HarvesterWorking {
                node_x,
                node_y,
                resource,
                mut timer,
            } => {
                timer -= dt;
                if timer > 0.0 {
                    self.actors[i].task = ActorTask::HarvesterWorking {
                        node_x,
                        node_y,
                        resource,
                        timer,
                    };
                    return;
                }
                // Harvest! (If woodcutter depletes a tree tile, start regrow timer!)
                if self.actors[i].profession_id == "woodcutter" {
                    let tile = self.map.get_mut(node_x, node_y);
                    if tile.terrain == TerrainKind::Forest && tile.resource_remaining > 0 {
                        tile.resource_remaining -= 10;
                        if tile.resource_remaining <= 0 {
                            tile.terrain = TerrainKind::Grass;
                            tile.tree_regrow_timer = 45.0;
                        }
                    }
                }

                self.actors[i].carrying_resource = Some(resource.clone());
                self.actors[i].carrying_amount = 1;
                let goals = home.adjacent_open_tiles(&self.map);
                let start = (self.actors[i].x as u16, self.actors[i].y as u16);
                self.actors[i].path = find_land_path_to_any(&self.map, start, &goals)
                    .unwrap_or_default();
                self.actors[i].task = ActorTask::HarvesterReturnHome {
                    home_id,
                    resource,
                    amount: 1,
                };
            }
            ActorTask::HarvesterReturnHome {
                home_id,
                resource,
                amount,
            } => {
                if let Some(b) = self.buildings.iter_mut().find(|b| b.id == home_id) {
                    *b.output_buffer.entry(resource).or_insert(0) += amount;
                }
                self.actors[i].carrying_resource = None;
                self.actors[i].carrying_amount = 0;
                self.actors[i].task = ActorTask::Idle;
                self.actors[i].idle_timer = 0.25;
            }
            _ => {}
        }
    }

    fn advance_shopper_actor(&mut self, i: usize, dt: f32) {
        let task = self.actors[i].task.clone();
        match task {
            ActorTask::Idle => {
                self.actors[i].idle_timer -= dt;
                if self.actors[i].idle_timer > 0.0 {
                    return;
                }
                let intent = self
                    .actors[i]
                    .profile
                    .as_ref()
                    .map(|p| p.intent)
                    .unwrap_or(FreewillIntent::BrowseMarket);
                let home_id = self.actors[i].home_building_id;
                let home_island = self
                    .buildings
                    .iter()
                    .find(|b| b.id == home_id)
                    .map(|b| b.island_id)
                    .unwrap_or(1);

                if let Some((gx, gy)) =
                    self.pick_freewill_destination(home_island, intent, self.actors[i].id)
                {
                    let start = (self.actors[i].x as u16, self.actors[i].y as u16);
                    if let Some(path) = find_land_path(&self.map, start, (gx, gy), true) {
                        self.actors[i].path = path;
                        self.actors[i].task = ActorTask::FreewillStroll {
                            target_x: gx,
                            target_y: gy,
                            linger_timer: 2.0 + ((self.actors[i].id % 3) as f32) * 0.7,
                            arriving: true,
                        };
                        return;
                    }
                }

                let houses: Vec<&BuildingEntity> =
                    self.buildings.iter().filter(|b| b.house.is_some()).collect();
                let stalls: Vec<&BuildingEntity> = self
                    .buildings
                    .iter()
                    .filter(|b| {
                        self.registry
                            .buildings
                            .get(&b.def_id)
                            .map_or(false, |d| !d.sells_resources.is_empty() || !d.service_tags.is_empty())
                    })
                    .collect();
                if let (Some(h), Some(s)) = (
                    houses.get((i * 3 + (self.sim_time as usize)) % houses.len().max(1)),
                    stalls.get((i * 5 + (self.sim_time as usize)) % stalls.len().max(1)),
                ) {
                    if h.island_id == s.island_id {
                        let start = (self.actors[i].x as u16, self.actors[i].y as u16);
                        let goal = s.access_tile(&self.map);
                        if let Some(path) = find_land_path(&self.map, start, goal, true) {
                            self.actors[i].path = path;
                            self.actors[i].task = ActorTask::ShopperToStall {
                                stall_id: s.id,
                                house_id: h.id,
                            };
                            return;
                        }
                    }
                }
                self.actors[i].idle_timer = 1.5;
            }
            ActorTask::FreewillStroll {
                target_x,
                target_y,
                mut linger_timer,
                arriving,
            } => {
                if arriving {
                    linger_timer -= dt;
                    if linger_timer > 0.0 {
                        self.actors[i].task = ActorTask::FreewillStroll {
                            target_x,
                            target_y,
                            linger_timer,
                            arriving: true,
                        };
                        return;
                    }
                    if let Some(prof) = &mut self.actors[i].profile {
                        let intent = prof.intent;
                        prof.relieve_loneliness_for_intent(intent);
                    }
                    let home_id = self.actors[i].home_building_id;
                    if let Some(h) = self.buildings.iter().find(|b| b.id == home_id) {
                        let start = (self.actors[i].x as u16, self.actors[i].y as u16);
                        let goal = h.access_tile(&self.map);
                        if let Some(path) = find_land_path(&self.map, start, goal, true) {
                            self.actors[i].path = path;
                        }
                    }
                    self.actors[i].task = ActorTask::FreewillStroll {
                        target_x,
                        target_y,
                        linger_timer: 0.0,
                        arriving: false,
                    };
                } else {
                    self.actors[i].task = ActorTask::Idle;
                    self.actors[i].idle_timer = 1.1;
                }
            }
            ActorTask::ShopperToStall { house_id, .. } => {
                if let Some(h) = self.buildings.iter().find(|b| b.id == house_id) {
                    let start = (self.actors[i].x as u16, self.actors[i].y as u16);
                    let goal = h.access_tile(&self.map);
                    if let Some(path) = find_land_path(&self.map, start, goal, true) {
                        self.actors[i].path = path;
                    }
                }
                self.actors[i].task = ActorTask::ShopperReturnHome { house_id };
            }
            ActorTask::ShopperReturnHome { .. } => {
                self.actors[i].task = ActorTask::Idle;
                self.actors[i].idle_timer = 1.0;
            }
            _ => {}
        }
    }

    fn step_houses_and_economy(&mut self, dt: f32) {
        let mut tax_bonus = 1.0_f32 + self.chronicle.active_tax_bonus();
        for tech_id in &self.economy.researched_techs {
            if let Some(TechEffect::TaxBonus { multiplier }) =
                self.registry.techs.get(tech_id).map(|t| &t.effect)
            {
                tax_bonus *= *multiplier;
            }
        }

        // Upkeep drain across all active buildings
        let mut total_upkeep_per_min = 0.0_f32;
        for b in &self.buildings {
            if !b.paused && b.owner_culture_id.is_none() {
                if let Some(def) = self.registry.buildings.get(&b.def_id) {
                    total_upkeep_per_min += def.upkeep_per_min;
                }
            }
        }

        let mut total_tax_per_min = 0.0_f32;
        let built_def_ids: HashSet<String> = self
            .buildings
            .iter()
            .filter(|b| b.owner_culture_id.is_none())
            .map(|b| b.def_id.clone())
            .collect();
        let total_pop = self.economy.total_population;
        let growth = self.feast_growth();

        for idx in 0..self.buildings.len() {
            if self.buildings[idx].house.is_none() || self.buildings[idx].owner_culture_id.is_some() {
                continue;
            }
            let tier_id = self.buildings[idx]
                .house
                .as_ref()
                .unwrap()
                .tier_id
                .clone();
            let Some(tier) = self.registry.tiers.get(&tier_id).cloned() else {
                continue;
            };
            let res_count = self.buildings[idx].house.as_ref().unwrap().residents;
            // A household down with fever pays no taxes until it is well again.
            // A pleasant street, with ornaments in reach, pays a little more.
            if self.buildings[idx].fever <= 0.0 {
                let charm = 1.0 + crate::economy::BEAUTY_TAX_BONUS * self.buildings[idx].house.as_ref().unwrap().beauty;
                total_tax_per_min += tier.base_tax_per_pop_per_min * tax_bonus * res_count * charm;
            }

            // Consumption & market-stall purchasing
            let stalls_in_range = self.buildings[idx]
                .house
                .as_ref()
                .unwrap()
                .stalls_in_range
                .clone();
            let services_in_range = self.buildings[idx]
                .house
                .as_ref()
                .unwrap()
                .services_in_range
                .clone();
            let (bx, by) = self.buildings[idx].center();

            let mut avg_sat = 0.0_f32;
            let mut need_count = 0_usize;

            for need in &tier.needs {
                need_count += 1;
                let matches = self.registry.matching_resources(&need.resource_or_tag);
                // Check if house is in range of a stall selling a matching resource AND stockpile has it.
                // Pick whichever matching resource currently has the HIGHEST stockpile so Fish & Meat stay balanced!
                let available_res = matches
                    .iter()
                    .filter(|r| {
                        stalls_in_range.contains(&r.id)
                            && *self.stockpile.get(&r.id).unwrap_or(&0) > 0
                    })
                    .max_by_key(|r| *self.stockpile.get(&r.id).unwrap_or(&0))
                    .map(|r| r.id.clone());

                if let Some(res_id) = available_res {
                    let rate = (need.rate_per_10_pop_per_min / 10.0) * res_count * (dt / 60.0);
                    let acc = self
                        .consumption_accum
                        .entry(res_id.clone())
                        .or_insert(0.0);
                    *acc += rate;
                    if *acc >= 1.0 {
                        let units = acc.floor() as i32;
                        *acc -= units as f32;
                        let have = *self.stockpile.get(&res_id).unwrap_or(&0);
                        let bought = units.min(have);
                        if bought > 0 {
                            *self.stockpile.entry(res_id).or_insert(0) -= bought;
                            let gold_earned = (bought * need.stall_price_gold) as f32;
                            self.economy.gold += gold_earned;
                            self.economy.recent_stall_gold += gold_earned;
                            self.pending_events.push(SimEvent::FloatingText {
                                x: bx,
                                y: by,
                                text: format!("+{}g", gold_earned as i32),
                                color: [0.98, 0.84, 0.25],
                            });
                        }
                    }
                    let cur = self.buildings[idx]
                        .house
                        .as_mut()
                        .unwrap()
                        .need_satisfaction
                        .entry(need.resource_or_tag.clone())
                        .or_insert(0.5);
                    *cur = (*cur + dt * 0.25).min(1.0);
                    avg_sat += *cur;
                } else {
                    let cur = self.buildings[idx]
                        .house
                        .as_mut()
                        .unwrap()
                        .need_satisfaction
                        .entry(need.resource_or_tag.clone())
                        .or_insert(0.0);
                    *cur = (*cur - dt * 0.12).max(0.0);
                    avg_sat += *cur;
                }
            }

            let sat_ratio = if need_count > 0 {
                avg_sat / need_count as f32
            } else {
                1.0
            };

            // Grow or shrink residents smoothly
            let target_res = (tier.max_residents_per_house as f32) * (0.35 + 0.65 * sat_ratio);
            let house_mut = self.buildings[idx].house.as_mut().unwrap();
            if house_mut.residents < target_res {
                house_mut.residents = (house_mut.residents + dt * 0.45 * growth).min(target_res);
            } else if house_mut.residents > target_res + 0.5 {
                house_mut.residents = (house_mut.residents - dt * 0.2).max(2.0);
            }

            // Check upgrade readiness!
            let mut missing = Vec::new();
            if let Some(next_id) = &tier.next_tier_id {
                if total_pop < tier.min_island_pop_for_upgrade {
                    missing.push(format!("Population {}/{}", total_pop, tier.min_island_pop_for_upgrade));
                }
                for req_b in &tier.required_buildings {
                    if !built_def_ids.contains(req_b) {
                        let name = self
                            .registry
                            .buildings
                            .get(req_b)
                            .map(|b| b.name.as_str())
                            .unwrap_or(req_b);
                        missing.push(format!("Build {}", name));
                    }
                }
                for s in &tier.service_needs {
                    if s.required_for_upgrade && !services_in_range.contains(&s.service_tag) {
                        missing.push(format!("{} in reach", self.registry.service_label(&s.service_tag)));
                    }
                }
                for n in &tier.needs {
                    if n.required_for_upgrade {
                        let sat = *house_mut
                            .need_satisfaction
                            .get(&n.resource_or_tag)
                            .unwrap_or(&0.0);
                        if sat < 0.70 {
                            missing.push(self.registry.need_label(&n.resource_or_tag));
                        }
                    }
                }
                for (res, &amt) in &tier.upgrade_cost {
                    if *self.stockpile.get(res).unwrap_or(&0) < amt {
                        missing.push(format!("{} {}", amt, self.registry.need_label(res)));
                    }
                }

                if missing.is_empty() && house_mut.residents >= (tier.max_residents_per_house as f32 * 0.75) {
                    for (res, &amt) in &tier.upgrade_cost {
                        *self.stockpile.entry(res.clone()).or_insert(0) -= amt;
                    }
                    house_mut.tier_id = next_id.clone();
                    let next_name = self
                        .registry
                        .tiers
                        .get(next_id)
                        .map(|t| t.name.clone())
                        .unwrap_or_else(|| next_id.clone());
                    self.pending_events.push(SimEvent::FloatingText {
                        x: bx,
                        y: by,
                        text: format!("Upgraded to {}!", next_name),
                        color: [0.40, 0.95, 0.55],
                    });
                }
            }
            house_mut.missing_for_upgrade = missing;
        }

        // Apply tax & upkeep
        self.economy.tax_gold_per_min = total_tax_per_min;
        self.economy.upkeep_gold_per_min = total_upkeep_per_min;
        self.economy.gold += (total_tax_per_min - total_upkeep_per_min) * (dt / 60.0);

        self.economy.stall_window_timer += dt;
        if self.economy.stall_window_timer >= 10.0 {
            self.economy.stall_gold_per_min =
                self.economy.recent_stall_gold * (60.0 / self.economy.stall_window_timer);
            self.economy.recent_stall_gold = 0.0;
            self.economy.stall_window_timer = 0.0;
        }
        self.economy.net_gold_per_min =
            self.economy.tax_gold_per_min + self.economy.stall_gold_per_min
                - self.economy.upkeep_gold_per_min;
    }

    fn is_valid_unit_spot(&self, x: f32, y: f32, is_ship: bool, is_flying: bool) -> bool {
        if x < 0.6
            || y < 0.6
            || x > self.map.width as f32 - 0.6
            || y > self.map.height as f32 - 0.6
        {
            return false;
        }
        if is_flying {
            return true;
        }
        let tx = x.floor() as u16;
        let ty = y.floor() as u16;
        let tile = self.map.get(tx, ty);
        if is_ship {
            tile.terrain.is_water() && tile.building_id.is_none()
        } else {
            tile.terrain.is_walkable_land() && tile.building_id.is_none()
        }
    }

    /// Checks whether `(x, y)` is already claimed by another unit (standing there or marching there) or in `reserved`.
    fn is_spot_occupied(
        &self,
        x: f32,
        y: f32,
        is_ship: bool,
        is_flying: bool,
        exclude_uid: Option<u32>,
        reserved: &[(f32, f32)],
        min_sep: f32,
    ) -> bool {
        let min_sep2 = min_sep * min_sep;
        if reserved
            .iter()
            .any(|&(rx, ry)| (rx - x).powi(2) + (ry - y).powi(2) < min_sep2)
        {
            return true;
        }
        for u in &self.units {
            if u.hp <= 0
                || Some(u.id) == exclude_uid
                || u.is_ship != is_ship
                || u.is_flying != is_flying
            {
                continue;
            }
            let (ux, uy) = match u.order {
                UnitOrder::MoveTo { x: mx, y: my } => (mx, my),
                _ => (u.x, u.y),
            };
            if (ux - x).powi(2) + (uy - y).powi(2) < min_sep2 {
                return true;
            }
        }
        false
    }

    /// Finds the nearest free, neat grid formation slot around `(anchor_x, anchor_y)` for a unit.
    fn find_free_formation_slot(
        &self,
        anchor_x: f32,
        anchor_y: f32,
        is_ship: bool,
        is_flying: bool,
        exclude_uid: Option<u32>,
        reserved: &[(f32, f32)],
    ) -> (f32, f32) {
        let spacing = if is_ship {
            1.35
        } else if is_flying {
            1.20
        } else {
            0.78
        };
        let min_sep = if is_ship {
            1.05
        } else if is_flying {
            0.95
        } else {
            0.60
        };

        // Ordered expanding grid ranks & files around the anchor point so units stand in neat rows
        let mut grid_pts: Vec<(i32, i32)> = Vec::with_capacity(169);
        for gy in -6..=6_i32 {
            for gx in -6..=6_i32 {
                grid_pts.push((gx, gy));
            }
        }
        grid_pts.sort_by_key(|&(gx, gy)| {
            let ring = gx.abs().max(gy.abs());
            (ring, gy.abs(), gx.abs(), gy, gx)
        });

        for (gx, gy) in grid_pts {
            let cx = (anchor_x + gx as f32 * spacing).clamp(0.6, self.map.width as f32 - 0.6);
            let cy = (anchor_y + gy as f32 * spacing).clamp(0.6, self.map.height as f32 - 0.6);
            if !self.is_valid_unit_spot(cx, cy, is_ship, is_flying) {
                continue;
            }
            if !self.is_spot_occupied(cx, cy, is_ship, is_flying, exclude_uid, reserved, min_sep) {
                return (cx, cy);
            }
        }
        (
            anchor_x.clamp(0.6, self.map.width as f32 - 0.6),
            anchor_y.clamp(0.6, self.map.height as f32 - 0.6),
        )
    }

    fn route_unit_to_slot(&mut self, unit_id: u32, dest_x: f32, dest_y: f32) -> bool {
        let Some((sx, sy, is_ship, is_flying)) = self
            .units
            .iter()
            .find(|u| u.id == unit_id && u.faction == UnitFaction::Player)
            .map(|u| {
                (
                    u.x.clamp(0.0, (self.map.width - 1) as f32) as u16,
                    u.y.clamp(0.0, (self.map.height - 1) as f32) as u16,
                    u.is_ship,
                    u.is_flying,
                )
            })
        else {
            return false;
        };
        let tx = dest_x.clamp(0.0, (self.map.width - 1) as f32) as u16;
        let ty = dest_y.clamp(0.0, (self.map.height - 1) as f32) as u16;

        if is_flying {
            if let Some(u) = self.units.iter_mut().find(|u| u.id == unit_id) {
                u.path.clear();
                u.order = UnitOrder::MoveTo {
                    x: dest_x.clamp(0.5, self.map.width as f32 - 0.5),
                    y: dest_y.clamp(0.5, self.map.height as f32 - 0.5),
                };
            }
            return true;
        }
        if is_ship {
            if let Some(path) = find_water_path(&self.map, (sx, sy), (tx, ty)) {
                if let Some(u) = self.units.iter_mut().find(|u| u.id == unit_id) {
                    u.path = path;
                    u.order = UnitOrder::MoveTo {
                        x: dest_x,
                        y: dest_y,
                    };
                }
                return true;
            }
            return false;
        }
        if let Some(path) = find_land_path(&self.map, (sx, sy), (tx, ty), false) {
            if let Some(u) = self.units.iter_mut().find(|u| u.id == unit_id) {
                u.path = path;
                u.order = UnitOrder::MoveTo {
                    x: dest_x,
                    y: dest_y,
                };
            }
            return true;
        }
        false
    }

    fn command_units_move_in_formation(
        &mut self,
        unit_ids: &[u32],
        x: f32,
        y: f32,
        formation: FormationKind,
    ) {
        let anchor_x = x.clamp(0.6, self.map.width as f32 - 0.6);
        let anchor_y = y.clamp(0.6, self.map.height as f32 - 0.6);
        let tx = anchor_x.floor() as u16;
        let ty = anchor_y.floor() as u16;
        let target_terrain = self.map.get(tx, ty).terrain;

        // Partition selected units by domain (land, ship, air) so each group gets tailored spacing
        // and melee troops form the front rank ahead of ranged/support units.
        let mut land_ids: Vec<(u8, u32)> = Vec::new();
        let mut ship_ids: Vec<u32> = Vec::new();
        let mut air_ids: Vec<u32> = Vec::new();
        for &uid in unit_ids {
            if let Some(u) = self
                .units
                .iter()
                .find(|u| u.id == uid && u.faction == UnitFaction::Player && u.hp > 0)
            {
                if u.is_flying {
                    air_ids.push(u.id);
                } else if u.is_ship {
                    ship_ids.push(u.id);
                } else {
                    let rank_prio = if u.attack_damage >= 8 && u.attack_range <= 2.2 {
                        0 // Frontline melee (Militiamen)
                    } else if u.attack_damage > 0 && u.attack_range <= 2.5 {
                        1 // Scouts
                    } else if u.attack_damage > 0 {
                        2 // Ranged (Crossbowmen)
                    } else {
                        3 // Villagers / Support
                    };
                    land_ids.push((rank_prio, u.id));
                }
            }
        }
        land_ids.sort_by_key(|&(prio, uid)| (prio, uid));
        ship_ids.sort();
        air_ids.sort();

        let mut blocked_land = false;
        let mut blocked_ship = false;

        // 1. Land squad formation
        if !land_ids.is_empty() {
            if !target_terrain.is_walkable_land() {
                blocked_land = true;
            } else {
                let offsets = formation.compute_offsets(land_ids.len(), 0.78);
                let mut reserved: Vec<(f32, f32)> = Vec::new();
                for ((_, uid), (dx, dy)) in land_ids.into_iter().zip(offsets.into_iter()) {
                    let cand_x = (anchor_x + dx).clamp(0.6, self.map.width as f32 - 0.6);
                    let cand_y = (anchor_y + dy).clamp(0.6, self.map.height as f32 - 0.6);
                    let (fx, fy) = if self.is_valid_unit_spot(cand_x, cand_y, false, false)
                        && !reserved
                            .iter()
                            .any(|&(rx, ry)| (rx - cand_x).powi(2) + (ry - cand_y).powi(2) < 0.36)
                    {
                        (cand_x, cand_y)
                    } else {
                        self.find_free_formation_slot(
                            anchor_x,
                            anchor_y,
                            false,
                            false,
                            Some(uid),
                            &reserved,
                        )
                    };
                    if self.route_unit_to_slot(uid, fx, fy) {
                        reserved.push((fx, fy));
                    } else if self.route_unit_to_slot(uid, tx as f32 + 0.5, ty as f32 + 0.5) {
                        reserved.push((tx as f32 + 0.5, ty as f32 + 0.5));
                    } else {
                        blocked_land = true;
                    }
                }
            }
        }

        // 2. Naval fleet formation
        if !ship_ids.is_empty() {
            if !target_terrain.is_water() {
                blocked_ship = true;
            } else {
                let offsets = formation.compute_offsets(ship_ids.len(), 1.35);
                let mut reserved: Vec<(f32, f32)> = Vec::new();
                for (uid, (dx, dy)) in ship_ids.into_iter().zip(offsets.into_iter()) {
                    let cand_x = (anchor_x + dx).clamp(0.6, self.map.width as f32 - 0.6);
                    let cand_y = (anchor_y + dy).clamp(0.6, self.map.height as f32 - 0.6);
                    let (fx, fy) = if self.is_valid_unit_spot(cand_x, cand_y, true, false) {
                        (cand_x, cand_y)
                    } else {
                        self.find_free_formation_slot(
                            anchor_x,
                            anchor_y,
                            true,
                            false,
                            Some(uid),
                            &reserved,
                        )
                    };
                    if self.route_unit_to_slot(uid, fx, fy) {
                        reserved.push((fx, fy));
                    } else if self.route_unit_to_slot(uid, tx as f32 + 0.5, ty as f32 + 0.5) {
                        reserved.push((tx as f32 + 0.5, ty as f32 + 0.5));
                    } else {
                        blocked_ship = true;
                    }
                }
            }
        }

        // 3. Air wing formation
        if !air_ids.is_empty() {
            let offsets = formation.compute_offsets(air_ids.len(), 1.20);
            for (uid, (dx, dy)) in air_ids.into_iter().zip(offsets.into_iter()) {
                let fx = (anchor_x + dx).clamp(0.6, self.map.width as f32 - 0.6);
                let fy = (anchor_y + dy).clamp(0.6, self.map.height as f32 - 0.6);
                self.route_unit_to_slot(uid, fx, fy);
            }
        }

        if blocked_land {
            self.pending_events.push(SimEvent::BannerNotice {
                text: "Land units cannot cross open water or mountains — route around terrain or use a Ship!".into(),
            });
        } else if blocked_ship {
            self.pending_events.push(SimEvent::BannerNotice {
                text: "Ships can only sail across open water!".into(),
            });
        }
    }

    fn step_training_and_research(&mut self, dt: f32, research_bonus: f32) {
        let mut spawns: Vec<(String, f32, f32, Option<(f32, f32)>)> = Vec::new();
        for b in &mut self.buildings {
            if let Some((prof_id, rem)) = b.train_queue.first_mut() {
                *rem -= dt;
                if *rem <= 0.0 {
                    let pid = prof_id.clone();
                    let role = self
                        .registry
                        .professions
                        .get(&pid)
                        .map(|p| p.role);
                    let rally = b.rally_point;
                    if role == Some(ProfessionRole::Ship) {
                        let (wx, wy) = self.map.find_water_near(b.tile_x, b.tile_y);
                        spawns.push((pid, wx as f32 + 0.5, wy as f32 + 0.5, rally));
                    } else if role == Some(ProfessionRole::Aircraft) {
                        let (cx, cy) = b.center();
                        spawns.push((pid, cx, cy, rally));
                    } else {
                        let (ex, ey) = b.access_tile(&self.map);
                        spawns.push((pid, ex as f32 + 0.5, ey as f32 + 0.5, rally));
                    }
                    b.train_queue.remove(0);
                }
            }
        }
        let mut reserved_slots: Vec<(f32, f32)> = Vec::new();
        for (pid, x, y, rally_point) in spawns {
            if let Some(uid) = self.spawn_unit(&pid, UnitFaction::Player, x, y) {
                let (is_ship, is_flying, display_name) = self
                    .units
                    .iter()
                    .find(|u| u.id == uid)
                    .map(|u| (u.is_ship, u.is_flying, u.name.clone()))
                    .unwrap_or((false, false, pid.clone()));

                // Pick a free, neat formation slot at the building's Meeting Point (or outside the exit)
                // so newly trained units never stack on top of or block one another.
                let (anchor_x, anchor_y) = rally_point.unwrap_or((x, y));
                let (slot_x, slot_y) = self.find_free_formation_slot(
                    anchor_x,
                    anchor_y,
                    is_ship,
                    is_flying,
                    Some(uid),
                    &reserved_slots,
                );
                reserved_slots.push((slot_x, slot_y));

                if rally_point.is_some() || (slot_x - x).hypot(slot_y - y) > 0.12 {
                    let _ = self.route_unit_to_slot(uid, slot_x, slot_y);
                }

                self.pending_events.push(SimEvent::FloatingText {
                    x,
                    y,
                    text: format!("{} ready!", display_name),
                    color: [0.45, 0.78, 0.98],
                });
            }
        }

        if let Some(mut res) = self.economy.active_research.take() {
            res.progress_seconds += dt * (1.0 + research_bonus);
            if res.progress_seconds >= res.total_seconds {
                self.economy.researched_techs.insert(res.tech_id.clone());
                let name = self
                    .registry
                    .techs
                    .get(&res.tech_id)
                    .map(|t| t.name.clone())
                    .unwrap_or(res.tech_id);
                self.pending_events.push(SimEvent::BannerNotice {
                    text: format!("Research complete: {}!", name),
                });
            } else {
                self.economy.active_research = Some(res);
            }
        }
    }

    fn step_units_and_combat(&mut self, dt: f32) {
        // Snapshot positions for targeting
        let snapshot: Vec<(u32, UnitFaction, f32, f32, i32)> = self
            .units
            .iter()
            .filter(|u| u.hp > 0)
            .map(|u| (u.id, u.faction, u.x, u.y, u.hp))
            .collect();

        let war = self.hostile_culture_ids();
        // Soldiers on foot cannot reach a ship at sea, so they never pick one as a target.
        let ship_ids: HashSet<u32> = self.units.iter().filter(|u| u.is_ship).map(|u| u.id).collect();
        // Culture id -> (island, Contor tile) for garrison decisions
        let culture_seats: HashMap<u32, (u16, (u16, u16))> = self
            .cultures
            .iter()
            .filter(|c| !c.defeated)
            .map(|c| (c.id, (c.island_id, c.hub_tile)))
            .collect();
        // (building id, damage, attacker)
        let mut building_hits: Vec<(u32, i32, UnitFaction)> = Vec::new();

        let len = self.units.len();
        for i in 0..len {
            if self.units[i].hp <= 0 {
                continue;
            }
            self.units[i].cooldown_timer = (self.units[i].cooldown_timer - dt).max(0.0);

            if self.units[i].faction == UnitFaction::Player {
                let rad = if self.units[i].is_flying { 12.5 } else { 7.5 };
                self.map.reveal_radius(self.units[i].x, self.units[i].y, rad);
            }

            let order = self.units[i].order.clone();
            match order {
                UnitOrder::Idle => {
                    let ux = self.units[i].x;
                    let uy = self.units[i].y;
                    let my_fac = self.units[i].faction;
                    let on_foot = !self.units[i].is_ship && !self.units[i].is_flying;
                    // Auto-acquire nearby enemies for soldiers / raiders / armed ships
                    let is_combat =
                        self.units[i].attack_damage >= 8 || my_fac == UnitFaction::Raider;
                    let mut engaged = false;
                    if is_combat {
                        let aggro_r2 = 7.0_f32.powi(2);
                        if let Some((tid, _, _, _, _)) = snapshot
                            .iter()
                            .filter(|(id, fac, tx, ty, hp)| {
                                *hp > 0
                                    && Self::factions_hostile(my_fac, *fac, &war)
                                    && (*tx - ux).powi(2) + (*ty - uy).powi(2) <= aggro_r2
                                    && !(on_foot && ship_ids.contains(id))
                            })
                            .min_by(|a, b| {
                                let da = (a.2 - ux).powi(2) + (a.3 - uy).powi(2);
                                let db = (b.2 - ux).powi(2) + (b.3 - uy).powi(2);
                                da.partial_cmp(&db).unwrap()
                            })
                        {
                            self.units[i].order = UnitOrder::AttackTarget {
                                target_unit_id: *tid,
                            };
                            engaged = true;
                        }
                    }

                    // Raiders (Skirmish only) and wartime garrisons then go for enemy buildings.
                    // The player's idle soldiers only answer enemy towers that can fire on them.
                    if !engaged && is_combat && on_foot {
                        let towers_only = my_fac == UnitFaction::Player;
                        let seek: Option<(f32, Option<u16>)> = match my_fac {
                            UnitFaction::Raider if !self.peaceful_mode => Some((12.0, None)),
                            UnitFaction::Culture(cid) if war.contains(&cid) => {
                                culture_seats.get(&cid).map(|(isl, _)| (18.0, Some(*isl)))
                            }
                            UnitFaction::Player if !war.is_empty() => Some((8.5, None)),
                            _ => None,
                        };
                        if let Some((radius, island)) = seek {
                            let target = self
                                .buildings
                                .iter()
                                .filter(|b| {
                                    Self::factions_hostile(my_fac, Self::building_faction(b), &war)
                                        && island.map_or(true, |isl| b.island_id == isl)
                                        && (!towers_only
                                            || self.registry.buildings.get(&b.def_id).is_some_and(
                                                |d| d.behavior_id.as_deref() == Some("watchtower_defense"),
                                            ))
                                })
                                .map(|b| (b.id, b.distance_to_footprint(ux, uy)))
                                .filter(|(_, d)| *d <= radius)
                                .min_by(|a, b| a.1.partial_cmp(&b.1).unwrap())
                                .map(|(id, _)| id);
                            if let Some(building_id) = target {
                                self.units[i].path.clear();
                                self.units[i].order = UnitOrder::AttackBuilding { building_id };
                                engaged = true;
                            }
                        }
                    }

                    // Garrison troops with nothing to fight drift back to their Contor.
                    if !engaged && on_foot {
                        if let UnitFaction::Culture(cid) = my_fac {
                            if let Some((_, (hx, hy))) = culture_seats.get(&cid).copied() {
                                let far = (ux - hx as f32).powi(2) + (uy - hy as f32).powi(2)
                                    > 7.0_f32.powi(2);
                                if far {
                                    if let Some((gx, gy)) = self.find_nearest_walkable_land(hx, hy) {
                                        let sx = ux.clamp(0.0, (self.map.width - 1) as f32) as u16;
                                        let sy = uy.clamp(0.0, (self.map.height - 1) as f32) as u16;
                                        if let Some(path) =
                                            find_land_path(&self.map, (sx, sy), (gx, gy), false)
                                        {
                                            self.units[i].path = path;
                                            self.units[i].order = UnitOrder::MoveTo {
                                                x: gx as f32 + 0.5,
                                                y: gy as f32 + 0.5,
                                            };
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                UnitOrder::MoveTo { x, y } => {
                    if self.move_unit_along_path(i, dt, x, y) {
                        self.units[i].order = UnitOrder::Idle;
                    }
                }
                UnitOrder::GatherTile {
                    tile_x,
                    tile_y,
                    mut timer,
                    returning,
                    carried_resource,
                    carried_amount,
                } => {
                    if !returning {
                        let gx = tile_x as f32 + 0.5;
                        let gy = tile_y as f32 + 0.5;
                        // Villagers work from the edge of the tile, not from inside the trees or rocks.
                        let near = (self.units[i].x - gx).powi(2) + (self.units[i].y - gy).powi(2)
                            <= 0.52_f32.powi(2);
                        if near {
                            self.units[i].path.clear();
                        }
                        if near || self.move_unit_along_path(i, dt, gx, gy) {
                            timer += dt;
                            if timer >= 2.2 {
                                let is_coastal = self.map.is_coastal_land(tile_x, tile_y);
                                let tile = self.map.get_mut(tile_x, tile_y);
                                let res = match tile.terrain {
                                    TerrainKind::Forest => Some("wood"),
                                    TerrainKind::StoneDeposit => Some("stone"),
                                    TerrainKind::IronDeposit => Some("iron_ore"),
                                    TerrainKind::SaltDeposit => Some("brine"),
                                    _ if is_coastal => Some("fish"),
                                    _ => None,
                                };
                                if let Some(r) = res {
                                    if tile.terrain == TerrainKind::Forest
                                        && tile.resource_remaining > 0
                                    {
                                        tile.resource_remaining -= 15;
                                        if tile.resource_remaining <= 0 {
                                            tile.terrain = TerrainKind::Grass;
                                            tile.tree_regrow_timer = 45.0;
                                        }
                                    }
                                    // Return to nearest Warehouse/Marketplace
                                    let ux = self.units[i].x;
                                    let uy = self.units[i].y;
                                    if let Some(hub) = self
                                        .buildings
                                        .iter()
                                        .filter(|b| {
                                            b.def_id == "warehouse" || b.def_id == "marketplace"
                                        })
                                        .min_by(|a, b| {
                                            let (ax, ay) = a.center();
                                            let (bx, by) = b.center();
                                            ((ax - ux).powi(2) + (ay - uy).powi(2))
                                                .partial_cmp(
                                                    &((bx - ux).powi(2) + (by - uy).powi(2)),
                                                )
                                                .unwrap()
                                        })
                                    {
                                        let goal = hub.access_tile(&self.map);
                                        self.units[i].path = find_land_path(
                                            &self.map,
                                            (ux as u16, uy as u16),
                                            goal,
                                            true,
                                        )
                                        .unwrap_or_default();
                                    }
                                    self.units[i].order = UnitOrder::GatherTile {
                                        tile_x,
                                        tile_y,
                                        timer: 0.0,
                                        returning: true,
                                        carried_resource: Some(r.to_string()),
                                        carried_amount: 3,
                                    };
                                } else {
                                    self.units[i].order = UnitOrder::Idle;
                                }
                            } else {
                                self.units[i].order = UnitOrder::GatherTile {
                                    tile_x,
                                    tile_y,
                                    timer,
                                    returning: false,
                                    carried_resource,
                                    carried_amount,
                                };
                            }
                        }
                    } else {
                        let ux = self.units[i].x;
                        let uy = self.units[i].y;
                        let (hx, hy) = self
                            .buildings
                            .iter()
                            .find(|b| b.def_id == "warehouse" || b.def_id == "marketplace")
                            .map(|b| b.center())
                            .unwrap_or((ux, uy));
                        if self.move_unit_along_path(i, dt, hx, hy) {
                            if let Some(res) = carried_resource {
                                *self.stockpile.entry(res.clone()).or_insert(0) += carried_amount;
                                self.pending_events.push(SimEvent::FloatingText {
                                    x: ux,
                                    y: uy,
                                    text: format!("+{} {}", carried_amount, res),
                                    color: [0.45, 0.90, 0.65],
                                });
                            }
                            let sx = self.units[i].x as u16;
                            let sy = self.units[i].y as u16;
                            self.units[i].path =
                                find_land_path(&self.map, (sx, sy), (tile_x, tile_y), false)
                                    .unwrap_or_default();
                            self.units[i].order = UnitOrder::GatherTile {
                                tile_x,
                                tile_y,
                                timer: 0.0,
                                returning: false,
                                carried_resource: None,
                                carried_amount: 0,
                            };
                        }
                    }
                }
                UnitOrder::FishAt {
                    x,
                    y,
                    mut timer,
                    returning,
                    caught,
                } => {
                    if !returning {
                        if self.move_unit_along_path(i, dt, x, y) {
                            let tx = x.clamp(0.0, (self.map.width - 1) as f32) as u16;
                            let ty = y.clamp(0.0, (self.map.height - 1) as f32) as u16;
                            let rate = if self.map.get(tx, ty).has_fish_shoal {
                                1.9
                            } else {
                                1.0
                            };
                            timer += dt * rate;
                            if timer >= 3.2 {
                                let cap = self
                                    .registry
                                    .professions
                                    .get(&self.units[i].profession_id)
                                    .map(|p| p.carry_capacity.max(1))
                                    .unwrap_or(6);
                                let ux = self.units[i].x;
                                let uy = self.units[i].y;
                                let drop_water = self
                                    .buildings
                                    .iter()
                                    .filter(|b| {
                                        b.owner_culture_id.is_none()
                                            && (b.def_id == "harbor" || b.def_id == "warehouse")
                                    })
                                    .min_by(|a, b| {
                                        let (ax, ay) = a.center();
                                        let (bx, by) = b.center();
                                        ((ax - ux).powi(2) + (ay - uy).powi(2))
                                            .partial_cmp(&((bx - ux).powi(2) + (by - uy).powi(2)))
                                            .unwrap()
                                    })
                                    .map(|b| self.map.find_water_near(b.tile_x, b.tile_y));
                                if let Some((wx, wy)) = drop_water {
                                    self.units[i].path = find_water_path(
                                        &self.map,
                                        (ux as u16, uy as u16),
                                        (wx, wy),
                                    )
                                    .unwrap_or_default();
                                }
                                self.units[i].ship_cargo = Some(("fish".into(), cap));
                                self.units[i].order = UnitOrder::FishAt {
                                    x,
                                    y,
                                    timer: 0.0,
                                    returning: true,
                                    caught: cap,
                                };
                            } else {
                                self.units[i].order = UnitOrder::FishAt {
                                    x,
                                    y,
                                    timer,
                                    returning: false,
                                    caught,
                                };
                            }
                        }
                    } else {
                        let ux = self.units[i].x;
                        let uy = self.units[i].y;
                        let (wx, wy) = self
                            .buildings
                            .iter()
                            .filter(|b| {
                                b.owner_culture_id.is_none()
                                    && (b.def_id == "harbor" || b.def_id == "warehouse")
                            })
                            .min_by(|a, b| {
                                let (ax, ay) = a.center();
                                let (bx, by) = b.center();
                                ((ax - ux).powi(2) + (ay - uy).powi(2))
                                    .partial_cmp(&((bx - ux).powi(2) + (by - uy).powi(2)))
                                    .unwrap()
                            })
                            .map(|b| self.map.find_water_near(b.tile_x, b.tile_y))
                            .unwrap_or((ux as u16, uy as u16));
                        if self.move_unit_along_path(i, dt, wx as f32 + 0.5, wy as f32 + 0.5) {
                            if caught > 0 {
                                *self.stockpile.entry("fish".into()).or_insert(0) += caught;
                                self.pending_events.push(SimEvent::FloatingText {
                                    x: ux,
                                    y: uy,
                                    text: format!("+{} Fish", caught),
                                    color: [0.38, 0.80, 0.96],
                                });
                            }
                            self.units[i].ship_cargo = None;
                            let tx = x.clamp(0.0, (self.map.width - 1) as f32) as u16;
                            let ty = y.clamp(0.0, (self.map.height - 1) as f32) as u16;
                            self.units[i].path =
                                find_water_path(&self.map, (ux as u16, uy as u16), (tx, ty))
                                    .unwrap_or_default();
                            self.units[i].order = UnitOrder::FishAt {
                                x,
                                y,
                                timer: 0.0,
                                returning: false,
                                caught: 0,
                            };
                        }
                    }
                }
                UnitOrder::BoardShip { ship_id } => {
                    let ship_pos = snapshot
                        .iter()
                        .find(|(id, _, _, _, hp)| *id == ship_id && *hp > 0)
                        .map(|(_, _, sx, sy, _)| (*sx, *sy));
                    if let Some((sx, sy)) = ship_pos {
                        let d2 = (self.units[i].x - sx).powi(2) + (self.units[i].y - sy).powi(2);
                        if d2 <= 3.0 * 3.0 || self.move_unit_along_path(i, dt, sx, sy) {
                            let unit_copy = self.units[i].clone();
                            let boarded = if let Some(ship) =
                                self.units.iter_mut().find(|u| u.id == ship_id && u.hp > 0)
                            {
                                if ship.embarked_units.len() < ship.transport_capacity as usize {
                                    let mut passenger = unit_copy;
                                    passenger.order = UnitOrder::Idle;
                                    passenger.path.clear();
                                    ship.embarked_units.push(passenger);
                                    true
                                } else {
                                    false
                                }
                            } else {
                                false
                            };
                            if boarded {
                                self.units[i].hp = 0; // Remove from land; lives inside ship.embarked_units!
                                self.pending_events.push(SimEvent::FloatingText {
                                    x: sx,
                                    y: sy,
                                    text: "Embarked!".into(),
                                    color: [0.45, 0.85, 0.98],
                                });
                            } else {
                                self.units[i].order = UnitOrder::Idle;
                            }
                        }
                    } else {
                        self.units[i].order = UnitOrder::Idle;
                    }
                }
                UnitOrder::DisembarkAt { land_x, land_y } => {
                    let gx = land_x as f32 + 0.5;
                    let gy = land_y as f32 + 0.5;
                    let d2 = (self.units[i].x - gx).powi(2) + (self.units[i].y - gy).powi(2);
                    if d2 <= 2.6 * 2.6 || self.move_unit_along_path(i, dt, gx, gy) {
                        let passengers = std::mem::take(&mut self.units[i].embarked_units);
                        let count = passengers.len();
                        for (idx_p, mut p) in passengers.into_iter().enumerate() {
                            p.x = gx + ((idx_p % 2) as f32 - 0.5) * 0.25;
                            p.y = gy + ((idx_p / 2) as f32 - 0.5) * 0.25;
                            p.order = UnitOrder::Idle;
                            p.path.clear();
                            self.units.push(p);
                        }
                        self.units[i].order = UnitOrder::Idle;
                        if count > 0 {
                            self.pending_events.push(SimEvent::FloatingText {
                                x: gx,
                                y: gy,
                                text: format!("Disembarked {} troops!", count),
                                color: [0.45, 0.95, 0.55],
                            });
                        }
                    }
                }
                UnitOrder::AttackTarget { target_unit_id } => {
                    let my_fac = self.units[i].faction;
                    let target_pos = snapshot
                        .iter()
                        .find(|(id, fac, _, _, hp)| {
                            *id == target_unit_id
                                && *hp > 0
                                && Self::factions_hostile(my_fac, *fac, &war)
                        })
                        .map(|(_, fac, tx, ty, _)| (*tx, *ty, *fac));
                    if let Some((tx, ty, target_fac)) = target_pos {
                        let dx = tx - self.units[i].x;
                        let dy = ty - self.units[i].y;
                        let dist = (dx * dx + dy * dy).sqrt();
                        if dist <= self.units[i].attack_range {
                            if self.units[i].cooldown_timer <= 0.0 {
                                self.units[i].cooldown_timer = self.units[i].attack_cooldown;
                                let dmg = self.units[i].attack_damage;
                                let fx = self.units[i].x;
                                let fy = self.units[i].y;
                                if let Some(t) =
                                    self.units.iter_mut().find(|u| u.id == target_unit_id)
                                {
                                    t.hp -= dmg;
                                    self.pending_events.push(SimEvent::Projectile {
                                        from_x: fx,
                                        from_y: fy,
                                        to_x: t.x,
                                        to_y: t.y,
                                        color: [0.95, 0.35, 0.25],
                                    });
                                }
                                if my_fac == UnitFaction::Player || target_fac == UnitFaction::Player
                                {
                                    self.combat_heat = 10.0;
                                }
                            }
                        } else {
                            let step = self.units[i].speed * dt;
                            let nx = self.units[i].x + (dx / dist) * step;
                            let ny = self.units[i].y + (dy / dist) * step;
                            let tx = nx.clamp(0.0, (self.map.width - 1) as f32) as u16;
                            let ty = ny.clamp(0.0, (self.map.height - 1) as f32) as u16;
                            let tile = self.map.get(tx, ty);
                            let ok = if self.units[i].is_flying {
                                true
                            } else if self.units[i].is_ship {
                                tile.terrain.is_water()
                            } else {
                                tile.terrain.is_walkable_land()
                            };
                            if ok {
                                self.units[i].x = nx;
                                self.units[i].y = ny;
                            } else {
                                self.units[i].order = UnitOrder::Idle;
                            }
                        }
                    } else {
                        self.units[i].order = UnitOrder::Idle;
                    }
                }
                UnitOrder::AttackBuilding { building_id } => {
                    let my_fac = self.units[i].faction;
                    let ux = self.units[i].x;
                    let uy = self.units[i].y;
                    let target = self
                        .buildings
                        .iter()
                        .find(|b| b.id == building_id)
                        .map(|b| (Self::building_faction(b), b.distance_to_footprint(ux, uy), b.center()));
                    let Some((b_fac, dist, (bcx, bcy))) = target else {
                        self.units[i].path.clear();
                        self.units[i].order = UnitOrder::Idle;
                        continue;
                    };
                    if !Self::factions_hostile(my_fac, b_fac, &war) {
                        self.units[i].path.clear();
                        self.units[i].order = UnitOrder::Idle;
                        continue;
                    }

                    // Garrisons and raiders drop the siege to answer soldiers who come close.
                    if my_fac != UnitFaction::Player {
                        let near = snapshot
                            .iter()
                            .filter(|(_, fac, tx, ty, hp)| {
                                *hp > 0
                                    && Self::factions_hostile(my_fac, *fac, &war)
                                    && (*tx - ux).powi(2) + (*ty - uy).powi(2) <= 4.5_f32.powi(2)
                            })
                            .map(|(id, _, _, _, _)| *id)
                            .next();
                        if let Some(tid) = near {
                            self.units[i].path.clear();
                            self.units[i].order = UnitOrder::AttackTarget { target_unit_id: tid };
                            continue;
                        }
                    }

                    let reach = self.units[i].attack_range.max(1.0) + 0.15;
                    if dist <= reach {
                        self.units[i].path.clear();
                        if self.units[i].cooldown_timer <= 0.0 {
                            self.units[i].cooldown_timer = self.units[i].attack_cooldown;
                            let mult = self
                                .registry
                                .professions
                                .get(&self.units[i].profession_id)
                                .map_or(1.0, |p| p.building_damage_mult);
                            let dmg = ((self.units[i].attack_damage as f32) * mult)
                                .round()
                                .max(1.0) as i32;
                            building_hits.push((building_id, dmg, my_fac));
                            self.pending_events.push(SimEvent::Projectile {
                                from_x: ux,
                                from_y: uy,
                                to_x: bcx,
                                to_y: bcy,
                                color: [0.98, 0.55, 0.22],
                            });
                        }
                    } else {
                        let flying = self.units[i].is_flying;
                        if !flying && self.units[i].path.is_empty() {
                            let planned = self.plan_approach_to_building(i, building_id);
                            let pointless = planned
                                && self.units[i].path.len() == 1
                                && self.units[i].path.first().is_some_and(|(px, py)| {
                                    (px - ux).powi(2) + (py - uy).powi(2) < 0.09
                                });
                            if !planned || pointless {
                                self.units[i].path.clear();
                                self.units[i].order = UnitOrder::Idle;
                                if my_fac == UnitFaction::Player {
                                    self.pending_events.push(SimEvent::FloatingText {
                                        x: ux,
                                        y: uy,
                                        text: "No way to reach that building".into(),
                                        color: [0.95, 0.70, 0.35],
                                    });
                                }
                                continue;
                            }
                        }
                        let (fx, fy) = if flying {
                            (bcx, bcy)
                        } else {
                            self.units[i].path.last().copied().unwrap_or((ux, uy))
                        };
                        self.move_unit_along_path(i, dt, fx, fy);
                    }
                }
                UnitOrder::Patrol {
                    ax,
                    ay,
                    bx,
                    by,
                    to_b,
                } => {
                    let (gx, gy) = if to_b { (bx, by) } else { (ax, ay) };
                    if self.move_unit_along_path(i, dt, gx, gy) {
                        self.units[i].order = UnitOrder::Patrol {
                            ax,
                            ay,
                            bx,
                            by,
                            to_b: !to_b,
                        };
                    }
                }
            }
        }

        self.apply_building_hits(building_hits);
        self.units.retain(|u| u.hp > 0);
        self.separate_overlapping_idle_units(dt);
    }

    /// Cultures the player is actively fighting: at war, not yet surrendered, not annexed.
    pub fn hostile_culture_ids(&self) -> HashSet<u32> {
        self.cultures
            .iter()
            .filter(|c| c.relation == DiplomaticRelation::War && !c.capitulated && !c.defeated)
            .map(|c| c.id)
            .collect()
    }

    fn factions_hostile(a: UnitFaction, b: UnitFaction, war: &HashSet<u32>) -> bool {
        match (a, b) {
            (UnitFaction::Player, UnitFaction::Raider)
            | (UnitFaction::Raider, UnitFaction::Player) => true,
            (UnitFaction::Player, UnitFaction::Culture(cid))
            | (UnitFaction::Culture(cid), UnitFaction::Player) => war.contains(&cid),
            _ => false,
        }
    }

    fn building_faction(b: &BuildingEntity) -> UnitFaction {
        match b.owner_culture_id {
            Some(cid) => UnitFaction::Culture(cid),
            None => UnitFaction::Player,
        }
    }

    /// True when the player's units may attack this building (its owner is at war with the player).
    pub fn is_building_hostile_to_player(&self, b: &BuildingEntity) -> bool {
        match b.owner_culture_id {
            Some(cid) => self.hostile_culture_ids().contains(&cid),
            None => false,
        }
    }

    /// Routes unit `i` to a spot from which it can strike the building; false if none is reachable.
    fn plan_approach_to_building(&mut self, i: usize, building_id: u32) -> bool {
        let Some(bi) = self.buildings.iter().position(|b| b.id == building_id) else {
            return false;
        };
        let ux = self.units[i].x;
        let uy = self.units[i].y;
        let sx = ux.clamp(0.0, (self.map.width - 1) as f32) as u16;
        let sy = uy.clamp(0.0, (self.map.height - 1) as f32) as u16;

        let path = if self.units[i].is_ship {
            // Anchor on the nearest water tile from which the guns still reach the walls.
            let reach = (self.units[i].attack_range - 0.4).max(0.6);
            let pad = reach.ceil() as i32 + 1;
            let b = &self.buildings[bi];
            let mut best: Option<(f32, u16, u16)> = None;
            for ty in (b.tile_y as i32 - pad)..=(b.tile_y as i32 + b.height as i32 + pad) {
                for tx in (b.tile_x as i32 - pad)..=(b.tile_x as i32 + b.width as i32 + pad) {
                    if !self.map.in_bounds(tx, ty) {
                        continue;
                    }
                    let (tx, ty) = (tx as u16, ty as u16);
                    if !self.map.get(tx, ty).terrain.is_water() {
                        continue;
                    }
                    let (cx, cy) = (tx as f32 + 0.5, ty as f32 + 0.5);
                    if b.distance_to_footprint(cx, cy) > reach {
                        continue;
                    }
                    let d2 = (cx - ux).powi(2) + (cy - uy).powi(2);
                    if best.map_or(true, |(bd, _, _)| d2 < bd) {
                        best = Some((d2, tx, ty));
                    }
                }
            }
            best.and_then(|(_, wx, wy)| find_water_path(&self.map, (sx, sy), (wx, wy)))
        } else {
            let goals = self.buildings[bi].adjacent_open_tiles(&self.map);
            find_land_path_to_any(&self.map, (sx, sy), &goals)
        };

        match path {
            Some(p) => {
                self.units[i].path = p;
                true
            }
            None => false,
        }
    }

    fn apply_building_hits(&mut self, hits: Vec<(u32, i32, UnitFaction)>) {
        for (building_id, dmg, attacker) in hits {
            let Some(idx) = self.buildings.iter().position(|b| b.id == building_id) else {
                continue;
            };
            let owner = self.buildings[idx].owner_culture_id;
            // A surrender earlier in the same tick ends the bombardment at once.
            if let Some(cid) = owner {
                if self.cultures.iter().any(|c| c.id == cid && (c.capitulated || c.defeated)) {
                    continue;
                }
            }
            self.buildings[idx].hp -= dmg;
            self.buildings[idx].last_damage_time = self.sim_time;
            if attacker == UnitFaction::Player || owner.is_none() {
                self.combat_heat = 10.0;
            }
            if let (Some(cid), UnitFaction::Player) = (owner, attacker) {
                if let Some(c) = self.cultures.iter_mut().find(|c| c.id == cid) {
                    c.war_damage_taken += dmg;
                }
            }
            if self.buildings[idx].hp <= 0 {
                self.on_building_destroyed(idx, attacker);
            }
        }
    }

    fn on_building_destroyed(&mut self, idx: usize, attacker: UnitFaction) {
        let owner = self.buildings[idx].owner_culture_id;
        let def_id = self.buildings[idx].def_id.clone();
        let (cx, cy) = self.buildings[idx].center();
        let name = self
            .registry
            .buildings
            .get(&def_id)
            .map(|d| d.name.clone())
            .unwrap_or_else(|| def_id.clone());

        // A culture whose Contor falls surrenders; the Contor itself is left standing in ruins.
        if let Some(cid) = owner {
            let is_seat = def_id == "warehouse"
                && self
                    .cultures
                    .iter()
                    .any(|c| c.id == cid && c.hub_tile == (self.buildings[idx].tile_x, self.buildings[idx].tile_y));
            if is_seat {
                self.buildings[idx].hp = 1;
                let mut cname = String::new();
                if let Some(c) = self.cultures.iter_mut().find(|c| c.id == cid) {
                    c.capitulated = true;
                    c.attitude = c.attitude.min(15);
                    cname = c.name.clone();
                }
                for u in &mut self.units {
                    if u.faction == UnitFaction::Culture(cid) {
                        u.order = UnitOrder::Idle;
                        u.path.clear();
                    }
                }
                self.pending_events.push(SimEvent::BannerNotice {
                    text: format!(
                        "{} has surrendered! Open Diplomacy to demand tribute or annex the island.",
                        cname
                    ),
                });
                self.chronicle_note(
                    ChronicleKind::War,
                    format!("{} Surrenders", cname),
                    format!("Our soldiers took the Contor of {}, and its people asked for terms.", cname),
                );
                self.pending_events.push(SimEvent::WarOutcome {
                    culture_id: cid,
                    victory: true,
                });
                return;
            }
        } else if def_id == "warehouse"
            && self
                .buildings
                .iter()
                .filter(|b| b.owner_culture_id.is_none() && b.def_id == "warehouse")
                .count()
                <= 1
        {
            // The player's last Contor cannot be lost outright (real defeat arrives with victory conditions).
            self.buildings[idx].hp = 1;
            if self.defeat_notice_cooldown <= 0.0 {
                self.defeat_notice_cooldown = 90.0;
                self.pending_events.push(SimEvent::BannerNotice {
                    text: "Your last Contor lies in ruins! Drive off the attackers so it can be repaired.".into(),
                });
                self.pending_events.push(SimEvent::WarOutcome {
                    culture_id: 0,
                    victory: false,
                });
            }
            return;
        }

        let b = self.buildings.remove(idx);
        for dy in 0..b.height as u16 {
            for dx in 0..b.width as u16 {
                self.map.get_mut(b.tile_x + dx, b.tile_y + dy).building_id = None;
            }
        }
        self.actors.retain(|a| a.home_building_id != b.id);
        self.pending_events.push(SimEvent::BuildingDestroyed {
            x: cx,
            y: cy,
            width: b.width,
            height: b.height,
            def_id: def_id.clone(),
            player_owned: owner.is_none(),
        });

        match owner {
            Some(cid) => {
                if let Some(c) = self.cultures.iter_mut().find(|c| c.id == cid) {
                    if b.house.is_some() {
                        c.population = (c.population - c.population / 10).max(8);
                    }
                    if attacker == UnitFaction::Player {
                        let loot = c.treasury.min(40.0).max(0.0);
                        c.treasury -= loot;
                        self.economy.gold += loot;
                        self.pending_events.push(SimEvent::FloatingText {
                            x: cx,
                            y: cy,
                            text: format!("{} destroyed (+{}g plundered)", name, loot as i32),
                            color: [0.98, 0.84, 0.25],
                        });
                    }
                }
            }
            None => {
                self.pending_events.push(SimEvent::BannerNotice {
                    text: format!("Your {} was destroyed by attackers!", name),
                });
            }
        }
        self.connectivity_valid = false;
    }

    /// Gently nudges apart idle same-faction units that are stacked closer than `min_d`
    /// without disturbing units already arranged in neat formations (`spacing = 0.78`).
    fn separate_overlapping_idle_units(&mut self, dt: f32) {
        let n = self.units.len();
        if n < 2 {
            return;
        }
        let mut pushes = vec![(0.0_f32, 0.0_f32); n];
        for i in 0..n {
            if !matches!(self.units[i].order, UnitOrder::Idle) {
                continue;
            }
            for j in (i + 1)..n {
                if !matches!(self.units[j].order, UnitOrder::Idle)
                    || self.units[i].faction != self.units[j].faction
                    || self.units[i].is_ship != self.units[j].is_ship
                    || self.units[i].is_flying != self.units[j].is_flying
                {
                    continue;
                }
                let min_d = if self.units[i].is_ship {
                    0.85
                } else if self.units[i].is_flying {
                    0.80
                } else {
                    0.44
                };
                let dx = self.units[j].x - self.units[i].x;
                let dy = self.units[j].y - self.units[i].y;
                let d2 = dx * dx + dy * dy;
                if d2 < min_d * min_d {
                    let (nx, ny, dist) = if d2 < 1e-5 {
                        let angle = ((self.units[i].id.wrapping_mul(37)
                            ^ self.units[j].id.wrapping_mul(17))
                            % 360) as f32
                            * std::f32::consts::TAU
                            / 360.0;
                        (angle.cos(), angle.sin(), 0.0)
                    } else {
                        let d = d2.sqrt();
                        (dx / d, dy / d, d)
                    };
                    let push = (min_d - dist) * 0.5 * (dt * 4.5).min(0.45);
                    pushes[i].0 -= nx * push;
                    pushes[i].1 -= ny * push;
                    pushes[j].0 += nx * push;
                    pushes[j].1 += ny * push;
                }
            }
        }
        for i in 0..n {
            let (px, py) = pushes[i];
            if px.abs() < 1e-4 && py.abs() < 1e-4 {
                continue;
            }
            let cand_x = self.units[i].x + px;
            let cand_y = self.units[i].y + py;
            if self.is_valid_unit_spot(cand_x, cand_y, self.units[i].is_ship, self.units[i].is_flying)
            {
                self.units[i].x = cand_x;
                self.units[i].y = cand_y;
            }
        }
    }

    fn move_unit_along_path(&mut self, i: usize, dt: f32, fallback_x: f32, fallback_y: f32) -> bool {
        let is_ship = self.units[i].is_ship;
        let is_flying = self.units[i].is_flying;
        let cur_x = self.units[i].x;
        let cur_y = self.units[i].y;
        let (target_x, target_y, has_path) = if let Some(&(nx, ny)) = self.units[i].path.first() {
            (nx, ny, true)
        } else {
            (fallback_x, fallback_y, false)
        };
        let dx = target_x - cur_x;
        let dy = target_y - cur_y;
        let dist = (dx * dx + dy * dy).sqrt();

        // Environmental force multiplier:
        // - Ships feel live Ocean Wind (1.40x running downwind, 0.65x tacking into headwind)
        // - Aircraft fly above terrain at steady high cruise speed
        // - Foot units feel Terrain & Elevation forces (Dirt Roads 1.60x, Sand 0.80x, Forest 0.65x, uphill drag)
        let env_mult = if is_flying {
            1.0
        } else if is_ship {
            if dist > 0.01 {
                let heading = dy.atan2(dx);
                let align = (heading - self.wind_angle_rad).cos(); // +1 downwind, -1 headwind
                (1.0 + align * 0.42 * self.wind_strength).clamp(0.62, 1.42)
            } else {
                1.0
            }
        } else {
            let ct = self.map.get(
                cur_x.clamp(0.0, (self.map.width - 1) as f32) as u16,
                cur_y.clamp(0.0, (self.map.height - 1) as f32) as u16,
            );
            let nt = self.map.get(
                target_x.clamp(0.0, (self.map.width - 1) as f32) as u16,
                target_y.clamp(0.0, (self.map.height - 1) as f32) as u16,
            );
            let base = if ct.road_paved {
                2.0
            } else if ct.has_road {
                1.60
            } else {
                match ct.terrain {
                    TerrainKind::Forest => 0.65,
                    TerrainKind::Sand => 0.80,
                    _ => 1.0,
                }
            };
            let slope = (1.0 - (nt.elevation - ct.elevation) * 2.0).clamp(0.65, 1.15);
            base * slope
        };

        let step_dist = self.units[i].speed * env_mult * dt;
        if has_path {
            if dist <= step_dist || dist < 0.08 {
                let tx = target_x.clamp(0.0, (self.map.width - 1) as f32) as u16;
                let ty = target_y.clamp(0.0, (self.map.height - 1) as f32) as u16;
                let tile = self.map.get(tx, ty);
                let ok = if is_flying {
                    true
                } else if is_ship {
                    tile.terrain.is_water()
                } else {
                    tile.terrain.is_walkable_land()
                };
                if ok {
                    self.units[i].x = target_x;
                    self.units[i].y = target_y;
                    self.units[i].path.remove(0);
                    false
                } else {
                    self.units[i].path.clear();
                    true
                }
            } else {
                let nx = cur_x + (dx / dist) * step_dist;
                let ny = cur_y + (dy / dist) * step_dist;
                let tx = nx.clamp(0.0, (self.map.width - 1) as f32) as u16;
                let ty = ny.clamp(0.0, (self.map.height - 1) as f32) as u16;
                let tile = self.map.get(tx, ty);
                let ok = if is_flying {
                    true
                } else if is_ship {
                    tile.terrain.is_water()
                } else {
                    tile.terrain.is_walkable_land()
                };
                if ok {
                    self.units[i].x = nx;
                    self.units[i].y = ny;
                    false
                } else {
                    self.units[i].path.clear();
                    true
                }
            }
        } else if dist <= step_dist || dist < 0.2 {
            let tx = fallback_x.clamp(0.0, (self.map.width - 1) as f32) as u16;
            let ty = fallback_y.clamp(0.0, (self.map.height - 1) as f32) as u16;
            let tile = self.map.get(tx, ty);
            let ok = if is_flying {
                true
            } else if is_ship {
                tile.terrain.is_water()
            } else {
                tile.terrain.is_walkable_land()
            };
            if ok {
                self.units[i].x = fallback_x;
                self.units[i].y = fallback_y;
            }
            true
        } else {
            let nx = cur_x + (dx / dist) * step_dist;
            let ny = cur_y + (dy / dist) * step_dist;
            let tx = nx.clamp(0.0, (self.map.width - 1) as f32) as u16;
            let ty = ny.clamp(0.0, (self.map.height - 1) as f32) as u16;
            let tile = self.map.get(tx, ty);
            let ok = if is_flying {
                true
            } else if is_ship {
                tile.terrain.is_water()
            } else {
                tile.terrain.is_walkable_land()
            };
            if ok {
                self.units[i].x = nx;
                self.units[i].y = ny;
                false
            } else {
                true
            }
        }
    }

    fn spawn_raider_skirmish(&mut self) {
        // Land a small raiding party on the far side of the player's home island.
        let (hx, hy) = self.map.starter_hub_tile;
        let home_island = self.map.get(hx, hy).island_id;
        let mut best: Option<(f32, u16, u16)> = None;
        for y in 2..(self.map.height - 2) {
            for x in 2..(self.map.width - 2) {
                let t = self.map.get(x, y);
                if t.island_id == home_island
                    && t.terrain == TerrainKind::Grass
                    && t.building_id.is_none()
                {
                    let d2 = (x as f32 - hx as f32).powi(2) + (y as f32 - hy as f32).powi(2);
                    if d2 > 14.0_f32.powi(2) && best.map_or(true, |(bd, _, _)| d2 > bd) {
                        best = Some((d2, x, y));
                    }
                }
            }
        }
        if let Some((_, sx, sy)) = best {
            let goal = self
                .find_nearest_walkable_land(hx, hy.saturating_sub(2))
                .unwrap_or((hx, hy));
            let path = find_land_path(&self.map, (sx, sy), goal, false);
            for k in 0..2 {
                if let Some(uid) = self.spawn_unit(
                    "raider",
                    UnitFaction::Raider,
                    sx as f32 + 0.3 * k as f32,
                    sy as f32 + 0.5,
                ) {
                    if let Some(u) = self.units.iter_mut().find(|u| u.id == uid) {
                        u.path = path.clone().unwrap_or_default();
                        u.order = UnitOrder::MoveTo {
                            x: goal.0 as f32 + 0.5,
                            y: goal.1 as f32 + 0.5,
                        };
                    }
                }
            }
            self.pending_events.push(SimEvent::BannerNotice {
                text: "Corsair Raiders sighted on your island shore!".into(),
            });
        }
    }

    pub fn refresh_economy_summary(&mut self) {
        let mut total_pop = 0_i32;
        let mut by_tier: BTreeMap<String, i32> = BTreeMap::new();
        let mut max_order = 1_u32;
        let mut max_tier = "pioneers".to_string();

        for b in &self.buildings {
            if b.owner_culture_id.is_some() {
                continue;
            }
            if let Some(house) = &b.house {
                let pop = house.residents.floor() as i32;
                total_pop += pop;
                *by_tier.entry(house.tier_id.clone()).or_insert(0) += pop;
                let rank = self.registry.tier_rank(&house.tier_id);
                if rank > max_order {
                    max_order = rank;
                    max_tier = house.tier_id.clone();
                }
            }
        }

        self.economy.total_population = total_pop;
        self.economy.pop_by_tier = by_tier;
        self.economy.highest_tier_order = max_order;
        self.economy.highest_tier_id = max_tier;
    }

    pub fn drain_events(&mut self) -> Vec<SimEvent> {
        std::mem::take(&mut self.pending_events)
    }

    pub fn save_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string(self)
    }

    pub fn load_json(json: &str) -> Result<Self, serde_json::Error> {
        let mut sim: Self = serde_json::from_str(json)?;
        sim.behaviors = BehaviorRegistry::with_defaults();
        sim.ensure_npc_profiles();
        sim.refresh_connectivity();
        Ok(sim)
    }

    /// Replaces the content definitions embedded in a loaded save with the ones installed in
    /// `packs_dir`, keeping the save's own choice of enabled packs.
    ///
    /// A save carries a snapshot of the registry it was created with. Rebinding lets an older
    /// save pick up renamed tiers and packs, new definition fields and balance changes. If the
    /// installed packs no longer define something the save uses, the embedded snapshot is kept
    /// and an error is returned.
    pub fn rebind_registry(&mut self, packs_dir: &Path) -> Result<(), RegistryError> {
        let mut wanted: Vec<String> = Vec::new();
        for id in &self.registry.enabled_pack_ids {
            let canon = canonical_pack_id(id).to_string();
            if !wanted.contains(&canon) {
                wanted.push(canon);
            }
        }
        // Packs released after the save was written join it when they are on by default, so an
        // older world grows into the new ages. Packs the save already knew keep its choice.
        let known: HashSet<String> = self
            .registry
            .discovered_packs
            .iter()
            .map(|p| canonical_pack_id(&p.id).to_string())
            .collect();
        for pack in ContentRegistry::discover_packs(packs_dir)? {
            if pack.enabled_by_default && !known.contains(&pack.id) && !wanted.contains(&pack.id) {
                wanted.push(pack.id);
            }
        }
        let fresh = ContentRegistry::load_from_dir(packs_dir, Some(&wanted))?;

        let missing = |kind: &str, id: &str| {
            RegistryError::Validation(format!(
                "Installed packs no longer define {} '{}' used by this save",
                kind, id
            ))
        };
        for b in &self.buildings {
            if !fresh.buildings.contains_key(&b.def_id) {
                return Err(missing("building", &b.def_id));
            }
            if let Some(house) = &b.house {
                if !fresh.tiers.contains_key(&house.tier_id) {
                    return Err(missing("tier", &house.tier_id));
                }
            }
        }
        for u in &self.units {
            if !fresh.professions.contains_key(&u.profession_id) {
                return Err(missing("profession", &u.profession_id));
            }
        }

        for id in fresh.resources.keys() {
            self.stockpile.entry(id.clone()).or_insert(0);
        }
        // Buildings keep their state of repair when a definition's hit points change.
        for b in &mut self.buildings {
            if let Some(def) = fresh.buildings.get(&b.def_id) {
                if def.max_hp > 0 && def.max_hp != b.max_hp {
                    let ratio = b.hp_ratio();
                    b.max_hp = def.max_hp;
                    b.hp = ((def.max_hp as f32) * ratio).round().max(1.0) as i32;
                }
            }
        }
        self.registry = fresh;
        self.packs_dir = packs_dir.to_path_buf();
        self.connectivity_valid = false;
        self.refresh_economy_summary();
        Ok(())
    }

    fn ensure_npc_profiles(&mut self) {
        for a in &mut self.actors {
            if a.profile.is_none() && a.kind != ActorKind::MarketCart {
                let is_shopper = a.kind == ActorKind::Shopper;
                let role_name = if is_shopper {
                    "Town Resident".to_string()
                } else {
                    self.registry
                        .professions
                        .get(&a.profession_id)
                        .map(|p| p.name.clone())
                        .unwrap_or_else(|| a.profession_id.clone())
                };
                a.profile = Some(NpcProfile::generate(
                    a.id,
                    &a.profession_id,
                    &role_name,
                    a.color,
                    is_shopper,
                ));
            }
        }
        for u in &mut self.units {
            if u.profile.is_none() && !u.is_ship {
                u.profile = Some(NpcProfile::generate(
                    u.id,
                    &u.profession_id,
                    &u.name,
                    u.color,
                    false,
                ));
            }
        }
    }

    fn pick_freewill_destination(
        &self,
        island_id: u16,
        intent: FreewillIntent,
        seed_id: u32,
    ) -> Option<(u16, u16)> {
        let mut candidates: Vec<&BuildingEntity> = self
            .buildings
            .iter()
            .filter(|b| b.island_id == island_id)
            .filter(|b| match intent {
                FreewillIntent::VisitTavern => b.def_id == "tavern",
                FreewillIntent::VisitChapel => {
                    b.def_id == "chapel" || b.def_id == "academy"
                }
                FreewillIntent::StrollCoast => {
                    b.def_id == "warehouse" || b.def_id == "harbor" || b.def_id == "fisher"
                }
                FreewillIntent::Socialize => b.house.is_some(),
                FreewillIntent::BrowseMarket | FreewillIntent::DutyFirst => self
                    .registry
                    .buildings
                    .get(&b.def_id)
                    .is_some_and(|d| {
                        !d.sells_resources.is_empty() || b.def_id == "marketplace"
                    }),
            })
            .collect();
        if candidates.is_empty() {
            candidates = self
                .buildings
                .iter()
                .filter(|b| {
                    b.island_id == island_id
                        && (b.def_id == "marketplace" || b.def_id == "warehouse")
                })
                .collect();
        }
        if candidates.is_empty() {
            return None;
        }
        let idx = ((seed_id as usize) * 7 + (self.sim_time as usize / 6)) % candidates.len();
        Some(candidates[idx].access_tile(&self.map))
    }

    fn step_npc_minds(&mut self, dt: f32) {
        let has_tavern = self.buildings.iter().any(|b| b.def_id == "tavern");
        let has_chapel = self.buildings.iter().any(|b| b.def_id == "chapel");
        let has_houses = self.buildings.iter().any(|b| b.house.is_some());
        let food_amt: i32 = self
            .registry
            .resources
            .iter()
            .filter(|(_, def)| def.category == crate::registry::ResourceCategory::Food)
            .map(|(id, _)| *self.stockpile.get(id).unwrap_or(&0))
            .sum();
        let tools_amt = *self.stockpile.get("tools").unwrap_or(&0);
        let charcoal_amt = *self.stockpile.get("charcoal").unwrap_or(&0);
        let raiders_alive = !self.peaceful_mode
            && self
                .units
                .iter()
                .any(|u| u.faction == UnitFaction::Raider && u.hp > 0 && !u.is_ship);
        let sim_t = self.sim_time;

        // Snapshot friendly positions for lightweight proximity / loneliness relief
        let mut friendly_positions: Vec<(f32, f32)> = Vec::with_capacity(self.actors.len() + self.units.len());
        for a in &self.actors {
            if a.kind != ActorKind::MarketCart && a.profile.is_some() {
                friendly_positions.push((a.x, a.y));
            }
        }
        for u in &self.units {
            if !u.is_ship && u.faction == UnitFaction::Player && u.hp > 0 && u.profile.is_some() {
                friendly_positions.push((u.x, u.y));
            }
        }

        // Snapshot home/workplace connectivity warnings by building id
        let bld_warnings: HashMap<u32, ConnectivityWarning> = self
            .buildings
            .iter()
            .filter_map(|b| b.connectivity_warning.map(|w| (b.id, w)))
            .collect();

        for a in &mut self.actors {
            let Some(prof) = &mut a.profile else {
                continue;
            };
            if a.kind == ActorKind::Harvester {
                if matches!(a.task, ActorTask::HarvesterWorking { .. }) {
                    prof.energy = (prof.energy - dt * 0.015).max(0.15);
                } else {
                    prof.energy = (prof.energy + dt * 0.010).min(1.0);
                }
            }

            // Count nearby friendly people within ~3.2 tiles (excluding self)
            let nearby = friendly_positions
                .iter()
                .filter(|&&(px, py)| {
                    let dx = px - a.x;
                    let dy = py - a.y;
                    let d2 = dx * dx + dy * dy;
                    d2 > 0.0004 && d2 <= 3.2 * 3.2
                })
                .count()
                .min(255) as u8;
            prof.nearby_people = nearby;

            let trait_social_mult = if prof.traits.iter().any(|t| t == "chatty" || t == "jovial") {
                1.25
            } else if prof.traits.iter().any(|t| t == "cautious" || t == "industrious") {
                0.80
            } else {
                1.0
            };
            if nearby >= 2 {
                prof.loneliness = (prof.loneliness - dt * 0.020).max(0.0);
            } else if nearby == 1 {
                prof.loneliness = (prof.loneliness - dt * 0.008).max(0.0);
            } else {
                let rate = if has_tavern { 0.0045 } else { 0.0070 };
                prof.loneliness = (prof.loneliness + dt * rate * trait_social_mult).min(1.0);
            }

            // Build grounded complaints directly from real simulation state (max 3)
            let mut complaints: Vec<String> = Vec::new();
            if let Some(warn) = bld_warnings.get(&a.home_building_id) {
                let msg = match warn {
                    ConnectivityWarning::NoRoadToMarketplace => {
                        "house has no Dirt Road to the Marketplace"
                    }
                    ConnectivityWarning::NoMarketplaceInRange => {
                        "house has no Marketplace nearby"
                    }
                    ConnectivityWarning::OutsideTerritory => {
                        "home is outside Marketplace territory"
                    }
                    ConnectivityWarning::NoRoadToHub => {
                        "workplace has no Dirt Road to the Warehouse"
                    }
                    ConnectivityWarning::NoPathToHub => {
                        "workplace path to the Warehouse is blocked"
                    }
                };
                complaints.push(msg.to_string());
            }
            if raiders_alive {
                complaints.push("Corsair raiders are prowling the island".to_string());
            }
            if has_houses && food_amt == 0 {
                complaints.push("food stores are empty at the market".to_string());
            } else if has_houses && food_amt <= 2 {
                complaints.push("food supplies are running very low".to_string());
            }
            if prof.loneliness >= 0.58 && !has_tavern {
                complaints.push("feeling lonely with no Tavern in town".to_string());
            } else if prof.loneliness >= 0.65 && has_tavern {
                complaints.push("feeling lonely and hoping to share a drink at the Tavern".to_string());
            }
            if tools_amt == 0
                && matches!(
                    a.profession_id.as_str(),
                    "ore_miner" | "woodcutter" | "stonecutter" | "toolsmith"
                )
            {
                complaints.push("stockpile is out of Tools".to_string());
            } else if charcoal_amt == 0 && a.profession_id == "ore_miner" {
                complaints.push("smelter is waiting on Charcoal".to_string());
            }
            if !has_chapel && prof.traits.iter().any(|t| t == "pious") {
                complaints.push("wishing for a Chapel in the settlement".to_string());
            }
            if prof.energy < 0.34 {
                complaints.push("exhausted from long shifts".to_string());
            }
            complaints.truncate(3);
            prof.complaints = complaints;
            prof.state_revision = compute_npc_state_revision(
                &prof.complaints,
                prof.loneliness,
                prof.energy,
                has_tavern,
                has_chapel,
                raiders_alive,
            );

            // Preserve Mini-LLM thoughts for 120s instead of clobbering them after 18s
            let thought_ttl = if prof.llm_driven { 120.0 } else { 18.0 };
            if sim_t - prof.last_thought_sim_time < thought_ttl {
                continue;
            }
            prof.last_thought_sim_time = sim_t;
            prof.llm_driven = false;

            let trait0 = prof.traits.first().map(|s| s.as_str()).unwrap_or("curious");
            let phase = (a.id as usize + (sim_t as usize / 18)) % 4;
            let home_warn = bld_warnings.get(&a.home_building_id).copied();
            let (new_intent, new_mood, new_thought) = if let Some(warn) = home_warn {
                match warn {
                    ConnectivityWarning::NoRoadToMarketplace | ConnectivityWarning::NoRoadToHub => (
                        FreewillIntent::BrowseMarket,
                        "grumbling",
                        "We need a proper Dirt Road linking us to the market!",
                    ),
                    ConnectivityWarning::NoMarketplaceInRange | ConnectivityWarning::OutsideTerritory => (
                        FreewillIntent::Socialize,
                        "worried",
                        "Too far from any Marketplace stall out here.",
                    ),
                    ConnectivityWarning::NoPathToHub => (
                        FreewillIntent::DutyFirst,
                        "grumbling",
                        "Our way to the Warehouse is blocked off.",
                    ),
                }
            } else if raiders_alive {
                (
                    FreewillIntent::Socialize,
                    "alert",
                    "Keep an eye on the shore; Corsair sails were spotted!",
                )
            } else if has_houses && food_amt == 0 {
                (
                    FreewillIntent::BrowseMarket,
                    "worried",
                    "Market food stalls are bare; hope the fishers bring a catch soon.",
                )
            } else if prof.loneliness >= 0.58 && !has_tavern {
                (
                    FreewillIntent::Socialize,
                    "lonely",
                    "Awfully quiet out here; wish the Governor would build a Tavern.",
                )
            } else if prof.loneliness >= 0.62 && has_tavern {
                (
                    FreewillIntent::VisitTavern,
                    "lonely",
                    "Been on my own all day; time to find company at the Tavern.",
                )
            } else if tools_amt == 0
                && matches!(a.profession_id.as_str(), "ore_miner" | "woodcutter")
            {
                (
                    FreewillIntent::BrowseMarket,
                    "worried",
                    "Tools are scarce; hope the smelter and kiln catch up soon.",
                )
            } else if charcoal_amt == 0 && a.profession_id == "ore_miner" {
                (
                    FreewillIntent::DutyFirst,
                    "focused",
                    "Pulling ore from the vein; the smelter will need charcoal next.",
                )
            } else if has_tavern && (trait0 == "jovial" || prof.energy < 0.42 || phase == 1) {
                (
                    FreewillIntent::VisitTavern,
                    "cheerful",
                    "A frothy tankard at the Tavern would brighten the afternoon.",
                )
            } else if has_chapel && (trait0 == "pious" || phase == 2) {
                (
                    FreewillIntent::VisitChapel,
                    "peaceful",
                    "Stopping by the Chapel bells to give thanks for fair winds.",
                )
            } else if trait0 == "sea-loving" || phase == 3 {
                (
                    FreewillIntent::StrollCoast,
                    "content",
                    "Fresh salt breeze by the Coastal Contor clears the head.",
                )
            } else {
                (
                    FreewillIntent::BrowseMarket,
                    "content",
                    "Always lively around the Marketplace stalls today.",
                )
            };
            prof.intent = new_intent;
            prof.mood = new_mood.to_string();
            prof.thought = new_thought.to_string();
        }

        for u in &mut self.units {
            let Some(prof) = &mut u.profile else {
                continue;
            };
            if u.faction == UnitFaction::Player && !u.is_ship {
                let nearby = friendly_positions
                    .iter()
                    .filter(|&&(px, py)| {
                        let dx = px - u.x;
                        let dy = py - u.y;
                        let d2 = dx * dx + dy * dy;
                        d2 > 0.0004 && d2 <= 3.2 * 3.2
                    })
                    .count()
                    .min(255) as u8;
                prof.nearby_people = nearby;
                if nearby >= 1 {
                    prof.loneliness = (prof.loneliness - dt * 0.015).max(0.0);
                } else {
                    prof.loneliness = (prof.loneliness + dt * 0.0040).min(1.0);
                }

                let mut complaints = Vec::new();
                if raiders_alive {
                    complaints.push("Corsair raiders are prowling the island".to_string());
                }
                if has_houses && food_amt == 0 {
                    complaints.push("food stores are empty".to_string());
                }
                if tools_amt == 0 && u.profession_id == "villager" {
                    complaints.push("stockpile is out of Tools".to_string());
                }
                if prof.loneliness >= 0.65 && !has_tavern {
                    complaints.push("long solitary watch with no Tavern to unwind".to_string());
                }
                complaints.truncate(3);
                prof.complaints = complaints;
                prof.state_revision = compute_npc_state_revision(
                    &prof.complaints,
                    prof.loneliness,
                    prof.energy,
                    has_tavern,
                    has_chapel,
                    raiders_alive,
                );
            }

            let thought_ttl = if prof.llm_driven { 120.0 } else { 20.0 };
            if sim_t - prof.last_thought_sim_time < thought_ttl {
                continue;
            }
            prof.last_thought_sim_time = sim_t;
            prof.llm_driven = false;
            let (mood, thought) = match u.faction {
                UnitFaction::Raider => ("restless", "Waiting for an unguarded cove to plunder."),
                UnitFaction::Player => match u.profession_id.as_str() {
                    "scout" => {
                        if prof.loneliness >= 0.65 {
                            ("lonely", "Quiet out on the ridges; haven't seen a soul for hours.")
                        } else {
                            ("observant", "Scanning the ridges and bays for resources.")
                        }
                    }
                    "militiaman" | "crossbowman" => {
                        if raiders_alive {
                            ("alert", "Weapons ready; raiders are prowling the islands.")
                        } else if prof.loneliness >= 0.65 && !has_tavern {
                            ("lonely", "Long quiet patrol; a Tavern would lift the garrison's spirits.")
                        } else {
                            ("steady", "Patrolling the settlement perimeter.")
                        }
                    }
                    _ => {
                        if tools_amt == 0 {
                            ("concerned", "Stockpile is out of Tools; gathering raw materials.")
                        } else if has_houses && food_amt == 0 {
                            ("worried", "Food stores are empty; we should expand fishing or hunting.")
                        } else {
                            ("industrious", "Ready for your orders, Governor.")
                        }
                    }
                },
                UnitFaction::Culture(_) => ("vigilant", "Guarding our island harbor and trade lanes."),
            };
            prof.mood = mood.to_string();
            prof.thought = thought.to_string();
        }
    }

    pub fn building_def(&self, def_id: &str) -> Option<&BuildingDef> {
        self.registry.buildings.get(def_id)
    }

    pub fn profession_def(&self, prof_id: &str) -> Option<&ProfessionDef> {
        self.registry.professions.get(prof_id)
    }

    /// Compass label (e.g. "NE") and speed in knots for the current archipelago ocean wind.
    pub fn wind_compass_label(&self) -> (&'static str, i32) {
        let deg = self.wind_angle_rad.to_degrees().rem_euclid(360.0);
        let dir = match ((deg + 22.5) / 45.0).floor() as i32 % 8 {
            0 => "E",
            1 => "SE",
            2 => "S",
            3 => "SW",
            4 => "W",
            5 => "NW",
            6 => "N",
            _ => "NE",
        };
        let knots = (self.wind_strength * 22.0).round() as i32;
        (dir, knots.max(4))
    }

    /// True if `b` is directly adjacent to a Warehouse/Marketplace on its island OR linked by a Dirt Road.
    fn is_hub_def(&self, def_id: &str) -> bool {
        def_id == "warehouse" || def_id == "marketplace"
    }

    fn is_marketplace_def(&self, def_id: &str) -> bool {
        def_id == "marketplace"
            || self
                .registry
                .buildings
                .get(def_id)
                .is_some_and(|d| d.service_tags.iter().any(|t| t == "market"))
    }

    /// Lays a continuous Dirt Road over buildable land between two starter buildings (preferring existing roads).
    fn lay_starter_road_between(&mut self, from_id: u32, to_id: u32) {
        let Some(from_b) = self.buildings.iter().find(|b| b.id == from_id).cloned() else {
            return;
        };
        let Some(to_b) = self.buildings.iter().find(|b| b.id == to_id).cloned() else {
            return;
        };
        if from_b.is_adjacent_to(&to_b) {
            return;
        }
        let starts: Vec<(u16, u16)> = from_b
            .adjacent_open_tiles(&self.map)
            .into_iter()
            .filter(|&(x, y)| {
                let t = self.map.get(x, y);
                t.has_road || t.terrain.is_buildable_land()
            })
            .collect();
        let goal_set: HashSet<(u16, u16)> = to_b
            .adjacent_open_tiles(&self.map)
            .into_iter()
            .filter(|&(x, y)| {
                let t = self.map.get(x, y);
                t.has_road || t.terrain.is_buildable_land()
            })
            .collect();
        if starts.is_empty() || goal_set.is_empty() {
            return;
        }

        // 0-1 BFS: existing road tiles cost 0, empty buildable tiles cost 1
        let mut dist: HashMap<(u16, u16), u32> = HashMap::new();
        let mut prev: HashMap<(u16, u16), (u16, u16)> = HashMap::new();
        let mut deque: VecDeque<(u16, u16)> = VecDeque::new();
        let start_set: HashSet<(u16, u16)> = starts.iter().copied().collect();

        for &s in &starts {
            let c = if self.map.get(s.0, s.1).has_road { 0 } else { 1 };
            dist.insert(s, c);
            if c == 0 {
                deque.push_front(s);
            } else {
                deque.push_back(s);
            }
        }

        let mut found_goal = None;
        let mut visited = 0usize;
        while let Some((x, y)) = deque.pop_front() {
            visited += 1;
            if visited > 4500 {
                break;
            }
            if goal_set.contains(&(x, y)) {
                found_goal = Some((x, y));
                break;
            }
            let cur_d = *dist.get(&(x, y)).unwrap_or(&u32::MAX);
            for (nx, ny) in self.map.neighbors4(x, y) {
                let t = self.map.get(nx, ny);
                if t.building_id.is_some() {
                    continue;
                }
                if !t.has_road && !t.terrain.is_buildable_land() {
                    continue;
                }
                let step = if t.has_road { 0 } else { 1 };
                let nd = cur_d.saturating_add(step);
                if nd < *dist.get(&(nx, ny)).unwrap_or(&u32::MAX) {
                    dist.insert((nx, ny), nd);
                    prev.insert((nx, ny), (x, y));
                    if step == 0 {
                        deque.push_front((nx, ny));
                    } else {
                        deque.push_back((nx, ny));
                    }
                }
            }
        }

        if let Some(mut cur) = found_goal {
            let mut tiles_to_pave = Vec::new();
            loop {
                tiles_to_pave.push(cur);
                if start_set.contains(&cur) {
                    break;
                }
                if let Some(&p) = prev.get(&cur) {
                    cur = p;
                } else {
                    break;
                }
            }
            for (rx, ry) in tiles_to_pave {
                let t = self.map.get(rx, ry);
                if t.terrain.is_buildable_land() && t.building_id.is_none() && !t.has_road {
                    let _ = self.force_place_building("road", rx, ry);
                }
            }
        }
    }

    /// Recomputes territory & Dirt Road connectivity for all buildings in O(R + B) via road-component BFS.
    pub fn refresh_connectivity(&mut self) {
        struct HubInfo {
            id: u32,
            island_id: u16,
            cx: f32,
            cy: f32,
            tile_x: u16,
            tile_y: u16,
            width: u8,
            height: u8,
            influence_radius: f32,
            is_hub: bool,
            is_marketplace: bool,
            road_comps: Vec<u32>,
            open_tiles: Vec<(u16, u16)>,
        }

        let footprints_adjacent =
            |ax: u16, ay: u16, aw: u8, ah: u8, bx: u16, by: u16, bw: u8, bh: u8| -> bool {
                let ax0 = ax as i32;
                let ay0 = ay as i32;
                let ax1 = ax0 + aw as i32 - 1;
                let ay1 = ay0 + ah as i32 - 1;
                let bx0 = bx as i32;
                let by0 = by as i32;
                let bx1 = bx0 + bw as i32 - 1;
                let by1 = by0 + bh as i32 - 1;
                let dx = if ax1 < bx0 {
                    bx0 - ax1
                } else if bx1 < ax0 {
                    ax0 - bx1
                } else {
                    0
                };
                let dy = if ay1 < by0 {
                    by0 - ay1
                } else if by1 < ay0 {
                    ay0 - by1
                } else {
                    0
                };
                dx + dy <= 1
            };

        // 1. Collect all active hubs (Warehouse / Marketplace) & Marketplaces
        let mut road_comp: HashMap<(u16, u16), u32> = HashMap::new();
        let mut next_comp: u32 = 1;
        let mut queue: VecDeque<(u16, u16)> = VecDeque::new();
        let mut hubs: Vec<HubInfo> = Vec::new();

        for b in &self.buildings {
            if b.paused || b.owner_culture_id.is_some() {
                continue;
            }
            let is_hub = self.is_hub_def(&b.def_id);
            let is_marketplace = self.is_marketplace_def(&b.def_id);
            if !is_hub && !is_marketplace {
                continue;
            }
            let rad = self
                .registry
                .buildings
                .get(&b.def_id)
                .map(|d| d.influence_radius)
                .unwrap_or(12.0);
            let (cx, cy) = b.center();
            let adj_roads = b.adjacent_road_tiles(&self.map);
            let mut comps = Vec::new();

            for &(rx, ry) in &adj_roads {
                let cid = if let Some(&existing) = road_comp.get(&(rx, ry)) {
                    existing
                } else {
                    let c = next_comp;
                    next_comp += 1;
                    road_comp.insert((rx, ry), c);
                    queue.push_back((rx, ry));
                    while let Some((qx, qy)) = queue.pop_front() {
                        for (nx, ny) in self.map.neighbors4(qx, qy) {
                            let nt = self.map.get(nx, ny);
                            if nt.has_road
                                && nt.terrain.is_walkable_land()
                                && !road_comp.contains_key(&(nx, ny))
                            {
                                road_comp.insert((nx, ny), c);
                                queue.push_back((nx, ny));
                            }
                        }
                    }
                    c
                };
                if !comps.contains(&cid) {
                    comps.push(cid);
                }
            }

            let open_tiles = if self.strict_roads {
                Vec::new()
            } else {
                b.adjacent_open_tiles(&self.map)
            };

            hubs.push(HubInfo {
                id: b.id,
                island_id: b.island_id,
                cx,
                cy,
                tile_x: b.tile_x,
                tile_y: b.tile_y,
                width: b.width,
                height: b.height,
                influence_radius: rad,
                is_hub,
                is_marketplace,
                road_comps: comps,
                open_tiles,
            });
        }

        // 2. Evaluate connectivity & warning state for every building
        let strict_roads = self.strict_roads;
        let len = self.buildings.len();
        for i in 0..len {
            if self.buildings[i].owner_culture_id.is_some() {
                self.buildings[i].connected_to_market = true;
                self.buildings[i].road_connected_to_marketplace = true;
                self.buildings[i].road_connected_to_hub = true;
                self.buildings[i].connectivity_warning = None;
                continue;
            }
            let (bx, by) = self.buildings[i].center();
            let b_id = self.buildings[i].id;
            let b_isl = self.buildings[i].island_id;
            let b_tx = self.buildings[i].tile_x;
            let b_ty = self.buildings[i].tile_y;
            let b_w = self.buildings[i].width;
            let b_h = self.buildings[i].height;
            let b_paused = self.buildings[i].paused;
            let is_house = self.buildings[i].house.is_some();
            let def_id = self.buildings[i].def_id.clone();

            let b_road_comps: Vec<u32> = self.buildings[i]
                .adjacent_road_tiles(&self.map)
                .into_iter()
                .filter_map(|p| road_comp.get(&p).copied())
                .collect();

            let connected_to_market = hubs.iter().any(|h| {
                h.is_hub
                    && h.island_id == b_isl
                    && (h.cx - bx).powi(2) + (h.cy - by).powi(2) <= (h.influence_radius + 1.5).powi(2)
            });

            let road_connected_to_hub = hubs.iter().any(|h| {
                if !h.is_hub || h.island_id != b_isl {
                    return false;
                }
                let r = h.influence_radius + 3.0;
                if (h.cx - bx).powi(2) + (h.cy - by).powi(2) > r * r {
                    return false;
                }
                h.id == b_id
                    || footprints_adjacent(
                        h.tile_x, h.tile_y, h.width, h.height, b_tx, b_ty, b_w, b_h,
                    )
                    || b_road_comps.iter().any(|c| h.road_comps.contains(c))
            });

            let in_marketplace_range = hubs.iter().any(|h| {
                h.is_marketplace
                    && h.island_id == b_isl
                    && (h.cx - bx).powi(2) + (h.cy - by).powi(2) <= (h.influence_radius + 1.5).powi(2)
            });

            let road_connected_to_marketplace = hubs.iter().any(|h| {
                if !h.is_marketplace || h.island_id != b_isl {
                    return false;
                }
                let r = h.influence_radius + 1.5;
                if (h.cx - bx).powi(2) + (h.cy - by).powi(2) > r * r {
                    return false;
                }
                h.id == b_id
                    || footprints_adjacent(
                        h.tile_x, h.tile_y, h.width, h.height, b_tx, b_ty, b_w, b_h,
                    )
                    || b_road_comps.iter().any(|c| h.road_comps.contains(c))
            });

            let warning = if is_house {
                if !connected_to_market {
                    Some(ConnectivityWarning::OutsideTerritory)
                } else if !in_marketplace_range {
                    Some(ConnectivityWarning::NoMarketplaceInRange)
                } else if !road_connected_to_marketplace {
                    Some(ConnectivityWarning::NoRoadToMarketplace)
                } else {
                    None
                }
            } else if b_paused || self.is_hub_def(&def_id) || self.is_marketplace_def(&def_id) {
                None
            } else if let Some(def) = self.registry.buildings.get(&def_id) {
                if !def.outputs.is_empty() {
                    if !connected_to_market {
                        Some(ConnectivityWarning::OutsideTerritory)
                    } else if strict_roads {
                        if !road_connected_to_hub {
                            Some(ConnectivityWarning::NoRoadToHub)
                        } else {
                            None
                        }
                    } else {
                        // Relaxed off-road mode: warn only if completely walled off with no walkable land path to any hub
                        let b_open = self.buildings[i].adjacent_open_tiles(&self.map);
                        let reachable = hubs.iter().any(|h| {
                            if !h.is_hub || h.island_id != b_isl {
                                return false;
                            }
                            let r = h.influence_radius + 3.0;
                            if (h.cx - bx).powi(2) + (h.cy - by).powi(2) > r * r {
                                return false;
                            }
                            if footprints_adjacent(
                                h.tile_x, h.tile_y, h.width, h.height, b_tx, b_ty, b_w, b_h,
                            ) {
                                return true;
                            }
                            if h.open_tiles.is_empty() || b_open.is_empty() {
                                return false;
                            }
                            b_open.iter().take(4).any(|&start| {
                                find_land_path_to_any(&self.map, start, &h.open_tiles).is_some()
                            })
                        });
                        if reachable {
                            None
                        } else {
                            Some(ConnectivityWarning::NoPathToHub)
                        }
                    }
                } else if !def.sells_resources.is_empty() || !def.service_tags.is_empty() {
                    if !connected_to_market {
                        Some(ConnectivityWarning::OutsideTerritory)
                    } else {
                        None
                    }
                } else {
                    None
                }
            } else {
                None
            };

            self.buildings[i].connected_to_market = connected_to_market;
            self.buildings[i].road_connected_to_hub = road_connected_to_hub;
            self.buildings[i].road_connected_to_marketplace = road_connected_to_marketplace;
            self.buildings[i].connectivity_warning = warning;
        }

        self.connectivity_valid = true;
        self.last_connectivity_strict_roads = self.strict_roads;
        self.last_connectivity_building_count = self.buildings.len();
    }

    /// True if `b` is directly adjacent to a Warehouse/Marketplace on its island OR linked by a Dirt Road.
    pub fn building_has_road_to_hub(&self, b: &BuildingEntity) -> bool {
        let prod_roads = b.adjacent_road_tiles(&self.map);
        for hub in &self.buildings {
            if hub.paused || hub.island_id != b.island_id || !self.is_hub_def(&hub.def_id) {
                continue;
            }
            let (hx, hy) = hub.center();
            let (bx, by) = b.center();
            let rad = self
                .registry
                .buildings
                .get(&hub.def_id)
                .map(|d| d.influence_radius + 3.0)
                .unwrap_or(15.0);
            if (bx - hx).powi(2) + (by - hy).powi(2) > rad * rad {
                continue;
            }
            if hub.is_adjacent_to(b) {
                return true;
            }
            if !prod_roads.is_empty() {
                let hub_roads = hub.adjacent_road_tiles(&self.map);
                if find_road_path_multi(&self.map, &hub_roads, &prod_roads).is_some() {
                    return true;
                }
            }
        }
        false
    }

    /// True if `b` is within range of an active Marketplace on its island AND directly adjacent or linked by Dirt Roads.
    pub fn house_has_road_to_marketplace(&self, b: &BuildingEntity) -> bool {
        let house_roads = b.adjacent_road_tiles(&self.map);
        for hub in &self.buildings {
            if hub.paused
                || hub.island_id != b.island_id
                || !self.is_marketplace_def(&hub.def_id)
            {
                continue;
            }
            let (hx, hy) = hub.center();
            let (bx, by) = b.center();
            let rad = self
                .registry
                .buildings
                .get(&hub.def_id)
                .map(|d| d.influence_radius + 1.5)
                .unwrap_or(13.5);
            if (bx - hx).powi(2) + (by - hy).powi(2) > rad * rad {
                continue;
            }
            if hub.is_adjacent_to(b) {
                return true;
            }
            if !house_roads.is_empty() {
                let hub_roads = hub.adjacent_road_tiles(&self.map);
                if find_road_path_multi(&self.map, &hub_roads, &house_roads).is_some() {
                    return true;
                }
            }
        }
        false
    }

    /// Returns a human-readable production/stall/housing status line and whether it indicates a blocker.
    pub fn building_diagnostic(&self, b: &BuildingEntity) -> Option<(String, bool)> {
        if b.house.is_some() {
            return b
                .connectivity_warning
                .map(|w| (w.message().to_string(), true));
        }
        let def = self.registry.buildings.get(&b.def_id)?;
        if def.outputs.is_empty() && def.sells_resources.is_empty() {
            return None;
        }
        if b.paused {
            return Some(("You have paused the work here".into(), true));
        }
        if !b.connected_to_market {
            return Some(("Outside Marketplace / Contor radius".into(), true));
        }

        if !def.outputs.is_empty() {
            if self.strict_roads {
                let has_road = if self.connectivity_valid {
                    b.road_connected_to_hub
                } else {
                    self.building_has_road_to_hub(b)
                };
                if !has_road {
                    return Some((
                        "No Dirt Road to Warehouse / Marketplace — connect with Dirt Roads!".into(),
                        true,
                    ));
                }
            } else if b.connectivity_warning == Some(ConnectivityWarning::NoPathToHub) {
                return Some((ConnectivityWarning::NoPathToHub.message().into(), true));
            }
            if b.total_buffered_output() >= 8 {
                return Some(("Output full (8/8) — awaiting Market Cart".into(), true));
            }
            let missing_inputs: Vec<String> = def
                .inputs
                .iter()
                .filter_map(|(res_id, &need)| {
                    let have = *self.stockpile.get(res_id).unwrap_or(&0);
                    if have < need {
                        let name = self
                            .registry
                            .resources
                            .get(res_id)
                            .map(|r| r.name.as_str())
                            .unwrap_or(res_id);
                        Some(format!("{} ({}/{})", name, have, need))
                    } else {
                        None
                    }
                })
                .collect();
            if !missing_inputs.is_empty() {
                return Some((format!("Waiting for: {}", missing_inputs.join(", ")), true));
            }
            if let Some(req_terrain) = &def.required_nearby_terrain {
                let (cx, cy) = b.center();
                let rad = def.nearby_radius.max(5.5);
                let r2 = rad * rad;
                let min_x = (cx - rad).floor().max(0.0) as u16;
                let max_x = (cx + rad).ceil().min((self.map.width - 1) as f32) as u16;
                let min_y = (cy - rad).floor().max(0.0) as u16;
                let max_y = (cy + rad).ceil().min((self.map.height - 1) as f32) as u16;
                let mut has_node = false;
                'scan: for ty in min_y..=max_y {
                    for tx in min_x..=max_x {
                        if self.map.get(tx, ty).terrain.as_tag() == req_terrain {
                            let d2 =
                                (tx as f32 + 0.5 - cx).powi(2) + (ty as f32 + 0.5 - cy).powi(2);
                            if d2 <= r2 {
                                has_node = true;
                                break 'scan;
                            }
                        }
                    }
                }
                if !has_node {
                    return Some((
                        format!(
                            "No {} in range (awaiting regrowth)",
                            req_terrain.replace('_', " ")
                        ),
                        true,
                    ));
                }
            }
            return Some(("Producing normally".into(), false));
        }

        if !def.sells_resources.is_empty() {
            let any_in_stock = def
                .sells_resources
                .iter()
                .any(|r| *self.stockpile.get(r).unwrap_or(&0) > 0);
            if !any_in_stock {
                let names: Vec<&str> = def
                    .sells_resources
                    .iter()
                    .map(|id| {
                        self.registry
                            .resources
                            .get(id)
                            .map(|r| r.name.as_str())
                            .unwrap_or(id.as_str())
                    })
                    .collect();
                return Some((format!("Out of stock: {}", names.join(" / ")), true));
            }
            return Some(("Selling to nearby homes".into(), false));
        }

        None
    }

    fn step_secrets_and_world_events(&mut self, dt: f32) {
        // 1. Check if any player unit or building has reached an unclaimed MapSecret
        let player_probes: Vec<(f32, f32)> = self
            .units
            .iter()
            .filter(|u| u.faction == UnitFaction::Player && u.hp > 0)
            .map(|u| (u.x, u.y))
            .chain(
                self.buildings
                    .iter()
                    .filter(|b| b.owner_culture_id.is_none())
                    .map(|b| b.center()),
            )
            .collect();

        let mut claimed_indices = Vec::new();
        for (idx, secret) in self.map.secrets.iter().enumerate() {
            if secret.claimed {
                continue;
            }
            let sx = secret.x as f32 + 0.5;
            let sy = secret.y as f32 + 0.5;
            if player_probes.iter().any(|&(px, py)| {
                let dx = px - sx;
                let dy = py - sy;
                dx * dx + dy * dy <= 3.6 * 3.6
            }) {
                claimed_indices.push(idx);
            }
        }

        for idx in claimed_indices {
            let (sx, sy, name, gold, res_reward, rev_rad) = {
                let s = &mut self.map.secrets[idx];
                s.claimed = true;
                (
                    s.x as f32 + 0.5,
                    s.y as f32 + 0.5,
                    s.name.clone(),
                    s.gold_reward,
                    s.resource_reward.clone(),
                    s.reveal_radius,
                )
            };

            self.economy.gold += gold as f32;
            let mut reward_parts = vec![format!("+{} Gold", gold)];
            if let Some((res_id, amt)) = res_reward {
                if self.registry.resources.contains_key(&res_id) {
                    *self.stockpile.entry(res_id.clone()).or_insert(0) += amt;
                    let rname = self
                        .registry
                        .resources
                        .get(&res_id)
                        .map(|r| r.name.as_str())
                        .unwrap_or(res_id.as_str());
                    reward_parts.push(format!("+{} {}", amt, rname));
                }
            }
            if rev_rad > 0.0 {
                self.map.reveal_radius(sx, sy, rev_rad);
            }
            let summary = reward_parts.join(", ");
            self.pending_events.push(SimEvent::FloatingText {
                x: sx,
                y: sy,
                text: format!("{} ({})", name, summary),
                color: [1.0, 0.88, 0.34],
            });
            self.pending_events.push(SimEvent::BannerNotice {
                text: format!("Secret Discovered — {}: {}!", name, summary),
            });
        }

        // 2. Periodic randomised archipelago world events (flotsam, trade winds, bounties)
        self.random_event_timer -= dt;
        if self.random_event_timer <= 0.0 {
            let h = self
                .seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add((self.sim_time as u64).wrapping_mul(1442695040888963407));
            self.random_event_timer = 155.0 + (h % 95) as f32;

            let (hx, hy) = self.map.starter_hub_tile;
            match (h >> 12) % 5 {
                0 => {
                    // Spawn a fresh drifting flotsam/shipwreck secret in explored or coastal water
                    let unclaimed = self.map.secrets.iter().filter(|s| !s.claimed).count();
                    if unclaimed < 28 {
                        let mut placed = None;
                        for step in 0..48u64 {
                            let rx = (((h.wrapping_add(step * 73)) % (self.map.width as u64 - 6)) + 3) as u16;
                            let ry = (((h.wrapping_add(step * 137)) % (self.map.height as u64 - 6)) + 3) as u16;
                            let t = self.map.get(rx, ry);
                            if t.terrain.is_water() && t.explored {
                                placed = Some((rx, ry));
                                break;
                            }
                        }
                        if let Some((rx, ry)) = placed {
                            let next_id = self.map.secrets.iter().map(|s| s.id).max().unwrap_or(0) + 1;
                            self.map.secrets.push(MapSecret {
                                id: next_id,
                                kind: SecretKind::Shipwreck,
                                x: rx,
                                y: ry,
                                name: "Drifting Merchant Flotsam".to_string(),
                                claimed: false,
                                gold_reward: 320,
                                resource_reward: Some(("tools".to_string(), 14)),
                                reveal_radius: 10.0,
                            });
                            self.pending_events.push(SimEvent::BannerNotice {
                                text: format!(
                                    "Lookout Report: Drifting Merchant Flotsam spotted at ({}, {}) — send a ship to salvage it!",
                                    rx, ry
                                ),
                            });
                        }
                    }
                }
                1 => {
                    // Favourable Trade Winds
                    let bonus = 240 + ((h >> 20) % 220) as i32;
                    self.economy.gold += bonus as f32;
                    self.pending_events.push(SimEvent::FloatingText {
                        x: hx as f32 + 1.5,
                        y: hy as f32 + 1.0,
                        text: format!("Trade Winds +{}g", bonus),
                        color: [1.0, 0.90, 0.35],
                    });
                    self.pending_events.push(SimEvent::BannerNotice {
                        text: format!(
                            "Favourable Trade Winds: A passing Hanseatic convoy paid +{} Gold in harbour duties!",
                            bonus
                        ),
                    });
                }
                2 => {
                    // Bountiful Fish Run
                    *self.stockpile.entry("fish".to_string()).or_insert(0) += 22;
                    self.pending_events.push(SimEvent::BannerNotice {
                        text: "Bountiful Fish Run: Silver herring flooded the bay (+22 Fish delivered to Contor)!".to_string(),
                    });
                }
                3 => {
                    // Travelling Guild Artisans
                    *self.stockpile.entry("tools".to_string()).or_insert(0) += 10;
                    *self.stockpile.entry("bricks".to_string()).or_insert(0) += 14;
                    self.pending_events.push(SimEvent::BannerNotice {
                        text: "Travelling Guild Artisans docked at your harbour (+10 Tools, +14 Bricks)!".to_string(),
                    });
                }
                _ => {
                    // Drift Timber & Salvage
                    *self.stockpile.entry("wood".to_string()).or_insert(0) += 30;
                    self.pending_events.push(SimEvent::BannerNotice {
                        text: "Storm Salvage: Seasoned oak timbers washed ashore (+30 Wood)!".to_string(),
                    });
                }
            }
        }
    }

    /// How much the realm's merchant fleet multiplies trade-pact income: each ship with a
    /// `trade_dividend_bonus` (the East Indiaman) adds its share, up to two and a half times.
    pub fn fleet_trade_multiplier(&self) -> f32 {
        let bonus: f32 = self
            .units
            .iter()
            .filter(|u| u.faction == UnitFaction::Player && u.hp > 0)
            .filter_map(|u| self.registry.professions.get(&u.profession_id))
            .map(|p| p.trade_dividend_bonus)
            .sum();
        let pirates = if self.pirates_lurking() {
            crate::pirates::PIRATE_TRADE_SHARE
        } else {
            1.0
        };
        (1.0 + bonus.clamp(0.0, 1.5)) * pirates
    }

    fn find_nearest_walkable_land(&self, sx: u16, sy: u16) -> Option<(u16, u16)> {
        let mut best: Option<(f32, u16, u16)> = None;
        let x0 = sx.saturating_sub(6);
        let y0 = sy.saturating_sub(6);
        let x1 = (sx + 6).min(self.map.width.saturating_sub(1));
        let y1 = (sy + 6).min(self.map.height.saturating_sub(1));
        for y in y0..=y1 {
            for x in x0..=x1 {
                let t = self.map.get(x, y);
                if t.terrain.is_walkable_land() && t.building_id.is_none() {
                    let d2 = (x as f32 - sx as f32).powi(2) + (y as f32 - sy as f32).powi(2);
                    if best.map_or(true, |(bd, _, _)| d2 < bd) {
                        best = Some((d2, x, y));
                    }
                }
            }
        }
        best.map(|(_, x, y)| (x, y))
    }

    fn setup_ai_cultures(&mut self) {
        let (hx, hy) = self.map.starter_hub_tile;
        let starter_island = self.map.get(hx, hy).island_id;
        let (rx, ry) = self.map.raider_camp_tile;
        let raider_island = self.map.get(rx, ry).island_id;

        let mut island_stats: HashMap<u16, (u64, u64, usize)> = HashMap::new();
        for t in &self.map.tiles {
            if t.island_id > 0
                && t.island_id != starter_island
                && t.terrain.is_buildable_land()
                && t.building_id.is_none()
            {
                let e = island_stats.entry(t.island_id).or_insert((0, 0, 0));
                e.0 += t.x as u64;
                e.1 += t.y as u64;
                e.2 += 1;
            }
        }

        let mut candidate_islands: Vec<(u16, f32, f32, usize)> = island_stats
            .into_iter()
            .filter(|(iid, (_, _, cnt))| *cnt >= 26 && (*iid != raider_island || self.map.width <= 80))
            .map(|(iid, (sx, sy, cnt))| (iid, sx as f32 / cnt as f32, sy as f32 / cnt as f32, cnt))
            .collect();
        candidate_islands.sort_by(|a, b| b.3.cmp(&a.3).then_with(|| a.0.cmp(&b.0)));

        let max_cultures = match self.map.width {
            0..=85 => 1,
            86..=150 => 2,
            151..=220 => 3,
            221..=280 => 4,
            _ => 5,
        };

        for (idx, (iid, cx, cy, _)) in candidate_islands.into_iter().take(max_cultures).enumerate() {
            let tpl = &CULTURE_TEMPLATES[idx % CULTURE_TEMPLATES.len()];
            let cid = idx as u32 + 1;
            let hub_tile = self.map.find_coastal_site(iid, cx, cy);

            self.cultures.push(AiCulture {
                id: cid,
                name: tpl.name.to_string(),
                leader_name: tpl.leader.to_string(),
                motto: tpl.motto.to_string(),
                island_id: iid,
                hub_tile,
                color: tpl.color,
                relation: DiplomaticRelation::Neutral,
                attitude: 52,
                discovered: false,
                population: 28 + (idx as i32) * 8,
                tier_id: "settlers".to_string(),
                treasury: 900.0,
                specialty_export: tpl.export.to_string(),
                desired_import: tpl.import.to_string(),
                development_timer: 18.0 + idx as f32 * 5.0,
                trade_income_timer: 14.0,
                garrison_timer: 0.0,
                capitulated: false,
                defeated: false,
                tribute_per_min: 0.0,
                war_damage_taken: 0,
            });

            self.place_ai_building(cid, iid, "warehouse", hub_tile.0, hub_tile.1);
            for (def_id, ox, oy) in [
                ("marketplace", 3i32, -3i32),
                ("pioneer_house", 2, 1),
                ("pioneer_house", 5, -1),
                ("pioneer_house", 4, 2),
                ("watchtower", -2, -2),
            ] {
                self.place_ai_building_near(cid, iid, def_id, hub_tile.0 as i32 + ox, hub_tile.1 as i32 + oy);
            }

            let (wx, wy) = self.map.find_water_near(hub_tile.0, hub_tile.1);
            if let Some(uid) = self.spawn_unit(
                "trade_ship",
                UnitFaction::Culture(cid),
                wx as f32 + 0.5,
                wy as f32 + 0.5,
            ) {
                if let Some(u) = self.units.iter_mut().find(|u| u.id == uid) {
                    u.color = tpl.color;
                    u.name = format!("{} Vessel", tpl.name);
                }
            }
        }
    }

    fn place_ai_building(
        &mut self,
        culture_id: u32,
        island_id: u16,
        def_id: &str,
        tx: u16,
        ty: u16,
    ) -> Option<u32> {
        let def = self.registry.buildings.get(def_id)?.clone();
        let w = def.footprint[0] as u16;
        let h = def.footprint[1] as u16;
        if tx + w > self.map.width || ty + h > self.map.height {
            return None;
        }
        for dy in 0..h {
            for dx in 0..w {
                let t = self.map.get(tx + dx, ty + dy);
                if t.island_id != island_id
                    || !t.terrain.is_buildable_land()
                    || t.building_id.is_some()
                    || t.has_road
                {
                    return None;
                }
            }
        }
        let id = self.alloc_id();
        for dy in 0..h {
            for dx in 0..w {
                let t = self.map.get_mut(tx + dx, ty + dy);
                t.building_id = Some(id);
                if t.terrain == TerrainKind::Forest {
                    t.terrain = TerrainKind::Grass;
                    t.resource_remaining = 0;
                }
            }
        }
        let house = if def.is_housing {
            Some(HouseState {
                tier_id: "settlers".to_string(),
                residents: 10.0,
                need_satisfaction: BTreeMap::new(),
                services_in_range: Vec::new(),
                stalls_in_range: Vec::new(),
                missing_for_upgrade: Vec::new(),
                market_buy_timer: 1.0,
                beauty: 0.0,
            })
        } else {
            None
        };
        self.buildings.push(BuildingEntity {
            id,
            def_id: def.id,
            tile_x: tx,
            tile_y: ty,
            width: def.footprint[0],
            height: def.footprint[1],
            island_id,
            hp: def.max_hp,
            max_hp: def.max_hp,
            paused: false,
            connected_to_market: true,
            road_connected_to_marketplace: true,
            road_connected_to_hub: true,
            connectivity_warning: None,
            work_progress: 0.0,
            speed_multiplier: 1.0,
            output_buffer: BTreeMap::new(),
            behavior_cooldown: 0.0,
            house,
            train_queue: Vec::new(),
            rally_point: None,
            owner_culture_id: Some(culture_id),
            last_damage_time: 0.0,
            burning: 0.0,
            fever: 0.0,
            fever_since: 0.0,
            stage: 0,
            raising: 0.0,
        });
        Some(id)
    }

    fn place_ai_building_near(
        &mut self,
        culture_id: u32,
        island_id: u16,
        def_id: &str,
        cx: i32,
        cy: i32,
    ) -> Option<u32> {
        let mut cands = Vec::new();
        for dy in -5_i32..=5 {
            for dx in -5_i32..=5 {
                let tx = (cx + dx).clamp(1, self.map.width as i32 - 4) as u16;
                let ty = (cy + dy).clamp(1, self.map.height as i32 - 4) as u16;
                cands.push((dx * dx + dy * dy, tx, ty));
            }
        }
        cands.sort_by_key(|c| c.0);
        for (_, tx, ty) in cands {
            if let Some(id) = self.place_ai_building(culture_id, island_id, def_id, tx, ty) {
                return Some(id);
            }
        }
        None
    }

    fn step_ai_cultures(&mut self, dt: f32) {
        let mut newly_discovered: Vec<String> = Vec::new();
        let mut grow_actions: Vec<(u32, u16, (u16, u16), String)> = Vec::new();
        let mut trade_gold = 0.0_f32;
        let fleet = self.fleet_trade_multiplier();
        // (culture id, Contor tile, colour, already standing) for defenders mustered this tick
        let mut musters: Vec<(u32, (u16, u16), [f32; 3], usize)> = Vec::new();

        for c in &mut self.cultures {
            if c.defeated {
                continue;
            }
            if !c.discovered {
                let (hx, hy) = c.hub_tile;
                let mut seen = false;
                'check_seen: for dy in -7_i32..=7 {
                    for dx in -7_i32..=7 {
                        let tx = (hx as i32 + dx).clamp(0, self.map.width as i32 - 1) as u16;
                        let ty = (hy as i32 + dy).clamp(0, self.map.height as i32 - 1) as u16;
                        if self.map.get(tx, ty).explored {
                            seen = true;
                            break 'check_seen;
                        }
                    }
                }
                if seen {
                    c.discovered = true;
                    newly_discovered.push(format!("{} ({})", c.name, c.leader_name));
                }
            }

            // At war a culture musters defenders at its Contor while its treasury lasts.
            if c.relation == DiplomaticRelation::War && !c.capitulated {
                c.garrison_timer -= dt;
                if c.garrison_timer <= 0.0 {
                    c.garrison_timer = 12.0;
                    let cap = (3 + c.population / 60).clamp(3, 10) as usize;
                    let standing = self
                        .units
                        .iter()
                        .filter(|u| {
                            u.faction == UnitFaction::Culture(c.id)
                                && !u.is_ship
                                && !u.is_flying
                                && u.hp > 0
                        })
                        .count();
                    if standing < cap && c.treasury >= 45.0 {
                        c.treasury -= 45.0;
                        musters.push((c.id, c.hub_tile, c.color, standing));
                    }
                }
            }

            c.development_timer -= dt;
            if c.development_timer <= 0.0 {
                c.development_timer = 24.0;
                c.population += 6;
                c.treasury += c.population as f32 * 0.6;
                // Rival towns climb the same ladder as the player, as far as the packs reach.
                const RIVAL_LADDER: [(&str, i32); 6] = [
                    ("engineers", 440),
                    ("machinists", 320),
                    ("notables", 220),
                    ("merchants", 130),
                    ("citizens", 80),
                    ("settlers", 0),
                ];
                c.tier_id = RIVAL_LADDER
                    .iter()
                    .find(|(id, min_pop)| {
                        c.population >= *min_pop && self.registry.tiers.contains_key(*id)
                    })
                    .map(|(id, _)| id.to_string())
                    .unwrap_or_else(|| "settlers".to_string());
                // Towns only grow and rebuild in peacetime.
                if c.relation != DiplomaticRelation::War {
                    grow_actions.push((c.id, c.island_id, c.hub_tile, c.tier_id.clone()));
                }
            }

            if matches!(
                c.relation,
                DiplomaticRelation::TradePact
                    | DiplomaticRelation::Alliance
                    | DiplomaticRelation::Vassal
            ) {
                c.trade_income_timer -= dt;
                if c.trade_income_timer <= 0.0 {
                    c.trade_income_timer = 15.0;
                    trade_gold += match c.relation {
                        DiplomaticRelation::Alliance => 22.0 * fleet,
                        DiplomaticRelation::Vassal => c.tribute_per_min / 4.0,
                        _ => 12.0 * fleet,
                    };
                }
            }
        }

        for (cid, hub, color, standing) in musters {
            let Some((gx, gy)) = self.find_nearest_walkable_land(hub.0, hub.1) else {
                continue;
            };
            // Every third defender is a crossbowman where the packs provide one.
            let prof = if standing % 3 == 2 && self.registry.professions.contains_key("crossbowman")
            {
                "crossbowman"
            } else {
                "militiaman"
            };
            let jitter = (standing % 4) as f32 * 0.22 - 0.33;
            if let Some(uid) = self.spawn_unit(
                prof,
                UnitFaction::Culture(cid),
                gx as f32 + 0.5 + jitter,
                gy as f32 + 0.5 - jitter,
            ) {
                if let Some(u) = self.units.iter_mut().find(|u| u.id == uid) {
                    u.color = color;
                }
            }
        }

        for label in newly_discovered {
            self.chronicle_note(
                ChronicleKind::Discovery,
                "A New People",
                format!("Our sailors met {} across the water.", label),
            );
            self.pending_events.push(SimEvent::BannerNotice {
                text: format!(
                    "New Culture Encountered: {}! Open Diplomacy in the top bar.",
                    label
                ),
            });
        }

        if trade_gold > 0.0 {
            self.economy.gold += trade_gold;
            let (hx, hy) = self.map.starter_hub_tile;
            self.pending_events.push(SimEvent::FloatingText {
                x: hx as f32 + 1.5,
                y: hy as f32 + 1.5,
                text: format!("Trade & Tribute +{}g", trade_gold as i32),
                color: [0.42, 0.92, 0.66],
            });
        }

        for (cid, iid, hub, tier_id) in grow_actions {
            let house_count = self
                .buildings
                .iter()
                .filter(|b| b.owner_culture_id == Some(cid) && b.house.is_some())
                .count();
            for b in &mut self.buildings {
                if b.owner_culture_id == Some(cid) {
                    if let Some(h) = &mut b.house {
                        h.tier_id = tier_id.clone();
                    }
                }
            }
            if house_count < 8 {
                let ox = ((house_count as i32 * 3) % 9) - 3;
                let oy = ((house_count as i32 * 2) % 7) - 3;
                self.place_ai_building_near(
                    cid,
                    iid,
                    "pioneer_house",
                    hub.0 as i32 + ox,
                    hub.1 as i32 + oy,
                );
            }
        }
    }
}

fn compute_npc_state_revision(
    complaints: &[String],
    loneliness: f32,
    energy: f32,
    has_tavern: bool,
    has_chapel: bool,
    raiders_alive: bool,
) -> u64 {
    let mut h: u64 = 14695981039346656037;
    let mix = |h: &mut u64, byte: u8| {
        *h ^= byte as u64;
        *h = h.wrapping_mul(1099511628211);
    };
    // Quantize continuous meters into coarse bands so tiny float drift doesn't trigger re-queries
    mix(&mut h, (loneliness * 4.0).floor().clamp(0.0, 4.0) as u8);
    mix(&mut h, (energy * 3.0).floor().clamp(0.0, 3.0) as u8);
    mix(&mut h, has_tavern as u8);
    mix(&mut h, has_chapel as u8);
    mix(&mut h, raiders_alive as u8);
    for c in complaints {
        mix(&mut h, 0xFF);
        for b in c.as_bytes() {
            mix(&mut h, *b);
        }
    }
    h
}
