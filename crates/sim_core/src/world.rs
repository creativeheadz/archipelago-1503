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
    pub resource_remaining: i32,
    pub tree_regrow_timer: f32,
    pub has_fish_shoal: bool,
    pub explored: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorldMap {
    pub width: u16,
    pub height: u16,
    pub tiles: Vec<Tile>,
    pub starter_hub_tile: (u16, u16),
    pub starter_ship_tile: (u16, u16),
    pub raider_camp_tile: (u16, u16),
}

impl WorldMap {
    pub fn generate(width: u16, height: u16, seed: u64) -> Self {
        let mut rng = StdRng::seed_from_u64(seed);
        let mut tiles = Vec::with_capacity((width as usize) * (height as usize));

        // Three island centers (normalized 0..1)
        // Island 1: Large starter island (west-south-center)
        // Island 2: Northern meadow island
        // Island 3: Eastern iron & corsair island
        let w = width as f32;
        let h = height as f32;

        let i1_cx = w * 0.34;
        let i1_cy = h * 0.52;
        let i2_cx = w * 0.42;
        let i2_cy = h * 0.19;
        let i3_cx = w * 0.78;
        let i3_cy = h * 0.48;

        for y in 0..height {
            for x in 0..width {
                let fx = x as f32;
                let fy = y as f32;

                // Subtle deterministic noise for organic coastlines
                let n = ((fx * 0.21 + (seed as f32) * 0.01).sin() * (fy * 0.19).cos()) * 1.8
                    + ((fx * 0.09 - fy * 0.11).sin()) * 1.4;

                let d1 = (((fx - i1_cx) / 1.15).powi(2) + (fy - i1_cy).powi(2)).sqrt() + n;
                let d2 = (((fx - i2_cx) / 1.25).powi(2) + (fy - i2_cy).powi(2)).sqrt() + n * 0.8;
                let d3 = ((fx - i3_cx).powi(2) + ((fy - i3_cy) / 1.15).powi(2)).sqrt() + n;

                // Carve a nice coastal bay on the south-west edge of Island 1 for the starter Contor!
                let bay_dist = ((fx - (i1_cx - 11.5)).powi(2) + (fy - (i1_cy + 10.5)).powi(2)).sqrt();

                let h1 = (17.0 - d1).max(0.0) / 17.0 - if bay_dist < 4.5 { 0.35 } else { 0.0 };
                let h2 = (9.5 - d2).max(0.0) / 9.5;
                let h3 = (12.5 - d3).max(0.0) / 12.5;

                let elev = h1.max(h2).max(h3);
                let terrain = if elev <= 0.01 {
                    if d1 < 22.0 || d2 < 13.0 || d3 < 16.0 {
                        TerrainKind::Water
                    } else {
                        TerrainKind::DeepWater
                    }
                } else if elev < 0.10 {
                    TerrainKind::Water
                } else if elev < 0.19 {
                    TerrainKind::Sand
                } else if elev > 0.84 {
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
        };

        // Flood-fill island IDs
        map.assign_island_ids();

        // Find starter coastal spot on Island 1 (southern/western coast near bay)
        let hub_tile = map.find_coastal_site(1, i1_cx - 8.0, i1_cy + 7.0);
        map.starter_hub_tile = hub_tile;

        // Place starter ship in nearby water
        map.starter_ship_tile = map.find_water_near(hub_tile.0, hub_tile.1);

        // Decorate islands with forests, stone outcrops, iron veins, and salt dome
        map.populate_resources(&mut rng, hub_tile);

        // Find raider camp on Island 3 (or far side of map if Island 3 is tiny)
        let camp = map.find_land_site_near(i3_cx as u16, i3_cy as u16);
        map.raider_camp_tile = camp;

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

    fn find_coastal_site(&self, island_id: u16, target_x: f32, target_y: f32) -> (u16, u16) {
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

    fn populate_resources(&mut self, rng: &mut StdRng, hub: (u16, u16)) {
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

        // Guarantee starter deposits on Island 1 within easy reach of hub!
        self.place_deposit_cluster(1, TerrainKind::Forest, hub.0 + 6, hub.1.saturating_sub(4), 6, 100);
        self.place_deposit_cluster(1, TerrainKind::StoneDeposit, hub.0 + 8, hub.1.saturating_sub(8), 3, 250);
        self.place_deposit_cluster(1, TerrainKind::StoneDeposit, hub.0 + 3, hub.1.saturating_sub(11), 2, 250);
        self.place_deposit_cluster(1, TerrainKind::IronDeposit, hub.0 + 11, hub.1.saturating_sub(13), 3, 250);
        self.place_deposit_cluster(1, TerrainKind::SaltDeposit, hub.0 + 7, hub.1.saturating_sub(15), 2, 250);

        // Deposits on Island 2 & 3
        let w = self.width;
        let h = self.height;
        self.place_deposit_cluster(2, TerrainKind::StoneDeposit, (w as f32 * 0.42) as u16, (h as f32 * 0.19) as u16, 3, 300);
        self.place_deposit_cluster(3, TerrainKind::IronDeposit, (w as f32 * 0.76) as u16, (h as f32 * 0.45) as u16, 4, 400);
        self.place_deposit_cluster(3, TerrainKind::StoneDeposit, (w as f32 * 0.80) as u16, (h as f32 * 0.52) as u16, 3, 300);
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
