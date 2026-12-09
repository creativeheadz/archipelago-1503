use bevy::prelude::*;
use bevy_egui::egui::{self, Color32, ColorImage, CornerRadius, Stroke, TextureHandle, TextureOptions};
use std::collections::HashMap;

pub const OAK_DARK: Color32 = Color32::from_rgba_premultiplied(30, 24, 18, 244);
pub const OAK_PANEL: Color32 = Color32::from_rgba_premultiplied(40, 32, 23, 244);
pub const OAK_CARD: Color32 = Color32::from_rgba_premultiplied(52, 41, 30, 248);
pub const OAK_CARD_HOVER: Color32 = Color32::from_rgba_premultiplied(68, 53, 37, 250);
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

pub fn apply_anno_theme(ctx: &egui::Context) {
    ctx.set_theme(egui::Theme::Dark);
    let mut style = (*ctx.style_of(egui::Theme::Dark)).clone();
    style.spacing.item_spacing = egui::vec2(8.0, 6.0);
    style.spacing.button_padding = egui::vec2(10.0, 6.0);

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
}

impl UiIconBank {
    pub fn ensure_loaded(&mut self, ctx: &egui::Context) {
        if self.initialized {
            return;
        }
        self.initialized = true;

        let res_ids = [
            "gold", "wood", "stone", "tools", "bricks", "fish", "meat", "wool", "cloth", "hops",
            "alcohol", "charcoal", "iron_ore", "iron", "brine", "salt", "steel", "manuscripts",
        ];
        for id in res_ids {
            let img = paint_resource_icon(id);
            let tex = ctx.load_texture(format!("res_{}", id), img, TextureOptions::LINEAR);
            self.resources.insert(id.to_string(), tex);
        }

        let archetypes = [
            "road",
            "warehouse",
            "marketplace",
            "house",
            "cabin",
            "quarry",
            "dock_hut",
            "farm",
            "workshop",
            "stall",
            "chapel",
            "tavern",
            "kiln",
            "mine",
            "forge",
            "academy",
            "harbor",
            "barracks",
            "tower",
        ];
        for arch in archetypes {
            let img = paint_building_icon(arch);
            let tex = ctx.load_texture(format!("bld_{}", arch), img, TextureOptions::LINEAR);
            self.buildings.insert(arch.to_string(), tex);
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

    fn into_image(self) -> ColorImage {
        ColorImage::new([self.w, self.h], self.pixels)
    }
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
        "charcoal" => {
            c.circle(14, 21, 6, Color32::from_rgb(48, 48, 54));
            c.circle(22, 20, 6, Color32::from_rgb(38, 38, 44));
            c.circle(18, 14, 5, Color32::from_rgb(64, 64, 70));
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
        _ => {
            c.circle(18, 18, 9, BRASS);
        }
    }
    c.into_image()
}

fn paint_building_icon(archetype: &str) -> ColorImage {
    let mut c = Canvas::new(48, 48, Color32::from_rgba_premultiplied(32, 26, 20, 180));
    let grass = Color32::from_rgb(66, 112, 48);
    let sea = Color32::from_rgb(26, 84, 128);
    let timber = Color32::from_rgb(128, 86, 48);
    let plaster = Color32::from_rgb(228, 218, 194);
    let roof_red = Color32::from_rgb(178, 68, 46);
    let roof_slate = Color32::from_rgb(94, 108, 134);
    let stone = Color32::from_rgb(154, 158, 164);

    // Base ground disk
    if matches!(archetype, "warehouse" | "harbor" | "dock_hut") {
        c.rect(2, 30, 45, 45, sea);
        c.rect(2, 22, 24, 34, grass);
    } else {
        c.rect(2, 32, 45, 45, grass);
    }

    match archetype {
        "road" => {
            c.rect(6, 22, 41, 34, Color32::from_rgb(158, 134, 96));
            c.circle(16, 28, 3, stone);
            c.circle(26, 26, 3, stone);
            c.circle(34, 29, 3, stone);
        }
        "warehouse" | "harbor" => {
            c.rect(8, 26, 40, 34, timber);
            c.rect(10, 16, 26, 28, plaster);
            c.tri(8, 16, 18, 7, 28, 16, roof_red);
            c.rect(32, 12, 35, 28, timber);
            c.rect(32, 12, 41, 15, timber);
        }
        "marketplace" => {
            c.rect(10, 14, 38, 26, plaster);
            c.tri(8, 14, 24, 6, 40, 14, roof_red);
            c.rect(8, 28, 20, 35, roof_red);
            c.rect(26, 28, 39, 35, Color32::from_rgb(56, 126, 178));
        }
        "house" => {
            c.rect(12, 20, 36, 36, plaster);
            c.rect(22, 20, 25, 36, timber);
            c.rect(12, 26, 36, 29, timber);
            c.tri(9, 20, 24, 7, 39, 20, roof_red);
        }
        "chapel" => {
            c.rect(12, 21, 36, 36, stone);
            c.rect(19, 11, 29, 24, stone);
            c.tri(17, 11, 24, 3, 31, 11, roof_slate);
        }
        "academy" => {
            c.rect(8, 20, 40, 36, plaster);
            c.circle(24, 16, 9, roof_slate);
            c.rect(14, 23, 17, 36, stone);
            c.rect(31, 23, 34, 36, stone);
        }
        "forge" | "kiln" | "mine" => {
            c.rect(8, 20, 34, 36, stone);
            c.tri(6, 20, 21, 10, 36, 20, roof_red);
            c.rect(32, 8, 39, 36, stone);
            c.circle(20, 30, 4, Color32::from_rgb(245, 124, 38));
        }
        "tower" => {
            c.rect(17, 14, 31, 38, stone);
            c.rect(14, 11, 34, 16, timber);
            c.tri(14, 11, 24, 4, 34, 11, roof_red);
        }
        "barracks" => {
            c.rect(8, 18, 40, 36, stone);
            c.tri(8, 18, 16, 10, 24, 18, roof_red);
            c.tri(24, 18, 32, 10, 40, 18, roof_red);
            c.rect(20, 26, 28, 36, timber);
        }
        "farm" => {
            c.rect(8, 18, 24, 35, plaster);
            c.tri(6, 18, 16, 9, 26, 18, roof_red);
            c.rect(26, 26, 42, 29, Color32::from_rgb(214, 182, 76));
            c.rect(26, 31, 42, 34, Color32::from_rgb(198, 164, 62));
        }
        "quarry" => {
            c.rect(8, 16, 24, 34, stone);
            c.rect(22, 22, 38, 35, Color32::from_rgb(184, 188, 194));
            c.tri(10, 16, 18, 9, 26, 16, timber);
        }
        "stall" => {
            c.rect(12, 24, 36, 36, timber);
            c.tri(9, 24, 24, 12, 39, 24, roof_red);
        }
        _ => {
            c.rect(10, 20, 38, 36, timber);
            c.tri(8, 20, 24, 9, 40, 20, roof_red);
        }
    }
    c.into_image()
}
