use bevy::prelude::*;
use bevy_egui::egui::{self, Color32, ColorImage, CornerRadius, Stroke, TextureHandle, TextureOptions};
use std::collections::HashMap;

pub const OAK_DARK: Color32 = Color32::from_rgb(30, 24, 18);
pub const OAK_PANEL: Color32 = Color32::from_rgb(40, 32, 23);
pub const OAK_CARD: Color32 = Color32::from_rgb(52, 41, 30);
pub const OAK_CARD_HOVER: Color32 = Color32::from_rgb(68, 53, 37);
pub const PARCHMENT: Color32 = Color32::from_rgb(235, 222, 194);
pub const PARCHMENT_DIM: Color32 = Color32::from_rgb(188, 174, 146);
pub const BRASS: Color32 = Color32::from_rgb(186, 146, 74);
pub const BRASS_BRIGHT: Color32 = Color32::from_rgb(236, 198, 108);

pub fn oak_frame() -> egui::Frame {
    egui::Frame::new()
        .fill(OAK_DARK)
        .stroke(Stroke::new(1.5, BRASS))
        .corner_radius(CornerRadius::same(6))
        .inner_margin(egui::Margin::same(10))
}

pub fn apply_oak_theme(ctx: &egui::Context) {
    ctx.set_theme(egui::Theme::Dark);
    ctx.options_mut(|o| o.zoom_with_keyboard = false);
    let mut style = (*ctx.style_of(egui::Theme::Dark)).clone();
    style.spacing.item_spacing = egui::vec2(8.0, 6.0);
    style.spacing.button_padding = egui::vec2(10.0, 6.0);
    // A list that goes on shows its bar at once, not only when the pointer finds it.
    style.spacing.scroll.floating_width = 4.0;
    style.spacing.scroll.dormant_handle_opacity = 0.55;
    style.spacing.scroll.dormant_background_opacity = 0.25;

    // Readable typography baseline across 1080p, 1440p, and 4K displays
    // (replaces egui's default 9pt Small font, which rendered ~5px tall letters)
    style.text_styles.insert(
        egui::TextStyle::Small,
        egui::FontId::new(12.5, egui::FontFamily::Proportional),
    );
    style.text_styles.insert(
        egui::TextStyle::Body,
        egui::FontId::new(14.5, egui::FontFamily::Proportional),
    );
    style.text_styles.insert(
        egui::TextStyle::Button,
        egui::FontId::new(14.5, egui::FontFamily::Proportional),
    );
    style.text_styles.insert(
        egui::TextStyle::Monospace,
        egui::FontId::new(13.0, egui::FontFamily::Monospace),
    );
    style.text_styles.insert(
        egui::TextStyle::Heading,
        egui::FontId::new(20.0, egui::FontFamily::Proportional),
    );

    let v = &mut style.visuals;
    v.dark_mode = true;
    v.panel_fill = OAK_DARK;
    v.window_fill = OAK_PANEL;
    v.window_stroke = Stroke::new(1.5, BRASS);
    v.window_corner_radius = CornerRadius::same(6);
    v.extreme_bg_color = Color32::from_rgb(20, 16, 12);
    v.faint_bg_color = Color32::from_rgb(48, 38, 28);

    v.widgets.noninteractive.bg_fill = OAK_PANEL;
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, Color32::from_rgb(96, 76, 44));
    v.widgets.noninteractive.fg_stroke = Stroke::new(1.0, PARCHMENT);

    v.widgets.inactive.bg_fill = OAK_CARD;
    v.widgets.inactive.bg_stroke = Stroke::new(1.0, Color32::from_rgb(122, 96, 52));
    v.widgets.inactive.fg_stroke = Stroke::new(1.0, PARCHMENT);
    v.widgets.inactive.corner_radius = CornerRadius::same(4);

    v.widgets.hovered.bg_fill = OAK_CARD_HOVER;
    v.widgets.hovered.bg_stroke = Stroke::new(1.5, BRASS_BRIGHT);
    v.widgets.hovered.fg_stroke = Stroke::new(1.2, Color32::WHITE);
    v.widgets.hovered.corner_radius = CornerRadius::same(4);

    v.widgets.active.bg_fill = Color32::from_rgb(88, 66, 38);
    v.widgets.active.bg_stroke = Stroke::new(1.5, BRASS_BRIGHT);
    v.widgets.active.fg_stroke = Stroke::new(1.5, Color32::WHITE);

    v.selection.bg_fill = Color32::from_rgb(138, 102, 42);
    v.selection.stroke = Stroke::new(1.5, BRASS_BRIGHT);

    ctx.set_style_of(egui::Theme::Dark, style);
}

#[derive(Resource, Default)]
pub struct UiIconBank {
    pub initialized: bool,
    pub resources: HashMap<String, TextureHandle>,
    pub buildings: HashMap<String, TextureHandle>,
    /// Small pictures for the top bar's weather: fair, rain, storm, drought.
    pub weather: HashMap<String, TextureHandle>,
}

/// Every building with its own painted icon, then archetype fallbacks for custom packs.
pub const BUILDING_ICON_IDS: &[&str] = &[
    "road",
    "paved_road",
    "warehouse",
    "marketplace",
    "pioneer_house",
    "woodcutter",
    "stonemason",
    "fisher",
    "hunter",
    "food_stall",
    "chapel",
    "sheep_farm",
    "weaver",
    "cloth_stall",
    "hop_farm",
    "brewery",
    "tavern",
    "charcoal_burner",
    "ore_mine",
    "ore_smelter",
    "toolmaker",
    "brickworks",
    "salt_mine",
    "salt_works",
    "salt_stall",
    "harbor",
    "barracks",
    "watchtower",
    "metal_forge",
    "academy",
    "archery_range",
    "solar_plant",
    "silicon_foundry",
    "chip_fab",
    "electronics_works",
    "tech_stall",
    "data_tower",
    "aerodrome",
    "sand_pit",
    "glassworks",
    "paper_mill",
    "printing_house",
    "clockmaker",
    "coffee_plantation",
    "coffee_roastery",
    "coffeehouse",
    "emporium",
    "university",
    "coal_mine",
    "engine_works",
    "textile_mill",
    "gasworks",
    "cannery",
    "market_hall",
    "copper_mine",
    "power_station",
    "lamp_works",
    "wireless_works",
    "tram_depot",
    "picture_house",
    "department_store",
    "airship_mast",
    "great_lighthouse",
    "observatory",
    "fire_watch",
    "well",
    "physician",
    "bathhouse",
    "shade_tree",
    "box_hedge",
    "flower_bed",
    "fountain",
    "statue",
    "harbour_battery",
    "cathedral",
    "guildhall",
    // Archetype fallbacks for custom user packs
    "house",
    "cabin",
    "quarry",
    "dock_hut",
    "farm",
    "workshop",
    "stall",
    "kiln",
    "mine",
    "forge",
    "tower",
];

impl UiIconBank {
    pub fn building_icon(&self, id: &str, archetype: &str) -> Option<&TextureHandle> {
        self.buildings
            .get(id)
            .or_else(|| self.buildings.get(archetype))
    }

    pub fn ensure_loaded(&mut self, ctx: &egui::Context) {
        if self.initialized {
            return;
        }
        self.initialized = true;

        let res_ids = [
            "gold", "wood", "stone", "tools", "bricks", "fish", "meat", "wool", "cloth", "hops",
            "alcohol", "charcoal", "iron_ore", "iron", "brine", "salt", "steel", "manuscripts",
            "silicon", "microchips", "electronics", "composite", "quartz_sand", "glass", "paper",
            "books", "clocks", "coffee_beans", "coffee", "coal", "steam_engines", "canned_food",
            "copper", "light_bulbs", "wireless_sets", "food", "regatta",
        ];
        for id in res_ids {
            let img = paint_resource_icon(id);
            let tex = ctx.load_texture(format!("res_{}", id), img, TextureOptions::LINEAR);
            self.resources.insert(id.to_string(), tex);
        }

        let building_ids = BUILDING_ICON_IDS;
        for id in building_ids {
            let img = paint_building_icon(id);
            let tex = ctx.load_texture(format!("bld_{}", id), img, TextureOptions::LINEAR);
            self.buildings.insert(id.to_string(), tex);
        }

        for id in ["fair", "rain", "storm", "drought", "night", "fire", "fever", "pirates"] {
            let img = paint_weather_icon(id);
            let tex = ctx.load_texture(format!("wx_{}", id), img, TextureOptions::LINEAR);
            self.weather.insert(id.to_string(), tex);
        }
    }
}

struct Canvas {
    w: usize,
    h: usize,
    pixels: Vec<Color32>,
}

impl Canvas {
    fn new(w: usize, h: usize, bg: Color32) -> Self {
        Self {
            w,
            h,
            pixels: vec![bg; w * h],
        }
    }

    fn put(&mut self, x: i32, y: i32, c: Color32) {
        if x >= 0 && y >= 0 && (x as usize) < self.w && (y as usize) < self.h {
            self.pixels[y as usize * self.w + x as usize] = c;
        }
    }

    fn rect(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, c: Color32) {
        for y in y0..=y1 {
            for x in x0..=x1 {
                self.put(x, y, c);
            }
        }
    }

    fn circle(&mut self, cx: i32, cy: i32, r: i32, c: Color32) {
        for dy in -r..=r {
            for dx in -r..=r {
                if dx * dx + dy * dy <= r * r {
                    self.put(cx + dx, cy + dy, c);
                }
            }
        }
    }

    fn tri(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, x2: i32, y2: i32, c: Color32) {
        let min_x = x0.min(x1).min(x2);
        let max_x = x0.max(x1).max(x2);
        let min_y = y0.min(y1).min(y2);
        let max_y = y0.max(y1).max(y2);
        let edge = |ax: i32, ay: i32, bx: i32, by: i32, px: i32, py: i32| -> i32 {
            (px - ax) * (by - ay) - (py - ay) * (bx - ax)
        };
        for py in min_y..=max_y {
            for px in min_x..=max_x {
                let w0 = edge(x0, y0, x1, y1, px, py);
                let w1 = edge(x1, y1, x2, y2, px, py);
                let w2 = edge(x2, y2, x0, y0, px, py);
                if (w0 >= 0 && w1 >= 0 && w2 >= 0) || (w0 <= 0 && w1 <= 0 && w2 <= 0) {
                    self.put(px, py, c);
                }
            }
        }
    }

    /// A one-pixel line between two points.
    fn line(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, c: Color32) {
        let steps = (x1 - x0).abs().max((y1 - y0).abs()).max(1);
        for i in 0..=steps {
            let x = x0 + (x1 - x0) * i / steps;
            let y = y0 + (y1 - y0) * i / steps;
            self.put(x, y, c);
        }
    }

    fn into_image(self) -> ColorImage {
        ColorImage::new([self.w, self.h], self.pixels)
    }
}

/// A sun, a rain cloud, a storm cloud with a bolt, or a hot sun over cracked earth.
fn paint_weather_icon(id: &str) -> ColorImage {
    let mut c = Canvas::new(36, 36, Color32::TRANSPARENT);
    let outline = Color32::from_rgb(28, 22, 16);
    let sun = |c: &mut Canvas, cx: i32, cy: i32, r: i32, core: Color32, ray: Color32| {
        for i in 0..8 {
            let a = i as f32 * std::f32::consts::FRAC_PI_4;
            let (dx, dy) = (a.cos(), a.sin());
            let x0 = cx + (dx * (r as f32 + 2.0)) as i32;
            let y0 = cy + (dy * (r as f32 + 2.0)) as i32;
            let x1 = cx + (dx * (r as f32 + 6.0)) as i32;
            let y1 = cy + (dy * (r as f32 + 6.0)) as i32;
            c.line(x0, y0, x1, y1, ray);
            c.line(x0 + 1, y0, x1 + 1, y1, ray);
        }
        c.circle(cx, cy, r + 1, outline);
        c.circle(cx, cy, r, core);
    };
    let cloud = |c: &mut Canvas, y: i32, body: Color32, top: Color32| {
        c.circle(12, y, 7, outline);
        c.circle(21, y - 4, 9, outline);
        c.circle(28, y + 1, 6, outline);
        c.rect(6, y, 33, y + 6, outline);
        c.circle(12, y, 6, body);
        c.circle(21, y - 4, 8, body);
        c.circle(28, y + 1, 5, body);
        c.rect(7, y, 32, y + 5, body);
        c.circle(20, y - 6, 4, top);
    };
    match id {
        "night" => {
            // A crescent moon among a few stars
            c.circle(17, 18, 11, outline);
            c.circle(17, 18, 10, Color32::from_rgb(236, 230, 196));
            c.circle(23, 14, 10, Color32::TRANSPARENT);
            let star = Color32::from_rgb(246, 238, 200);
            for (x, y) in [(29, 25), (27, 6), (8, 5), (31, 15)] {
                c.put(x, y, star);
                c.put(x + 1, y, star);
                c.put(x, y + 1, star);
            }
        }
        "pirates" => {
            // A black flag on its pole, with a white skull over crossed bones
            let pole = Color32::from_rgb(92, 66, 44);
            let black = Color32::from_rgb(34, 32, 36);
            let edge = Color32::from_rgb(150, 140, 128);
            let bone = Color32::from_rgb(240, 236, 224);
            c.rect(7, 3, 10, 33, outline);
            c.rect(8, 4, 9, 32, pole);
            c.circle(8, 3, 2, Color32::from_rgb(214, 178, 96));
            c.rect(9, 5, 32, 24, edge);
            c.rect(10, 6, 31, 23, black);
            c.circle(20, 12, 4, bone);
            c.rect(18, 15, 22, 17, bone);
            c.put(18, 12, black);
            c.put(19, 12, black);
            c.put(21, 12, black);
            c.put(22, 12, black);
            for d in 0..2 {
                c.line(14, 17 + d, 26, 21 + d, bone);
                c.line(26, 17 + d, 14, 21 + d, bone);
            }
            c.rect(3, 32, 15, 34, Color32::from_rgb(120, 104, 84));
        }
        "fever" => {
            // The yellow fever flag on its pole
            let pole = Color32::from_rgb(92, 66, 44);
            let yellow = Color32::from_rgb(246, 210, 60);
            c.rect(9, 4, 12, 33, outline);
            c.rect(10, 5, 11, 32, pole);
            c.circle(10, 4, 2, Color32::from_rgb(214, 178, 96));
            c.rect(11, 6, 30, 20, outline);
            c.rect(12, 7, 29, 19, yellow);
            c.tri(29, 7, 33, 13, 29, 19, outline);
            c.tri(29, 8, 31, 13, 29, 18, yellow);
            c.rect(12, 16, 29, 19, Color32::from_rgb(222, 184, 44));
            c.rect(5, 32, 17, 34, Color32::from_rgb(120, 104, 84));
        }
        "fire" => {
            // A flame: red outer tongue, orange body, yellow heart
            c.circle(18, 24, 10, outline);
            c.tri(8, 23, 18, 1, 28, 23, outline);
            c.circle(18, 24, 9, Color32::from_rgb(214, 66, 40));
            c.tri(9, 23, 18, 3, 27, 23, Color32::from_rgb(214, 66, 40));
            c.tri(24, 18, 29, 8, 27, 22, Color32::from_rgb(214, 66, 40));
            c.circle(18, 26, 6, Color32::from_rgb(246, 140, 48));
            c.tri(12, 25, 18, 10, 24, 25, Color32::from_rgb(246, 140, 48));
            c.circle(18, 28, 3, Color32::from_rgb(255, 226, 120));
            c.tri(15, 28, 18, 19, 21, 28, Color32::from_rgb(255, 226, 120));
        }
        "rain" => {
            cloud(&mut c, 13, Color32::from_rgb(176, 186, 198), Color32::from_rgb(214, 222, 230));
            let drop = Color32::from_rgb(120, 176, 232);
            for (x, y) in [(9, 23), (16, 25), (23, 23), (30, 25), (12, 30), (26, 30)] {
                c.line(x, y, x - 2, y + 4, drop);
            }
        }
        "storm" => {
            cloud(&mut c, 12, Color32::from_rgb(92, 100, 114), Color32::from_rgb(130, 138, 150));
            c.tri(20, 18, 13, 27, 18, 27, outline);
            c.tri(18, 25, 22, 25, 14, 35, outline);
            c.tri(20, 19, 15, 26, 19, 26, Color32::from_rgb(252, 226, 96));
            c.tri(18, 25, 21, 25, 15, 33, Color32::from_rgb(252, 226, 96));
            let drop = Color32::from_rgb(120, 176, 232);
            for (x, y) in [(9, 22), (28, 22), (31, 28), (7, 29)] {
                c.line(x, y, x - 2, y + 4, drop);
            }
        }
        "drought" => {
            sun(&mut c, 18, 13, 7, Color32::from_rgb(246, 150, 60), Color32::from_rgb(236, 120, 48));
            c.rect(3, 27, 32, 33, outline);
            c.rect(4, 28, 31, 32, Color32::from_rgb(176, 128, 74));
            let crack = Color32::from_rgb(92, 62, 34);
            c.line(8, 28, 11, 32, crack);
            c.line(11, 32, 14, 29, crack);
            c.line(19, 28, 21, 31, crack);
            c.line(21, 31, 25, 30, crack);
            c.line(27, 28, 29, 32, crack);
        }
        _ => {
            sun(&mut c, 18, 18, 8, Color32::from_rgb(252, 214, 84), Color32::from_rgb(246, 186, 60));
            c.circle(16, 16, 3, Color32::from_rgb(255, 238, 160));
        }
    }
    c.into_image()
}

fn paint_resource_icon(id: &str) -> ColorImage {
    let mut c = Canvas::new(36, 36, Color32::TRANSPARENT);
    let outline = Color32::from_rgb(28, 22, 16);
    match id {
        "gold" => {
            c.circle(18, 19, 12, outline);
            c.circle(18, 19, 10, Color32::from_rgb(235, 190, 60));
            c.circle(18, 18, 7, Color32::from_rgb(252, 222, 110));
        }
        "wood" => {
            c.rect(5, 18, 30, 26, Color32::from_rgb(122, 74, 36));
            c.rect(7, 10, 28, 18, Color32::from_rgb(148, 94, 48));
            c.circle(9, 14, 4, Color32::from_rgb(206, 164, 110));
            c.circle(9, 22, 4, Color32::from_rgb(206, 164, 110));
            c.circle(26, 22, 4, Color32::from_rgb(190, 148, 94));
        }
        "stone" => {
            c.rect(6, 15, 22, 27, Color32::from_rgb(138, 142, 148));
            c.rect(14, 10, 29, 22, Color32::from_rgb(168, 172, 178));
            c.rect(14, 10, 29, 13, Color32::from_rgb(198, 202, 208));
        }
        "tools" => {
            c.rect(16, 10, 20, 29, Color32::from_rgb(138, 92, 48));
            c.rect(9, 8, 27, 15, Color32::from_rgb(156, 170, 188));
            c.rect(9, 8, 27, 10, Color32::from_rgb(204, 218, 232));
        }
        "bricks" => {
            c.rect(5, 19, 18, 26, Color32::from_rgb(186, 82, 56));
            c.rect(19, 19, 31, 26, Color32::from_rgb(166, 70, 48));
            c.rect(11, 11, 25, 18, Color32::from_rgb(204, 94, 66));
        }
        // A racing boat, for the Regatta.
        "regatta" => {
            c.tri(17, 4, 17, 24, 6, 24, Color32::from_rgb(240, 232, 210));
            c.tri(20, 7, 20, 24, 30, 24, Color32::from_rgb(206, 72, 58));
            c.rect(18, 3, 19, 27, Color32::from_rgb(150, 104, 60));
            c.rect(6, 26, 30, 28, Color32::from_rgb(150, 104, 60));
            c.rect(9, 28, 27, 31, Color32::from_rgb(120, 78, 42));
            c.rect(3, 32, 33, 33, Color32::from_rgb(120, 176, 204));
        }
        // Food of every kind: a round loaf.
        "food" => {
            c.circle(18, 20, 12, Color32::from_rgb(134, 80, 34));
            c.rect(6, 22, 30, 29, Color32::from_rgb(134, 80, 34));
            c.circle(18, 19, 10, Color32::from_rgb(214, 150, 74));
            c.rect(8, 21, 28, 27, Color32::from_rgb(196, 130, 60));
            for x in [12, 18, 24] {
                c.rect(x - 1, 13, x + 1, 19, Color32::from_rgb(246, 214, 152));
            }
        }
        "fish" => {
            c.circle(19, 18, 8, Color32::from_rgb(78, 156, 212));
            c.tri(8, 12, 8, 24, 16, 18, Color32::from_rgb(62, 132, 186));
            c.circle(23, 16, 2, Color32::WHITE);
        }
        "meat" => {
            c.circle(19, 18, 9, Color32::from_rgb(192, 68, 62));
            c.circle(19, 18, 5, Color32::from_rgb(228, 120, 110));
            c.rect(7, 16, 13, 20, Color32::from_rgb(238, 228, 206));
        }
        "wool" => {
            c.circle(14, 19, 7, Color32::from_rgb(235, 230, 215));
            c.circle(22, 19, 7, Color32::from_rgb(235, 230, 215));
            c.circle(18, 14, 7, Color32::from_rgb(246, 242, 230));
        }
        "cloth" => {
            c.rect(7, 12, 28, 25, Color32::from_rgb(218, 196, 148));
            c.circle(26, 18, 6, Color32::from_rgb(190, 162, 114));
            c.circle(26, 18, 2, Color32::from_rgb(112, 82, 50));
        }
        "hops" => {
            c.circle(18, 18, 9, Color32::from_rgb(98, 164, 62));
            c.circle(15, 15, 4, Color32::from_rgb(138, 202, 88));
        }
        "alcohol" => {
            c.rect(10, 12, 24, 28, Color32::from_rgb(176, 114, 42));
            c.rect(24, 15, 28, 24, Color32::from_rgb(136, 86, 30));
            c.rect(9, 8, 25, 13, Color32::from_rgb(248, 242, 225));
        }
        // Coal and charcoal get a pale rim, or they vanish on the dark oak.
        "charcoal" => {
            let rim = Color32::from_rgb(158, 150, 142);
            c.circle(13, 22, 8, rim);
            c.circle(23, 21, 8, rim);
            c.circle(18, 13, 7, rim);
            c.circle(13, 22, 6, Color32::from_rgb(58, 56, 60));
            c.circle(23, 21, 6, Color32::from_rgb(46, 44, 50));
            c.circle(18, 13, 5, Color32::from_rgb(76, 74, 80));
            c.rect(16, 11, 18, 13, Color32::from_rgb(232, 120, 60));
        }
        "iron_ore" => {
            c.circle(18, 19, 10, Color32::from_rgb(118, 84, 74));
            c.circle(21, 16, 4, Color32::from_rgb(168, 124, 112));
        }
        "iron" | "steel" => {
            let col = if id == "steel" {
                Color32::from_rgb(168, 194, 222)
            } else {
                Color32::from_rgb(142, 150, 166)
            };
            c.rect(6, 15, 29, 25, col);
            c.rect(8, 11, 27, 16, Color32::from_rgb(212, 226, 242));
        }
        "brine" => {
            c.circle(18, 20, 9, Color32::from_rgb(132, 196, 226));
            c.tri(18, 7, 11, 18, 25, 18, Color32::from_rgb(164, 218, 242));
        }
        "salt" => {
            c.tri(18, 8, 7, 27, 29, 27, Color32::from_rgb(240, 244, 250));
            c.tri(18, 8, 18, 27, 29, 27, Color32::from_rgb(208, 218, 232));
        }
        "manuscripts" => {
            c.rect(8, 9, 27, 27, Color32::from_rgb(236, 222, 180));
            c.rect(11, 14, 24, 16, Color32::from_rgb(110, 86, 56));
            c.rect(11, 19, 22, 21, Color32::from_rgb(110, 86, 56));
        }
        "silicon" => {
            c.circle(18, 18, 11, Color32::from_rgb(92, 118, 152));
            c.circle(18, 18, 8, Color32::from_rgb(148, 184, 224));
            c.rect(12, 17, 24, 19, Color32::from_rgb(212, 232, 250));
        }
        "microchips" => {
            c.rect(9, 9, 27, 27, Color32::from_rgb(32, 92, 74));
            c.rect(13, 13, 23, 23, Color32::from_rgb(38, 44, 52));
            c.rect(15, 15, 21, 21, Color32::from_rgb(80, 210, 235));
        }
        "electronics" => {
            c.rect(7, 10, 29, 24, Color32::from_rgb(42, 48, 58));
            c.rect(9, 12, 27, 22, Color32::from_rgb(76, 188, 235));
            c.rect(14, 25, 22, 28, Color32::from_rgb(168, 176, 188));
        }
        "composite" => {
            c.tri(8, 25, 18, 9, 28, 25, Color32::from_rgb(82, 96, 114));
            c.tri(13, 25, 21, 12, 29, 25, Color32::from_rgb(142, 164, 188));
        }
        "coal" => {
            let rim = Color32::from_rgb(142, 152, 172);
            c.circle(12, 23, 8, rim);
            c.circle(24, 23, 8, rim);
            c.circle(18, 13, 8, rim);
            c.circle(12, 23, 6, Color32::from_rgb(50, 52, 62));
            c.circle(24, 23, 6, Color32::from_rgb(40, 42, 52));
            c.circle(18, 13, 6, Color32::from_rgb(62, 64, 76));
            c.rect(15, 9, 18, 11, Color32::from_rgb(214, 224, 240));
            c.rect(9, 19, 12, 21, Color32::from_rgb(190, 200, 220));
            c.rect(22, 19, 25, 21, Color32::from_rgb(180, 190, 210));
        }
        "steam_engines" => {
            c.rect(5, 18, 21, 28, Color32::from_rgb(86, 104, 88));
            c.rect(7, 13, 11, 18, Color32::from_rgb(70, 84, 72));
            c.rect(4, 28, 22, 30, Color32::from_rgb(60, 60, 64));
            c.circle(26, 20, 8, Color32::from_rgb(168, 52, 40));
            c.circle(26, 20, 5, Color32::from_rgb(40, 34, 30));
            c.circle(26, 20, 2, Color32::from_rgb(214, 172, 80));
            c.rect(14, 19, 26, 20, Color32::from_rgb(190, 190, 196));
        }
        "copper" => {
            let dark = Color32::from_rgb(150, 76, 40);
            let mid = Color32::from_rgb(200, 110, 62);
            let lite = Color32::from_rgb(236, 160, 104);
            c.rect(4, 22, 17, 29, dark);
            c.rect(5, 22, 16, 23, lite);
            c.rect(19, 22, 32, 29, dark);
            c.rect(20, 22, 31, 23, lite);
            c.rect(11, 13, 25, 20, mid);
            c.rect(12, 13, 24, 14, lite);
            c.put(29, 9, Color32::from_rgb(110, 170, 140));
            c.put(30, 10, Color32::from_rgb(110, 170, 140));
        }
        "light_bulbs" => {
            c.circle(18, 14, 10, Color32::from_rgb(120, 96, 40));
            c.circle(18, 14, 9, Color32::from_rgb(252, 230, 140));
            c.circle(15, 11, 3, Color32::from_rgb(255, 250, 220));
            c.line(15, 17, 18, 13, Color32::from_rgb(214, 128, 40));
            c.line(18, 13, 21, 17, Color32::from_rgb(214, 128, 40));
            c.rect(14, 23, 22, 30, Color32::from_rgb(196, 160, 72));
            for y in [25, 28] {
                c.rect(14, y, 22, y, Color32::from_rgb(130, 104, 50));
            }
            c.rect(16, 31, 20, 32, Color32::from_rgb(60, 52, 44));
        }
        "wireless_sets" => {
            c.rect(5, 9, 31, 30, Color32::from_rgb(70, 44, 26));
            c.rect(6, 10, 30, 29, Color32::from_rgb(126, 82, 46));
            c.tri(6, 10, 18, 4, 30, 10, Color32::from_rgb(126, 82, 46));
            c.circle(14, 19, 6, Color32::from_rgb(200, 172, 120));
            for y in [15, 18, 21, 24] {
                c.rect(9, y, 19, y, Color32::from_rgb(160, 132, 88));
            }
            c.circle(25, 15, 3, Color32::from_rgb(236, 210, 140));
            c.put(25, 13, Color32::from_rgb(60, 40, 26));
            c.circle(23, 24, 2, Color32::from_rgb(40, 30, 22));
            c.circle(28, 24, 2, Color32::from_rgb(40, 30, 22));
        }
        "canned_food" => {
            c.rect(9, 9, 27, 29, Color32::from_rgb(188, 192, 198));
            c.rect(9, 14, 27, 24, Color32::from_rgb(176, 50, 44));
            c.rect(9, 8, 27, 10, Color32::from_rgb(140, 144, 150));
            c.rect(14, 17, 22, 21, Color32::from_rgb(232, 222, 196));
            c.rect(16, 18, 20, 20, Color32::from_rgb(80, 150, 186));
        }
        "quartz_sand" => {
            c.tri(18, 9, 5, 28, 31, 28, Color32::from_rgb(220, 204, 156));
            c.tri(18, 9, 18, 28, 31, 28, Color32::from_rgb(196, 178, 128));
            for (x, y) in [(14, 20), (20, 17), (23, 24), (11, 25), (17, 25)] {
                c.put(x, y, Color32::from_rgb(250, 244, 222));
            }
        }
        "glass" => {
            c.rect(13, 14, 23, 29, Color32::from_rgb(108, 170, 168));
            c.rect(16, 7, 20, 14, Color32::from_rgb(108, 170, 168));
            c.rect(15, 6, 21, 8, Color32::from_rgb(80, 132, 130));
            c.rect(15, 16, 17, 26, Color32::from_rgb(190, 232, 228));
        }
        "paper" => {
            c.rect(9, 13, 27, 28, Color32::from_rgb(196, 184, 150));
            c.rect(8, 11, 26, 26, Color32::from_rgb(226, 216, 186));
            c.rect(7, 9, 25, 24, Color32::from_rgb(246, 240, 222));
        }
        "books" => {
            c.rect(7, 10, 16, 29, Color32::from_rgb(120, 50, 62));
            c.rect(17, 12, 27, 29, Color32::from_rgb(58, 84, 136));
            c.rect(7, 13, 16, 14, Color32::from_rgb(218, 178, 84));
            c.rect(7, 25, 16, 26, Color32::from_rgb(218, 178, 84));
            c.rect(17, 15, 27, 16, Color32::from_rgb(218, 178, 84));
            c.rect(17, 25, 27, 26, Color32::from_rgb(218, 178, 84));
        }
        "clocks" => {
            c.circle(18, 18, 12, Color32::from_rgb(184, 146, 74));
            c.circle(18, 18, 9, Color32::from_rgb(240, 230, 204));
            c.rect(17, 10, 18, 18, Color32::from_rgb(36, 30, 26));
            c.rect(18, 17, 24, 18, Color32::from_rgb(36, 30, 26));
        }
        "coffee_beans" => {
            c.rect(18, 7, 26, 11, Color32::from_rgb(86, 136, 64));
            c.circle(13, 20, 6, Color32::from_rgb(176, 44, 40));
            c.circle(23, 22, 6, Color32::from_rgb(156, 36, 34));
            c.circle(18, 14, 5, Color32::from_rgb(196, 56, 48));
            c.circle(12, 18, 2, Color32::from_rgb(236, 128, 112));
        }
        "coffee" => {
            c.rect(9, 15, 24, 27, Color32::from_rgb(236, 228, 210));
            c.rect(11, 15, 22, 18, Color32::from_rgb(92, 58, 36));
            c.rect(24, 18, 28, 23, Color32::from_rgb(236, 228, 210));
            c.rect(6, 28, 28, 30, Color32::from_rgb(200, 188, 166));
            c.rect(13, 7, 14, 12, Color32::from_rgb(200, 200, 200));
            c.rect(18, 6, 19, 11, Color32::from_rgb(200, 200, 200));
        }
        _ => {
            c.circle(18, 18, 9, BRASS);
        }
    }
    c.into_image()
}

fn paint_building_icon(id: &str) -> ColorImage {
    let mut c = Canvas::new(48, 48, Color32::from_rgba_premultiplied(30, 24, 18, 200));
    let grass = Color32::from_rgb(66, 114, 50);
    let sea = Color32::from_rgb(24, 86, 132);
    let timber = Color32::from_rgb(134, 88, 48);
    let dark_wood = Color32::from_rgb(86, 54, 28);
    let plaster = Color32::from_rgb(232, 220, 194);
    let roof_red = Color32::from_rgb(184, 70, 48);
    let roof_slate = Color32::from_rgb(84, 104, 138);
    let roof_teal = Color32::from_rgb(48, 112, 104);
    let stone = Color32::from_rgb(156, 160, 166);
    let brick = Color32::from_rgb(176, 78, 54);
    let iron = Color32::from_rgb(112, 124, 138);
    let copper = Color32::from_rgb(206, 124, 68);
    let aqua = Color32::from_rgb(94, 198, 222);
    let cyan = Color32::from_rgb(76, 214, 244);
    let panel = Color32::from_rgb(226, 234, 242);

    if matches!(id, "warehouse" | "harbor" | "fisher" | "dock_hut") {
        c.rect(2, 30, 45, 45, sea);
        c.rect(2, 24, 22, 33, grass);
    } else if matches!(
        id,
        "solar_plant" | "silicon_foundry" | "chip_fab" | "electronics_works" | "data_tower" | "aerodrome" | "tech_stall"
    ) {
        c.rect(2, 32, 45, 45, Color32::from_rgb(56, 64, 74));
    } else {
        c.rect(2, 32, 45, 45, grass);
    }

    match id {
        "paved_road" => {
            // Grey cobbles set in rows, with a kerb on either side
            c.rect(6, 20, 41, 36, Color32::from_rgb(96, 96, 100));
            c.rect(6, 20, 41, 21, Color32::from_rgb(176, 172, 164));
            c.rect(6, 35, 41, 36, Color32::from_rgb(176, 172, 164));
            for (row, y) in [23, 27, 31].iter().enumerate() {
                let shift = if row % 2 == 0 { 0 } else { 3 };
                for x in (8 + shift..39).step_by(6) {
                    c.rect(x, *y, x + 4, y + 2, Color32::from_rgb(170, 168, 162));
                }
            }
        }
        "road" => {
            c.rect(6, 22, 41, 34, Color32::from_rgb(158, 134, 96));
            c.circle(16, 28, 3, stone);
            c.circle(26, 26, 3, stone);
            c.circle(34, 29, 3, stone);
        }
        "warehouse" => {
            c.rect(8, 26, 40, 34, timber);
            c.rect(10, 16, 26, 28, plaster);
            c.tri(8, 16, 18, 7, 28, 16, roof_red);
            c.rect(32, 11, 35, 28, dark_wood);
            c.rect(32, 11, 41, 14, dark_wood);
            c.rect(37, 17, 42, 22, timber);
        }
        "harbor" => {
            c.rect(8, 28, 40, 35, timber);
            c.rect(22, 20, 42, 29, dark_wood);
            c.rect(24, 12, 27, 24, timber);
            c.rect(31, 12, 34, 24, timber);
            c.rect(38, 12, 41, 24, timber);
            c.rect(20, 9, 43, 12, dark_wood);
            c.rect(9, 18, 18, 28, plaster);
            c.tri(7, 18, 14, 11, 21, 18, roof_red);
        }
        "marketplace" => {
            c.rect(10, 14, 38, 26, plaster);
            c.tri(8, 14, 24, 6, 40, 14, roof_red);
            c.rect(8, 28, 19, 35, roof_red);
            c.rect(20, 28, 29, 35, Color32::from_rgb(232, 182, 54));
            c.rect(30, 28, 40, 35, Color32::from_rgb(56, 126, 178));
        }
        "pioneer_house" | "house" => {
            c.rect(11, 20, 37, 36, plaster);
            c.rect(22, 20, 25, 36, dark_wood);
            c.rect(11, 27, 37, 30, dark_wood);
            c.tri(8, 20, 24, 7, 40, 20, roof_teal);
            c.rect(29, 9, 34, 18, brick);
        }
        "woodcutter" | "cabin" => {
            c.rect(9, 20, 28, 35, timber);
            c.tri(7, 20, 18, 11, 30, 20, Color32::from_rgb(208, 174, 96));
            c.circle(35, 31, 4, dark_wood);
            c.circle(40, 31, 4, dark_wood);
            c.circle(37, 26, 4, timber);
        }
        "hunter" => {
            c.rect(9, 20, 30, 35, dark_wood);
            c.tri(7, 20, 19, 10, 32, 20, Color32::from_rgb(76, 122, 62));
            c.circle(38, 26, 6, Color32::from_rgb(220, 190, 112));
            c.circle(38, 26, 3, roof_red);
        }
        "stonemason" | "quarry" => {
            c.rect(8, 18, 24, 35, stone);
            c.tri(7, 18, 16, 10, 26, 18, roof_slate);
            c.rect(27, 24, 39, 35, Color32::from_rgb(188, 192, 198));
            c.rect(29, 16, 37, 24, stone);
        }
        "fisher" | "dock_hut" => {
            c.rect(6, 26, 42, 32, timber);
            c.rect(10, 16, 26, 26, dark_wood);
            c.tri(8, 16, 18, 8, 28, 16, Color32::from_rgb(54, 122, 176));
            c.rect(31, 14, 39, 25, aqua);
        }
        "sheep_farm" | "farm" => {
            c.rect(7, 18, 22, 35, plaster);
            c.tri(5, 18, 14, 9, 24, 18, roof_red);
            c.rect(24, 28, 42, 36, Color32::from_rgb(88, 148, 62));
            c.circle(30, 28, 4, Color32::WHITE);
            c.circle(38, 30, 4, Color32::WHITE);
        }
        "hop_farm" => {
            c.rect(7, 19, 21, 35, brick);
            c.tri(6, 19, 14, 8, 22, 19, roof_red);
            for x in [27, 33, 39] {
                c.rect(x, 14, x + 2, 35, dark_wood);
                c.rect(x - 1, 16, x + 3, 28, Color32::from_rgb(92, 164, 64));
            }
        }
        "weaver" | "workshop" => {
            c.rect(8, 19, 27, 35, plaster);
            c.tri(6, 19, 17, 10, 29, 19, roof_red);
            c.rect(31, 15, 34, 33, Color32::from_rgb(206, 56, 56));
            c.rect(35, 15, 38, 33, Color32::from_rgb(56, 118, 204));
            c.rect(39, 15, 42, 33, Color32::from_rgb(228, 178, 52));
        }
        "brewery" => {
            c.rect(8, 18, 28, 35, brick);
            c.tri(6, 18, 18, 9, 30, 18, roof_red);
            c.circle(34, 24, 7, copper);
            c.rect(31, 29, 39, 36, timber);
        }
        "charcoal_burner" => {
            c.circle(21, 29, 13, Color32::from_rgb(44, 44, 50));
            c.rect(6, 31, 42, 37, grass);
            c.circle(21, 30, 4, Color32::from_rgb(245, 118, 32));
            c.rect(34, 24, 42, 32, dark_wood);
        }
        "ore_mine" | "mine" => {
            c.rect(10, 22, 28, 35, Color32::from_rgb(64, 66, 72));
            c.rect(14, 10, 17, 32, dark_wood);
            c.rect(23, 10, 26, 32, dark_wood);
            c.circle(20, 10, 5, iron);
            c.tri(30, 35, 36, 22, 42, 35, Color32::from_rgb(166, 86, 62));
        }
        "salt_mine" => {
            c.tri(8, 34, 17, 15, 26, 34, Color32::from_rgb(242, 246, 252));
            c.rect(24, 12, 27, 32, timber);
            c.rect(20, 14, 38, 17, dark_wood);
            c.rect(28, 25, 42, 34, aqua);
        }
        "ore_smelter" | "forge" => {
            c.rect(11, 16, 27, 36, Color32::from_rgb(92, 96, 104));
            c.rect(15, 6, 23, 18, Color32::from_rgb(110, 114, 122));
            c.circle(19, 30, 5, Color32::from_rgb(250, 128, 34));
            c.rect(30, 27, 41, 35, iron);
        }
        "toolmaker" => {
            c.rect(8, 19, 29, 35, plaster);
            c.tri(6, 19, 18, 10, 31, 19, roof_slate);
            c.rect(32, 26, 42, 31, iron);
            c.rect(34, 31, 40, 36, timber);
        }
        "brickworks" | "kiln" => {
            c.rect(8, 20, 28, 36, brick);
            c.rect(29, 7, 35, 36, brick);
            c.circle(18, 30, 4, Color32::from_rgb(250, 128, 34));
            c.rect(36, 26, 43, 35, Color32::from_rgb(212, 92, 62));
        }
        "salt_works" => {
            c.rect(7, 16, 41, 26, stone);
            c.tri(5, 16, 24, 9, 43, 16, roof_slate);
            c.rect(7, 28, 22, 35, aqua);
            c.rect(25, 28, 41, 35, aqua);
            c.tri(19, 35, 24, 24, 29, 35, Color32::WHITE);
        }
        "metal_forge" => {
            c.rect(7, 17, 33, 36, Color32::from_rgb(86, 88, 96));
            c.tri(5, 17, 20, 8, 35, 17, brick);
            c.rect(34, 6, 40, 36, brick);
            c.circle(20, 29, 5, Color32::from_rgb(255, 152, 48));
        }
        "food_stall" | "stall" => {
            c.rect(12, 24, 36, 36, timber);
            c.tri(9, 24, 24, 12, 39, 24, roof_red);
            c.circle(20, 28, 3, aqua);
            c.circle(28, 28, 3, roof_red);
        }
        "cloth_stall" => {
            c.rect(12, 24, 36, 36, timber);
            c.tri(9, 24, 24, 12, 39, 24, Color32::from_rgb(64, 118, 198));
            c.rect(16, 26, 32, 31, Color32::from_rgb(232, 182, 54));
        }
        "salt_stall" => {
            c.rect(12, 24, 36, 36, timber);
            c.tri(9, 24, 24, 12, 39, 24, Color32::from_rgb(232, 238, 246));
            c.tri(18, 31, 24, 23, 30, 31, Color32::WHITE);
        }
        "tech_stall" => {
            c.rect(10, 22, 38, 35, panel);
            c.rect(14, 25, 34, 31, cyan);
            c.rect(8, 18, 40, 22, iron);
        }
        "chapel" => {
            c.rect(12, 21, 36, 36, stone);
            c.rect(19, 11, 29, 24, stone);
            c.tri(17, 11, 24, 3, 31, 11, roof_slate);
        }
        "tavern" => {
            c.rect(10, 19, 36, 36, plaster);
            c.tri(8, 19, 23, 8, 38, 19, roof_red);
            c.rect(16, 26, 22, 32, Color32::from_rgb(248, 202, 74));
            c.rect(27, 26, 33, 32, Color32::from_rgb(248, 202, 74));
            c.rect(36, 20, 42, 26, Color32::from_rgb(236, 192, 62));
        }
        "academy" => {
            c.rect(8, 21, 40, 36, stone);
            c.circle(24, 16, 8, copper);
            c.rect(13, 24, 16, 36, Color32::WHITE);
            c.rect(22, 24, 25, 36, Color32::WHITE);
            c.rect(31, 24, 34, 36, Color32::WHITE);
        }
        "barracks" => {
            c.rect(8, 18, 40, 36, stone);
            c.tri(8, 18, 16, 10, 24, 18, roof_red);
            c.tri(24, 18, 32, 10, 40, 18, roof_red);
            c.rect(20, 26, 28, 36, dark_wood);
        }
        "archery_range" => {
            c.rect(8, 19, 22, 35, timber);
            c.tri(6, 19, 15, 11, 24, 19, Color32::from_rgb(54, 116, 182));
            c.circle(36, 27, 7, Color32::from_rgb(218, 186, 102));
            c.circle(36, 27, 4, roof_red);
        }
        "watchtower" | "tower" => {
            c.rect(17, 14, 31, 38, stone);
            c.rect(14, 11, 34, 16, dark_wood);
            c.tri(14, 11, 24, 4, 34, 11, roof_red);
        }
        "solar_plant" => {
            c.rect(8, 16, 24, 28, Color32::from_rgb(36, 84, 162));
            c.rect(26, 16, 42, 28, Color32::from_rgb(36, 84, 162));
            c.rect(10, 29, 38, 34, panel);
        }
        "silicon_foundry" | "chip_fab" => {
            c.rect(8, 18, 34, 35, panel);
            c.rect(12, 23, 30, 27, cyan);
            c.rect(35, 14, 41, 35, iron);
        }
        "electronics_works" => {
            c.rect(8, 17, 40, 35, panel);
            c.rect(12, 22, 36, 30, Color32::from_rgb(56, 162, 224));
            c.rect(6, 14, 42, 17, Color32::from_rgb(36, 84, 162));
        }
        "data_tower" => {
            c.rect(15, 27, 33, 36, panel);
            c.rect(22, 9, 26, 28, iron);
            c.circle(24, 8, 4, cyan);
        }
        "aerodrome" => {
            c.rect(20, 24, 42, 35, Color32::from_rgb(76, 84, 96));
            c.rect(27, 27, 35, 31, Color32::from_rgb(242, 198, 54));
            c.rect(7, 16, 21, 35, panel);
            c.circle(14, 16, 7, iron);
        }
        "coal_mine" => {
            c.rect(4, 22, 18, 37, Color32::from_rgb(120, 64, 50));
            c.tri(3, 22, 11, 16, 19, 22, roof_slate);
            c.rect(6, 8, 9, 22, Color32::from_rgb(120, 64, 50));
            c.rect(24, 14, 26, 37, Color32::from_rgb(52, 56, 60));
            c.rect(36, 14, 38, 37, Color32::from_rgb(52, 56, 60));
            c.rect(24, 24, 38, 25, Color32::from_rgb(52, 56, 60));
            c.circle(31, 12, 7, Color32::from_rgb(150, 70, 50));
            c.circle(31, 12, 4, Color32::from_rgb(30, 28, 26));
            c.rect(30, 11, 32, 13, Color32::from_rgb(150, 70, 50));
            c.tri(30, 40, 38, 32, 46, 40, Color32::from_rgb(40, 40, 46));
        }
        "engine_works" => {
            c.rect(4, 22, 36, 38, Color32::from_rgb(120, 64, 50));
            for i in 0..4 {
                let x = 4 + i * 8;
                c.tri(x, 22, x + 8, 15, x + 8, 22, roof_slate);
                c.rect(x + 7, 15, x + 8, 22, aqua);
            }
            c.rect(16, 29, 24, 38, dark_wood);
            c.rect(38, 4, 42, 38, Color32::from_rgb(120, 64, 50));
            c.rect(37, 3, 43, 5, Color32::from_rgb(70, 70, 76));
            c.circle(40, 32, 5, Color32::from_rgb(168, 52, 40));
            c.circle(40, 32, 2, Color32::from_rgb(40, 36, 34));
        }
        "textile_mill" => {
            c.rect(4, 12, 32, 38, Color32::from_rgb(120, 64, 50));
            c.tri(3, 12, 18, 8, 33, 12, roof_slate);
            for y in [15, 21, 27, 33] {
                for x in [6, 11, 16, 21, 26] {
                    c.rect(x, y, x + 2, y + 3, Color32::from_rgb(250, 206, 96));
                }
            }
            c.rect(37, 2, 41, 38, Color32::from_rgb(120, 64, 50));
            c.rect(36, 1, 42, 3, Color32::from_rgb(70, 70, 76));
            c.rect(33, 26, 44, 38, Color32::from_rgb(120, 64, 50));
        }
        "gasworks" => {
            c.circle(28, 26, 13, Color32::from_rgb(70, 104, 86));
            c.rect(15, 26, 41, 38, Color32::from_rgb(70, 104, 86));
            for x in [14, 21, 28, 35, 42] {
                c.rect(x, 10, x + 1, 38, Color32::from_rgb(40, 44, 46));
            }
            c.rect(14, 12, 43, 13, Color32::from_rgb(40, 44, 46));
            c.rect(14, 24, 43, 25, Color32::from_rgb(40, 44, 46));
            c.rect(2, 28, 12, 38, Color32::from_rgb(120, 64, 50));
            c.rect(4, 14, 6, 28, Color32::from_rgb(120, 64, 50));
            c.rect(6, 33, 8, 36, Color32::from_rgb(255, 150, 44));
        }
        "cannery" => {
            c.rect(4, 18, 30, 36, Color32::from_rgb(120, 64, 50));
            c.tri(2, 18, 17, 9, 32, 18, roof_slate);
            c.rect(13, 7, 21, 11, plaster);
            c.rect(8, 26, 14, 36, dark_wood);
            c.rect(19, 24, 24, 29, Color32::from_rgb(250, 206, 96));
            for (x, y) in [(33, 32), (39, 32), (36, 26)] {
                c.rect(x, y, x + 5, y + 6, Color32::from_rgb(188, 192, 198));
                c.rect(x, y + 2, x + 5, y + 3, Color32::from_rgb(176, 50, 44));
            }
            c.rect(2, 38, 46, 40, sea);
        }
        "market_hall" => {
            c.rect(3, 18, 8, 38, Color32::from_rgb(120, 64, 50));
            c.rect(40, 18, 45, 38, Color32::from_rgb(120, 64, 50));
            c.tri(8, 18, 24, 6, 40, 18, Color32::from_rgb(150, 206, 214));
            for x in [12, 18, 24, 30, 36] {
                c.rect(x, 12, x, 38, Color32::from_rgb(44, 48, 52));
            }
            c.rect(8, 18, 40, 19, Color32::from_rgb(44, 48, 52));
            c.rect(11, 30, 17, 33, Color32::from_rgb(188, 192, 198));
            c.rect(21, 30, 27, 33, Color32::from_rgb(40, 40, 46));
            c.rect(31, 30, 37, 33, Color32::from_rgb(176, 50, 44));
            c.circle(5, 25, 2, Color32::from_rgb(250, 206, 96));
            c.circle(42, 25, 2, Color32::from_rgb(250, 206, 96));
        }
        "copper_mine" => {
            let terra = Color32::from_rgb(168, 86, 60);
            let steel = Color32::from_rgb(96, 104, 112);
            c.rect(4, 24, 16, 38, terra);
            c.tri(3, 24, 10, 18, 17, 24, roof_red);
            c.rect(5, 8, 7, 24, terra);
            for (a, b) in [((22, 38), (28, 10)), ((40, 38), (34, 10))] {
                c.line(a.0, a.1, b.0, b.1, steel);
                c.line(a.0 + 1, a.1, b.0 + 1, b.1, steel);
            }
            for y in [18, 26, 34] {
                c.line(24, y, 38, y, steel);
            }
            c.line(23, 34, 37, 18, steel);
            c.circle(31, 10, 6, copper);
            c.circle(31, 10, 3, Color32::from_rgb(30, 28, 26));
            c.tri(30, 42, 38, 33, 46, 42, Color32::from_rgb(100, 160, 136));
        }
        "power_station" => {
            let terra = Color32::from_rgb(168, 86, 60);
            c.rect(3, 18, 30, 38, terra);
            c.tri(2, 18, 16, 11, 31, 18, roof_slate);
            for x in [6, 13, 20, 26] {
                c.rect(x, 22, x + 3, 34, Color32::from_rgb(250, 214, 110));
                c.circle(x + 1, 22, 2, Color32::from_rgb(250, 214, 110));
            }
            c.rect(8, 2, 11, 18, terra);
            c.rect(17, 2, 20, 18, terra);
            c.rect(7, 1, 12, 3, Color32::from_rgb(70, 70, 76));
            c.rect(16, 1, 21, 3, Color32::from_rgb(70, 70, 76));
            let steel = Color32::from_rgb(96, 104, 112);
            c.line(34, 38, 39, 8, steel);
            c.line(44, 38, 39, 8, steel);
            c.line(33, 14, 45, 14, steel);
            c.line(35, 20, 43, 20, steel);
            c.line(36, 28, 42, 22, steel);
            c.line(36, 22, 42, 28, steel);
            for x in [33, 39, 45] {
                c.put(x, 15, Color32::from_rgb(240, 240, 240));
            }
        }
        "lamp_works" => {
            let terra = Color32::from_rgb(168, 86, 60);
            c.rect(4, 26, 38, 40, terra);
            c.tri(3, 26, 21, 20, 39, 26, aqua);
            c.rect(17, 32, 24, 40, dark_wood);
            c.rect(8, 30, 12, 35, Color32::from_rgb(250, 214, 110));
            c.rect(30, 30, 34, 35, Color32::from_rgb(250, 214, 110));
            c.circle(24, 10, 8, Color32::from_rgb(140, 110, 46));
            c.circle(24, 10, 7, Color32::from_rgb(255, 236, 150));
            c.circle(22, 8, 2, Color32::from_rgb(255, 252, 230));
            c.rect(21, 17, 27, 21, Color32::from_rgb(196, 160, 72));
            c.rect(21, 19, 27, 19, Color32::from_rgb(130, 104, 50));
        }
        "wireless_works" => {
            let cream = Color32::from_rgb(236, 226, 204);
            c.rect(3, 20, 28, 40, cream);
            c.rect(3, 36, 28, 40, Color32::from_rgb(168, 86, 60));
            for x in [6, 13, 20] {
                c.rect(x, 24, x + 4, 28, Color32::from_rgb(250, 214, 110));
            }
            c.rect(12, 31, 17, 40, dark_wood);
            c.rect(6, 30, 25, 30, Color32::from_rgb(250, 214, 110));
            let steel = Color32::from_rgb(96, 104, 112);
            c.line(33, 40, 38, 4, steel);
            c.line(43, 40, 38, 4, steel);
            for y in [12, 20, 28, 36] {
                let half = (y - 4) / 7;
                c.line(38 - half, y, 38 + half, y, steel);
            }
            c.line(34, 34, 42, 22, steel);
            c.circle(38, 3, 2, Color32::from_rgb(236, 72, 52));
            c.line(37, 6, 14, 20, Color32::from_rgb(40, 40, 44));
        }
        "tram_depot" => {
            let terra = Color32::from_rgb(168, 86, 60);
            c.rect(2, 14, 45, 30, terra);
            c.tri(1, 14, 23, 7, 46, 14, roof_slate);
            for x in [6, 20, 34] {
                c.rect(x, 21, x + 7, 30, Color32::from_rgb(34, 30, 28));
                c.circle(x + 3, 21, 3, Color32::from_rgb(34, 30, 28));
            }
            c.rect(8, 32, 40, 37, Color32::from_rgb(52, 104, 78));
            c.rect(8, 37, 40, 41, Color32::from_rgb(236, 226, 204));
            for x in [11, 17, 23, 29, 35] {
                c.rect(x, 33, x + 3, 35, Color32::from_rgb(250, 214, 110));
            }
            c.line(24, 32, 32, 26, Color32::from_rgb(40, 40, 44));
            c.rect(2, 42, 46, 43, iron);
        }
        "picture_house" => {
            let cream = Color32::from_rgb(236, 226, 204);
            c.rect(6, 16, 40, 40, cream);
            c.rect(12, 10, 34, 16, cream);
            c.rect(18, 5, 28, 10, cream);
            c.rect(4, 28, 42, 30, Color32::from_rgb(60, 60, 66));
            for x in (6..=40).step_by(5) {
                c.put(x, 31, Color32::from_rgb(255, 230, 130));
            }
            for x in [14, 21, 28] {
                c.rect(x, 33, x + 4, 40, Color32::from_rgb(196, 160, 72));
            }
            c.rect(8, 33, 11, 38, Color32::from_rgb(60, 110, 190));
            c.rect(35, 33, 38, 38, Color32::from_rgb(190, 60, 50));
            c.rect(36, 6, 40, 26, Color32::from_rgb(190, 60, 50));
            for y in [9, 13, 17, 21] {
                c.put(38, y, Color32::from_rgb(255, 230, 130));
            }
        }
        "department_store" => {
            let cream = Color32::from_rgb(236, 226, 204);
            c.rect(2, 12, 32, 40, cream);
            for y in [16, 23] {
                for x in [5, 12, 19, 26] {
                    c.rect(x, y, x + 3, y + 4, Color32::from_rgb(250, 214, 110));
                }
            }
            for x in [3, 11, 19, 27] {
                c.rect(x, 30, x + 5, 31, Color32::from_rgb(52, 104, 78));
                c.rect(x, 32, x + 5, 39, Color32::from_rgb(250, 214, 110));
            }
            c.rect(32, 14, 44, 40, cream);
            c.circle(38, 14, 6, Color32::from_rgb(110, 170, 140));
            c.rect(32, 14, 44, 15, cream);
            c.rect(38, 2, 38, 8, Color32::from_rgb(40, 40, 44));
            c.rect(39, 2, 43, 4, Color32::from_rgb(190, 60, 50));
            c.circle(38, 22, 3, Color32::from_rgb(250, 240, 214));
            c.put(38, 21, Color32::from_rgb(40, 40, 44));
            c.rect(35, 30, 41, 39, dark_wood);
        }
        "airship_mast" => {
            let steel = Color32::from_rgb(96, 104, 112);
            c.line(14, 42, 21, 14, steel);
            c.line(28, 42, 21, 14, steel);
            for y in [22, 30, 38] {
                let half = (y - 14) / 4;
                c.line(21 - half, y, 21 + half, y, steel);
            }
            c.line(16, 38, 26, 22, steel);
            c.rect(18, 12, 24, 14, steel);
            c.circle(34, 12, 7, Color32::from_rgb(206, 206, 198));
            c.rect(24, 9, 40, 15, Color32::from_rgb(206, 206, 198));
            c.circle(26, 12, 4, Color32::from_rgb(206, 206, 198));
            c.tri(40, 8, 46, 5, 44, 12, Color32::from_rgb(186, 186, 178));
            c.tri(40, 16, 46, 19, 44, 12, Color32::from_rgb(186, 186, 178));
            c.rect(30, 17, 36, 19, dark_wood);
            c.rect(24, 12, 25, 12, Color32::from_rgb(190, 60, 50));
            c.rect(4, 34, 11, 42, Color32::from_rgb(236, 226, 204));
            c.tri(3, 34, 7, 30, 12, 34, roof_red);
        }
        "great_lighthouse" => {
            let white = Color32::from_rgb(240, 236, 226);
            let red = Color32::from_rgb(178, 66, 50);
            let beam = Color32::from_rgb(255, 236, 160);
            c.rect(2, 38, 46, 46, sea);
            c.tri(6, 40, 20, 33, 34, 40, Color32::from_rgb(96, 98, 104));
            c.rect(30, 32, 40, 39, white);
            c.tri(29, 32, 35, 28, 41, 32, roof_red);
            // Banded tower narrowing upwards
            for (i, y) in (13..37).step_by(4).enumerate() {
                let half = 5 - (i as i32 * 2 / 3).min(3);
                let half = (half + (36 - y) / 12).clamp(3, 6);
                let col = if i % 2 == 0 { white } else { red };
                c.rect(20 - half + 2, y, 20 + half - 2 + 1, y + 3, col);
            }
            c.rect(16, 11, 25, 12, Color32::from_rgb(52, 56, 60));
            c.rect(17, 6, 24, 10, Color32::from_rgb(150, 206, 214));
            c.rect(19, 7, 22, 9, beam);
            c.tri(16, 6, 20, 2, 25, 6, Color32::from_rgb(70, 140, 118));
            c.tri(25, 7, 46, 2, 46, 13, Color32::from_rgb(112, 98, 62));
            c.tri(16, 7, 2, 3, 2, 12, Color32::from_rgb(112, 98, 62));
            c.rect(20, 33, 21, 36, dark_wood);
        }
        "sand_pit" => {
            c.rect(4, 30, 44, 36, Color32::from_rgb(214, 196, 146));
            c.tri(18, 30, 26, 16, 36, 30, Color32::from_rgb(222, 204, 152));
            c.tri(26, 16, 26, 30, 36, 30, Color32::from_rgb(196, 176, 126));
            c.rect(6, 20, 16, 31, timber);
            c.tri(5, 20, 11, 14, 17, 20, roof_red);
            c.rect(36, 10, 37, 26, dark_wood);
            c.rect(34, 25, 39, 29, iron);
        }
        "glassworks" => {
            c.tri(8, 38, 21, 4, 34, 38, brick);
            c.rect(18, 3, 24, 8, Color32::from_rgb(70, 70, 76));
            c.circle(21, 33, 4, Color32::from_rgb(255, 150, 44));
            c.rect(33, 24, 43, 36, brick);
            c.tri(32, 24, 38, 19, 44, 24, roof_slate);
            c.rect(36, 28, 39, 33, aqua);
        }
        "paper_mill" => {
            c.rect(6, 20, 28, 36, plaster);
            c.rect(6, 28, 28, 36, stone);
            c.tri(4, 20, 17, 10, 30, 20, roof_red);
            c.rect(8, 35, 44, 40, sea);
            c.circle(35, 28, 9, dark_wood);
            c.circle(35, 28, 6, Color32::from_rgb(30, 24, 18));
            c.rect(26, 27, 44, 29, timber);
            c.rect(34, 19, 36, 37, timber);
            c.circle(35, 28, 2, timber);
        }
        "printing_house" => {
            c.rect(10, 26, 30, 37, brick);
            c.rect(9, 15, 31, 26, plaster);
            c.tri(8, 15, 20, 4, 32, 15, roof_slate);
            c.rect(13, 29, 27, 35, Color32::from_rgb(250, 206, 96));
            c.rect(32, 20, 41, 21, iron);
            c.rect(35, 21, 42, 30, Color32::from_rgb(110, 62, 92));
            c.rect(37, 24, 40, 27, plaster);
        }
        "clockmaker" => {
            c.rect(6, 22, 26, 37, plaster);
            c.tri(4, 22, 15, 14, 27, 22, roof_slate);
            c.rect(9, 27, 21, 33, Color32::from_rgb(150, 196, 204));
            c.rect(29, 10, 41, 37, brick);
            c.tri(28, 10, 35, 2, 42, 10, Color32::from_rgb(112, 160, 140));
            c.circle(35, 18, 5, Color32::from_rgb(236, 198, 108));
            c.circle(35, 18, 3, Color32::from_rgb(242, 234, 212));
            c.rect(35, 15, 35, 18, Color32::from_rgb(30, 26, 22));
            c.rect(35, 18, 37, 18, Color32::from_rgb(30, 26, 22));
        }
        "coffee_plantation" => {
            c.rect(4, 20, 14, 31, plaster);
            c.tri(3, 20, 9, 14, 15, 20, roof_red);
            for (row, y) in [24, 31, 38].iter().enumerate() {
                for k in 0..4 {
                    let x = 19 + k * 7 + (row as i32 % 2) * 2;
                    c.circle(x, *y, 3, Color32::from_rgb(46, 92, 44));
                    c.put(x + 1, *y - 1, Color32::from_rgb(214, 54, 44));
                    c.put(x - 1, *y + 1, Color32::from_rgb(214, 54, 44));
                }
            }
        }
        "coffee_roastery" => {
            c.rect(6, 20, 26, 37, brick);
            c.tri(4, 20, 16, 11, 28, 20, roof_red);
            c.circle(35, 31, 6, iron);
            c.rect(31, 30, 39, 32, Color32::from_rgb(236, 198, 108));
            c.rect(33, 9, 37, 25, brick);
            c.tri(31, 10, 35, 4, 39, 10, copper);
            c.rect(30, 37, 40, 39, Color32::from_rgb(255, 140, 40));
        }
        "coffeehouse" => {
            c.rect(7, 13, 41, 33, plaster);
            c.tri(5, 13, 24, 4, 43, 13, roof_slate);
            c.rect(5, 22, 43, 25, Color32::from_rgb(220, 164, 50));
            c.rect(11, 27, 16, 33, Color32::from_rgb(250, 206, 96));
            c.rect(32, 27, 37, 33, Color32::from_rgb(250, 206, 96));
            c.rect(21, 27, 27, 35, dark_wood);
            c.circle(12, 39, 2, dark_wood);
            c.circle(36, 39, 2, dark_wood);
            c.rect(19, 15, 28, 19, Color32::from_rgb(236, 228, 210));
            c.rect(21, 15, 26, 16, Color32::from_rgb(92, 58, 36));
        }
        "emporium" => {
            c.rect(8, 12, 40, 36, brick);
            c.tri(6, 12, 24, 3, 42, 12, roof_slate);
            for i in 0..6 {
                let col = if i % 2 == 0 {
                    Color32::from_rgb(64, 96, 150)
                } else {
                    Color32::from_rgb(232, 224, 204)
                };
                c.rect(7 + i * 6, 20, 12 + i * 6, 23, col);
            }
            c.rect(10, 25, 38, 34, Color32::from_rgb(184, 146, 74));
            c.rect(12, 26, 36, 33, Color32::from_rgb(150, 196, 204));
            c.rect(15, 29, 17, 33, Color32::from_rgb(120, 50, 62));
            c.circle(24, 29, 2, Color32::from_rgb(236, 198, 108));
            c.rect(31, 28, 32, 33, Color32::from_rgb(80, 150, 140));
        }
        "fire_watch" => {
            let red = Color32::from_rgb(186, 52, 40);
            // Engine house with red doors, a bell tower and the red pump cart
            c.rect(3, 22, 27, 40, Color32::from_rgb(232, 220, 196));
            for x in [3, 15, 26] {
                c.rect(x, 22, x + 1, 40, dark_wood);
            }
            c.rect(3, 30, 27, 31, dark_wood);
            c.tri(1, 22, 15, 12, 29, 22, roof_red);
            c.rect(7, 31, 14, 40, red);
            c.rect(16, 31, 23, 40, red);
            c.rect(32, 8, 33, 40, dark_wood);
            c.rect(41, 8, 42, 40, dark_wood);
            c.rect(31, 20, 43, 21, timber);
            c.tri(29, 8, 37, 1, 45, 8, roof_red);
            c.tri(34, 15, 37, 9, 40, 15, Color32::from_rgb(226, 182, 72));
            c.rect(33, 32, 45, 39, red);
            c.circle(35, 41, 3, dark_wood);
            c.circle(43, 41, 3, dark_wood);
            c.rect(38, 27, 40, 32, Color32::from_rgb(226, 182, 72));
        }
        "well" => {
            let stone_dark = Color32::from_rgb(120, 116, 108);
            c.rect(10, 28, 38, 42, stone);
            c.rect(10, 28, 38, 30, stone_dark);
            for (x, y) in [(13, 33), (21, 36), (29, 33), (34, 38), (16, 39)] {
                c.rect(x, y, x + 4, y + 1, stone_dark);
            }
            c.rect(12, 12, 14, 29, dark_wood);
            c.rect(34, 12, 36, 29, dark_wood);
            c.rect(12, 15, 36, 17, timber);
            c.tri(6, 13, 24, 3, 42, 13, roof_red);
            c.rect(23, 17, 24, 22, Color32::from_rgb(200, 180, 140));
            c.rect(20, 22, 27, 27, Color32::from_rgb(120, 82, 50));
            c.rect(36, 15, 39, 16, dark_wood);
        }
        "shade_tree" => {
            let leaf = Color32::from_rgb(70, 132, 64);
            let leaf_light = Color32::from_rgb(110, 172, 86);
            c.rect(10, 40, 38, 44, stone);
            c.rect(12, 38, 36, 41, Color32::from_rgb(96, 150, 74));
            c.rect(22, 22, 26, 40, Color32::from_rgb(110, 76, 46));
            c.circle(24, 16, 13, leaf);
            c.circle(14, 22, 8, leaf);
            c.circle(34, 22, 8, leaf);
            c.circle(20, 11, 6, leaf_light);
            c.circle(29, 14, 4, leaf_light);
        }
        "box_hedge" => {
            let leaf = Color32::from_rgb(62, 120, 58);
            let leaf_light = Color32::from_rgb(98, 160, 80);
            c.rect(5, 26, 43, 42, leaf);
            c.rect(5, 26, 43, 28, leaf_light);
            for x in [10, 20, 30, 38] {
                c.rect(x, 32, x + 2, 33, Color32::from_rgb(48, 96, 46));
            }
            c.rect(23, 18, 25, 26, Color32::from_rgb(110, 76, 46));
            c.circle(24, 13, 8, leaf);
            c.circle(22, 11, 3, leaf_light);
        }
        "flower_bed" => {
            c.rect(4, 26, 44, 42, Color32::from_rgb(150, 104, 60));
            c.rect(7, 28, 41, 39, Color32::from_rgb(98, 66, 42));
            let petals = [
                Color32::from_rgb(240, 178, 56),
                Color32::from_rgb(160, 112, 196),
                Color32::from_rgb(214, 70, 76),
                Color32::from_rgb(244, 240, 226),
            ];
            for (k, (x, y)) in [(11, 31), (19, 33), (27, 31), (35, 33), (15, 36), (23, 37), (31, 36), (39, 37)].iter().enumerate() {
                c.circle(*x, *y + 2, 2, Color32::from_rgb(70, 130, 64));
                c.circle(*x, *y - 1, 3, petals[k % petals.len()]);
            }
        }
        "fountain" => {
            let water = Color32::from_rgb(110, 184, 226);
            let stone_dark = Color32::from_rgb(132, 128, 120);
            c.rect(4, 32, 44, 44, stone);
            c.rect(4, 32, 44, 34, stone_dark);
            c.rect(8, 30, 40, 33, water);
            c.rect(22, 14, 26, 32, stone);
            c.rect(14, 18, 34, 21, stone);
            c.rect(16, 16, 32, 18, water);
            c.circle(24, 8, 3, water);
            c.rect(23, 9, 25, 14, water);
            for (x0, x1) in [(15, 11), (33, 37)] {
                c.line(x0, 21, x1, 30, water);
            }
        }
        "harbour_battery" => {
            // Two black cannon behind a stone breastwork on the shore, the flag above
            let sea = Color32::from_rgb(76, 136, 186);
            let stone_dark = Color32::from_rgb(132, 128, 120);
            let iron = Color32::from_rgb(36, 36, 40);
            let wood = Color32::from_rgb(124, 86, 52);
            c.rect(0, 42, 48, 48, sea);
            c.rect(2, 34, 46, 43, stone);
            c.rect(2, 41, 46, 43, stone_dark);
            // Barrels pointing out to sea, on timber carriages with wheels
            for (x, y) in [(8, 24), (26, 24)] {
                for d in 0..4 {
                    c.line(x, y + d, x + 14, y - 4 + d, iron);
                }
                c.circle(x + 14, y - 3, 2, iron);
                c.rect(x + 1, y + 3, x + 10, y + 7, wood);
                c.circle(x + 2, y + 8, 2, Color32::from_rgb(86, 58, 34));
                c.circle(x + 9, y + 8, 2, Color32::from_rgb(86, 58, 34));
            }
            // The breastwork, with gaps for the guns
            for (x0, x1) in [(2, 7), (19, 25), (37, 46)] {
                c.rect(x0, 30, x1, 35, stone_dark);
                c.rect(x0, 29, x1, 30, stone);
            }
            // The flagstaff and the realm's flag
            c.rect(41, 4, 42, 30, Color32::from_rgb(92, 66, 44));
            c.rect(31, 5, 41, 12, Color32::from_rgb(196, 52, 44));
            c.rect(31, 8, 41, 9, Color32::from_rgb(240, 234, 220));
        }
        "cathedral" => {
            // A west front with a rose window and a door, the nave behind, and a tall spire
            let stone_light = Color32::from_rgb(214, 206, 188);
            let stone_dark = Color32::from_rgb(150, 142, 128);
            let slate = Color32::from_rgb(78, 88, 104);
            let glow = Color32::from_rgb(246, 206, 112);
            let gold = Color32::from_rgb(226, 182, 74);
            // The nave's roof running back, and the spire over the crossing
            c.tri(14, 22, 40, 22, 30, 12, slate);
            c.rect(30, 14, 37, 24, stone_dark);
            c.tri(29, 14, 38, 14, 33, 0, slate);
            c.rect(33, 0, 33, 0, gold);
            // The aisle walls with buttresses
            c.rect(14, 22, 42, 44, stone_dark);
            for x in [26, 33, 40] {
                c.rect(x, 26, x + 1, 44, stone_light);
            }
            for x in [29, 36] {
                c.rect(x, 30, x + 1, 37, glow);
            }
            // The west front and its gable
            c.rect(4, 22, 24, 45, stone_light);
            c.tri(4, 22, 24, 22, 14, 9, stone_light);
            c.rect(13, 5, 15, 13, gold);
            c.rect(11, 7, 17, 8, gold);
            // The rose window and the door under its arch
            c.circle(14, 24, 5, stone_dark);
            c.circle(14, 24, 4, glow);
            c.rect(14, 20, 14, 28, stone_dark);
            c.rect(10, 24, 18, 24, stone_dark);
            c.rect(11, 35, 17, 45, Color32::from_rgb(86, 54, 28));
            c.tri(11, 35, 17, 35, 14, 31, Color32::from_rgb(86, 54, 28));
            c.rect(4, 45, 42, 46, stone_dark);
        }
        "guildhall" => {
            // A brick hall over a stone arcade, the stepped gable and the guild's arms
            let stone_dark = Color32::from_rgb(132, 128, 120);
            let dark = Color32::from_rgb(40, 34, 30);
            let glow = Color32::from_rgb(246, 206, 112);
            let gold = Color32::from_rgb(226, 182, 74);
            let crimson = Color32::from_rgb(180, 46, 40);
            // The stepped gable
            for (i, (x0, x1)) in [(8, 40), (11, 37), (14, 34), (17, 31), (20, 28)].into_iter().enumerate() {
                let y = 20 - i as i32 * 4;
                c.rect(x0, y - 3, x1, y, brick);
                c.rect(x0 - 1, y - 4, x1 + 1, y - 4, stone);
            }
            c.rect(22, 6, 26, 9, glow);
            // The hall
            c.rect(6, 20, 42, 32, brick);
            c.rect(6, 32, 42, 33, stone_dark);
            c.rect(10, 23, 14, 30, glow);
            c.rect(34, 23, 38, 30, glow);
            c.rect(20, 22, 28, 31, crimson);
            c.rect(22, 24, 26, 28, gold);
            c.tri(22, 28, 26, 28, 24, 30, gold);
            // The arcade
            c.rect(6, 34, 42, 46, stone);
            for x in [9, 21, 33] {
                c.rect(x, 38, x + 6, 46, dark);
                c.circle(x + 3, 38, 3, dark);
            }
            // Banners
            c.rect(3, 22, 5, 34, Color32::from_rgb(56, 104, 176));
            c.rect(43, 22, 45, 34, Color32::from_rgb(222, 172, 56));
        }
        "statue" => {
            let bronze = Color32::from_rgb(86, 150, 128);
            let stone_dark = Color32::from_rgb(132, 128, 120);
            c.rect(6, 40, 42, 45, stone_dark);
            c.rect(12, 26, 36, 40, stone);
            c.rect(10, 24, 38, 26, stone_dark);
            c.rect(20, 32, 28, 35, Color32::from_rgb(214, 172, 80));
            // The governor: coat, head and tricorn, an arm raised
            c.rect(20, 12, 28, 24, bronze);
            c.rect(19, 18, 29, 24, bronze);
            c.circle(24, 9, 3, bronze);
            c.rect(19, 5, 29, 6, bronze);
            c.line(28, 13, 34, 5, bronze);
            c.line(29, 13, 35, 6, bronze);
            c.circle(8, 40, 3, Color32::from_rgb(62, 120, 58));
            c.circle(40, 40, 3, Color32::from_rgb(62, 120, 58));
        }
        "physician" => {
            let plaster = Color32::from_rgb(236, 226, 204);
            let green = Color32::from_rgb(52, 112, 78);
            let brass = Color32::from_rgb(214, 172, 80);
            // A tall plaster house with a green door, a hanging mortar sign and a herb bed
            c.rect(8, 14, 34, 42, plaster);
            c.tri(5, 15, 21, 3, 37, 15, roof_red);
            c.rect(28, 4, 31, 11, Color32::from_rgb(150, 74, 56));
            for (x, y) in [(11, 18), (24, 18), (11, 28)] {
                c.rect(x, y, x + 6, y + 6, Color32::from_rgb(120, 156, 190));
            }
            c.rect(24, 30, 31, 42, green);
            c.circle(29, 36, 1, brass);
            // The sign on its bracket: a mortar and pestle
            c.rect(34, 20, 43, 21, dark_wood);
            c.rect(37, 22, 43, 30, Color32::from_rgb(244, 236, 214));
            c.tri(38, 25, 42, 25, 40, 29, brass);
            c.line(40, 25, 42, 22, dark_wood);
            // Herbs in the bed
            c.rect(2, 40, 22, 44, Color32::from_rgb(110, 82, 56));
            for x in [4, 8, 12, 16, 20] {
                c.circle(x, 39, 2, Color32::from_rgb(86, 150, 80));
            }
        }
        "bathhouse" => {
            let stone_dark = Color32::from_rgb(132, 128, 120);
            let copper = Color32::from_rgb(92, 160, 140);
            let steam = Color32::from_rgb(236, 240, 244);
            // Steam rising from the dome's vent
            c.circle(26, 5, 3, steam);
            c.circle(30, 3, 2, steam);
            // A low stone hall with a verdigris dome and arched windows
            c.circle(24, 22, 11, copper);
            c.rect(12, 22, 36, 26, copper);
            c.rect(23, 8, 25, 12, stone_dark);
            c.rect(4, 24, 44, 42, stone);
            c.rect(4, 24, 44, 26, stone_dark);
            for x in [8, 18, 28, 37] {
                c.rect(x, 30, x + 4, 37, Color32::from_rgb(110, 150, 186));
                c.circle(x + 2, 30, 2, Color32::from_rgb(110, 150, 186));
            }
            c.rect(20, 34, 27, 42, dark_wood);
            // A pool of blue water in front
            c.rect(6, 43, 42, 46, Color32::from_rgb(96, 170, 210));
        }
        "observatory" => {
            let night = Color32::from_rgb(40, 52, 84);
            let star = Color32::from_rgb(250, 236, 170);
            c.rect(3, 2, 45, 24, night);
            for (x, y) in [(8, 6), (40, 5), (35, 13), (12, 15), (20, 4)] {
                c.rect(x, y, x + 1, y + 1, star);
            }
            // House to the left, drum tower with a copper dome and a telescope
            c.rect(4, 27, 17, 40, Color32::from_rgb(232, 224, 204));
            c.tri(3, 27, 10, 21, 18, 27, roof_slate);
            c.rect(7, 31, 10, 34, Color32::from_rgb(250, 206, 96));
            c.circle(30, 19, 11, Color32::from_rgb(98, 160, 138));
            c.rect(19, 19, 41, 42, stone);
            c.rect(18, 19, 42, 21, Color32::from_rgb(120, 116, 108));
            c.rect(28, 8, 31, 18, Color32::from_rgb(34, 36, 40));
            c.line(30, 14, 41, 5, Color32::from_rgb(212, 172, 72));
            c.line(30, 15, 41, 6, Color32::from_rgb(212, 172, 72));
            c.line(31, 15, 42, 6, Color32::from_rgb(180, 140, 56));
            c.rect(27, 33, 32, 42, Color32::from_rgb(60, 48, 36));
            c.rect(23, 26, 25, 30, Color32::from_rgb(250, 206, 96));
            c.rect(35, 26, 37, 30, Color32::from_rgb(250, 206, 96));
            c.rect(2, 42, 46, 45, Color32::from_rgb(150, 146, 136));
        }
        "university" => {
            c.rect(4, 20, 44, 37, stone);
            c.tri(3, 20, 12, 14, 21, 20, roof_slate);
            c.tri(27, 20, 36, 14, 45, 20, roof_slate);
            c.rect(19, 12, 29, 37, Color32::from_rgb(176, 178, 180));
            c.tri(18, 12, 24, 1, 30, 12, Color32::from_rgb(112, 160, 140));
            c.circle(24, 18, 3, Color32::from_rgb(242, 234, 212));
            c.rect(21, 29, 27, 37, Color32::from_rgb(60, 48, 36));
            for x in [8, 14, 33, 39] {
                c.rect(x, 25, x + 2, 30, Color32::from_rgb(250, 206, 96));
            }
        }
        _ => {
            c.rect(10, 20, 38, 36, timber);
            c.tri(8, 20, 24, 9, 40, 20, roof_red);
        }
    }
    c.into_image()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_building_in_the_packs_has_its_own_icon() {
        let packs = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/packs");
        let reg = sim_core::ContentRegistry::load_from_dir(&packs, None).unwrap();
        let missing: Vec<&String> = reg.buildings.keys().filter(|id| !BUILDING_ICON_IDS.contains(&id.as_str())).collect();
        assert!(missing.is_empty(), "buildings without a painted icon: {missing:?}");
    }
}
