use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TerrainKind {
    DeepWater,
    Water,
    Sand,
    Grass,
    Forest,
    StoneDeposit,
    IronDeposit,
    SaltDeposit,
    Mountain,
}

impl TerrainKind {
    pub fn as_tag(self) -> &'static str {
        match self {
            TerrainKind::DeepWater => "deep_water",
            TerrainKind::Water => "water",
            TerrainKind::Sand => "sand",
            TerrainKind::Grass => "grass",
            TerrainKind::Forest => "forest",
            TerrainKind::StoneDeposit => "stone_deposit",
            TerrainKind::IronDeposit => "iron_deposit",
            TerrainKind::SaltDeposit => "salt_deposit",
            TerrainKind::Mountain => "mountain",
        }
    }

    pub fn is_water(self) -> bool {
        matches!(self, TerrainKind::DeepWater | TerrainKind::Water)
    }

    pub fn is_buildable_land(self) -> bool {
        matches!(self, TerrainKind::Sand | TerrainKind::Grass | TerrainKind::Forest)
    }

    pub fn is_walkable_land(self) -> bool {
        !self.is_water() && self != TerrainKind::Mountain
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Tile {
    pub x: u16,
    pub y: u16,
    pub terrain: TerrainKind,
    pub elevation: f32,
    pub island_id: u16,
    pub building_id: Option<u32>,
    pub has_road: bool,
    /// The road on this tile is cobbled (faster than dirt).
    #[serde(default)]
    pub road_paved: bool,
    pub resource_remaining: i32,
    pub tree_regrow_timer: f32,
    pub has_fish_shoal: bool,
    pub explored: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MapSizePreset {
    Standard,
    Large,
    Huge,
    Grand,
    Continental,
}

impl MapSizePreset {
    pub fn dimensions(self) -> (u16, u16) {
        match self {
            MapSizePreset::Standard => (72, 56),
            MapSizePreset::Large => (128, 96),
            MapSizePreset::Huge => (192, 144),
            MapSizePreset::Grand => (256, 192),
            MapSizePreset::Continental => (320, 240),
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            MapSizePreset::Standard => "Standard (72×56 · 3 Islands)",
            MapSizePreset::Large => "Large (128×96 · 8 Islands)",
            MapSizePreset::Huge => "Huge (192×144 · 14 Islands)",
            MapSizePreset::Grand => "Grand (256×192 · 22 Islands)",
            MapSizePreset::Continental => "Continental (320×240 · 30 Islands)",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SecretKind {
    Shipwreck,
    AncientRuins,
    SmugglerCove,
    SunkenTreasure,
    FertileSpring,
    HermitObservatory,
}

impl SecretKind {
    pub fn is_water_site(self) -> bool {
        matches!(self, SecretKind::Shipwreck | SecretKind::SunkenTreasure)
    }

    pub fn label(self) -> &'static str {
        match self {
            SecretKind::Shipwreck => "Shipwreck",
            SecretKind::AncientRuins => "Ancient Ruins",
            SecretKind::SmugglerCove => "Smuggler's Cove",
            SecretKind::SunkenTreasure => "Sunken Treasure",
            SecretKind::FertileSpring => "Fertile Spring",
            SecretKind::HermitObservatory => "Hermit's Observatory",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MapSecret {
    pub id: u32,
    pub kind: SecretKind,
    pub x: u16,
    pub y: u16,
    pub name: String,
    pub claimed: bool,
    pub gold_reward: i32,
    pub resource_reward: Option<(String, i32)>,
    pub reveal_radius: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorldMap {
    pub width: u16,
    pub height: u16,
    pub tiles: Vec<Tile>,
    pub starter_hub_tile: (u16, u16),
    pub starter_ship_tile: (u16, u16),
    pub raider_camp_tile: (u16, u16),
    #[serde(default)]
    pub secrets: Vec<MapSecret>,
}

impl WorldMap {
    pub fn generate(width: u16, height: u16, seed: u64) -> Self {
        let mut rng = StdRng::seed_from_u64(seed);
        let mut tiles = Vec::with_capacity((width as usize) * (height as usize));

        let w = width as f32;
        let h = height as f32;

        // Build island seeds: classic 3-island layout for Standard maps (<= 80 wide),
        // sprawling multi-island archipelagos for Large (128x96) and Huge (192x144) maps!
        struct IslandSpec {
            cx: f32,
            cy: f32,
            rx: f32,
            ry: f32,
            radius: f32,
            has_bay: bool,
            mountain_bias: f32,
        }

        let mut island_specs: Vec<IslandSpec> = Vec::new();
        let i1_cx;
        let i1_cy;
        let far_cx;
        let far_cy;

        if width <= 80 {
            i1_cx = w * 0.34;
            i1_cy = h * 0.52;
            far_cx = w * 0.78;
            far_cy = h * 0.48;
            island_specs.push(IslandSpec {
                cx: i1_cx,
                cy: i1_cy,
                rx: 1.15,
                ry: 1.0,
                radius: 17.0,
                has_bay: true,
                mountain_bias: 0.0,
            });
            island_specs.push(IslandSpec {
                cx: w * 0.42,
                cy: h * 0.19,
                rx: 1.25,
                ry: 1.0,
                radius: 9.5,
                has_bay: false,
                mountain_bias: 0.0,
            });
            island_specs.push(IslandSpec {
                cx: far_cx,
                cy: far_cy,
                rx: 1.0,
                ry: 1.15,
                radius: 12.5,
                has_bay: false,
                mountain_bias: 0.0,
            });
        } else {
            // Starter island anchored in the south-west quadrant with generous room to grow
            i1_cx = w * 0.22;
            i1_cy = h * 0.62;
            island_specs.push(IslandSpec {
                cx: i1_cx,
                cy: i1_cy,
                rx: 1.18,
                ry: 1.02,
                radius: if width >= 280 {
                    26.0
                } else if width >= 240 {
                    24.0
                } else if width >= 180 {
                    22.0
                } else {
                    19.0
                },
                has_bay: true,
                mountain_bias: -0.02,
            });

            // Guaranteed distant Corsair stronghold island in north-east
            far_cx = w * 0.82;
            far_cy = h * 0.24;
            island_specs.push(IslandSpec {
                cx: far_cx,
                cy: far_cy,
                rx: 1.08,
                ry: 1.15,
                radius: if width >= 240 {
                    18.5
                } else if width >= 180 {
                    16.5
                } else {
                    14.0
                },
                has_bay: false,
                mountain_bias: 0.08,
            });

            // Scatter additional varied islands across the huge ocean
            let target_islands = if width >= 300 {
                30usize
            } else if width >= 240 {
                22usize
            } else if width >= 180 {
                14usize
            } else {
                8usize
            };
            for _attempt in 0..900 {
                if island_specs.len() >= target_islands {
                    break;
                }
                let radius = rng.gen_range(8.5_f32..17.5_f32);
                let margin = radius + 6.0;
                if w <= margin * 2.0 || h <= margin * 2.0 {
                    continue;
                }
                let cx = rng.gen_range(margin..(w - margin));
                let cy = rng.gen_range(margin..(h - margin));
                let too_close = island_specs.iter().any(|other| {
                    let dx = other.cx - cx;
                    let dy = other.cy - cy;
                    let min_sep = other.radius + radius + 7.5;
                    dx * dx + dy * dy < min_sep * min_sep
                });
                if too_close {
                    continue;
                }
                island_specs.push(IslandSpec {
                    cx,
                    cy,
                    rx: rng.gen_range(0.85..1.35),
                    ry: rng.gen_range(0.85..1.35),
                    radius,
                    has_bay: false,
                    mountain_bias: rng.gen_range(-0.04..0.10),
                });
            }
        }

        let seed_phase_a = (seed % 997) as f32 * 0.031;
        let seed_phase_b = ((seed / 997) % 991) as f32 * 0.027;

        for y in 0..height {
            for x in 0..width {
                let fx = x as f32;
                let fy = y as f32;

                // Multi-frequency deterministic coastline noise
                let n = if width <= 80 {
                    ((fx * 0.21 + (seed as f32) * 0.01).sin() * (fy * 0.19).cos()) * 1.8
                        + ((fx * 0.09 - fy * 0.11).sin()) * 1.4
                } else {
                    ((fx * 0.19 + seed_phase_a).sin() * (fy * 0.17 + seed_phase_b).cos()) * 2.1
                        + ((fx * 0.08 - fy * 0.10 + seed_phase_a).sin()) * 1.9
                        + ((fx * 0.34 + fy * 0.29).cos()) * 0.65
                };

                let mut elev = 0.0_f32;
                let mut near_coast_water = false;
                let mut m_bias = 0.0_f32;

                for (idx_i, spec) in island_specs.iter().enumerate() {
                    let n_scale = if idx_i == 1 && width <= 80 { 0.8 } else { 1.0 };
                    let d = (((fx - spec.cx) / spec.rx).powi(2)
                        + ((fy - spec.cy) / spec.ry).powi(2))
                    .sqrt()
                        + n * n_scale;
                    if d < spec.radius + 4.5 {
                        near_coast_water = true;
                    }
                    let mut hi = (spec.radius - d).max(0.0) / spec.radius;
                    if spec.has_bay {
                        let bay_dist = ((fx - (spec.cx - spec.radius * 0.68)).powi(2)
                            + (fy - (spec.cy + spec.radius * 0.62)).powi(2))
                        .sqrt();
                        if bay_dist < 4.5 {
                            hi -= 0.35;
                        }
                    }
                    if hi > elev {
                        elev = hi;
                        m_bias = spec.mountain_bias;
                    }
                }

                let terrain = if elev <= 0.01 {
                    if near_coast_water {
                        TerrainKind::Water
                    } else {
                        TerrainKind::DeepWater
                    }
                } else if elev < 0.10 {
                    TerrainKind::Water
                } else if elev < 0.19 {
                    TerrainKind::Sand
                } else if elev + m_bias > 0.84 {
                    TerrainKind::Mountain
                } else {
                    TerrainKind::Grass
                };

                let has_fish_shoal = terrain == TerrainKind::Water && rng.gen_bool(0.11);

                tiles.push(Tile {
                    x,
                    y,
                    terrain,
                    elevation: elev,
                    island_id: 0,
                    building_id: None,
                    has_road: false,
                    road_paved: false,
                    resource_remaining: 0,
                    tree_regrow_timer: 0.0,
                    has_fish_shoal,
                    explored: false,
                });
            }
        }

        let mut map = Self {
            width,
            height,
            tiles,
            starter_hub_tile: (0, 0),
            starter_ship_tile: (0, 0),
            raider_camp_tile: (0, 0),
            secrets: Vec::new(),
        };

        // Flood-fill island IDs
        map.assign_island_ids();

        // Find starter island ID at (i1_cx, i1_cy)
        let starter_island_id = {
            let t = map.get(
                (i1_cx as u16).min(width - 1),
                (i1_cy as u16).min(height - 1),
            );
            if t.island_id > 0 { t.island_id } else { 1 }
        };

        // Find starter coastal spot on starter island (south-western coast near bay)
        let hub_tile = map.find_coastal_site(starter_island_id, i1_cx - 8.0, i1_cy + 7.0);
        map.starter_hub_tile = hub_tile;

        // Place starter ship in nearby water
        map.starter_ship_tile = map.find_water_near(hub_tile.0, hub_tile.1);

        // Decorate islands with forests, stone outcrops, iron veins, and salt domes
        map.populate_resources(&mut rng, hub_tile, starter_island_id);

        // Find raider camp on the distant stronghold island
        let camp = map.find_land_site_near(far_cx as u16, far_cy as u16);
        map.raider_camp_tile = camp;

        // Scatter randomised secrets across distant islands and uncharted seas
        map.populate_secrets(&mut rng, hub_tile, starter_island_id);

        // Reveal initial area around starter hub & ship
        map.reveal_radius(hub_tile.0 as f32, hub_tile.1 as f32, 16.0);
        map.reveal_radius(map.starter_ship_tile.0 as f32, map.starter_ship_tile.1 as f32, 8.0);

        map
    }

    pub fn idx(&self, x: u16, y: u16) -> usize {
        (y as usize) * (self.width as usize) + (x as usize)
    }

    pub fn in_bounds(&self, x: i32, y: i32) -> bool {
        x >= 0 && y >= 0 && x < self.width as i32 && y < self.height as i32
    }

    pub fn get(&self, x: u16, y: u16) -> &Tile {
        &self.tiles[self.idx(x, y)]
    }

    pub fn get_mut(&mut self, x: u16, y: u16) -> &mut Tile {
        let i = self.idx(x, y);
        &mut self.tiles[i]
    }

    pub fn neighbors4(&self, x: u16, y: u16) -> Vec<(u16, u16)> {
        let mut out = Vec::with_capacity(4);
        if x > 0 {
            out.push((x - 1, y));
        }
        if x + 1 < self.width {
            out.push((x + 1, y));
        }
        if y > 0 {
            out.push((x, y - 1));
        }
        if y + 1 < self.height {
            out.push((x, y + 1));
        }
        out
    }

    pub fn is_coastal_land(&self, x: u16, y: u16) -> bool {
        let t = self.get(x, y);
        if !t.terrain.is_buildable_land() {
            return false;
        }
        self.neighbors4(x, y)
            .into_iter()
            .any(|(nx, ny)| self.get(nx, ny).terrain.is_water())
    }

    pub fn reveal_radius(&mut self, cx: f32, cy: f32, radius: f32) {
        let r2 = radius * radius;
        let min_x = (cx - radius).floor().max(0.0) as u16;
        let max_x = (cx + radius).ceil().min((self.width - 1) as f32) as u16;
        let min_y = (cy - radius).floor().max(0.0) as u16;
        let max_y = (cy + radius).ceil().min((self.height - 1) as f32) as u16;
        for y in min_y..=max_y {
            for x in min_x..=max_x {
                let dx = x as f32 - cx;
                let dy = y as f32 - cy;
                if dx * dx + dy * dy <= r2 {
                    self.get_mut(x, y).explored = true;
                }
            }
        }
    }

    fn assign_island_ids(&mut self) {
        let mut next_id = 1u16;
        let total = self.tiles.len();
        let mut visited = vec![false; total];
        for y in 0..self.height {
            for x in 0..self.width {
                let idx = self.idx(x, y);
                if visited[idx] || self.tiles[idx].terrain.is_water() {
                    continue;
                }
                let mut queue = VecDeque::new();
                queue.push_back((x, y));
                visited[idx] = true;
                while let Some((cx, cy)) = queue.pop_front() {
                    self.get_mut(cx, cy).island_id = next_id;
                    for (nx, ny) in self.neighbors4(cx, cy) {
                        let nidx = self.idx(nx, ny);
                        if !visited[nidx] && !self.tiles[nidx].terrain.is_water() {
                            visited[nidx] = true;
                            queue.push_back((nx, ny));
                        }
                    }
                }
                next_id += 1;
            }
        }
    }

    pub fn find_coastal_site(&self, island_id: u16, target_x: f32, target_y: f32) -> (u16, u16) {
        let mut best = (self.width / 3, self.height / 2);
        let mut best_d2 = f32::MAX;
        for y in 2..(self.height - 4) {
            for x in 2..(self.width - 4) {
                // Needs a clean 3x2 buildable footprint near water
                let mut ok = true;
                let mut touches_water = false;
                for dy in 0..2 {
                    for dx in 0..3 {
                        let t = self.get(x + dx, y + dy);
                        if t.island_id != island_id || !t.terrain.is_buildable_land() {
                            ok = false;
                            break;
                        }
                        if self.is_coastal_land(x + dx, y + dy) {
                            touches_water = true;
                        }
                    }
                }
                if ok && touches_water {
                    let d2 = (x as f32 - target_x).powi(2) + (y as f32 - target_y).powi(2);
                    if d2 < best_d2 {
                        best_d2 = d2;
                        best = (x, y);
                    }
                }
            }
        }
        best
    }

    pub fn find_water_near(&self, sx: u16, sy: u16) -> (u16, u16) {
        let mut best = (sx.saturating_sub(3), sy);
        let mut best_d2 = f32::MAX;
        for y in 1..(self.height - 1) {
            for x in 1..(self.width - 1) {
                if self.get(x, y).terrain.is_water() {
                    let d2 = (x as f32 - sx as f32).powi(2) + (y as f32 - sy as f32).powi(2);
                    if d2 > 6.0 && d2 < best_d2 {
                        best_d2 = d2;
                        best = (x, y);
                    }
                }
            }
        }
        best
    }

    fn find_land_site_near(&self, tx: u16, ty: u16) -> (u16, u16) {
        let mut best = (tx, ty);
        let mut best_d2 = f32::MAX;
        for y in 1..(self.height - 1) {
            for x in 1..(self.width - 1) {
                if self.get(x, y).terrain == TerrainKind::Grass {
                    let d2 = (x as f32 - tx as f32).powi(2) + (y as f32 - ty as f32).powi(2);
                    if d2 < best_d2 {
                        best_d2 = d2;
                        best = (x, y);
                    }
                }
            }
        }
        best
    }

    fn populate_resources(&mut self, rng: &mut StdRng, hub: (u16, u16), starter_island_id: u16) {
        // Clear grass area immediately around starter hub so building is pleasant
        for y in 0..self.height {
            for x in 0..self.width {
                let d = ((x as f32 - hub.0 as f32).powi(2) + (y as f32 - hub.1 as f32).powi(2)).sqrt();
                let idx = self.idx(x, y);
                if self.tiles[idx].terrain == TerrainKind::Grass && d > 5.0 {
                    let n = ((x as f32 * 0.28).sin() + (y as f32 * 0.26).cos()) * 0.5;
                    if n > 0.25 && rng.gen_bool(0.55) {
                        self.tiles[idx].terrain = TerrainKind::Forest;
                        self.tiles[idx].resource_remaining = 80;
                    }
                }
            }
        }

        // Guarantee starter deposits on Starter Island within easy reach of hub!
        self.place_deposit_cluster(starter_island_id, TerrainKind::Forest, hub.0 + 6, hub.1.saturating_sub(4), 6, 100);
        self.place_deposit_cluster(starter_island_id, TerrainKind::StoneDeposit, hub.0 + 8, hub.1.saturating_sub(8), 3, 250);
        self.place_deposit_cluster(starter_island_id, TerrainKind::StoneDeposit, hub.0 + 3, hub.1.saturating_sub(11), 2, 250);
        self.place_deposit_cluster(starter_island_id, TerrainKind::IronDeposit, hub.0 + 11, hub.1.saturating_sub(13), 3, 250);
        self.place_deposit_cluster(starter_island_id, TerrainKind::SaltDeposit, hub.0 + 7, hub.1.saturating_sub(15), 2, 250);

        if self.width <= 80 {
            let w = self.width;
            let h = self.height;
            self.place_deposit_cluster(2, TerrainKind::StoneDeposit, (w as f32 * 0.42) as u16, (h as f32 * 0.19) as u16, 3, 300);
            self.place_deposit_cluster(3, TerrainKind::IronDeposit, (w as f32 * 0.76) as u16, (h as f32 * 0.45) as u16, 4, 400);
            self.place_deposit_cluster(3, TerrainKind::StoneDeposit, (w as f32 * 0.80) as u16, (h as f32 * 0.52) as u16, 3, 300);
        } else {
            // Collect centroids for every outer island so each gets distinctive mineral riches
            let mut sums: std::collections::HashMap<u16, (u64, u64, u64)> = std::collections::HashMap::new();
            for t in &self.tiles {
                if t.island_id > 0 && t.island_id != starter_island_id {
                    let e = sums.entry(t.island_id).or_insert((0, 0, 0));
                    e.0 += t.x as u64;
                    e.1 += t.y as u64;
                    e.2 += 1;
                }
            }
            let mut ids: Vec<u16> = sums.keys().copied().collect();
            ids.sort_unstable();
            for (rank, iid) in ids.into_iter().enumerate() {
                let (sx, sy, cnt) = sums[&iid];
                if cnt < 24 {
                    continue;
                }
                let cx = (sx / cnt) as u16;
                let cy = (sy / cnt) as u16;
                match rank % 3 {
                    0 => {
                        self.place_deposit_cluster(iid, TerrainKind::IronDeposit, cx, cy, 5, 450);
                        self.place_deposit_cluster(iid, TerrainKind::StoneDeposit, cx.saturating_add(4), cy.saturating_sub(3), 3, 350);
                    }
                    1 => {
                        self.place_deposit_cluster(iid, TerrainKind::SaltDeposit, cx, cy, 4, 420);
                        self.place_deposit_cluster(iid, TerrainKind::StoneDeposit, cx.saturating_sub(3), cy.saturating_add(3), 3, 320);
                    }
                    _ => {
                        self.place_deposit_cluster(iid, TerrainKind::StoneDeposit, cx, cy, 4, 380);
                        self.place_deposit_cluster(iid, TerrainKind::IronDeposit, cx.saturating_add(3), cy.saturating_add(2), 3, 350);
                        self.place_deposit_cluster(iid, TerrainKind::SaltDeposit, cx.saturating_sub(3), cy.saturating_sub(2), 2, 320);
                    }
                }
            }
        }
    }

    fn populate_secrets(&mut self, rng: &mut StdRng, hub: (u16, u16), _starter_island_id: u16) {
        let target_count: usize = if self.width >= 300 {
            46
        } else if self.width >= 240 {
            34
        } else if self.width >= 180 {
            24
        } else if self.width >= 110 {
            14
        } else {
            6
        };

        const SHIPWRECK_NAMES: &[&str] = &[
            "Wreck of the Santa Clara",
            "Gilded Carrack Hulk",
            "Shattered Spice Galleon",
            "Barnacled Hanseatic Cog",
            "Driftwood Charter Vessel",
        ];
        const RUIN_NAMES: &[&str] = &[
            "Mossy Stone Obelisk",
            "Sunken Astrolabe Arch",
            "Forgotten Watchman's Shrine",
            "Weathered Navigator's Cairn",
            "Old Basalt Sanctuary",
        ];
        const COVE_NAMES: &[&str] = &[
            "Corsair Smuggler's Cache",
            "Hidden Rum Barrel Stash",
            "Freebooter's Supply Cave",
            "Tidepool Salvage Crate",
        ];
        const TREASURE_NAMES: &[&str] = &[
            "Gilded Amber Reef",
            "Sunken Doubloon Chest",
            "Lost Guild Strongbox",
            "Coral-Crusted Coffer",
        ];
        const SPRING_NAMES: &[&str] = &[
            "Crystal Mountain Spring",
            "Ancient Orchard Glade",
            "Emerald Salt Grotto",
        ];
        const OBSERVATORY_NAMES: &[&str] = &[
            "Hermit's Brass Observatory",
            "Old Cartographer's Spire",
            "Abandoned Chart Room",
        ];

        let kinds = [
            SecretKind::Shipwreck,
            SecretKind::AncientRuins,
            SecretKind::SmugglerCove,
            SecretKind::SunkenTreasure,
            SecretKind::FertileSpring,
            SecretKind::HermitObservatory,
        ];

        let mut next_id = 1u32;
        for attempt in 0..(target_count * 60) {
            if self.secrets.len() >= target_count {
                break;
            }
            let kind = kinds[(self.secrets.len() + attempt) % kinds.len()];
            let x = rng.gen_range(3..(self.width - 3));
            let y = rng.gen_range(3..(self.height - 3));

            // Keep secrets away from the immediate starting hamlet so players explore for them
            let dh2 = (x as f32 - hub.0 as f32).powi(2) + (y as f32 - hub.1 as f32).powi(2);
            if dh2 < 14.0 * 14.0 {
                continue;
            }

            let t = self.get(x, y);
            let terrain_ok = if kind.is_water_site() {
                t.terrain == TerrainKind::Water || t.terrain == TerrainKind::DeepWater
            } else {
                t.terrain.is_buildable_land() && t.building_id.is_none()
            };
            if !terrain_ok {
                continue;
            }

            // Keep secrets spaced out across the archipelago
            let min_sep = if self.width >= 180 { 16.0 } else { 11.0 };
            let too_close = self.secrets.iter().any(|s| {
                let dx = s.x as f32 - x as f32;
                let dy = s.y as f32 - y as f32;
                dx * dx + dy * dy < min_sep * min_sep
            });
            if too_close {
                continue;
            }

            let (name, gold_reward, resource_reward, reveal_radius) = match kind {
                SecretKind::Shipwreck => (
                    SHIPWRECK_NAMES[rng.gen_range(0..SHIPWRECK_NAMES.len())].to_string(),
                    rng.gen_range(260..520),
                    Some(("tools".to_string(), rng.gen_range(12..24))),
                    13.0,
                ),
                SecretKind::SunkenTreasure => (
                    TREASURE_NAMES[rng.gen_range(0..TREASURE_NAMES.len())].to_string(),
                    rng.gen_range(450..850),
                    Some(("steel".to_string(), rng.gen_range(8..18))),
                    11.0,
                ),
                SecretKind::AncientRuins => (
                    RUIN_NAMES[rng.gen_range(0..RUIN_NAMES.len())].to_string(),
                    rng.gen_range(220..420),
                    Some(("bricks".to_string(), rng.gen_range(18..36))),
                    18.0,
                ),
                SecretKind::SmugglerCove => (
                    COVE_NAMES[rng.gen_range(0..COVE_NAMES.len())].to_string(),
                    rng.gen_range(300..560),
                    Some(("alcohol".to_string(), rng.gen_range(14..28))),
                    12.0,
                ),
                SecretKind::FertileSpring => (
                    SPRING_NAMES[rng.gen_range(0..SPRING_NAMES.len())].to_string(),
                    rng.gen_range(180..340),
                    Some(("salt".to_string(), rng.gen_range(14..28))),
                    14.0,
                ),
                SecretKind::HermitObservatory => (
                    OBSERVATORY_NAMES[rng.gen_range(0..OBSERVATORY_NAMES.len())].to_string(),
                    rng.gen_range(200..360),
                    Some(("manuscripts".to_string(), rng.gen_range(6..14))),
                    26.0,
                ),
            };

            self.secrets.push(MapSecret {
                id: next_id,
                kind,
                x,
                y,
                name,
                claimed: false,
                gold_reward,
                resource_reward,
                reveal_radius,
            });
            next_id += 1;
        }
    }

    fn place_deposit_cluster(
        &mut self,
        preferred_island: u16,
        kind: TerrainKind,
        cx: u16,
        cy: u16,
        count: usize,
        amount: i32,
    ) {
        let mut candidates = Vec::new();
        for y in 2..(self.height - 2) {
            for x in 2..(self.width - 2) {
                let t = self.get(x, y);
                if (t.island_id == preferred_island || preferred_island == 0)
                    && matches!(t.terrain, TerrainKind::Grass | TerrainKind::Forest)
                    && t.building_id.is_none()
                {
                    let d2 = (x as i32 - cx as i32).pow(2) + (y as i32 - cy as i32).pow(2);
                    candidates.push((d2, x, y));
                }
            }
        }
        candidates.sort_by_key(|c| c.0);
        for (_, x, y) in candidates.into_iter().take(count) {
            let t = self.get_mut(x, y);
            t.terrain = kind;
            t.resource_remaining = amount;
        }
    }
}
