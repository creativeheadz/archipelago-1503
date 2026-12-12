use crate::autosave::{AutosaveState, latest_save_path, manual_save_path, spawn_background_save};
use crate::entity_render::{EntityVisualMap, building_warning_height};
use crate::npc_mind::NpcMindManager;
use crate::sound::{MusicSource, SoundEffect, SoundSystem};
use crate::state::{CameraRig, GameSim, ToolMode, UiState};
use crate::ui_art::{BRASS, BRASS_BRIGHT, OAK_CARD, OAK_PANEL, PARCHMENT, PARCHMENT_DIM, UiIconBank, apply_anno_theme, oak_frame};
use crate::updater::{
    APP_VERSION, BUILD_GIT_SHORT, UpdaterHandle, current_appimage_path, synced_packs_override_dir,
};
use crate::world_render::{WorldVisualCache, tile_surface_y};
use bevy::app::AppExit;
use bevy::prelude::*;
use bevy_egui::{EguiContexts, egui};
use sim_core::{
    ActorKind, BuildingCategory, BuildingDef, ContentRegistry, DiplomaticRelation, MapSizePreset,
    NpcProfile, PlacementResult, ResourceCategory, SimCommand, Simulation, TerrainKind, UnitFaction,
};

#[allow(clippy::too_many_arguments)]
pub fn draw_hud(
    mut contexts: EguiContexts,
    mut commands: Commands,
    mut game: ResMut<GameSim>,
    mut ui_state: ResMut<UiState>,
    mut rig: ResMut<CameraRig>,
    cam_q: Query<(&Camera, &GlobalTransform), With<Camera3d>>,
    mut world_cache: ResMut<WorldVisualCache>,
    mut vis_map: ResMut<EntityVisualMap>,
    updater: Res<UpdaterHandle>,
    mut autosave: ResMut<AutosaveState>,
    mut sound: ResMut<SoundSystem>,
    mut icons: ResMut<UiIconBank>,
    mut npc_mind: ResMut<NpcMindManager>,
    mut app_exit: MessageWriter<AppExit>,
) -> Result {
    let ctx = contexts.ctx_mut()?;
    apply_anno_theme(ctx);
    icons.ensure_loaded(ctx);

    // Background world-projected popups + AoE2 drag-select marquee
    let painter = ctx.layer_painter(egui::LayerId::new(
        egui::Order::Background,
        egui::Id::new("world_fx"),
    ));
    if let Ok((camera, cam_gt)) = cam_q.single() {
        for p in &ui_state.popups {
            let rise = (p.age / p.duration) * 1.4;
            if let Ok(vp) =
                camera.world_to_viewport(cam_gt, Vec3::new(p.world_x, 1.3 + rise, p.world_y))
            {
                let alpha = (1.0 - p.age / p.duration).clamp(0.0, 1.0);
                let col = egui::Color32::from_rgba_unmultiplied(
                    (p.color[0] * 255.0) as u8,
                    (p.color[1] * 255.0) as u8,
                    (p.color[2] * 255.0) as u8,
                    (alpha * 255.0) as u8,
                );
                painter.text(
                    egui::pos2(vp.x, vp.y),
                    egui::Align2::CENTER_CENTER,
                    &p.text,
                    egui::FontId::proportional(14.0),
                    col,
                );
            }
        }

        // Hover / selected connectivity warning caption directly above the floating 3D warning sign
        let hovered_bid = if !ui_state.pointer_over_ui {
            ui_state
                .hovered_tile
                .and_then(|(tx, ty)| game.sim.map.get(tx, ty).building_id)
        } else {
            None
        };
        let caption_bid = hovered_bid.or(ui_state.selected_building_id);
        if let Some(bid) = caption_bid {
            if let Some(b) = game.sim.buildings.iter().find(|b| b.id == bid) {
                if let (Some(warn), Some(def)) = (
                    b.connectivity_warning,
                    game.sim.registry.buildings.get(&b.def_id),
                ) {
                    let (cx, cz) = b.center();
                    let t = game.sim.map.get(b.tile_x, b.tile_y);
                    let wy = tile_surface_y(t.terrain, t.elevation)
                        + building_warning_height(b, def)
                        + 0.78;
                    if let Ok(vp) = camera.world_to_viewport(cam_gt, Vec3::new(cx, wy, cz)) {
                        let label = format!("! {}", warn.short_label());
                        let galley = painter.layout_no_wrap(
                            label,
                            egui::FontId::proportional(12.5),
                            if warn.is_territory_issue() {
                                egui::Color32::from_rgb(255, 210, 195)
                            } else {
                                egui::Color32::from_rgb(255, 224, 130)
                            },
                        );
                        let pad = egui::vec2(8.0, 4.0);
                        let rect = egui::Rect::from_center_size(
                            egui::pos2(vp.x, vp.y - galley.size().y * 0.5),
                            galley.size() + pad * 2.0,
                        );
                        let stroke_col = if warn.is_territory_issue() {
                            egui::Color32::from_rgb(235, 92, 76)
                        } else {
                            egui::Color32::from_rgb(240, 174, 58)
                        };
                        painter.rect_filled(
                            rect,
                            4.0,
                            egui::Color32::from_rgba_unmultiplied(28, 20, 14, 226),
                        );
                        painter.rect_stroke(
                            rect,
                            4.0,
                            egui::Stroke::new(1.2, stroke_col),
                            egui::StrokeKind::Middle,
                        );
                        painter.galley(rect.min + pad, galley, egui::Color32::WHITE);
                    }
                }
            }
        }
    }
    if let (Some(a), Some(b)) = (ui_state.drag_select_start, ui_state.drag_select_current) {
        if a.distance(b) > 8.0 {
            let rect = egui::Rect::from_two_pos(egui::pos2(a.x, a.y), egui::pos2(b.x, b.y));
            painter.rect_filled(
                rect,
                0.0,
                egui::Color32::from_rgba_unmultiplied(60, 210, 110, 35),
            );
            painter.rect_stroke(
                rect,
                0.0,
                egui::Stroke::new(1.5, egui::Color32::from_rgb(70, 230, 120)),
                egui::StrokeKind::Middle,
            );
        }
    }

    // 1. TOP RESOURCE & CONTROL BAR (Weathered Oak + Brass + Illustrated Icons)
    let full_width = ctx.content_rect().width();
    egui::Area::new(egui::Id::new("top_bar"))
        .fixed_pos(egui::pos2(0.0, 0.0))
        .show(ctx, |ui| {
            oak_frame()
                .corner_radius(egui::CornerRadius::ZERO)
                .inner_margin(egui::Margin::symmetric(12, 6))
                .show(ui, |ui| {
                    ui.set_min_width((full_width - 26.0).max(240.0));
                    ui.horizontal_wrapped(|ui| {
                        // Gold icon + Treasury + Net/min
                        if let Some(tex) = icons.resources.get("gold") {
                            ui.image((tex.id(), egui::vec2(22.0, 22.0)));
                        }
                        let gold = game.sim.economy.gold as i32;
                        let net = game.sim.economy.net_gold_per_min;
                        let net_col = if net >= 0.0 {
                            egui::Color32::from_rgb(125, 228, 138)
                        } else {
                            egui::Color32::from_rgb(245, 112, 98)
                        };
                        ui.label(
                            egui::RichText::new(format!("{}", gold))
                                .size(16.0)
                                .strong()
                                .color(BRASS_BRIGHT),
                        )
                        .on_hover_text(format!(
                            "Tax: +{:.1}/m | Market Stalls: +{:.1}/m | Upkeep: -{:.1}/m",
                            game.sim.economy.tax_gold_per_min,
                            game.sim.economy.stall_gold_per_min,
                            game.sim.economy.upkeep_gold_per_min
                        ));
                        ui.label(egui::RichText::new(format!("({:+.1}/m)", net)).color(net_col));
                        ui.separator();

                        // Population summary
                        let mut tier_parts = Vec::new();
                        for tid in &game.sim.registry.tier_order {
                            let count = *game.sim.economy.pop_by_tier.get(tid).unwrap_or(&0);
                            if count > 0 {
                                let tname = game.sim.registry.tiers[tid].name.as_str();
                                tier_parts.push(format!("{}: {}", tname, count));
                            }
                        }
                        let pop_tip = if tier_parts.is_empty() {
                            "Build Citizen Houses to attract Pioneers!".into()
                        } else {
                            tier_parts.join(" | ")
                        };
                        ui.label(
                            egui::RichText::new(format!(
                                "Pop {}",
                                game.sim.economy.total_population
                            ))
                            .size(15.0)
                            .strong()
                            .color(PARCHMENT),
                        )
                        .on_hover_text(pop_tip);
                        let (wdir, wkt) = game.sim.wind_compass_label();
                        ui.label(
                            egui::RichText::new(format!("Wind {} {}kt", wdir, wkt))
                                .size(12.5)
                                .color(egui::Color32::from_rgb(155, 215, 240)),
                        )
                        .on_hover_text(
                            "Live Ocean Wind — ships sail up to 40% faster downwind and slower into headwinds; chimney smoke drifts with the breeze.",
                        );
                        ui.separator();

                        // Illustrated Stockpile Badges (Click any resource icon to see required buildings!)
                        let quick_res = [
                            ("wood", "Wood"),
                            ("stone", "Stone"),
                            ("tools", "Tools"),
                            ("bricks", "Bricks"),
                            ("fish", "Fish"),
                            ("cloth", "Cloth"),
                            ("alcohol", "Ale"),
                            ("salt", "Salt"),
                            ("steel", "Steel"),
                            ("manuscripts", "Books"),
                            ("silicon", "Silicon"),
                            ("electronics", "Tech"),
                        ];
                        for (id, label) in quick_res {
                            if game.sim.registry.resources.contains_key(id) {
                                let amt = *game.sim.stockpile.get(id).unwrap_or(&0);
                                let selected = ui_state.resource_guide_id.as_deref() == Some(id);
                                let amt_text = format!("{}", amt);
                                let resp = draw_resource_chip(
                                    ui,
                                    egui::Id::new(("top_res_badge", id)),
                                    icons.resources.get(id),
                                    &amt_text,
                                    selected,
                                    if amt == 0 {
                                        egui::Color32::from_rgb(235, 130, 115)
                                    } else {
                                        PARCHMENT
                                    },
                                );
                                let tip = format_resource_hover_tip(&game.sim, id, label);
                                if resp.on_hover_text(tip).clicked() {
                                    sound.play(SoundEffect::UiClick);
                                    ui_state.resource_guide_id = if selected {
                                        None
                                    } else {
                                        Some(id.to_string())
                                    };
                                }
                            }
                        }
                        if ui
                            .button("All Goods")
                            .on_hover_text("View all resources (including Iron Ore, Charcoal, Iron) — click any icon to inspect its build chain!")
                            .clicked()
                        {
                            ui_state.show_full_stockpile = !ui_state.show_full_stockpile;
                        }
                        if ui
                            .button(egui::RichText::new("Trade").color(BRASS_BRIGHT))
                            .on_hover_text("Buy emergency Tools/goods or sell surplus at your Coastal Contor")
                            .clicked()
                        {
                            ui_state.show_trade_panel = !ui_state.show_trade_panel;
                        }
                        ui.separator();

                        // Speed controls
                        if ui.selectable_label(game.sim.paused, "||").clicked() {
                            game.sim.paused = !game.sim.paused;
                        }
                        for spd in [1.0_f32, 2.0, 4.0] {
                            if ui
                                .selectable_label(
                                    !game.sim.paused
                                        && (game.sim.speed_multiplier - spd).abs() < 0.1,
                                    format!("{}x", spd as i32),
                                )
                                .clicked()
                            {
                                game.sim.paused = false;
                                game.sim.speed_multiplier = spd;
                            }
                        }
                        ui.separator();

                        if ui.button("Techs").clicked() {
                            ui_state.show_tech_panel = !ui_state.show_tech_panel;
                        }
                        let disc_count = game.sim.cultures.iter().filter(|c| c.discovered).count();
                        let dip_lbl = if disc_count > 0 {
                            format!("Diplomacy ({})", disc_count)
                        } else {
                            "Diplomacy".to_string()
                        };
                        let dip_col = if disc_count > 0 {
                            BRASS_BRIGHT
                        } else {
                            PARCHMENT_DIM
                        };
                        if ui
                            .button(egui::RichText::new(dip_lbl).color(dip_col))
                            .on_hover_text("Inspect discovered island cultures, sign Trade Pacts, form Alliances, or trade specialty goods")
                            .clicked()
                        {
                            ui_state.show_diplomacy_panel = !ui_state.show_diplomacy_panel;
                        }
                        let npc_col = if npc_mind.config.enabled {
                            egui::Color32::from_rgb(152, 232, 168)
                        } else {
                            PARCHMENT
                        };
                        if ui
                            .button(egui::RichText::new("NPCs").color(npc_col))
                            .on_hover_text("Inspect NPC Micro Character JSONs & optional Mini-LLM partial freewill")
                            .clicked()
                        {
                            ui_state.show_npc_panel = !ui_state.show_npc_panel;
                        }
                        if ui
                            .button(egui::RichText::new("Packs").color(egui::Color32::from_rgb(138, 214, 248)))
                            .clicked()
                        {
                            ui_state.pending_pack_selection =
                                game.sim.registry.enabled_pack_ids.iter().cloned().collect();
                            ui_state.show_packs_modal = !ui_state.show_packs_modal;
                        }

                        let up_snap = updater.snapshot();
                        let (up_lbl, up_col) = if up_snap.appimage_restart_ready {
                            ("Restart!", egui::Color32::from_rgb(110, 240, 140))
                        } else if up_snap.has_newer_release() || up_snap.has_newer_packs() {
                            ("Update!", BRASS_BRIGHT)
                        } else {
                            ("Updates", PARCHMENT_DIM)
                        };
                        if ui
                            .button(egui::RichText::new(up_lbl).strong().color(up_col))
                            .clicked()
                        {
                            ui_state.show_updater_modal = !ui_state.show_updater_modal;
                        }

                        let snd_lbl = if sound.settings.master_muted {
                            "Audio:Muted"
                        } else if sound.settings.music_enabled
                            && sound.settings.music_source.is_radio()
                        {
                            "Radio"
                        } else {
                            "Audio"
                        };
                        let snd_col = if sound.settings.master_muted {
                            egui::Color32::from_rgb(235, 130, 120)
                        } else if ui_state.show_audio_panel {
                            BRASS_BRIGHT
                        } else {
                            PARCHMENT
                        };
                        if ui
                            .button(egui::RichText::new(snd_lbl).strong().color(snd_col))
                            .on_hover_text(
                                "Open Soundscape & Old Forge Radio Mixer (independent Ocean, Music, SFX & Chime controls)",
                            )
                            .clicked()
                        {
                            ui_state.show_audio_panel = !ui_state.show_audio_panel;
                        }

                        if ui
                            .button(egui::RichText::new("Menu (Esc)").strong().color(BRASS_BRIGHT))
                            .clicked()
                        {
                            ui_state.show_game_menu = !ui_state.show_game_menu;
                        }
                    });
                });
        });

    // Status Banner
    if let Some((msg, _)) = &ui_state.status_banner {
        let max_banner_w = (full_width - 80.0).clamp(260.0, 760.0);
        egui::Area::new(egui::Id::new("status_banner"))
            .anchor(egui::Align2::CENTER_TOP, [0.0, 54.0])
            .interactable(false)
            .order(egui::Order::Foreground)
            .show(ctx, |ui| {
                let galley = egui::WidgetText::from(
                    egui::RichText::new(msg).size(14.0).color(BRASS_BRIGHT),
                )
                .into_galley(
                    ui,
                    Some(egui::TextWrapMode::Wrap),
                    max_banner_w,
                    egui::TextStyle::Body,
                );
                oak_frame()
                    .inner_margin(egui::Margin::symmetric(16, 7))
                    .show(ui, |ui| {
                        ui.add(egui::Label::new(galley).selectable(false));
                    });
            });
    }

    // Placement validation tooltip
    if let (ToolMode::Build(def_id), Some((tx, ty))) = (&ui_state.tool, ui_state.hovered_tile) {
        let res = game.sim.can_place_building(def_id, tx, ty);
        let msg = match res {
            PlacementResult::Ok => None,
            PlacementResult::Locked(s) => Some(s),
            PlacementResult::InsufficientGold(g) => Some(format!("Need {} Gold", g)),
            PlacementResult::InsufficientResource(r, a) => Some(format!("Need {} {}", a, r)),
            PlacementResult::InvalidTerrain(s) => Some(s),
            PlacementResult::OutOfBounds => Some("Out of map bounds".into()),
            PlacementResult::OutOfMarketTerritory => {
                Some("Outside Marketplace/Contor territory".into())
            }
        };
        if let Some(err) = msg {
            let max_hint_w = (full_width - 80.0).clamp(240.0, 560.0);
            egui::Area::new(egui::Id::new("place_hint"))
                .anchor(egui::Align2::CENTER_BOTTOM, [0.0, -310.0])
                .interactable(false)
                .order(egui::Order::Foreground)
                .show(ctx, |ui| {
                    let galley = egui::WidgetText::from(
                        egui::RichText::new(err)
                            .strong()
                            .color(egui::Color32::WHITE),
                    )
                    .into_galley(
                        ui,
                        Some(egui::TextWrapMode::Wrap),
                        max_hint_w,
                        egui::TextStyle::Body,
                    );
                    egui::Frame::new()
                        .fill(egui::Color32::from_rgba_unmultiplied(115, 28, 22, 232))
                        .stroke(egui::Stroke::new(1.2, egui::Color32::from_rgb(230, 120, 100)))
                        .corner_radius(4.0)
                        .inner_margin(egui::Margin::symmetric(12, 5))
                        .show(ui, |ui| {
                            ui.add(egui::Label::new(galley).selectable(false));
                        });
                });
        }
    }

    // 2. BOTTOM-LEFT: FRAMED MINIMAP + INSPECTOR / UNIT COMMAND CARD
    egui::Window::new("Settlement & Command")
        .anchor(egui::Align2::LEFT_BOTTOM, [10.0, -10.0])
        .resizable(false)
        .collapsible(false)
        .title_bar(false)
        .frame(oak_frame())
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                // Clickable Minimap with brass frame (auto-scales cleanly from 72x56 up to Huge 192x144!)
                let tile_px = (184.0 / game.sim.map.width as f32)
                    .min(144.0 / game.sim.map.height as f32)
                    .clamp(0.92, 2.2);
                let mw = game.sim.map.width as f32 * tile_px;
                let mh = game.sim.map.height as f32 * tile_px;
                let (rect, resp) =
                    ui.allocate_exact_size(egui::vec2(mw, mh), egui::Sense::click_and_drag());
                let mp = ui.painter_at(rect);
                // Dark fog base so unexplored tiles cost zero draw calls on Huge maps
                mp.rect_filled(rect, 3.0, egui::Color32::from_rgb(10, 14, 20));

                let step: usize = if game.sim.map.width >= 250 {
                    3
                } else if game.sim.map.width >= 160 {
                    2
                } else {
                    1
                };
                let cell = (tile_px * step as f32 + 0.35).max(1.4);
                for y in (0..game.sim.map.height as usize).step_by(step) {
                    for x in (0..game.sim.map.width as usize).step_by(step) {
                        let t = game.sim.map.get(x as u16, y as u16);
                        if !t.explored {
                            continue;
                        }
                        let col = if let Some(bid) = t.building_id {
                            if let Some(c_col) = game
                                .sim
                                .buildings
                                .iter()
                                .find(|b| b.id == bid)
                                .and_then(|b| b.owner_culture_id)
                                .and_then(|cid| game.sim.cultures.iter().find(|c| c.id == cid))
                                .map(|c| c.color)
                            {
                                egui::Color32::from_rgb(
                                    (c_col[0] * 255.0) as u8,
                                    (c_col[1] * 255.0) as u8,
                                    (c_col[2] * 255.0) as u8,
                                )
                            } else {
                                egui::Color32::from_rgb(235, 195, 95)
                            }
                        } else if t.has_road {
                            egui::Color32::from_rgb(175, 145, 100)
                        } else {
                            match t.terrain {
                                TerrainKind::Sand => egui::Color32::from_rgb(200, 180, 130),
                                TerrainKind::Grass => egui::Color32::from_rgb(76, 132, 58),
                                TerrainKind::Forest => egui::Color32::from_rgb(44, 96, 42),
                                TerrainKind::StoneDeposit => egui::Color32::from_rgb(130, 134, 136),
                                TerrainKind::IronDeposit => egui::Color32::from_rgb(120, 82, 72),
                                TerrainKind::SaltDeposit => egui::Color32::from_rgb(220, 230, 235),
                                TerrainKind::Mountain => egui::Color32::from_rgb(110, 106, 112),
                                TerrainKind::Water => egui::Color32::from_rgb(22, 62, 102),
                                TerrainKind::DeepWater => egui::Color32::from_rgb(13, 34, 58),
                            }
                        };
                        let px = rect.left() + x as f32 * tile_px;
                        let py = rect.top() + y as f32 * tile_px;
                        mp.rect_filled(
                            egui::Rect::from_min_size(egui::pos2(px, py), egui::vec2(cell, cell)),
                            0.0,
                            col,
                        );
                    }
                }

                // Bright golden markers for discovered unclaimed secrets on the minimap
                for sec in &game.sim.map.secrets {
                    if sec.claimed || !game.sim.map.get(sec.x, sec.y).explored {
                        continue;
                    }
                    let sx = rect.left() + (sec.x as f32 + 0.5) * tile_px;
                    let sy = rect.top() + (sec.y as f32 + 0.5) * tile_px;
                    mp.circle_filled(
                        egui::pos2(sx, sy),
                        3.0,
                        egui::Color32::from_rgb(255, 222, 72),
                    );
                }

                for u in &game.sim.units {
                    let col = if u.faction == UnitFaction::Player {
                        egui::Color32::from_rgb(70, 210, 255)
                    } else {
                        egui::Color32::from_rgb(245, 65, 65)
                    };
                    mp.circle_filled(
                        egui::pos2(rect.left() + u.x * tile_px, rect.top() + u.y * tile_px),
                        2.5,
                        col,
                    );
                }

                mp.circle_stroke(
                    egui::pos2(
                        rect.left() + rig.focus.x * tile_px,
                        rect.top() + rig.focus.z * tile_px,
                    ),
                    5.5,
                    egui::Stroke::new(1.4, egui::Color32::WHITE),
                );
                mp.rect_stroke(
                    rect,
                    3.0,
                    egui::Stroke::new(1.5, BRASS),
                    egui::StrokeKind::Middle,
                );

                if resp.clicked() || resp.dragged() {
                    if let Some(pos) = resp.interact_pointer_pos() {
                        let nx = ((pos.x - rect.left()) / tile_px)
                            .clamp(2.0, game.sim.map.width as f32 - 2.0);
                        let nz = ((pos.y - rect.top()) / tile_px)
                            .clamp(2.0, game.sim.map.height as f32 - 2.0);
                        rig.target_focus.x = nx;
                        rig.target_focus.z = nz;
                    }
                }

                ui.separator();

                // Inspector Card
                ui.vertical(|ui| {
                    ui.set_min_width(275.0);
                    ui.set_max_width(305.0);

                    if !ui_state.selected_unit_ids.is_empty() {
                        let count = ui_state.selected_unit_ids.len();
                        ui.label(
                            egui::RichText::new(format!("{} Unit(s) Selected", count))
                                .size(15.0)
                                .strong()
                                .color(egui::Color32::from_rgb(130, 238, 165)),
                        );
                        for uid in ui_state.selected_unit_ids.iter().take(4) {
                            if let Some(u) = game.sim.units.iter().find(|u| u.id == *uid) {
                                let label = if let Some(prof) = &u.profile {
                                    format!("• {} — {} (HP {}/{})", prof.name, u.name, u.hp, u.max_hp)
                                } else {
                                    format!("• {} (HP {}/{})", u.name, u.hp, u.max_hp)
                                };
                                ui.label(label);
                            }
                        }
                        if count == 1 {
                            let uid = *ui_state.selected_unit_ids.iter().next().unwrap();
                            if let Some(u) = game.sim.units.iter().find(|u| u.id == uid).cloned() {
                                if u.transport_capacity > 0 {
                                    ui.label(
                                        egui::RichText::new(format!(
                                            "Embarked Troops: {}/{}",
                                            u.embarked_units.len(),
                                            u.transport_capacity
                                        ))
                                        .color(BRASS_BRIGHT),
                                    );
                                    for p in &u.embarked_units {
                                        ui.label(
                                            egui::RichText::new(format!("  • {}", p.name))
                                                .small()
                                                .color(PARCHMENT_DIM),
                                        );
                                    }
                                }
                                if let Some((ref cargo, amt)) = u.ship_cargo {
                                    ui.label(
                                        egui::RichText::new(format!("Cargo Hold: {} {}", amt, cargo))
                                            .small()
                                            .color(egui::Color32::from_rgb(138, 214, 248)),
                                    );
                                }
                                if let Some(prof) = &u.profile {
                                    draw_npc_profile_card(ui, &game.sim, &mut npc_mind, true, u.id, prof);
                                }
                            }
                        }
                        ui.separator();
                        ui.label(
                            egui::RichText::new(
                                "Right-click land/water to Move (Aircraft fly anywhere!).\nFishing Boats: right-click water to fish.\nTroops: right-click Transport to board; right-click shore to land.",
                            )
                            .small()
                            .color(PARCHMENT_DIM),
                        );
                    } else if let Some(aid) = ui_state.selected_actor_id {
                        if let Some(a) = game.sim.actors.iter().find(|a| a.id == aid).cloned() {
                            if let Some(prof) = &a.profile {
                                draw_npc_profile_card(ui, &game.sim, &mut npc_mind, false, a.id, prof);
                            }
                        } else {
                            ui_state.selected_actor_id = None;
                        }
                    } else if let Some(bid) = ui_state.selected_building_id {
                        if let Some(b) = game.sim.buildings.iter().find(|b| b.id == bid).cloned() {
                            if let Some(def) = game.sim.registry.buildings.get(&b.def_id).cloned() {
                                ui.horizontal(|ui| {
                                    if let Some(tex) = icons.building_icon(&def.id, &def.archetype) {
                                        ui.image((tex.id(), egui::vec2(34.0, 34.0)));
                                    }
                                    ui.vertical(|ui| {
                                        ui.label(
                                            egui::RichText::new(&def.name)
                                                .size(15.0)
                                                .strong()
                                                .color(BRASS_BRIGHT),
                                        );
                                        if !def.is_housing && !def.outputs.is_empty() {
                                            let lbl = if b.paused { "Resume" } else { "Pause" };
                                            if ui.small_button(lbl).clicked() {
                                                let _ = game.sim.issue_command(
                                                    SimCommand::TogglePauseBuilding {
                                                        building_id: b.id,
                                                    },
                                                );
                                            }
                                        }
                                    });
                                });

                                if let Some(house) = &b.house {
                                    if let Some(warn) = b.connectivity_warning {
                                        let wcol = if warn.is_territory_issue() {
                                            egui::Color32::from_rgb(245, 108, 94)
                                        } else {
                                            egui::Color32::from_rgb(245, 176, 86)
                                        };
                                        ui.label(
                                            egui::RichText::new(format!("! {}", warn.message()))
                                                .small()
                                                .strong()
                                                .color(wcol),
                                        );
                                    }
                                    let tier_name = game
                                        .sim
                                        .registry
                                        .tiers
                                        .get(&house.tier_id)
                                        .map(|t| t.name.as_str())
                                        .unwrap_or(&house.tier_id);
                                    ui.label(format!(
                                        "Tier: {} ({:.0} residents)",
                                        tier_name, house.residents
                                    ));
                                    for (need, sat) in &house.need_satisfaction {
                                        ui.add(
                                            egui::ProgressBar::new(*sat)
                                                .text(format!("{}: {:.0}%", need, sat * 100.0)),
                                        );
                                    }
                                    if !house.missing_for_upgrade.is_empty() {
                                        ui.label(
                                            egui::RichText::new(format!(
                                                "Next tier needs: {}",
                                                house.missing_for_upgrade.join(", ")
                                            ))
                                            .small()
                                            .color(BRASS_BRIGHT),
                                        );
                                    }
                                } else {
                                    if !def.inputs.is_empty() || !def.outputs.is_empty() {
                                        ui.label(
                                            egui::RichText::new(format!(
                                                "Speed: {:.0}% | Upkeep: -{:.0}g/m",
                                                b.speed_multiplier * 100.0,
                                                def.upkeep_per_min
                                            ))
                                            .small()
                                            .color(PARCHMENT_DIM),
                                        );
                                        if let Some(recipe) =
                                            format_building_recipe(&game.sim.registry, &def, false)
                                        {
                                            ui.label(
                                                egui::RichText::new(recipe)
                                                    .small()
                                                    .color(PARCHMENT),
                                            );
                                        }
                                    }
                                    if let Some((diag, is_warn)) = game.sim.building_diagnostic(&b) {
                                        let col = if is_warn {
                                            egui::Color32::from_rgb(245, 168, 92)
                                        } else {
                                            egui::Color32::from_rgb(130, 226, 150)
                                        };
                                        ui.label(egui::RichText::new(diag).small().color(col));
                                    } else if !b.connected_to_market {
                                        ui.label(
                                            egui::RichText::new("! Outside Market Radius")
                                                .small()
                                                .color(egui::Color32::from_rgb(245, 100, 90)),
                                        );
                                    }
                                    if !b.output_buffer.is_empty() {
                                        let buf: Vec<String> = b
                                            .output_buffer
                                            .iter()
                                            .filter(|(_, v)| **v > 0)
                                            .map(|(k, v)| {
                                                format!(
                                                    "{}: {}",
                                                    res_display_name(&game.sim.registry, k),
                                                    v
                                                )
                                            })
                                            .collect();
                                        if !buf.is_empty() {
                                            ui.label(format!("Awaiting Cart: {}", buf.join(", ")));
                                        }
                                    }
                                    if !def.sells_resources.is_empty() {
                                        let sold: Vec<&str> = def
                                            .sells_resources
                                            .iter()
                                            .map(|r| res_display_name(&game.sim.registry, r))
                                            .collect();
                                        ui.label(
                                            egui::RichText::new(format!("Sells: {}", sold.join(", ")))
                                                .small()
                                                .color(BRASS_BRIGHT),
                                        );
                                    }
                                    if def.id == "warehouse" {
                                        ui.separator();
                                        ui.horizontal_wrapped(|ui| {
                                            if ui.button("Open Contor Trade").clicked() {
                                                ui_state.show_trade_panel = true;
                                            }
                                            let tool_price =
                                                game.sim.registry.resource_buy_price("tools");
                                            if ui
                                                .button(format!("Buy 1 Tool ({}g)", tool_price))
                                                .clicked()
                                            {
                                                try_trade_resource(
                                                    &mut game,
                                                    &mut ui_state,
                                                    &sound,
                                                    "tools",
                                                    1,
                                                );
                                            }
                                        });
                                    }
                                }

                                if !def.trainable_units.is_empty() {
                                    ui.separator();
                                    ui.label(egui::RichText::new("Train Units:").strong());
                                    ui.horizontal_wrapped(|ui| {
                                        for uid in &def.trainable_units {
                                            if let Some(prof) =
                                                game.sim.registry.professions.get(uid)
                                            {
                                                let cost_txt: Vec<String> = prof
                                                    .train_cost
                                                    .iter()
                                                    .map(|(k, v)| format!("{} {}", v, k))
                                                    .collect();
                                                if ui
                                                    .button(format!("+ {}", prof.name))
                                                    .on_hover_text(format!(
                                                        "{}\nCost: {}",
                                                        prof.description,
                                                        cost_txt.join(", ")
                                                    ))
                                                    .clicked()
                                                {
                                                    if let Err(err) = game.sim.issue_command(
                                                        SimCommand::TrainUnit {
                                                            building_id: b.id,
                                                            profession_id: uid.clone(),
                                                        },
                                                    ) {
                                                        ui_state.status_banner = Some((err, 3.0));
                                                    }
                                                }
                                            }
                                        }
                                    });
                                    if !b.train_queue.is_empty() {
                                        ui.label(format!(
                                            "Training: {} ({:.1}s)",
                                            b.train_queue[0].0, b.train_queue[0].1
                                        ));
                                    }
                                }
                            }
                        }
                    } else {
                        ui.label(
                            egui::RichText::new("Archipelago 1503")
                                .size(15.0)
                                .strong()
                                .color(BRASS_BRIGHT),
                        );
                        ui.label(
                            egui::RichText::new(
                                "WASD / Space+Drag: Pan | Q/E: Rotate | Wheel: Zoom\nLeft-drag: Box-select units | Esc: Menu\nStart with Marketplace, Houses & Woodcutter!",
                            )
                            .small()
                            .color(PARCHMENT_DIM),
                        );
                    }
                });
            });
        });

    // 3. LARGE, READABLE BOTTOM-RIGHT BUILD PALETTE (Illustrated Cards!)
    egui::Window::new("Build Palette")
        .anchor(egui::Align2::RIGHT_BOTTOM, [-10.0, -10.0])
        .resizable(false)
        .collapsible(false)
        .title_bar(false)
        .frame(oak_frame())
        .show(ctx, |ui| {
            ui.set_min_width(600.0);
            ui.set_max_width(635.0);
            ui.horizontal_wrapped(|ui| {
                let cats = [
                    (BuildingCategory::Infrastructure, "Infra"),
                    (BuildingCategory::Housing, "Houses"),
                    (BuildingCategory::Gathering, "Gather"),
                    (BuildingCategory::Food, "Food"),
                    (BuildingCategory::Processing, "Industry"),
                    (BuildingCategory::Civic, "Civic"),
                    (BuildingCategory::Military, "Military"),
                ];
                for (cat, label) in cats {
                    let active = ui_state.build_category == cat;
                    let text = egui::RichText::new(label)
                        .size(14.0)
                        .strong()
                        .color(if active { BRASS_BRIGHT } else { PARCHMENT });
                    if ui.selectable_label(active, text).clicked() {
                        ui_state.build_category = cat;
                    }
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui
                        .selectable_label(
                            ui_state.tool == ToolMode::Demolish,
                            egui::RichText::new("Demolish (X)")
                                .size(13.0)
                                .color(egui::Color32::from_rgb(245, 130, 120)),
                        )
                        .on_hover_text(
                            "Demolish buildings or roads (refunds 50% Gold & building goods)",
                        )
                        .clicked()
                    {
                        ui_state.tool = if ui_state.tool == ToolMode::Demolish {
                            ToolMode::Select
                        } else {
                            ToolMode::Demolish
                        };
                    }
                });
            });
            ui.separator();

            egui::ScrollArea::vertical()
                .max_height(230.0)
                .show(ui, |ui| {
                    egui::Grid::new("build_cards_grid")
                        .num_columns(3)
                        .spacing([8.0, 8.0])
                        .show(ui, |ui| {
                            let mut col_i = 0;
                            let order = game.sim.registry.building_order.clone();
                            for def_id in order {
                                let def = game.sim.registry.buildings[&def_id].clone();
                                if def.category != ui_state.build_category {
                                    continue;
                                }
                                let unlocked = game.sim.is_building_unlocked(&def);
                                let selected = ui_state.tool == ToolMode::Build(def_id.clone());
                                let pack_src = game
                                    .sim
                                    .registry
                                    .source_pack_of_building
                                    .get(&def_id)
                                    .map(|s| s.as_str())
                                    .unwrap_or("core");

                                let mut costs = vec![format!("{}g", def.gold_cost)];
                                for (r, a) in &def.resource_cost {
                                    costs.push(format!(
                                        "{} {}",
                                        a,
                                        &r[..r.len().min(3)].to_uppercase()
                                    ));
                                }
                                let compact_recipe =
                                    format_building_recipe(&game.sim.registry, &def, true);

                                let card_bg = if selected {
                                    egui::Color32::from_rgb(98, 72, 36)
                                } else if unlocked.is_ok() {
                                    OAK_CARD
                                } else {
                                    OAK_PANEL
                                };
                                let border = if selected {
                                    egui::Stroke::new(2.0, BRASS_BRIGHT)
                                } else if unlocked.is_ok() {
                                    egui::Stroke::new(1.0, BRASS)
                                } else {
                                    egui::Stroke::new(1.0, egui::Color32::from_rgb(76, 62, 48))
                                };

                                let frame_resp = egui::Frame::new()
                                    .fill(card_bg)
                                    .stroke(border)
                                    .corner_radius(5.0)
                                    .inner_margin(egui::Margin::same(6))
                                    .show(ui, |ui| {
                                        ui.set_min_size(egui::vec2(176.0, 62.0));
                                        ui.set_max_size(egui::vec2(184.0, 68.0));
                                        ui.horizontal(|ui| {
                                            if let Some(tex) = icons.building_icon(&def.id, &def.archetype) {
                                                ui.image((tex.id(), egui::vec2(40.0, 40.0)));
                                            }
                                            ui.vertical(|ui| {
                                                ui.spacing_mut().item_spacing.y = 1.5;
                                                let title_col = if unlocked.is_ok() {
                                                    PARCHMENT
                                                } else {
                                                    PARCHMENT_DIM
                                                };
                                                ui.label(
                                                    egui::RichText::new(&def.name)
                                                        .size(13.0)
                                                        .strong()
                                                        .color(title_col),
                                                );
                                                if unlocked.is_ok() {
                                                    ui.label(
                                                        egui::RichText::new(costs.join(" · "))
                                                            .size(11.0)
                                                            .color(BRASS_BRIGHT),
                                                    );
                                                } else if let Err(ref reason) = unlocked {
                                                    ui.label(
                                                        egui::RichText::new(reason)
                                                            .size(11.0)
                                                            .color(egui::Color32::from_rgb(
                                                                225, 130, 115,
                                                            )),
                                                    );
                                                }
                                                if let Some(ref rec) = compact_recipe {
                                                    ui.label(
                                                        egui::RichText::new(rec)
                                                            .size(10.5)
                                                            .color(PARCHMENT_DIM),
                                                    );
                                                }
                                            });
                                        });
                                    });

                                let interact = ui.interact(
                                    frame_resp.response.rect,
                                    egui::Id::new(("bld_card", &def_id)),
                                    egui::Sense::click(),
                                );
                                let full_recipe =
                                    format_building_recipe(&game.sim.registry, &def, false);
                                let mut extra = Vec::new();
                                if let Some(r) = full_recipe {
                                    extra.push(r);
                                }
                                if let Some(req) = &def.required_nearby_terrain {
                                    extra.push(format!(
                                        "Requires nearby {} ({:.0} tiles)",
                                        req.replace('_', " "),
                                        def.nearby_radius
                                    ));
                                }
                                if def.upkeep_per_min > 0.0 {
                                    extra.push(format!("Upkeep: -{:.0}g/min", def.upkeep_per_min));
                                }
                                let extra_block = if extra.is_empty() {
                                    String::new()
                                } else {
                                    format!("\n{}", extra.join(" | "))
                                };
                                let tip = match unlocked {
                                    Ok(()) => format!(
                                        "{} [Pack: {}]\n{}{}",
                                        def.name, pack_src, def.description, extra_block
                                    ),
                                    Err(ref reason) => {
                                        format!(
                                            "{}{}\nLocked: {}",
                                            def.description, extra_block, reason
                                        )
                                    }
                                };
                                if interact.on_hover_text(tip).clicked() && unlocked.is_ok() {
                                    ui_state.tool = if selected {
                                        ToolMode::Select
                                    } else {
                                        ToolMode::Build(def_id)
                                    };
                                }

                                col_i += 1;
                                if col_i % 3 == 0 {
                                    ui.end_row();
                                }
                            }
                        });
                });
        });

    // 4. GAME / PAUSE MENU MODAL (Esc or Menu button)
    if ui_state.show_game_menu {
        let mut open = ui_state.show_game_menu;
        egui::Window::new("Archipelago 1503 — Game Menu")
            .open(&mut open)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .collapsible(false)
            .resizable(false)
            .default_width(340.0)
            .show(ctx, |ui| {
                ui.vertical_centered_justified(|ui| {
                    if ui
                        .button(
                            egui::RichText::new("Resume Game")
                                .size(15.0)
                                .strong()
                                .color(BRASS_BRIGHT),
                        )
                        .clicked()
                    {
                        ui_state.show_game_menu = false;
                    }

                    if let Some((latest_path, label)) = latest_save_path() {
                        if ui
                            .button(format!("Continue Latest ({})", label))
                            .clicked()
                        {
                            if let Ok(json) = std::fs::read_to_string(&latest_path) {
                                if let Ok(loaded) = Simulation::load_json(&json) {
                                    game.sim = loaded;
                                    clear_visual_caches(&mut commands, &mut world_cache, &mut vis_map);
                                    ui_state.selected_building_id = None;
                                    ui_state.selected_unit_ids.clear();
                                    ui_state.show_game_menu = false;
                                    ui_state.status_banner =
                                        Some((format!("Loaded {}", label), 4.0));
                                }
                            }
                        }
                    }

                    if ui.button("Save Game (Manual Slot)").clicked() {
                        let dest = manual_save_path();
                        spawn_background_save(&game.sim, dest);
                        ui_state.status_banner = Some(("Saved manual_save.json!".into(), 3.5));
                    }

                    if ui.button("Load Manual Save").clicked() {
                        let path = manual_save_path();
                        if let Ok(json) = std::fs::read_to_string(&path) {
                            if let Ok(loaded) = Simulation::load_json(&json) {
                                game.sim = loaded;
                                clear_visual_caches(&mut commands, &mut world_cache, &mut vis_map);
                                ui_state.selected_building_id = None;
                                ui_state.selected_unit_ids.clear();
                                ui_state.show_game_menu = false;
                                ui_state.status_banner = Some(("Loaded manual save!".into(), 3.5));
                            }
                        } else {
                            ui_state.status_banner =
                                Some(("No manual save found yet.".into(), 3.0));
                        }
                    }

                    ui.separator();
                    let mode_lbl = if game.sim.peaceful_mode {
                        "Mode: Peaceful Builder (click for Skirmish)"
                    } else {
                        "Mode: Skirmish with Raiders (click for Peaceful)"
                    };
                    if ui.button(mode_lbl).clicked() {
                        let next = !game.sim.peaceful_mode;
                        let _ = game.sim.issue_command(SimCommand::SetPeacefulMode(next));
                    }
                    let road_lbl = if game.sim.strict_roads {
                        "Carts: Strict Dirt Roads ON (click for Off-Road)"
                    } else {
                        "Carts: Relaxed Off-Road (click for Strict Dirt Roads)"
                    };
                    if ui.button(road_lbl).clicked() {
                        let next = !game.sim.strict_roads;
                        let _ = game.sim.issue_command(SimCommand::SetStrictRoads(next));
                    }
                    if ui.button("Spawn Test Corsair Raid").clicked() {
                        let _ = game.sim.issue_command(SimCommand::SpawnRaiderWave);
                        ui_state.show_game_menu = false;
                    }
                    ui.separator();
                    ui.label(
                        egui::RichText::new(format!(
                            "Current Map: {}×{} · Secrets Found: {}/{}",
                            game.sim.map.width,
                            game.sim.map.height,
                            game.sim.map.secrets.iter().filter(|s| s.claimed).count(),
                            game.sim.map.secrets.len()
                        ))
                        .small()
                        .color(PARCHMENT_DIM),
                    );
                    ui.horizontal_wrapped(|ui| {
                        for preset in [
                            MapSizePreset::Standard,
                            MapSizePreset::Large,
                            MapSizePreset::Huge,
                            MapSizePreset::Grand,
                            MapSizePreset::Continental,
                        ] {
                            let short = match preset {
                                MapSizePreset::Standard => "Standard",
                                MapSizePreset::Large => "Large",
                                MapSizePreset::Huge => "Huge",
                                MapSizePreset::Grand => "Grand",
                                MapSizePreset::Continental => "Continental",
                            };
                            ui.selectable_value(&mut ui_state.new_map_size, preset, short);
                        }
                    });
                    if ui
                        .button(format!(
                            "New Random Archipelago ({})",
                            ui_state.new_map_size.label()
                        ))
                        .clicked()
                    {
                        let new_seed = game.sim.seed.wrapping_mul(31).wrapping_add(17);
                        let (mw, mh) = ui_state.new_map_size.dimensions();
                        if let Ok(new_sim) = Simulation::new_with_size(
                            game.packs_dir.clone(),
                            Some(&game.enabled_pack_ids),
                            new_seed,
                            game.sim.peaceful_mode,
                            mw,
                            mh,
                        ) {
                            let (hx, hy) = new_sim.map.starter_hub_tile;
                            let secret_count = new_sim.map.secrets.len();
                            game.sim = new_sim;
                            clear_visual_caches(&mut commands, &mut world_cache, &mut vis_map);
                            rig.focus = Vec3::new(hx as f32 + 2.5, 0.0, hy as f32 - 2.5);
                            rig.target_focus = rig.focus;
                            ui_state.selected_building_id = None;
                            ui_state.selected_actor_id = None;
                            ui_state.selected_unit_ids.clear();
                            ui_state.show_game_menu = false;
                            ui_state.status_banner = Some((
                                format!(
                                    "Generated {}×{} archipelago (seed {}, {} secrets hidden across the seas)!",
                                    mw, mh, new_seed, secret_count
                                ),
                                6.0,
                            ));
                        }
                    }

                    ui.separator();
                    let mut audio_changed = false;
                    audio_changed |= ui
                        .checkbox(&mut sound.settings.ocean_enabled, "Coastal Ocean Ambience")
                        .changed();
                    audio_changed |= ui
                        .checkbox(&mut sound.settings.music_enabled, "Music & Old Forge Radio")
                        .changed();
                    audio_changed |= ui
                        .checkbox(
                            &mut sound.settings.ui_build_sfx_enabled,
                            "UI & Construction SFX",
                        )
                        .changed();
                    audio_changed |= ui
                        .checkbox(
                            &mut sound.settings.market_chimes_enabled,
                            "Market Stall Coin Chimes (throttled)",
                        )
                        .changed();
                    audio_changed |= ui
                        .checkbox(
                            &mut sound.settings.alerts_sfx_enabled,
                            "Milestones & Raid Alerts",
                        )
                        .changed();
                    if audio_changed {
                        sound.sync_and_save();
                    }
                    if ui
                        .button(
                            egui::RichText::new("Soundscape & Old Forge Radio Mixer...")
                                .color(BRASS_BRIGHT),
                        )
                        .clicked()
                    {
                        ui_state.show_audio_panel = true;
                        ui_state.show_game_menu = false;
                    }
                    ui.checkbox(&mut autosave.enabled, "Autosave every 90s (3 rotating slots)");
                    if let Some(last) = &autosave.last_saved_label {
                        ui.label(
                            egui::RichText::new(format!("Last autosave: {}", last))
                                .small()
                                .weak(),
                        );
                    }

                    ui.separator();
                    if ui
                        .button(
                            egui::RichText::new("Quit Game")
                                .color(egui::Color32::from_rgb(245, 130, 120)),
                        )
                        .clicked()
                    {
                        app_exit.write(AppExit::Success);
                    }
                });
            });
        ui_state.show_game_menu = open;
    }

    // 5. OPTIONAL FULL STOCKPILE POPOVER (Click any resource icon to inspect its build chain!)
    if ui_state.show_full_stockpile {
        let mut open = ui_state.show_full_stockpile;
        egui::Window::new("Island Stockpile (All Registered Resources)")
            .open(&mut open)
            .default_width(520.0)
            .show(ctx, |ui| {
                ui.label(
                    egui::RichText::new(
                        "Click any resource icon below to see what buildings you need to produce it.",
                    )
                    .small()
                    .color(BRASS_BRIGHT),
                );
                ui.separator();
                let res_list: Vec<(String, String, i32)> = game
                    .sim
                    .registry
                    .resources
                    .iter()
                    .map(|(id, def)| {
                        let amt = *game.sim.stockpile.get(id).unwrap_or(&0);
                        (id.clone(), def.name.clone(), amt)
                    })
                    .collect();
                egui::Grid::new("stock_grid")
                    .striped(true)
                    .spacing([12.0, 5.0])
                    .show(ui, |ui| {
                        for (id, name, amt) in res_list {
                            let selected = ui_state.resource_guide_id.as_deref() == Some(&id);
                            let chip_resp = draw_resource_chip(
                                ui,
                                egui::Id::new(("stock_res_chip", &id)),
                                icons.resources.get(&id),
                                &name,
                                selected,
                                PARCHMENT,
                            );
                            if chip_resp
                                .on_hover_text(format_resource_hover_tip(&game.sim, &id, &name))
                                .clicked()
                            {
                                sound.play(SoundEffect::UiClick);
                                ui_state.resource_guide_id = Some(id.clone());
                            }
                            ui.label(egui::RichText::new(format!("{}", amt)).strong());
                            let producer_hint = {
                                let producers = game.sim.registry.producers_of(&id);
                                if producers.is_empty() {
                                    "—".to_string()
                                } else {
                                    producers
                                        .iter()
                                        .map(|b| b.name.as_str())
                                        .collect::<Vec<_>>()
                                        .join(" / ")
                                }
                            };
                            ui.label(egui::RichText::new(producer_hint).small().color(PARCHMENT_DIM));
                            let buy_p = game.sim.registry.resource_buy_price(&id);
                            let sell_p = game.sim.registry.resource_sell_price(&id);
                            ui.label(
                                egui::RichText::new(format!("Buy {}g / Sell {}g", buy_p, sell_p))
                                    .small()
                                    .weak(),
                            );
                            if ui.small_button("How to make").clicked() {
                                sound.play(SoundEffect::UiClick);
                                ui_state.resource_guide_id = Some(id);
                            }
                            ui.end_row();
                        }
                    });
            });
        ui_state.show_full_stockpile = open;
    }

    // 6. OPTIONAL TECH RESEARCH WINDOW
    if ui_state.show_tech_panel {
        let mut open = ui_state.show_tech_panel;
        egui::Window::new("Technology & Guild Research")
            .open(&mut open)
            .show(ctx, |ui| {
                if let Some(active) = &game.sim.economy.active_research {
                    let frac = (active.progress_seconds / active.total_seconds).clamp(0.0, 1.0);
                    ui.add(egui::ProgressBar::new(frac).text(format!(
                        "Researching {} ({:.0}%)",
                        active.tech_id,
                        frac * 100.0
                    )));
                    ui.separator();
                }
                let order = game.sim.registry.tech_order.clone();
                for tid in order {
                    let tech = game.sim.registry.techs[&tid].clone();
                    let done = game.sim.economy.researched_techs.contains(&tid);
                    let has_bld = game
                        .sim
                        .buildings
                        .iter()
                        .any(|b| b.def_id == tech.required_building);
                    ui.horizontal(|ui| {
                        let status = if done {
                            "[Done] "
                        } else if !has_bld {
                            "[Needs Building] "
                        } else {
                            ""
                        };
                        ui.label(egui::RichText::new(format!("{}{}", status, tech.name)).strong())
                            .on_hover_text(&tech.description);
                        if !done
                            && has_bld
                            && game.sim.economy.active_research.is_none()
                            && ui.button(format!("Research ({}g)", tech.gold_cost)).clicked()
                        {
                            if let Err(err) =
                                game.sim.issue_command(SimCommand::StartResearch { tech_id: tid })
                            {
                                ui_state.status_banner = Some((err, 3.0));
                            }
                        }
                    });
                    ui.label(egui::RichText::new(&tech.description).small().weak());
                }
            });
        ui_state.show_tech_panel = open;
    }

    // 7. PLUG-AND-PLAY PACKS & REGISTRY INSPECTOR MODAL
    if ui_state.show_packs_modal {
        let mut open = ui_state.show_packs_modal;
        egui::Window::new("Plug-and-Play Packs & Registry Inspector")
            .open(&mut open)
            .default_width(580.0)
            .show(ctx, |ui| {
                ui.label("Drop any new pack folder in data/packs/ with resources.toml, professions.toml, buildings.toml, tiers.toml, techs.toml to extend the game!");
                ui.separator();
                for pack in &game.sim.registry.discovered_packs {
                    let mut checked = ui_state.pending_pack_selection.contains(&pack.id);
                    let locked = pack.id == "anno1503_pilot";
                    ui.add_enabled_ui(!locked, |ui| {
                        if ui
                            .checkbox(
                                &mut checked,
                                format!("{} (v{}) [{}]", pack.name, pack.version, pack.id),
                            )
                            .changed()
                        {
                            if checked {
                                ui_state.pending_pack_selection.insert(pack.id.clone());
                            } else {
                                ui_state.pending_pack_selection.remove(&pack.id);
                            }
                        }
                    });
                    ui.label(egui::RichText::new(&pack.description).small().weak());
                }
                ui.separator();
                if ui
                    .button("Apply Selected Packs & Start Fresh Archipelago")
                    .clicked()
                {
                    let mut ids: Vec<String> =
                        ui_state.pending_pack_selection.iter().cloned().collect();
                    if !ids.contains(&"anno1503_pilot".to_string()) {
                        ids.push("anno1503_pilot".to_string());
                    }
                    match Simulation::new(
                        game.packs_dir.clone(),
                        Some(&ids),
                        game.sim.seed.wrapping_add(1),
                        game.sim.peaceful_mode,
                    ) {
                        Ok(new_sim) => {
                            game.sim = new_sim;
                            game.enabled_pack_ids = ids;
                            clear_visual_caches(&mut commands, &mut world_cache, &mut vis_map);
                            ui_state.selected_building_id = None;
                            ui_state.selected_unit_ids.clear();
                            ui_state.tool = ToolMode::Select;
                            ui_state.show_packs_modal = false;
                            ui_state.status_banner = Some((
                                "Reloaded packs and generated fresh archipelago!".into(),
                                5.0,
                            ));
                        }
                        Err(e) => {
                            ui_state.status_banner = Some((format!("Pack error: {}", e), 5.0));
                        }
                    }
                }
                ui.separator();
                ui.collapsing(
                    format!("Active Citizen Tiers ({})", game.sim.registry.tier_order.len()),
                    |ui| {
                        for tid in &game.sim.registry.tier_order {
                            let t = &game.sim.registry.tiers[tid];
                            let req_b = if t.required_buildings.is_empty() {
                                "None".into()
                            } else {
                                t.required_buildings.join(", ")
                            };
                            ui.label(format!(
                                "{}. {} (Pop gate: {}, Required buildings: {})",
                                t.order, t.name, t.min_island_pop_for_upgrade, req_b
                            ));
                        }
                    },
                );
                ui.collapsing(
                    format!(
                        "Registered Rust Behavior Plugins ({})",
                        game.sim.behaviors.list().len()
                    ),
                    |ui| {
                        for (id, desc) in game.sim.behaviors.list() {
                            ui.label(format!("• {} — {}", id, desc));
                        }
                    },
                );
            });
        ui_state.show_packs_modal = open;
    }

    // 8. SELF-UPDATER MODAL
    if ui_state.show_updater_modal {
        let mut open = ui_state.show_updater_modal;
        let snap = updater.snapshot();
        egui::Window::new("Self-Updater (GitHub: creativeheadz/archipelago-1503)")
            .open(&mut open)
            .default_width(500.0)
            .show(ctx, |ui| {
                ui.label(format!(
                    "Engine Build: v{} (commit {})",
                    APP_VERSION, BUILD_GIT_SHORT
                ));
                ui.label(format!(
                    "Active Content Commit: {}",
                    snap.active_content_short()
                ));
                if let Some(appimage) = current_appimage_path() {
                    ui.label(
                        egui::RichText::new(format!("AppImage: {}", appimage.display()))
                            .small()
                            .weak(),
                    );
                }
                ui.separator();

                if let Some(busy) = &snap.busy_message {
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label(busy);
                    });
                } else if snap.checking {
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label("Checking GitHub for latest commit & release...");
                    });
                }

                if let Some(err) = &snap.last_error {
                    ui.label(
                        egui::RichText::new(err)
                            .color(egui::Color32::from_rgb(245, 110, 100)),
                    );
                }

                ui.heading("1. Packs, Textures & Balance (tracks main)");
                if let Some(r_short) = &snap.remote_commit_short {
                    let msg = snap.remote_commit_message.as_deref().unwrap_or("");
                    ui.label(format!("Latest on main: {} — {}", r_short, msg));
                    if snap.has_newer_packs() {
                        if ui
                            .button(format!("Sync Latest Packs & Assets ({})", r_short))
                            .clicked()
                        {
                            updater.sync_packs_async();
                        }
                    } else {
                        ui.label(
                            egui::RichText::new("Packs & assets are up to date with main.")
                                .color(egui::Color32::from_rgb(120, 225, 145)),
                        );
                    }
                } else {
                    ui.label("Remote commit not checked yet.");
                }

                if snap.packs_updated_pending_apply {
                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new("New packs downloaded!")
                                .color(egui::Color32::from_rgb(120, 235, 150)),
                        );
                        if ui
                            .button("Apply Packs & Start Fresh Archipelago")
                            .clicked()
                        {
                            if let Some(new_dir) = synced_packs_override_dir() {
                                let ids = game.enabled_pack_ids.clone();
                                if let Ok(new_sim) = Simulation::new(
                                    new_dir.clone(),
                                    Some(&ids),
                                    game.sim.seed.wrapping_add(1),
                                    game.sim.peaceful_mode,
                                ) {
                                    game.packs_dir = new_dir;
                                    game.sim = new_sim;
                                    clear_visual_caches(
                                        &mut commands,
                                        &mut world_cache,
                                        &mut vis_map,
                                    );
                                    ui_state.selected_building_id = None;
                                    ui_state.selected_unit_ids.clear();
                                    updater.clear_packs_pending_apply();
                                    ui_state.status_banner = Some((
                                        "Applied latest packs from GitHub!".into(),
                                        5.0,
                                    ));
                                }
                            }
                        }
                    });
                }

                ui.separator();

                ui.heading("2. Engine Binary Releases");
                if let Some(tag) = &snap.remote_release_tag {
                    ui.label(format!("Latest GitHub Release: {}", tag));
                    if snap.appimage_restart_ready {
                        if ui
                            .button(
                                egui::RichText::new("AppImage Updated — Click to Relaunch")
                                    .strong()
                                    .color(egui::Color32::from_rgb(120, 240, 145)),
                            )
                            .clicked()
                        {
                            if let Some(path) = current_appimage_path() {
                                let _ = std::process::Command::new(path).spawn();
                                app_exit.write(AppExit::Success);
                            }
                        }
                    } else if snap.has_newer_release() {
                        if current_appimage_path().is_some() && snap.remote_appimage_url.is_some() {
                            if ui
                                .button(format!("Download & Replace AppImage ({})", tag))
                                .clicked()
                            {
                                updater.update_appimage_async();
                            }
                        } else if let Some(url) = &snap.remote_release_notes_url {
                            ui.hyperlink_to(format!("Open Release {} on GitHub", tag), url);
                        }
                    } else {
                        ui.label(
                            egui::RichText::new("Engine binary is on the latest release.")
                                .color(egui::Color32::from_rgb(120, 225, 145)),
                        );
                    }
                } else {
                    ui.label("No published release found yet (or offline).");
                }

                ui.separator();
                ui.horizontal(|ui| {
                    if ui.button("Check Now").clicked() {
                        updater.check_updates_async();
                    }
                    let mut auto = snap.check_on_startup;
                    if ui.checkbox(&mut auto, "Check GitHub on startup").changed() {
                        updater.set_check_on_startup(auto);
                    }
                });
            });
        ui_state.show_updater_modal = open;
    }

    // 9. CLICKABLE RESOURCE PRODUCTION GUIDE WINDOW ("Tools requires you to build X, Y, Z")
    draw_resource_guide_window(ctx, &mut game, &mut ui_state, &icons, &sound);

    // 10. COASTAL CONTOR TRADE WINDOW
    draw_trade_window(ctx, &mut game, &mut ui_state, &icons, &sound);

    // 11. NPC MINDS & MINI-LLM FREEWILL WINDOW
    draw_npc_minds_window(ctx, &game, &mut ui_state, &mut rig, &mut npc_mind, &sound);

    // 12. SOUNDSCAPE, CUSTOM MUSIC FOLDER & OLD FORGE RADIO MIXER WINDOW
    draw_audio_mixer_window(ctx, &mut ui_state, &mut sound);

    // 13. AUTONOMOUS CULTURES & DIPLOMACY WINDOW
    draw_diplomacy_window(ctx, &mut game, &mut ui_state, &mut rig, &sound);

    ui_state.pointer_over_ui = ctx.egui_wants_pointer_input() || ctx.is_pointer_over_egui();
    if !ui_state.pointer_over_ui {
        if ui_state.space_pan_active {
            ctx.set_cursor_icon(egui::CursorIcon::Grabbing);
        } else if ctx.input(|i| i.key_down(egui::Key::Space)) {
            ctx.set_cursor_icon(egui::CursorIcon::Grab);
        }
    }
    Ok(())
}

fn draw_resource_chip(
    ui: &mut egui::Ui,
    id: egui::Id,
    tex: Option<&egui::TextureHandle>,
    text: &str,
    selected: bool,
    text_color: egui::Color32,
) -> egui::Response {
    let bg = if selected {
        egui::Color32::from_rgb(98, 72, 36)
    } else {
        egui::Color32::from_rgba_premultiplied(46, 36, 26, 200)
    };
    let stroke = if selected {
        egui::Stroke::new(1.2, BRASS_BRIGHT)
    } else {
        egui::Stroke::new(0.8, egui::Color32::from_rgb(98, 78, 46))
    };
    let frame = egui::Frame::new()
        .fill(bg)
        .stroke(stroke)
        .corner_radius(4.0)
        .inner_margin(egui::Margin::symmetric(5, 2))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                if let Some(t) = tex {
                    ui.image((t.id(), egui::vec2(18.0, 18.0)));
                }
                ui.label(egui::RichText::new(text).size(13.5).strong().color(text_color));
            });
        });
    let resp = ui.interact(frame.response.rect, id, egui::Sense::click());
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp
}

fn res_display_name<'a>(registry: &'a ContentRegistry, res_id: &'a str) -> &'a str {
    registry
        .resources
        .get(res_id)
        .map(|r| r.name.as_str())
        .unwrap_or(res_id)
}

fn category_tab_label(cat: BuildingCategory) -> &'static str {
    match cat {
        BuildingCategory::Infrastructure => "Infra",
        BuildingCategory::Housing => "Houses",
        BuildingCategory::Gathering => "Gather",
        BuildingCategory::Food => "Food",
        BuildingCategory::Processing => "Industry",
        BuildingCategory::Civic => "Civic",
        BuildingCategory::Military => "Military",
    }
}

fn resource_category_label(cat: ResourceCategory) -> &'static str {
    match cat {
        ResourceCategory::Raw => "Raw Material",
        ResourceCategory::Processed => "Processed Good",
        ResourceCategory::Food => "Food",
        ResourceCategory::Consumer => "Consumer Good",
        ResourceCategory::Strategic => "Strategic Good",
    }
}

fn format_building_recipe(
    registry: &ContentRegistry,
    def: &BuildingDef,
    compact: bool,
) -> Option<String> {
    if !def.outputs.is_empty() {
        let outputs: Vec<String> = def
            .outputs
            .iter()
            .map(|(r, amt)| {
                let name = res_display_name(registry, r);
                if compact && *amt == 1 {
                    name.to_string()
                } else {
                    format!("{} {}", amt, name)
                }
            })
            .collect();
        if def.inputs.is_empty() {
            if let Some(req) = &def.required_nearby_terrain {
                let src = req.replace("_deposit", "").replace('_', " ");
                return Some(if compact {
                    format!("{} -> {}", src, outputs.join("+"))
                } else {
                    format!("Gathers ({}): {}", src, outputs.join(", "))
                });
            }
            return Some(if compact {
                format!("-> {}", outputs.join("+"))
            } else {
                format!("Produces: {}", outputs.join(", "))
            });
        }
        let inputs: Vec<String> = def
            .inputs
            .iter()
            .map(|(r, amt)| {
                let name = res_display_name(registry, r);
                if compact && *amt == 1 {
                    name.to_string()
                } else {
                    format!("{} {}", amt, name)
                }
            })
            .collect();
        return Some(if compact {
            format!("{} -> {}", inputs.join("+"), outputs.join("+"))
        } else {
            format!("Recipe: {} -> {}", inputs.join(" + "), outputs.join(" + "))
        });
    }
    if !def.sells_resources.is_empty() {
        let sold: Vec<&str> = def
            .sells_resources
            .iter()
            .map(|r| res_display_name(registry, r))
            .collect();
        return Some(format!("Sells: {}", sold.join(", ")));
    }
    None
}

fn format_resource_hover_tip(sim: &Simulation, res_id: &str, short_label: &str) -> String {
    let name = res_display_name(&sim.registry, res_id);
    let amt = *sim.stockpile.get(res_id).unwrap_or(&0);
    let chain = sim.registry.production_chain_for_resource(res_id);
    if chain.is_empty() {
        format!("{}: {} ({})\nClick for details.", name, amt, short_label)
    } else {
        let steps: Vec<&str> = chain
            .iter()
            .filter_map(|s| sim.registry.buildings.get(&s.building_id).map(|b| b.name.as_str()))
            .collect();
        format!(
            "{}: {}\nRequires: {}\nClick to inspect build chain & status!",
            name,
            amt,
            steps.join(" -> ")
        )
    }
}

fn draw_resource_guide_window(
    ctx: &egui::Context,
    game: &mut GameSim,
    ui_state: &mut UiState,
    icons: &UiIconBank,
    sound: &SoundSystem,
) {
    let Some(active_res_id) = ui_state.resource_guide_id.clone() else {
        return;
    };
    let Some(res_def) = game.sim.registry.resources.get(&active_res_id).cloned() else {
        ui_state.resource_guide_id = None;
        return;
    };

    let mut open = true;
    egui::Window::new("Production Guide — Required Buildings")
        .open(&mut open)
        .default_width(590.0)
        .max_height(560.0)
        .show(ctx, |ui| {
            // Quick resource switcher strip so players can inspect raw/intermediate materials too
            let all_res: Vec<(String, String)> = game
                .sim
                .registry
                .resources
                .iter()
                .map(|(id, r)| (id.clone(), r.name.clone()))
                .collect();
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = egui::vec2(5.0, 4.0);
                for (rid, rname) in all_res {
                    let is_cur = rid == active_res_id;
                    let resp = draw_resource_chip(
                        ui,
                        egui::Id::new(("guide_picker", &rid)),
                        icons.resources.get(&rid),
                        &rname,
                        is_cur,
                        if is_cur { BRASS_BRIGHT } else { PARCHMENT_DIM },
                    );
                    if resp.clicked() {
                        sound.play(SoundEffect::UiClick);
                        ui_state.resource_guide_id = Some(rid);
                    }
                }
            });
            ui.separator();

            // Header with Stockpile + Contor quick trade
            let stockpile_amt = *game.sim.stockpile.get(&active_res_id).unwrap_or(&0);
            let buy_price = game.sim.registry.resource_buy_price(&active_res_id);
            let sell_price = game.sim.registry.resource_sell_price(&active_res_id);
            let has_contor = game.sim.buildings.iter().any(|b| b.def_id == "warehouse");

            ui.horizontal(|ui| {
                if let Some(tex) = icons.resources.get(&active_res_id) {
                    ui.image((tex.id(), egui::vec2(34.0, 34.0)));
                }
                ui.vertical(|ui| {
                    ui.label(
                        egui::RichText::new(format!(
                            "{} ({})",
                            res_def.name,
                            resource_category_label(res_def.category)
                        ))
                        .size(16.0)
                        .strong()
                        .color(BRASS_BRIGHT),
                    );
                    ui.label(
                        egui::RichText::new(format!(
                            "In Stockpile: {}  |  Contor Merchant: Buy {}g / Sell {}g",
                            stockpile_amt, buy_price, sell_price
                        ))
                        .small()
                        .color(PARCHMENT_DIM),
                    );
                });
                if has_contor {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui
                            .button(format!("Sell 1 (+{}g)", sell_price))
                            .on_hover_text("Sell 1 unit at your Coastal Contor")
                            .clicked()
                        {
                            try_trade_resource(game, ui_state, sound, &active_res_id, -1);
                        }
                        if ui
                            .button(format!("Buy 1 (-{}g)", buy_price))
                            .on_hover_text("Buy 1 unit from visiting merchant at your Coastal Contor")
                            .clicked()
                        {
                            try_trade_resource(game, ui_state, sound, &active_res_id, 1);
                        }
                    });
                }
            });

            ui.separator();

            let chain = game.sim.registry.production_chain_for_resource(&active_res_id);
            if chain.is_empty() {
                ui.label(format!(
                    "No building in the active packs produces {}.",
                    res_def.name
                ));
            } else {
                let chain_names: Vec<String> = chain
                    .iter()
                    .filter_map(|step| {
                        game.sim
                            .registry
                            .buildings
                            .get(&step.building_id)
                            .map(|b| b.name.clone())
                    })
                    .collect();

                egui::Frame::new()
                    .fill(OAK_CARD)
                    .stroke(egui::Stroke::new(1.0, BRASS))
                    .corner_radius(5.0)
                    .inner_margin(egui::Margin::same(8))
                    .show(ui, |ui| {
                        ui.label(
                            egui::RichText::new(format!(
                                "{} requires you to build:",
                                res_def.name
                            ))
                            .strong()
                            .color(BRASS_BRIGHT),
                        );
                        ui.label(
                            egui::RichText::new(chain_names.join("  ->  "))
                                .size(13.5)
                                .strong()
                                .color(PARCHMENT),
                        );
                        if let Some(src) = ContentRegistry::villager_gather_source(&active_res_id) {
                            ui.label(
                                egui::RichText::new(format!(
                                    "Tip: Directable Villagers can also right-click {} to gather {} directly.",
                                    src, res_def.name
                                ))
                                .small()
                                .color(egui::Color32::from_rgb(135, 224, 165)),
                            );
                        }
                    });

                ui.add_space(6.0);
                egui::ScrollArea::vertical()
                    .max_height(280.0)
                    .show(ui, |ui| {
                        for (idx, step) in chain.iter().enumerate() {
                            let Some(bdef) =
                                game.sim.registry.buildings.get(&step.building_id).cloned()
                            else {
                                continue;
                            };
                            let built_instances: Vec<_> = game
                                .sim
                                .buildings
                                .iter()
                                .filter(|b| b.def_id == bdef.id)
                                .cloned()
                                .collect();
                            let built_count = built_instances.len();
                            let unlocked = game.sim.is_building_unlocked(&bdef);

                            egui::Frame::new()
                                .fill(if built_count > 0 {
                                    OAK_CARD
                                } else {
                                    OAK_PANEL
                                })
                                .stroke(egui::Stroke::new(
                                    1.0,
                                    if built_count > 0 {
                                        egui::Color32::from_rgb(96, 152, 92)
                                    } else {
                                        egui::Color32::from_rgb(165, 92, 74)
                                    },
                                ))
                                .corner_radius(5.0)
                                .inner_margin(egui::Margin::same(7))
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        if let Some(tex) = icons.building_icon(&bdef.id, &bdef.archetype) {
                                            ui.image((tex.id(), egui::vec2(36.0, 36.0)));
                                        }
                                        ui.vertical(|ui| {
                                            ui.spacing_mut().item_spacing.y = 2.0;
                                            ui.horizontal_wrapped(|ui| {
                                                ui.label(
                                                    egui::RichText::new(format!(
                                                        "{}. {} [{} tab]",
                                                        idx + 1,
                                                        bdef.name,
                                                        category_tab_label(bdef.category)
                                                    ))
                                                    .strong()
                                                    .color(PARCHMENT),
                                                );
                                                if built_count > 0 {
                                                    ui.label(
                                                        egui::RichText::new(format!(
                                                            "Built: {}",
                                                            built_count
                                                        ))
                                                        .small()
                                                        .strong()
                                                        .color(egui::Color32::from_rgb(
                                                            130, 228, 148,
                                                        )),
                                                    );
                                                } else {
                                                    ui.label(
                                                        egui::RichText::new("Missing (0 built)")
                                                            .small()
                                                            .strong()
                                                            .color(egui::Color32::from_rgb(
                                                                245, 132, 112,
                                                            )),
                                                    );
                                                }
                                            });

                                            if let Some(rec) =
                                                format_building_recipe(&game.sim.registry, &bdef, false)
                                            {
                                                ui.label(
                                                    egui::RichText::new(rec)
                                                        .small()
                                                        .color(BRASS_BRIGHT),
                                                );
                                            }

                                            // Clickable prerequisite ingredients for this step
                                            if !bdef.inputs.is_empty() {
                                                ui.horizontal_wrapped(|ui| {
                                                    ui.label(
                                                        egui::RichText::new("Ingredients:")
                                                            .small()
                                                            .color(PARCHMENT_DIM),
                                                    );
                                                    for (in_res, &need) in &bdef.inputs {
                                                        let have = *game
                                                            .sim
                                                            .stockpile
                                                            .get(in_res)
                                                            .unwrap_or(&0);
                                                        let rname = res_display_name(
                                                            &game.sim.registry,
                                                            in_res,
                                                        );
                                                        let lbl = format!(
                                                            "{} ({}/{})",
                                                            rname, have, need
                                                        );
                                                        let col = if have >= need {
                                                            egui::Color32::from_rgb(138, 226, 152)
                                                        } else {
                                                            egui::Color32::from_rgb(245, 140, 118)
                                                        };
                                                        let resp = draw_resource_chip(
                                                            ui,
                                                            egui::Id::new((
                                                                "guide_ing",
                                                                &bdef.id,
                                                                in_res,
                                                            )),
                                                            icons.resources.get(in_res),
                                                            &lbl,
                                                            false,
                                                            col,
                                                        );
                                                        if resp
                                                            .on_hover_text(format!(
                                                                "Click to inspect how to produce {}",
                                                                rname
                                                            ))
                                                            .clicked()
                                                        {
                                                            sound.play(SoundEffect::UiClick);
                                                            ui_state.resource_guide_id =
                                                                Some(in_res.clone());
                                                        }
                                                    }
                                                });
                                            }

                                            let mut cost_parts = vec![format!("{}g", bdef.gold_cost)];
                                            for (r, amt) in &bdef.resource_cost {
                                                cost_parts.push(format!(
                                                    "{} {}",
                                                    amt,
                                                    res_display_name(&game.sim.registry, r)
                                                ));
                                            }
                                            ui.label(
                                                egui::RichText::new(format!(
                                                    "Build cost: {}",
                                                    cost_parts.join(", ")
                                                ))
                                                .small()
                                                .color(PARCHMENT_DIM),
                                            );

                                            if let Err(ref reason) = unlocked {
                                                ui.label(
                                                    egui::RichText::new(format!(
                                                        "Locked: {}",
                                                        reason
                                                    ))
                                                    .small()
                                                    .color(egui::Color32::from_rgb(235, 130, 115)),
                                                );
                                            } else if let Some(warn) = built_instances
                                                .iter()
                                                .filter_map(|inst| game.sim.building_diagnostic(inst))
                                                .find(|(_, is_warn)| *is_warn)
                                            {
                                                ui.label(
                                                    egui::RichText::new(format!(
                                                        "Status: {}",
                                                        warn.0
                                                    ))
                                                    .small()
                                                    .color(egui::Color32::from_rgb(245, 174, 96)),
                                                );
                                            }
                                        });

                                        ui.with_layout(
                                            egui::Layout::right_to_left(egui::Align::Center),
                                            |ui| {
                                                let btn_lbl = if built_count == 0 {
                                                    "Select to Build"
                                                } else {
                                                    "Build Another"
                                                };
                                                if ui
                                                    .add_enabled(
                                                        unlocked.is_ok(),
                                                        egui::Button::new(btn_lbl),
                                                    )
                                                    .clicked()
                                                {
                                                    sound.play(SoundEffect::UiClick);
                                                    ui_state.build_category = bdef.category;
                                                    ui_state.tool = ToolMode::Build(bdef.id);
                                                }
                                            },
                                        );
                                    });
                                });
                            ui.add_space(4.0);
                        }
                    });
            }

            // Used By section (helps clarify e.g. Iron feeds both Toolmaker and Metal Forge!)
            let consumers = game.sim.registry.consumers_of(&active_res_id);
            let sellers = game.sim.registry.sellers_of(&active_res_id);
            if !consumers.is_empty() || !sellers.is_empty() {
                ui.separator();
                ui.horizontal_wrapped(|ui| {
                    ui.label(
                        egui::RichText::new("Used by:")
                            .small()
                            .strong()
                            .color(PARCHMENT_DIM),
                    );
                    for c in consumers {
                        let outs: Vec<&str> = c
                            .outputs
                            .keys()
                            .map(|k| res_display_name(&game.sim.registry, k))
                            .collect();
                        ui.label(
                            egui::RichText::new(format!("{} (-> {})", c.name, outs.join(", ")))
                                .small()
                                .color(PARCHMENT),
                        );
                    }
                    for s in sellers {
                        ui.label(
                            egui::RichText::new(format!("{} (sells for Gold)", s.name))
                                .small()
                                .color(BRASS_BRIGHT),
                        );
                    }
                });
            }
        });

    if !open {
        ui_state.resource_guide_id = None;
    }
}

fn draw_trade_window(
    ctx: &egui::Context,
    game: &mut GameSim,
    ui_state: &mut UiState,
    icons: &UiIconBank,
    sound: &SoundSystem,
) {
    if !ui_state.show_trade_panel {
        return;
    }
    let mut open = ui_state.show_trade_panel;
    let has_contor = game.sim.buildings.iter().any(|b| b.def_id == "warehouse");
    egui::Window::new("Coastal Contor — Free Trader Market")
        .open(&mut open)
        .default_width(560.0)
        .show(ctx, |ui| {
            if !has_contor {
                ui.label(
                    egui::RichText::new("Build a Coastal Contor to trade with visiting ships.")
                        .color(egui::Color32::from_rgb(245, 130, 115)),
                );
                return;
            }
            ui.label(
                egui::RichText::new(format!(
                    "Treasury: {}g — Buy emergency goods (like Tools) or sell surplus cargo at your Coastal Contor. Click any icon for its build chain.",
                    game.sim.economy.gold as i32
                ))
                .small()
                .color(PARCHMENT_DIM),
            );
            ui.separator();
            let res_list: Vec<(String, String, i32, i32, i32)> = game
                .sim
                .registry
                .resources
                .iter()
                .map(|(id, def)| {
                    (
                        id.clone(),
                        def.name.clone(),
                        *game.sim.stockpile.get(id).unwrap_or(&0),
                        game.sim.registry.resource_buy_price(id),
                        game.sim.registry.resource_sell_price(id),
                    )
                })
                .collect();

            egui::ScrollArea::vertical()
                .max_height(380.0)
                .show(ui, |ui| {
                    egui::Grid::new("contor_trade_grid")
                        .striped(true)
                        .spacing([10.0, 5.0])
                        .show(ui, |ui| {
                            for (id, name, amt, buy_p, sell_p) in res_list {
                                let selected =
                                    ui_state.resource_guide_id.as_deref() == Some(&id);
                                if draw_resource_chip(
                                    ui,
                                    egui::Id::new(("trade_chip", &id)),
                                    icons.resources.get(&id),
                                    &name,
                                    selected,
                                    PARCHMENT,
                                )
                                .on_hover_text("Click to see required buildings")
                                .clicked()
                                {
                                    sound.play(SoundEffect::UiClick);
                                    ui_state.resource_guide_id = Some(id.clone());
                                }
                                ui.label(egui::RichText::new(format!("Stock: {}", amt)).small());

                                for qty in [1_i32, 5] {
                                    let can_buy = game.sim.economy.gold >= (buy_p * qty) as f32;
                                    if ui
                                        .add_enabled(
                                            can_buy,
                                            egui::Button::new(format!("+{} ({}g)", qty, buy_p * qty)),
                                        )
                                        .clicked()
                                    {
                                        try_trade_resource(game, ui_state, sound, &id, qty);
                                    }
                                }
                                for qty in [1_i32, 5] {
                                    if ui
                                        .add_enabled(
                                            amt >= qty,
                                            egui::Button::new(format!(
                                                "-{} (+{}g)",
                                                qty,
                                                sell_p * qty
                                            )),
                                        )
                                        .clicked()
                                    {
                                        try_trade_resource(game, ui_state, sound, &id, -qty);
                                    }
                                }
                                ui.end_row();
                            }
                        });
                });
        });
    ui_state.show_trade_panel = open;
}

fn try_trade_resource(
    game: &mut GameSim,
    ui_state: &mut UiState,
    sound: &SoundSystem,
    resource_id: &str,
    delta: i32,
) {
    match game.sim.issue_command(SimCommand::TradeResource {
        resource_id: resource_id.to_string(),
        delta,
    }) {
        Ok(()) => sound.play(SoundEffect::CoinChime),
        Err(err) => ui_state.status_banner = Some((err, 3.0)),
    }
}

fn draw_npc_profile_card(
    ui: &mut egui::Ui,
    sim: &Simulation,
    npc_mind: &mut NpcMindManager,
    is_unit: bool,
    entity_id: u32,
    prof: &NpcProfile,
) {
    ui.separator();
    ui.horizontal_wrapped(|ui| {
        ui.label(
            egui::RichText::new(&prof.name)
                .size(14.5)
                .strong()
                .color(BRASS_BRIGHT),
        );
        ui.label(
            egui::RichText::new(format!("({})", prof.role_title))
                .small()
                .color(PARCHMENT_DIM),
        );
    });
    ui.label(
        egui::RichText::new(format!(
            "Traits: {} | Mood: {} | {}",
            prof.traits.join(", "),
            prof.mood,
            if prof.llm_driven { "Mini-LLM" } else { "Micro-Mind" }
        ))
        .small()
        .color(PARCHMENT_DIM),
    );
    ui.label(
        egui::RichText::new(format!("Freewill: {}", prof.intent.label()))
            .small()
            .color(egui::Color32::from_rgb(138, 224, 165)),
    );
    ui.add(
        egui::ProgressBar::new(prof.energy.clamp(0.0, 1.0))
            .text(format!("Energy: {:.0}%", prof.energy * 100.0)),
    );
    let lonely_text = if prof.nearby_people > 0 {
        format!(
            "Loneliness: {:.0}% ({} nearby)",
            prof.loneliness * 100.0,
            prof.nearby_people
        )
    } else {
        format!("Loneliness: {:.0}% (alone)", prof.loneliness * 100.0)
    };
    let mut lonely_bar = egui::ProgressBar::new(prof.loneliness.clamp(0.0, 1.0)).text(lonely_text);
    if prof.is_lonely() {
        lonely_bar = lonely_bar.fill(egui::Color32::from_rgb(205, 132, 62));
    }
    ui.add(lonely_bar);
    if !prof.complaints.is_empty() {
        ui.label(
            egui::RichText::new(format!("Complaints: {}", prof.complaints.join(" · ")))
                .small()
                .color(egui::Color32::from_rgb(245, 178, 108)),
        );
    }
    ui.label(
        egui::RichText::new(format!("\"{}\"", prof.thought))
            .small()
            .italics()
            .color(PARCHMENT),
    );
    if npc_mind.config.enabled {
        if ui
            .add_enabled(!npc_mind.in_flight, egui::Button::new("Ask Mini-LLM Now"))
            .clicked()
        {
            npc_mind.request_npc_thought(sim, is_unit, entity_id);
        }
    }
    ui.collapsing("Micro Character JSON", |ui| {
        if let Ok(pretty) = serde_json::to_string_pretty(prof) {
            ui.label(
                egui::RichText::new(pretty)
                    .monospace()
                    .size(10.5)
                    .color(PARCHMENT_DIM),
            );
        }
    });
}

fn draw_npc_minds_window(
    ctx: &egui::Context,
    game: &GameSim,
    ui_state: &mut UiState,
    rig: &mut CameraRig,
    npc_mind: &mut NpcMindManager,
    sound: &SoundSystem,
) {
    if !ui_state.show_npc_panel {
        return;
    }
    let mut open = ui_state.show_npc_panel;
    egui::Window::new("NPC Minds — Styled Characters & Mini-LLM Freewill")
        .open(&mut open)
        .default_width(580.0)
        .max_height(560.0)
        .show(ctx, |ui| {
            ui.checkbox(
                &mut npc_mind.config.enabled,
                "Enable Tiny Mini-LLM Spotlight (1-at-a-time, strict JSON, event-driven)",
            );
            ui.checkbox(
                &mut npc_mind.config.on_demand_only,
                "On-demand only (query only on inspect / button; zero background Ollama load)",
            );
            ui.horizontal_wrapped(|ui| {
                ui.label("Preset:");
                if ui.small_button("Gemma 3 1B (Tiny)").clicked() {
                    npc_mind.config.endpoint_url =
                        "http://127.0.0.1:11434/v1/chat/completions".into();
                    npc_mind.config.model = "gemma3:1b".into();
                }
                if ui.small_button("Qwen 2.5 0.5B").clicked() {
                    npc_mind.config.endpoint_url =
                        "http://127.0.0.1:11434/v1/chat/completions".into();
                    npc_mind.config.model = "qwen2.5:0.5b".into();
                }
                if ui.small_button("Gemma 3 270M").clicked() {
                    npc_mind.config.endpoint_url =
                        "http://127.0.0.1:11434/v1/chat/completions".into();
                    npc_mind.config.model = "gemma3:270m".into();
                }
                if ui.small_button("Zeus llama.cpp (:8090)").clicked() {
                    npc_mind.config.endpoint_url =
                        "http://192.168.1.246:8090/v1/chat/completions".into();
                    npc_mind.config.model = "gemma-4-12b".into();
                }
            });
            ui.horizontal(|ui| {
                ui.label("Endpoint:");
                ui.text_edit_singleline(&mut npc_mind.config.endpoint_url);
            });
            ui.horizontal(|ui| {
                ui.label("Model:");
                ui.text_edit_singleline(&mut npc_mind.config.model);
                ui.add_enabled_ui(!npc_mind.config.on_demand_only, |ui| {
                    ui.label("Every (s):");
                    ui.add(
                        egui::DragValue::new(&mut npc_mind.config.interval_secs).range(5.0..=120.0),
                    );
                });
                ui.label("NPC CD (s):");
                ui.add(
                    egui::DragValue::new(&mut npc_mind.config.per_npc_cooldown_secs)
                        .range(30.0..=300.0),
                );
            });
            ui.horizontal(|ui| {
                ui.label("API Key (opt):");
                ui.add(egui::TextEdit::singleline(&mut npc_mind.config.api_key).password(true));
            });
            let stats_line = match npc_mind.last_latency_ms {
                Some(ms) => format!(
                    "Calls: {} · Last: {}ms · {}",
                    npc_mind.total_queries, ms, npc_mind.last_status
                ),
                None => format!("Calls: {} · {}", npc_mind.total_queries, npc_mind.last_status),
            };
            ui.label(
                egui::RichText::new(stats_line)
                    .small()
                    .color(BRASS_BRIGHT),
            );
            if let Some(err) = &npc_mind.last_error {
                ui.label(
                    egui::RichText::new(err)
                        .small()
                        .color(egui::Color32::from_rgb(245, 130, 115)),
                );
            }
            ui.separator();
            ui.label(
                egui::RichText::new(
                    "Click any townsperson below to center camera and inspect their Micro Character JSON:",
                )
                .small()
                .color(PARCHMENT_DIM),
            );

            egui::ScrollArea::vertical()
                .max_height(280.0)
                .show(ui, |ui| {
                    for a in &game.sim.actors {
                        if a.kind == ActorKind::MarketCart {
                            continue;
                        }
                        let Some(prof) = &a.profile else {
                            continue;
                        };
                        let is_sel = ui_state.selected_actor_id == Some(a.id);
                        ui.horizontal(|ui| {
                            if ui
                                .selectable_label(
                                    is_sel,
                                    format!("{} ({})", prof.name, prof.role_title),
                                )
                                .clicked()
                            {
                                sound.play(SoundEffect::UiClick);
                                ui_state.selected_actor_id = Some(a.id);
                                ui_state.selected_building_id = None;
                                ui_state.selected_unit_ids.clear();
                                rig.target_focus.x = a.x;
                                rig.target_focus.z = a.y;
                            }
                            let badge = if !prof.complaints.is_empty() {
                                "[!] "
                            } else if prof.is_lonely() {
                                "[lonely] "
                            } else {
                                ""
                            };
                            let text_col = if !prof.complaints.is_empty() || prof.is_lonely() {
                                egui::Color32::from_rgb(245, 192, 126)
                            } else {
                                PARCHMENT_DIM
                            };
                            ui.label(
                                egui::RichText::new(format!(
                                    "{}[{} · {}] \"{}\"",
                                    badge,
                                    prof.mood,
                                    prof.intent.label(),
                                    prof.thought
                                ))
                                .small()
                                .color(text_col),
                            );
                        });
                    }
                    for u in &game.sim.units {
                        if u.is_ship || u.faction != UnitFaction::Player {
                            continue;
                        }
                        let Some(prof) = &u.profile else {
                            continue;
                        };
                        let is_sel = ui_state.selected_unit_ids.contains(&u.id);
                        ui.horizontal(|ui| {
                            if ui
                                .selectable_label(
                                    is_sel,
                                    format!("{} ({})", prof.name, prof.role_title),
                                )
                                .clicked()
                            {
                                sound.play(SoundEffect::UiClick);
                                ui_state.selected_unit_ids.clear();
                                ui_state.selected_unit_ids.insert(u.id);
                                ui_state.selected_actor_id = None;
                                ui_state.selected_building_id = None;
                                rig.target_focus.x = u.x;
                                rig.target_focus.z = u.y;
                            }
                            let badge = if !prof.complaints.is_empty() {
                                "[!] "
                            } else if prof.is_lonely() {
                                "[lonely] "
                            } else {
                                ""
                            };
                            let text_col = if !prof.complaints.is_empty() || prof.is_lonely() {
                                egui::Color32::from_rgb(245, 192, 126)
                            } else {
                                PARCHMENT_DIM
                            };
                            ui.label(
                                egui::RichText::new(format!(
                                    "{}[{} · {}] \"{}\"",
                                    badge,
                                    prof.mood,
                                    prof.intent.label(),
                                    prof.thought
                                ))
                                .small()
                                .color(text_col),
                            );
                        });
                    }
                });
        });
    ui_state.show_npc_panel = open;
}

fn draw_audio_mixer_window(
    ctx: &egui::Context,
    ui_state: &mut UiState,
    sound: &mut SoundSystem,
) {
    if !ui_state.show_audio_panel {
        return;
    }
    let mut open = ui_state.show_audio_panel;
    let mut changed = false;

    egui::Window::new("Soundscape & Old Forge Radio")
        .open(&mut open)
        .default_width(470.0)
        .resizable(true)
        .frame(oak_frame())
        .show(ctx, |ui| {
            // Master Controls
            ui.horizontal(|ui| {
                changed |= ui
                    .checkbox(&mut sound.settings.master_muted, "Mute All")
                    .changed();
                ui.add_space(10.0);
                ui.label(egui::RichText::new("Master Volume:").color(PARCHMENT));
                changed |= ui
                    .add(egui::Slider::new(&mut sound.settings.master_volume, 0.0..=1.0).show_value(false))
                    .changed();
                ui.label(
                    egui::RichText::new(format!(
                        "{}%",
                        (sound.settings.master_volume * 100.0).round() as i32
                    ))
                    .small()
                    .color(PARCHMENT_DIM),
                );
            });

            ui.separator();
            ui.label(
                egui::RichText::new("Independent Soundscape Channels")
                    .strong()
                    .color(BRASS_BRIGHT),
            );
            ui.label(
                egui::RichText::new(
                    "Each channel works independently — turn off ocean or SFX while keeping music/radio playing.",
                )
                .small()
                .color(PARCHMENT_DIM),
            );
            ui.add_space(4.0);

            egui::Grid::new("audio_channels_grid")
                .num_columns(3)
                .spacing([10.0, 6.0])
                .show(ui, |ui| {
                    // 1. Ocean Ambience
                    changed |= ui
                        .checkbox(&mut sound.settings.ocean_enabled, "Coastal Ocean Waves")
                        .changed();
                    changed |= ui
                        .add_enabled(
                            sound.settings.ocean_enabled,
                            egui::Slider::new(&mut sound.settings.ocean_volume, 0.0..=1.0)
                                .show_value(false),
                        )
                        .changed();
                    ui.label(
                        egui::RichText::new(format!(
                            "{}%",
                            (sound.settings.ocean_volume * 100.0).round() as i32
                        ))
                        .small()
                        .color(PARCHMENT_DIM),
                    );
                    ui.end_row();

                    // 2. Music & Radio
                    changed |= ui
                        .checkbox(&mut sound.settings.music_enabled, "Music & Radio")
                        .changed();
                    changed |= ui
                        .add_enabled(
                            sound.settings.music_enabled,
                            egui::Slider::new(&mut sound.settings.music_volume, 0.0..=1.0)
                                .show_value(false),
                        )
                        .changed();
                    ui.label(
                        egui::RichText::new(format!(
                            "{}%",
                            (sound.settings.music_volume * 100.0).round() as i32
                        ))
                        .small()
                        .color(PARCHMENT_DIM),
                    );
                    ui.end_row();

                    // 3. UI & Construction SFX
                    changed |= ui
                        .checkbox(
                            &mut sound.settings.ui_build_sfx_enabled,
                            "UI & Construction SFX",
                        )
                        .on_hover_text("Clicks, placing buildings, demolishing, and manual Contor trades")
                        .changed();
                    changed |= ui
                        .add_enabled(
                            sound.settings.ui_build_sfx_enabled,
                            egui::Slider::new(&mut sound.settings.ui_build_sfx_volume, 0.0..=1.0)
                                .show_value(false),
                        )
                        .changed();
                    ui.label(
                        egui::RichText::new(format!(
                            "{}%",
                            (sound.settings.ui_build_sfx_volume * 100.0).round() as i32
                        ))
                        .small()
                        .color(PARCHMENT_DIM),
                    );
                    ui.end_row();

                    // 4. Market Stall Coin Chimes (default OFF, rate-limited)
                    changed |= ui
                        .checkbox(
                            &mut sound.settings.market_chimes_enabled,
                            "Market Stall Coin Chimes",
                        )
                        .on_hover_text(
                            "Passive stall sale chimes (off by default; rate-limited to max 1 per 3.5s when enabled)",
                        )
                        .changed();
                    changed |= ui
                        .add_enabled(
                            sound.settings.market_chimes_enabled,
                            egui::Slider::new(&mut sound.settings.market_chimes_volume, 0.0..=1.0)
                                .show_value(false),
                        )
                        .changed();
                    ui.label(
                        egui::RichText::new(format!(
                            "{}%",
                            (sound.settings.market_chimes_volume * 100.0).round() as i32
                        ))
                        .small()
                        .color(PARCHMENT_DIM),
                    );
                    ui.end_row();

                    // 5. Milestones & Alerts
                    changed |= ui
                        .checkbox(
                            &mut sound.settings.alerts_sfx_enabled,
                            "Milestones & Raid Horns",
                        )
                        .on_hover_text("House tier upgrades, secret discoveries, and Corsair raids")
                        .changed();
                    changed |= ui
                        .add_enabled(
                            sound.settings.alerts_sfx_enabled,
                            egui::Slider::new(&mut sound.settings.alerts_sfx_volume, 0.0..=1.0)
                                .show_value(false),
                        )
                        .changed();
                    ui.label(
                        egui::RichText::new(format!(
                            "{}%",
                            (sound.settings.alerts_sfx_volume * 100.0).round() as i32
                        ))
                        .small()
                        .color(PARCHMENT_DIM),
                    );
                    ui.end_row();
                });

            ui.separator();
            ui.label(
                egui::RichText::new("Music & Radio Source")
                    .strong()
                    .color(BRASS_BRIGHT),
            );

            let prev_source = sound.settings.music_source;
            for src in [
                MusicSource::BuiltInMedieval,
                MusicSource::OldForgeRadioGlobal,
                MusicSource::OldForgeRadioUk,
                MusicSource::CustomFolder,
                MusicSource::CustomRadioUrl,
            ] {
                if ui
                    .radio_value(&mut sound.settings.music_source, src, src.label())
                    .clicked()
                {
                    if prev_source != src {
                        sound.settings.music_enabled = true;
                        sound.set_music_source(src);
                    }
                }
            }

            ui.add_space(4.0);
            // Source-specific controls
            match sound.settings.music_source {
                MusicSource::BuiltInMedieval => {
                    ui.horizontal(|ui| {
                        if ui.button("◀ Prev Track").clicked() {
                            sound.prev_track();
                        }
                        if ui.button("Next Track ▶").clicked() {
                            sound.next_track();
                        }
                        ui.label(
                            egui::RichText::new(format!(
                                "{} CC0 medieval tracks bundled",
                                sound.builtin_track_count()
                            ))
                            .small()
                            .color(PARCHMENT_DIM),
                        );
                    });
                }
                MusicSource::OldForgeRadioGlobal | MusicSource::OldForgeRadioUk => {
                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new(format!("Status: {}", sound.radio_status()))
                                .small()
                                .color(egui::Color32::from_rgb(135, 225, 165)),
                        );
                        if ui.button("Reconnect").clicked() {
                            sound.reconnect_radio();
                        }
                    });
                    ui.label(
                        egui::RichText::new(
                            "Streaming directly from radio.oldforge.tech (public-domain classical, opera, 78s & UK classics).",
                        )
                        .small()
                        .color(PARCHMENT_DIM),
                    );
                }
                MusicSource::CustomFolder => {
                    ui.label(
                        egui::RichText::new("Music Directory (supports .ogg, .mp3, .wav, and ~):")
                            .small()
                            .color(PARCHMENT),
                    );
                    ui.horizontal(|ui| {
                        ui.add(
                            egui::TextEdit::singleline(&mut sound.settings.custom_music_dir)
                                .hint_text("~/Music/Medieval")
                                .desired_width(300.0),
                        );
                        if ui.button("Load Folder").clicked() {
                            match sound.reload_custom_folder() {
                                Ok(n) => {
                                    ui_state.status_banner = Some((
                                        format!("Loaded {} audio track(s) from custom music folder!", n),
                                        4.0,
                                    ));
                                }
                                Err(err) => {
                                    ui_state.status_banner = Some((err, 4.5));
                                }
                            }
                        }
                    });
                    ui.horizontal(|ui| {
                        if ui.button("◀ Prev Track").clicked() {
                            sound.prev_track();
                        }
                        if ui.button("Next Track ▶").clicked() {
                            sound.next_track();
                        }
                        ui.label(
                            egui::RichText::new(format!(
                                "{} track(s) loaded",
                                sound.custom_track_count()
                            ))
                            .small()
                            .color(PARCHMENT_DIM),
                        );
                    });
                }
                MusicSource::CustomRadioUrl => {
                    ui.label(
                        egui::RichText::new("Direct HTTP/HTTPS MP3 Stream URL:")
                            .small()
                            .color(PARCHMENT),
                    );
                    ui.horizontal(|ui| {
                        ui.add(
                            egui::TextEdit::singleline(&mut sound.settings.custom_radio_url)
                                .hint_text("https://radio.oldforge.tech/listen/global/radio.mp3")
                                .desired_width(310.0),
                        );
                        if ui.button("Connect").clicked() {
                            sound.settings.music_enabled = true;
                            sound.sync_and_save();
                            sound.reconnect_radio();
                        }
                    });
                    ui.label(
                        egui::RichText::new(format!("Status: {}", sound.radio_status()))
                            .small()
                            .color(PARCHMENT_DIM),
                    );
                }
            }

            ui.add_space(6.0);
            // Live Now Playing bar
            egui::Frame::new()
                .fill(OAK_CARD)
                .stroke(egui::Stroke::new(1.0, BRASS))
                .corner_radius(4.0)
                .inner_margin(egui::Margin::symmetric(10, 6))
                .show(ui, |ui| {
                    let np = if sound.settings.master_muted || !sound.settings.music_enabled {
                        "Music paused".to_string()
                    } else {
                        sound.now_playing()
                    };
                    ui.horizontal_wrapped(|ui| {
                        ui.label(egui::RichText::new("♪ Now Playing:").strong().color(BRASS_BRIGHT));
                        ui.label(egui::RichText::new(np).color(PARCHMENT));
                    });
                });
        });

    if changed {
        sound.sync_and_save();
    }
    ui_state.show_audio_panel = open;
}

fn clear_visual_caches(
    commands: &mut Commands,
    world_cache: &mut WorldVisualCache,
    vis_map: &mut EntityVisualMap,
) {
    for (_, (ent, _)) in world_cache.spawned_props.drain() {
        commands.entity(ent).despawn();
    }
    world_cache.last_checksum = 0;
    for (_, (ent, _)) in vis_map.buildings.drain() {
        commands.entity(ent).despawn();
    }
    for (_, (ent, _, _)) in vis_map.warning_badges.drain() {
        commands.entity(ent).despawn();
    }
    for (_, (ent, _)) in vis_map.actors.drain() {
        commands.entity(ent).despawn();
    }
    for (_, ent) in vis_map.units.drain() {
        commands.entity(ent).despawn();
    }
    if let Some((ent, _)) = vis_map.ruins_landmark.take() {
        commands.entity(ent).despawn();
    }
    if let Some(ent) = vis_map.ghost.take() {
        commands.entity(ent).despawn();
    }
}

fn draw_diplomacy_window(
    ctx: &egui::Context,
    game: &mut GameSim,
    ui_state: &mut UiState,
    rig: &mut CameraRig,
    sound: &SoundSystem,
) {
    if !ui_state.show_diplomacy_panel {
        return;
    }
    let mut open = ui_state.show_diplomacy_panel;
    egui::Window::new("Archipelago Diplomacy & Rival Cultures")
        .open(&mut open)
        .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
        .collapsible(false)
        .default_width(540.0)
        .show(ctx, |ui| {
            let total = game.sim.cultures.len();
            let discovered: Vec<_> = game
                .sim
                .cultures
                .iter()
                .filter(|c| c.discovered)
                .cloned()
                .collect();
            ui.label(
                egui::RichText::new(format!(
                    "Discovered Cultures: {}/{} — Sail ships or fly craft across distant islands to encounter neighbors!",
                    discovered.len(),
                    total
                ))
                .small()
                .color(PARCHMENT_DIM),
            );
            ui.separator();
            if discovered.is_empty() {
                ui.label(
                    egui::RichText::new(
                        "No foreign settlements sighted yet. Dispatch a Trade Ship or Recon Gyrocopter to chart distant islands!",
                    )
                    .color(PARCHMENT),
                );
                return;
            }

            egui::ScrollArea::vertical().max_height(380.0).show(ui, |ui| {
                for c in discovered {
                    let rel_col = match c.relation {
                        DiplomaticRelation::Alliance => egui::Color32::from_rgb(110, 235, 145),
                        DiplomaticRelation::TradePact => egui::Color32::from_rgb(120, 205, 248),
                        DiplomaticRelation::Neutral => BRASS_BRIGHT,
                        DiplomaticRelation::War => egui::Color32::from_rgb(245, 105, 95),
                    };
                    let banner_col = egui::Color32::from_rgb(
                        (c.color[0] * 255.0) as u8,
                        (c.color[1] * 255.0) as u8,
                        (c.color[2] * 255.0) as u8,
                    );
                    egui::Frame::new()
                        .fill(OAK_CARD)
                        .stroke(egui::Stroke::new(1.2, banner_col))
                        .corner_radius(5.0)
                        .inner_margin(egui::Margin::same(8))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.label(
                                    egui::RichText::new(&c.name)
                                        .size(15.0)
                                        .strong()
                                        .color(BRASS_BRIGHT),
                                );
                                ui.label(
                                    egui::RichText::new(format!("[{}]", c.relation.label()))
                                        .strong()
                                        .color(rel_col),
                                );
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    if ui.small_button("Locate Island").clicked() {
                                        sound.play(SoundEffect::UiClick);
                                        rig.target_focus.x = c.hub_tile.0 as f32;
                                        rig.target_focus.z = c.hub_tile.1 as f32;
                                    }
                                });
                            });
                            ui.label(
                                egui::RichText::new(format!(
                                    "{} · \"{}\" · Pop {} ({}) · Attitude: {}/100 ({})",
                                    c.leader_name,
                                    c.motto,
                                    c.population,
                                    c.tier_id,
                                    c.attitude,
                                    c.attitude_label()
                                ))
                                .small()
                                .color(PARCHMENT_DIM),
                            );
                            ui.label(
                                egui::RichText::new(format!(
                                    "Exports: {} (22% off) · Seeks: {} (+30% gold)",
                                    res_display_name(&game.sim.registry, &c.specialty_export),
                                    res_display_name(&game.sim.registry, &c.desired_import),
                                ))
                                .small()
                                .color(PARCHMENT),
                            );
                            ui.horizontal_wrapped(|ui| {
                                if ui.button("Gift 100g (+Attitude)").clicked() {
                                    sound.play(SoundEffect::UiClick);
                                    if let Err(err) = game.sim.issue_command(SimCommand::DiplomacyOfferGift {
                                        culture_id: c.id,
                                        gold: 100,
                                    }) {
                                        ui_state.status_banner = Some((err, 3.0));
                                    }
                                }
                                if c.relation == DiplomaticRelation::Neutral
                                    && ui.button("Sign Trade Pact").clicked()
                                {
                                    sound.play(SoundEffect::UiClick);
                                    if let Err(err) = game.sim.issue_command(SimCommand::DiplomacySetRelation {
                                        culture_id: c.id,
                                        relation: DiplomaticRelation::TradePact,
                                    }) {
                                        ui_state.status_banner = Some((err, 3.0));
                                    }
                                }
                                if c.relation == DiplomaticRelation::TradePact
                                    && ui.button("Form Alliance").clicked()
                                {
                                    sound.play(SoundEffect::UiClick);
                                    if let Err(err) = game.sim.issue_command(SimCommand::DiplomacySetRelation {
                                        culture_id: c.id,
                                        relation: DiplomaticRelation::Alliance,
                                    }) {
                                        ui_state.status_banner = Some((err, 3.0));
                                    }
                                }
                                if matches!(
                                    c.relation,
                                    DiplomaticRelation::TradePact | DiplomaticRelation::Alliance
                                ) {
                                    if ui
                                        .button(format!("Buy 5 {}", c.specialty_export))
                                        .clicked()
                                    {
                                        sound.play(SoundEffect::MarketSaleChime);
                                        if let Err(err) = game.sim.issue_command(SimCommand::DiplomacyTrade {
                                            culture_id: c.id,
                                            buy_export: true,
                                            amount: 5,
                                        }) {
                                            ui_state.status_banner = Some((err, 3.0));
                                        }
                                    }
                                    if ui
                                        .button(format!("Sell 5 {}", c.desired_import))
                                        .clicked()
                                    {
                                        sound.play(SoundEffect::MarketSaleChime);
                                        if let Err(err) = game.sim.issue_command(SimCommand::DiplomacyTrade {
                                            culture_id: c.id,
                                            buy_export: false,
                                            amount: 5,
                                        }) {
                                            ui_state.status_banner = Some((err, 3.0));
                                        }
                                    }
                                }
                                if c.relation == DiplomaticRelation::War {
                                    if ui.button("Negotiate Peace (120g)").clicked() {
                                        sound.play(SoundEffect::UiClick);
                                        if let Err(err) = game.sim.issue_command(SimCommand::DiplomacySetRelation {
                                            culture_id: c.id,
                                            relation: DiplomaticRelation::Neutral,
                                        }) {
                                            ui_state.status_banner = Some((err, 3.0));
                                        }
                                    }
                                } else if ui
                                    .button(egui::RichText::new("Declare War").color(egui::Color32::from_rgb(245, 115, 105)))
                                    .clicked()
                                {
                                    sound.play(SoundEffect::RaidHorn);
                                    let _ = game.sim.issue_command(SimCommand::DiplomacySetRelation {
                                        culture_id: c.id,
                                        relation: DiplomaticRelation::War,
                                    });
                                }
                            });
                        });
                    ui.add_space(6.0);
                }
            });
        });
    ui_state.show_diplomacy_panel = open;
}
