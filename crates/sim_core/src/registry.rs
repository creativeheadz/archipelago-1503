use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::path::{Path, PathBuf};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum RegistryError {
    #[error("I/O error reading pack data at {path}: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("TOML parse error in {path}: {source}")]
    Toml {
        path: PathBuf,
        #[source]
        source: toml::de::Error,
    },
    #[error("Validation error: {0}")]
    Validation(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PackManifest {
    pub id: String,
    pub name: String,
    pub version: String,
    #[serde(default)]
    pub author: String,
    #[serde(default)]
    pub description: String,
    #[serde(default = "default_load_order")]
    pub load_order: i32,
    #[serde(default = "default_true")]
    pub enabled_by_default: bool,
    #[serde(skip)]
    pub folder_name: String,
}

fn default_load_order() -> i32 {
    100
}
fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ResourceCategory {
    Raw,
    Processed,
    Food,
    Consumer,
    Strategic,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResourceDef {
    pub id: String,
    pub name: String,
    pub category: ResourceCategory,
    #[serde(default = "default_price")]
    pub market_price: i32,
    #[serde(default)]
    pub starting_amount: i32,
    #[serde(default = "default_color")]
    pub color: [f32; 3],
}

fn default_price() -> i32 {
    10
}
fn default_color() -> [f32; 3] {
    [0.7, 0.7, 0.7]
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProfessionRole {
    Harvester,
    Crafter,
    Carrier,
    Vendor,
    Scholar,
    Villager,
    Soldier,
    Scout,
    Ship,
    Aircraft,
    Raider,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProfessionDef {
    pub id: String,
    pub name: String,
    pub role: ProfessionRole,
    #[serde(default = "default_speed")]
    pub move_speed: f32,
    #[serde(default = "default_carry")]
    pub carry_capacity: i32,
    #[serde(default)]
    pub transport_capacity: u8,
    #[serde(default = "default_work_dur")]
    pub work_duration: f32,
    #[serde(default)]
    pub target_terrain: Option<String>,
    #[serde(default = "default_hp")]
    pub max_hp: i32,
    #[serde(default)]
    pub attack_damage: i32,
    #[serde(default = "default_range")]
    pub attack_range: f32,
    #[serde(default = "default_cd")]
    pub attack_cooldown: f32,
    /// Share of `attack_damage` this unit deals to buildings (1.0 = full, crossbows far less).
    #[serde(default = "default_building_damage_mult")]
    pub building_damage_mult: f32,
    #[serde(default = "default_train_time")]
    pub train_time: f32,
    #[serde(default)]
    pub train_cost: BTreeMap<String, i32>,
    #[serde(default = "default_color")]
    pub color: [f32; 3],
    #[serde(default)]
    pub model: Option<String>,
    #[serde(default = "default_model_scale")]
    pub model_scale: f32,
    #[serde(default)]
    pub model_yaw_deg: f32,
    #[serde(default)]
    pub description: String,
}

fn default_model_scale() -> f32 {
    1.0
}

fn default_speed() -> f32 {
    2.2
}
fn default_carry() -> i32 {
    1
}
fn default_work_dur() -> f32 {
    3.5
}
fn default_hp() -> i32 {
    50
}
fn default_range() -> f32 {
    1.2
}
fn default_cd() -> f32 {
    1.2
}
fn default_train_time() -> f32 {
    8.0
}
fn default_building_damage_mult() -> f32 {
    1.0
}
fn default_building_hp() -> i32 {
    500
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BuildingCategory {
    Infrastructure,
    Housing,
    Gathering,
    Food,
    Processing,
    Civic,
    Military,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PlacementRule {
    Land,
    Coast,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BuildingDef {
    pub id: String,
    pub name: String,
    pub category: BuildingCategory,
    #[serde(default = "default_footprint")]
    pub footprint: [u8; 2],
    #[serde(default = "default_placement")]
    pub placement: PlacementRule,
    #[serde(default)]
    pub required_nearby_terrain: Option<String>,
    #[serde(default = "default_nearby_radius")]
    pub nearby_radius: f32,
    #[serde(default)]
    pub gold_cost: i32,
    #[serde(default)]
    pub resource_cost: BTreeMap<String, i32>,
    #[serde(default)]
    pub upkeep_per_min: f32,
    #[serde(default)]
    pub influence_radius: f32,
    #[serde(default)]
    pub service_tags: Vec<String>,
    #[serde(default)]
    pub sells_resources: Vec<String>,
    #[serde(default)]
    pub spawns_carriers: u8,
    #[serde(default)]
    pub carrier_profession: Option<String>,
    #[serde(default)]
    pub is_housing: bool,
    #[serde(default)]
    pub starting_tier: Option<String>,
    #[serde(default)]
    pub profession: Option<String>,
    #[serde(default)]
    pub cycle_seconds: f32,
    #[serde(default)]
    pub inputs: BTreeMap<String, i32>,
    #[serde(default)]
    pub outputs: BTreeMap<String, i32>,
    #[serde(default)]
    pub trainable_units: Vec<String>,
    #[serde(default)]
    pub unlock_min_pop: i32,
    #[serde(default)]
    pub unlock_tier: Option<String>,
    #[serde(default)]
    pub unlock_required_buildings: Vec<String>,
    #[serde(default)]
    pub behavior_id: Option<String>,
    #[serde(default = "default_archetype")]
    pub archetype: String,
    #[serde(default)]
    pub model: Option<String>,
    #[serde(default = "default_model_scale")]
    pub model_scale: f32,
    #[serde(default)]
    pub model_yaw_deg: f32,
    #[serde(default)]
    pub model_offset: [f32; 3],
    #[serde(default)]
    pub smoke_offset: Option<[f32; 3]>,
    /// Hit points of a finished building; it collapses when attackers reduce them to zero.
    #[serde(default = "default_building_hp")]
    pub max_hp: i32,
    /// For `archetype = "road"`: a paved surface that may also be laid over an existing Dirt Road.
    #[serde(default)]
    pub paved: bool,
    #[serde(default = "default_color")]
    pub color: [f32; 3],
    #[serde(default)]
    pub description: String,
}

fn default_footprint() -> [u8; 2] {
    [2, 2]
}
fn default_placement() -> PlacementRule {
    PlacementRule::Land
}
fn default_nearby_radius() -> f32 {
    5.0
}
fn default_archetype() -> String {
    "workshop".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TierNeedDef {
    pub resource_or_tag: String,
    pub rate_per_10_pop_per_min: f32,
    #[serde(default = "default_true")]
    pub required_for_upgrade: bool,
    #[serde(default = "default_price")]
    pub stall_price_gold: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TierServiceNeedDef {
    pub service_tag: String,
    #[serde(default = "default_true")]
    pub required_for_upgrade: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CitizenTierDef {
    pub id: String,
    pub name: String,
    pub order: u32,
    pub max_residents_per_house: i32,
    pub base_tax_per_pop_per_min: f32,
    #[serde(default)]
    pub next_tier_id: Option<String>,
    #[serde(default)]
    pub min_island_pop_for_upgrade: i32,
    #[serde(default)]
    pub upgrade_cost: BTreeMap<String, i32>,
    #[serde(default)]
    pub required_buildings: Vec<String>,
    #[serde(default)]
    pub needs: Vec<TierNeedDef>,
    #[serde(default)]
    pub service_needs: Vec<TierServiceNeedDef>,
    #[serde(default = "default_roof")]
    pub roof_color: [f32; 3],
    #[serde(default = "default_wall")]
    pub wall_color: [f32; 3],
}

fn default_roof() -> [f32; 3] {
    [0.65, 0.45, 0.30]
}
fn default_wall() -> [f32; 3] {
    [0.82, 0.78, 0.68]
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TierPatchDef {
    pub target_tier_id: String,
    #[serde(default)]
    pub set_next_tier_id: Option<String>,
    #[serde(default)]
    pub add_needs: Vec<TierNeedDef>,
    #[serde(default)]
    pub add_service_needs: Vec<TierServiceNeedDef>,
    #[serde(default)]
    pub add_required_buildings: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum TechEffect {
    ProductionSpeed {
        target_building: String,
        multiplier: f32,
    },
    CarrierSpeed {
        multiplier: f32,
    },
    TaxBonus {
        multiplier: f32,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TechDef {
    pub id: String,
    pub name: String,
    pub required_building: String,
    #[serde(default)]
    pub gold_cost: i32,
    #[serde(default)]
    pub resource_cost: BTreeMap<String, i32>,
    #[serde(default = "default_research_secs")]
    pub research_seconds: f32,
    pub effect: TechEffect,
    #[serde(default)]
    pub description: String,
}

fn default_research_secs() -> f32 {
    12.0
}

#[derive(Debug, Default, Deserialize)]
struct ResourcesFile {
    #[serde(default)]
    resources: Vec<ResourceDef>,
}

#[derive(Debug, Default, Deserialize)]
struct ProfessionsFile {
    #[serde(default)]
    professions: Vec<ProfessionDef>,
}

#[derive(Debug, Default, Deserialize)]
struct BuildingsFile {
    #[serde(default)]
    buildings: Vec<BuildingDef>,
}

#[derive(Debug, Default, Deserialize)]
struct TiersFile {
    #[serde(default)]
    tiers: Vec<CitizenTierDef>,
    #[serde(default)]
    tier_patches: Vec<TierPatchDef>,
}

#[derive(Debug, Default, Deserialize)]
struct TechsFile {
    #[serde(default)]
    techs: Vec<TechDef>,
}

/// Central plug-and-play registry built by layering enabled TOML packs.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContentRegistry {
    pub discovered_packs: Vec<PackManifest>,
    pub enabled_pack_ids: Vec<String>,
    pub resources: BTreeMap<String, ResourceDef>,
    pub professions: BTreeMap<String, ProfessionDef>,
    pub buildings: BTreeMap<String, BuildingDef>,
    pub building_order: Vec<String>,
    pub tiers: BTreeMap<String, CitizenTierDef>,
    pub tier_order: Vec<String>,
    pub techs: BTreeMap<String, TechDef>,
    pub tech_order: Vec<String>,
    /// Tracks which pack contributed each entry for the in-game Plug-and-Play Inspector.
    pub source_pack_of_building: HashMap<String, String>,
    pub source_pack_of_profession: HashMap<String, String>,
    pub source_pack_of_resource: HashMap<String, String>,
}

/// Pack ids written into saves before v0.2.9, mapped to the ids those packs carry today.
const LEGACY_PACK_IDS: &[(&str, &str)] = &[
    ("anno1503_pilot", "dawn"),
    ("aoe_forge_academy", "forge_academy"),
];

/// Resolves a pack id from an older save to its current id (unknown ids pass through unchanged).
pub fn canonical_pack_id(id: &str) -> &str {
    LEGACY_PACK_IDS
        .iter()
        .find(|(old, _)| *old == id)
        .map(|(_, new)| *new)
        .unwrap_or(id)
}

impl ContentRegistry {
    /// The foundation pack every world needs: the discovered pack with the lowest load order.
    pub fn base_pack_id(&self) -> Option<&str> {
        self.discovered_packs.first().map(|p| p.id.as_str())
    }

    pub fn discover_packs(packs_dir: &Path) -> Result<Vec<PackManifest>, RegistryError> {
        let mut manifests = Vec::new();
        if !packs_dir.exists() {
            return Err(RegistryError::Validation(format!(
                "Packs directory does not exist: {}",
                packs_dir.display()
            )));
        }

        let entries = fs::read_dir(packs_dir).map_err(|e| RegistryError::Io {
            path: packs_dir.to_path_buf(),
            source: e,
        })?;

        for entry in entries.flatten() {
            let path = entry.path();
            if !path.is_dir() {
                continue;
            }
            let manifest_path = path.join("pack.toml");
            if !manifest_path.exists() {
                continue;
            }
            let raw = fs::read_to_string(&manifest_path).map_err(|e| RegistryError::Io {
                path: manifest_path.clone(),
                source: e,
            })?;
            let mut manifest: PackManifest =
                toml::from_str(&raw).map_err(|e| RegistryError::Toml {
                    path: manifest_path,
                    source: e,
                })?;
            manifest.folder_name = entry.file_name().to_string_lossy().into_owned();
            manifests.push(manifest);
        }

        manifests.sort_by(|a, b| {
            a.load_order
                .cmp(&b.load_order)
                .then_with(|| a.id.cmp(&b.id))
        });
        Ok(manifests)
    }

    pub fn load_from_dir(
        packs_dir: &Path,
        explicit_enabled_ids: Option<&[String]>,
    ) -> Result<Self, RegistryError> {
        let discovered = Self::discover_packs(packs_dir)?;
        let enabled_ids: Vec<String> = match explicit_enabled_ids {
            Some(ids) => ids.to_vec(),
            None => discovered
                .iter()
                .filter(|p| p.enabled_by_default)
                .map(|p| p.id.clone())
                .collect(),
        };

        let mut resources = BTreeMap::new();
        let mut professions = BTreeMap::new();
        let mut buildings = BTreeMap::new();
        let mut building_order = Vec::new();
        let mut tiers = BTreeMap::new();
        let mut tier_patches = Vec::new();
        let mut techs = BTreeMap::new();
        let mut tech_order = Vec::new();
        let mut source_pack_of_building = HashMap::new();
        let mut source_pack_of_profession = HashMap::new();
        let mut source_pack_of_resource = HashMap::new();

        for pack in &discovered {
            if !enabled_ids.contains(&pack.id) {
                continue;
            }
            let dir = packs_dir.join(&pack.folder_name);

            if let Some(rf) = read_optional_toml::<ResourcesFile>(&dir.join("resources.toml"))? {
                for r in rf.resources {
                    source_pack_of_resource.insert(r.id.clone(), pack.id.clone());
                    resources.insert(r.id.clone(), r);
                }
            }

            if let Some(pf) = read_optional_toml::<ProfessionsFile>(&dir.join("professions.toml"))? {
                for p in pf.professions {
                    source_pack_of_profession.insert(p.id.clone(), pack.id.clone());
                    professions.insert(p.id.clone(), p);
                }
            }

            if let Some(bf) = read_optional_toml::<BuildingsFile>(&dir.join("buildings.toml"))? {
                for b in bf.buildings {
                    if !buildings.contains_key(&b.id) {
                        building_order.push(b.id.clone());
                    }
                    source_pack_of_building.insert(b.id.clone(), pack.id.clone());
                    buildings.insert(b.id.clone(), b);
                }
            }

            if let Some(tf) = read_optional_toml::<TiersFile>(&dir.join("tiers.toml"))? {
                for t in tf.tiers {
                    tiers.insert(t.id.clone(), t);
                }
                tier_patches.extend(tf.tier_patches);
            }

            if let Some(tf) = read_optional_toml::<TechsFile>(&dir.join("techs.toml"))? {
                for tech in tf.techs {
                    if !techs.contains_key(&tech.id) {
                        tech_order.push(tech.id.clone());
                    }
                    techs.insert(tech.id.clone(), tech);
                }
            }
        }

        // Apply plug-and-play tier patches from later packs!
        for patch in tier_patches {
            if let Some(tier) = tiers.get_mut(&patch.target_tier_id) {
                if let Some(next_id) = patch.set_next_tier_id {
                    tier.next_tier_id = Some(next_id);
                }
                for need in patch.add_needs {
                    if !tier
                        .needs
                        .iter()
                        .any(|n| n.resource_or_tag == need.resource_or_tag)
                    {
                        tier.needs.push(need);
                    }
                }
                for s in patch.add_service_needs {
                    if !tier
                        .service_needs
                        .iter()
                        .any(|x| x.service_tag == s.service_tag)
                    {
                        tier.service_needs.push(s);
                    }
                }
                for req in patch.add_required_buildings {
                    if !tier.required_buildings.contains(&req) {
                        tier.required_buildings.push(req);
                    }
                }
            }
        }

        let mut tier_vec: Vec<_> = tiers.values().collect();
        tier_vec.sort_by_key(|t| t.order);
        let tier_order = tier_vec.into_iter().map(|t| t.id.clone()).collect();

        let reg = Self {
            discovered_packs: discovered,
            enabled_pack_ids: enabled_ids,
            resources,
            professions,
            buildings,
            building_order,
            tiers,
            tier_order,
            techs,
            tech_order,
            source_pack_of_building,
            source_pack_of_profession,
            source_pack_of_resource,
        };
        reg.validate()?;
        Ok(reg)
    }

    pub fn validate(&self) -> Result<(), RegistryError> {
        for b in self.buildings.values() {
            if let Some(prof) = &b.profession {
                if !self.professions.contains_key(prof) {
                    return Err(RegistryError::Validation(format!(
                        "Building '{}' references unknown profession '{}'",
                        b.id, prof
                    )));
                }
            }
            if let Some(cp) = &b.carrier_profession {
                if !self.professions.contains_key(cp) {
                    return Err(RegistryError::Validation(format!(
                        "Building '{}' references unknown carrier_profession '{}'",
                        b.id, cp
                    )));
                }
            }
            for res_id in b.inputs.keys().chain(b.outputs.keys()).chain(b.resource_cost.keys()) {
                if !self.resources.contains_key(res_id) {
                    return Err(RegistryError::Validation(format!(
                        "Building '{}' references unknown resource '{}'",
                        b.id, res_id
                    )));
                }
            }
            for unit_id in &b.trainable_units {
                if !self.professions.contains_key(unit_id) {
                    return Err(RegistryError::Validation(format!(
                        "Building '{}' references unknown trainable unit '{}'",
                        b.id, unit_id
                    )));
                }
            }
            for req_b in &b.unlock_required_buildings {
                if !self.buildings.contains_key(req_b) {
                    return Err(RegistryError::Validation(format!(
                        "Building '{}' requires unknown building '{}'",
                        b.id, req_b
                    )));
                }
            }
        }
        for tier in self.tiers.values() {
            if let Some(next_id) = &tier.next_tier_id {
                if !self.tiers.contains_key(next_id) {
                    return Err(RegistryError::Validation(format!(
                        "Tier '{}' points to unknown next_tier_id '{}'",
                        tier.id, next_id
                    )));
                }
            }
            for req_b in &tier.required_buildings {
                if !self.buildings.contains_key(req_b) {
                    return Err(RegistryError::Validation(format!(
                        "Tier '{}' requires unknown building '{}'",
                        tier.id, req_b
                    )));
                }
            }
        }
        Ok(())
    }

    pub fn tier_rank(&self, tier_id: &str) -> u32 {
        self.tiers.get(tier_id).map(|t| t.order).unwrap_or(0)
    }

    /// Resolves whether a resource ID matches either a specific resource ID or a category tag (e.g. "food").
    pub fn matching_resources(&self, resource_or_tag: &str) -> Vec<&ResourceDef> {
        if let Some(exact) = self.resources.get(resource_or_tag) {
            return vec![exact];
        }
        self.resources
            .values()
            .filter(|r| match resource_or_tag {
                "food" => r.category == ResourceCategory::Food,
                "raw" => r.category == ResourceCategory::Raw,
                "processed" => r.category == ResourceCategory::Processed,
                "consumer" => r.category == ResourceCategory::Consumer,
                "strategic" => r.category == ResourceCategory::Strategic,
                _ => false,
            })
            .collect()
    }

    /// Cost in Gold to buy 1 unit of a resource from the visiting merchant at a Coastal Contor.
    pub fn resource_buy_price(&self, resource_id: &str) -> i32 {
        let base = self
            .resources
            .get(resource_id)
            .map(|r| r.market_price)
            .unwrap_or(10);
        (base * 2).max(2)
    }

    /// Gold received when selling 1 unit of a resource at a Coastal Contor.
    pub fn resource_sell_price(&self, resource_id: &str) -> i32 {
        let base = self
            .resources
            .get(resource_id)
            .map(|r| r.market_price)
            .unwrap_or(10);
        ((base * 2) / 5).max(1)
    }

    /// All buildings (in pack load order) that directly output `resource_id`.
    pub fn producers_of(&self, resource_id: &str) -> Vec<&BuildingDef> {
        self.building_order
            .iter()
            .filter_map(|id| self.buildings.get(id))
            .filter(|b| b.outputs.get(resource_id).copied().unwrap_or(0) > 0)
            .collect()
    }

    /// All buildings (in pack load order) that consume `resource_id` as an input.
    pub fn consumers_of(&self, resource_id: &str) -> Vec<&BuildingDef> {
        self.building_order
            .iter()
            .filter_map(|id| self.buildings.get(id))
            .filter(|b| b.inputs.get(resource_id).copied().unwrap_or(0) > 0)
            .collect()
    }

    /// All market stalls / civic buildings that sell `resource_id` to citizens.
    pub fn sellers_of(&self, resource_id: &str) -> Vec<&BuildingDef> {
        self.building_order
            .iter()
            .filter_map(|id| self.buildings.get(id))
            .filter(|b| b.sells_resources.iter().any(|r| r == resource_id))
            .collect()
    }

    /// Returns the full deduplicated production chain required to produce `resource_id`,
    /// ordered from foundational raw-material buildings up to the final producer.
    pub fn production_chain_for_resource(&self, resource_id: &str) -> Vec<ProductionChainStep> {
        let mut steps = Vec::new();
        let mut seen_buildings = std::collections::HashSet::new();
        let mut visiting_resources = std::collections::HashSet::new();
        self.collect_chain_steps(
            resource_id,
            0,
            &mut visiting_resources,
            &mut seen_buildings,
            &mut steps,
        );
        steps
    }

    fn collect_chain_steps(
        &self,
        resource_id: &str,
        depth: usize,
        visiting_resources: &mut std::collections::HashSet<String>,
        seen_buildings: &mut std::collections::HashSet<String>,
        steps: &mut Vec<ProductionChainStep>,
    ) {
        if !visiting_resources.insert(resource_id.to_string()) {
            return;
        }
        if let Some(producer) = self.producers_of(resource_id).into_iter().next() {
            for input_res in producer.inputs.keys() {
                self.collect_chain_steps(
                    input_res,
                    depth + 1,
                    visiting_resources,
                    seen_buildings,
                    steps,
                );
            }
            if seen_buildings.insert(producer.id.clone()) {
                steps.push(ProductionChainStep {
                    resource_id: resource_id.to_string(),
                    building_id: producer.id.clone(),
                    depth,
                });
            }
        }
        visiting_resources.remove(resource_id);
    }

    /// Terrain hint when directable Villagers can gather `resource_id` themselves.
    pub fn villager_gather_source(resource_id: &str) -> Option<&'static str> {
        match resource_id {
            "wood" => Some("Forest tiles"),
            "stone" => Some("Stone deposits"),
            "iron_ore" => Some("Iron deposits"),
            "brine" => Some("Salt deposits"),
            "fish" => Some("Coastal shore tiles"),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProductionChainStep {
    pub resource_id: String,
    pub building_id: String,
    pub depth: usize,
}

fn read_optional_toml<T: serde::de::DeserializeOwned>(
    path: &Path,
) -> Result<Option<T>, RegistryError> {
    if !path.exists() {
        return Ok(None);
    }
    let raw = fs::read_to_string(path).map_err(|e| RegistryError::Io {
        path: path.to_path_buf(),
        source: e,
    })?;
    let parsed = toml::from_str(&raw).map_err(|e| RegistryError::Toml {
        path: path.to_path_buf(),
        source: e,
    })?;
    Ok(Some(parsed))
}
