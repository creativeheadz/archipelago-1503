use crate::autosave::{
    AutosaveState, SaveEntry, delete_save, list_saves, map_size_short_name, name_for_realm, realm_key,
    rename_save, resolve_named_save, spawn_autosave, spawn_backfill, spawn_player_save, suggest_save_name,
};
use crate::build_menu;
use crate::game_menu::{self, MenuAction};
use crate::kit;
use crate::saves_ui::{self, SaveAction};
use crate::stores;
use crate::top_bar::{self, BarAction, BarNews, UpdateNews};
use crate::entity_render::{EntityVisualMap, building_warning_height};
use crate::npc_mind::NpcMindManager;
use crate::sound::{MusicSource, SoundEffect, SoundSystem};
use crate::state::Panel;
use crate::state::{CameraRig, GameSim, ToolMode, UI_SCALE_MAX, UI_SCALE_MIN, UiState};
use crate::ui_art::{BRASS, BRASS_BRIGHT, OAK_CARD, OAK_PANEL, PARCHMENT, PARCHMENT_DIM, UiIconBank, apply_oak_theme, oak_frame};
use crate::updater::{
    APP_VERSION, BUILD_GIT_SHORT, UpdaterHandle, current_appimage_path, synced_packs_override_dir,
};
use crate::world_render::{WorldVisualCache, tile_surface_y};
use bevy::app::AppExit;
use bevy::prelude::*;
use bevy_egui::{EguiContexts, egui};
use sim_core::{
    ActorKind, BuildingDef, CharterKind, ContentRegistry, DiplomaticRelation, FormationKind,
    MapSizePreset, NpcProfile, PlacementResult, ResourceCategory, SimCommand, Simulation,
    TerrainKind, UnitFaction,
};

#[allow(clippy::too_many_arguments)]
pub fn draw_hud(
    mut contexts: EguiContexts,
    mut commands: Commands,
    windows: Query<&Window>,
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
    apply_oak_theme(ctx);
    icons.ensure_loaded(ctx);

    let (win_w, win_h) = windows
        .single()
        .map(|w| (w.width(), w.height()))
        .unwrap_or((1440.0, 900.0));

    // Persisted UI Scale keyboard shortcuts (Ctrl+/Ctrl-/Ctrl+0)
    let zoom_in = ctx.input_mut(|i| {
        i.consume_shortcut(&egui::gui_zoom::kb_shortcuts::ZOOM_IN)
            || i.consume_shortcut(&egui::gui_zoom::kb_shortcuts::ZOOM_IN_SECONDARY)
    });
    let zoom_out = ctx.input_mut(|i| i.consume_shortcut(&egui::gui_zoom::kb_shortcuts::ZOOM_OUT));
    let zoom_reset =
        ctx.input_mut(|i| i.consume_shortcut(&egui::gui_zoom::kb_shortcuts::ZOOM_RESET));
    if zoom_reset {
        ui_state.ui_settings.ui_scale = None;
        ui_state.ui_settings.save();
        let eff = ui_state.ui_settings.effective_scale(win_w, win_h);
        ui_state.status_banner = Some((
            format!("UI Scale: Auto ({:.0}%)", eff * 100.0),
            3.0,
        ));
    } else if zoom_in || zoom_out {
        let cur = ui_state.ui_settings.effective_scale(win_w, win_h);
        let delta = if zoom_in { 0.10 } else { -0.10 };
        let next = (((cur + delta) * 20.0).round() / 20.0).clamp(UI_SCALE_MIN, UI_SCALE_MAX);
        ui_state.ui_settings.ui_scale = Some(next);
        ui_state.ui_settings.save();
        ui_state.status_banner = Some((
            format!("UI Scale: {:.0}% (Ctrl+0 for Auto)", next * 100.0),
            3.0,
        ));
    }

    let target_zoom = ui_state.ui_settings.effective_scale(win_w, win_h);
    if (ctx.zoom_factor() - target_zoom).abs() > 0.005 {
        ctx.set_zoom_factor(target_zoom);
    }
    let zoom = ctx.zoom_factor().max(0.5);

    // 0. THE TITLE SCREEN: the world turns slowly behind it, and nothing else is drawn.
    if ui_state.show_title {
        refresh_saves_cache(&mut ui_state, &mut autosave, false);
        game.sim.paused = true;
        let dt = ctx.input(|i| i.stable_dt).min(0.1);
        rig.target_yaw += dt * 0.045;
        ui_state.pointer_over_ui = true;
        ui_state.keyboard_captured_by_ui = true;
        let action = crate::title::draw_title(ctx, &mut ui_state, &game.sim, env!("CARGO_PKG_VERSION"));
        let leave = match action {
            Some(crate::title::TitleAction::Resume) => true,
            Some(crate::title::TitleAction::Load(entry)) => load_save_entry(
                &entry,
                &mut commands,
                &mut game,
                &mut ui_state,
                &mut rig,
                &mut world_cache,
                &mut vis_map,
                &mut autosave,
            ),
            Some(crate::title::TitleAction::Edit(edit)) => {
                edit_save(edit, &mut ui_state, &mut autosave, &sound);
                false
            }
            Some(crate::title::TitleAction::Found) => {
                let (size, seed, peaceful, charter) =
                    (ui_state.new_map_size, ui_state.new_seed, ui_state.new_peaceful, ui_state.new_charter);
                found_new_realm(
                    &mut commands,
                    &mut game,
                    &mut ui_state,
                    &mut rig,
                    &mut world_cache,
                    &mut vis_map,
                    &mut autosave,
                    size,
                    seed,
                    peaceful,
                    charter,
                )
            }
            Some(crate::title::TitleAction::Quit) => {
                app_exit.write(AppExit::Success);
                false
            }
            None => false,
        };
        if leave {
            sound.play(SoundEffect::UiClick);
            ui_state.show_title = false;
            ui_state.title_from_game = false;
            ui_state.title_page = crate::title::PAGE_MAIN;
            ui_state.pointer_over_ui = false;
            ui_state.keyboard_captured_by_ui = false;
            game.sim.paused = false;
        }
        return Ok(());
    }

    // Background world-projected popups + drag-select marquee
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
                    egui::pos2(vp.x / zoom, vp.y / zoom),
                    egui::Align2::CENTER_CENTER,
                    &p.text,
                    egui::FontId::proportional(14.5),
                    col,
                );
            }
        }

        // Preview of a road being dragged: the snapped run of tiles and what it will cost
        if let (ToolMode::Build(def_id), false) = (&ui_state.tool, ui_state.road_drag_path.is_empty()) {
            if let Some(def) = game.sim.registry.buildings.get(def_id) {
                let mut layable = 0i32;
                for &(tx, ty) in &ui_state.road_drag_path {
                    let ok = game.sim.can_place_building(def_id, tx, ty) == PlacementResult::Ok;
                    if ok {
                        layable += 1;
                    }
                    let t = game.sim.map.get(tx, ty);
                    let y = crate::world_render::tile_surface_y(t.terrain, t.elevation) + 0.09;
                    let corners = [
                        (tx as f32 + 0.06, ty as f32 + 0.06),
                        (tx as f32 + 0.94, ty as f32 + 0.06),
                        (tx as f32 + 0.94, ty as f32 + 0.94),
                        (tx as f32 + 0.06, ty as f32 + 0.94),
                    ];
                    let pts: Vec<egui::Pos2> = corners
                        .iter()
                        .filter_map(|(wx, wz)| {
                            camera
                                .world_to_viewport(cam_gt, Vec3::new(*wx, y, *wz))
                                .ok()
                                .map(|vp| egui::pos2(vp.x / zoom, vp.y / zoom))
                        })
                        .collect();
                    if pts.len() == 4 {
                        let (fill, edge) = if ok {
                            (
                                egui::Color32::from_rgba_unmultiplied(143, 191, 106, 120),
                                egui::Color32::from_rgb(190, 230, 150),
                            )
                        } else {
                            (
                                egui::Color32::from_rgba_unmultiplied(188, 174, 146, 55),
                                egui::Color32::from_rgba_unmultiplied(188, 174, 146, 150),
                            )
                        };
                        painter.add(egui::Shape::convex_polygon(
                            pts,
                            fill,
                            egui::Stroke::new(1.2, edge),
                        ));
                    }
                }
                if let Some(&(lx, lz)) = ui_state.road_drag_path.last() {
                    let t = game.sim.map.get(lx, lz);
                    let y = crate::world_render::tile_surface_y(t.terrain, t.elevation) + 0.9;
                    if let Ok(vp) =
                        camera.world_to_viewport(cam_gt, Vec3::new(lx as f32 + 0.5, y, lz as f32 + 0.5))
                    {
                        let mut parts = vec![
                            format!("{} tiles", layable),
                            format!("{}g", layable * def.gold_cost),
                        ];
                        for (res, amt) in &def.resource_cost {
                            parts.push(format!(
                                "{} {}",
                                layable * amt,
                                res_display_name(&game.sim.registry, res)
                            ));
                        }
                        let pos = egui::pos2(vp.x / zoom, vp.y / zoom);
                        let galley = painter.layout_no_wrap(
                            parts.join(" · "),
                            egui::FontId::proportional(14.5),
                            PARCHMENT,
                        );
                        let rect = egui::Rect::from_center_size(pos, galley.size() + egui::vec2(14.0, 8.0));
                        painter.rect_filled(rect, 4.0, egui::Color32::from_rgba_unmultiplied(30, 24, 18, 225));
                        painter.galley(rect.min + egui::vec2(7.0, 4.0), galley, PARCHMENT);
                    }
                }
            }
        }

        // Health bars over damaged buildings and wounded units; an attack hint over a hovered enemy building
        let bar_good = egui::Color32::from_rgb(143, 191, 106);
        let bar_warn = egui::Color32::from_rgb(224, 168, 60);
        let bar_bad = egui::Color32::from_rgb(212, 106, 85);
        let bar_back = egui::Color32::from_rgba_unmultiplied(20, 16, 12, 215);
        let hostile_cultures = game.sim.hostile_culture_ids();
        let hovered_building = ui_state
            .hovered_tile
            .and_then(|(tx, ty)| game.sim.map.get(tx, ty).building_id);
        let army_selected = !ui_state.selected_unit_ids.is_empty();
        for b in &game.sim.buildings {
            let hostile = b
                .owner_culture_id
                .is_some_and(|cid| hostile_cultures.contains(&cid));
            let attack_hint = army_selected && hostile && hovered_building == Some(b.id);
            if (b.hp >= b.max_hp && !attack_hint)
                || !game.sim.map.get(b.tile_x, b.tile_y).explored
            {
                continue;
            }
            let (cx, cz) = b.center();
            let Ok(vp) = camera.world_to_viewport(cam_gt, Vec3::new(cx, 2.3, cz)) else {
                continue;
            };
            let pos = egui::pos2(vp.x / zoom, vp.y / zoom);
            let w = 40.0 + 10.0 * b.width as f32;
            let rect = egui::Rect::from_center_size(pos, egui::vec2(w, 6.0));
            let ratio = b.hp_ratio();
            let col = if hostile || ratio <= 0.25 {
                bar_bad
            } else if ratio <= 0.55 {
                bar_warn
            } else {
                bar_good
            };
            painter.rect_filled(rect.expand(1.5), 2.0, bar_back);
            painter.rect_filled(
                egui::Rect::from_min_size(rect.min, egui::vec2(w * ratio, 6.0)),
                1.5,
                col,
            );
            if attack_hint {
                painter.text(
                    pos - egui::vec2(0.0, 9.0),
                    egui::Align2::CENTER_BOTTOM,
                    "Right-click to attack",
                    egui::FontId::proportional(13.5),
                    bar_bad,
                );
            }
        }
        for u in &game.sim.units {
            if u.hp <= 0 || u.hp >= u.max_hp {
                continue;
            }
            let ux = (u.x.max(0.0) as u16).min(game.sim.map.width - 1);
            let uy = (u.y.max(0.0) as u16).min(game.sim.map.height - 1);
            if !game.sim.map.get(ux, uy).explored {
                continue;
            }
            let height = if u.is_flying { 3.1 } else { 1.05 };
            let Ok(vp) = camera.world_to_viewport(cam_gt, Vec3::new(u.x, height, u.y)) else {
                continue;
            };
            let pos = egui::pos2(vp.x / zoom, vp.y / zoom);
            let rect = egui::Rect::from_center_size(pos, egui::vec2(26.0, 4.0));
            let ratio = (u.hp as f32 / u.max_hp.max(1) as f32).clamp(0.0, 1.0);
            let col = if u.faction != UnitFaction::Player {
                bar_bad
            } else if ratio <= 0.35 {
                bar_warn
            } else {
                bar_good
            };
            painter.rect_filled(rect.expand(1.0), 1.5, bar_back);
            painter.rect_filled(
                egui::Rect::from_min_size(rect.min, egui::vec2(26.0 * ratio, 4.0)),
                1.0,
                col,
            );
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
                            egui::FontId::proportional(13.5),
                            if warn.is_territory_issue() {
                                egui::Color32::from_rgb(255, 210, 195)
                            } else {
                                egui::Color32::from_rgb(255, 224, 130)
                            },
                        );
                        let pad = egui::vec2(8.0, 4.0);
                        let rect = egui::Rect::from_center_size(
                            egui::pos2(vp.x / zoom, vp.y / zoom - galley.size().y * 0.5),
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
            let rect = egui::Rect::from_two_pos(
                egui::pos2(a.x / zoom, a.y / zoom),
                egui::pos2(b.x / zoom, b.y / zoom),
            );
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

    // 1. THE TOP BAR
    let full_width = ctx.content_rect().width();
    let news = {
        let snap = updater.snapshot();
        BarNews {
            update: if snap.appimage_restart_ready {
                UpdateNews::RestartReady
            } else if snap.has_newer_release() || snap.has_newer_packs() {
                UpdateNews::Available
            } else {
                UpdateNews::None
            },
            muted: sound.settings.master_muted,
        }
    };
    let mut bar = top_bar::draw_top_bar(ctx, &mut game.sim, &mut ui_state, &icons, &news);
    if !ctx.egui_wants_keyboard_input() && !ui_state.menu_open() {
        bar = bar.or(panel_keys(ctx, &mut game.sim));
    }
    if let Some(what) = bar {
        sound.play(SoundEffect::UiClick);
        match what {
            BarAction::Stores => ui_state.toggle_panel(Panel::Stores),
            BarAction::Trade => ui_state.toggle_panel(Panel::Trade),
            BarAction::Research => ui_state.toggle_panel(Panel::Research),
            BarAction::Neighbours => ui_state.toggle_panel(Panel::Neighbours),
            BarAction::Updates => ui_state.show_updater_modal = !ui_state.show_updater_modal,
            BarAction::Chronicle => ui_state.show_chronicle = !ui_state.show_chronicle,
            BarAction::Letter => ui_state.letter_set_aside = None,
            BarAction::Menu => {
                refresh_saves_cache(&mut ui_state, &mut autosave, true);
                ui_state.open_game_menu(game_menu::PAGE_MAIN);
            }
            BarAction::Sound => {
                ui_state.settings_tab = game_menu::TAB_SOUND;
                ui_state.open_game_menu(game_menu::PAGE_SETTINGS);
            }
        }
    }
    if ctx.input(|i| i.key_pressed(egui::Key::F5)) {
        refresh_saves_cache(&mut ui_state, &mut autosave, false);
        save_under_current_name(&game.sim, &mut ui_state, &mut autosave);
    }
    let top_bar_bottom = kit::TOP_BAR_H;

    // Fires and fevers: an alert under the top bar for each; a click flies to each place in turn.
    let mut alert_y = top_bar_bottom + 8.0;
    let fires: Vec<(f32, f32)> = game
        .sim
        .buildings
        .iter()
        .filter(|b| b.burning > 0.0 && b.owner_culture_id.is_none())
        .map(|b| b.center())
        .collect();
    if !fires.is_empty() {
        let text = if fires.len() == 1 {
            "Fire in the town".to_string()
        } else {
            format!("{} fires in the town", fires.len())
        };
        let tip = format!(
            "{} burning. A burning building does no work, and a fire can spread to its neighbours. \
             A Fire Watch in reach puts a fire out in moments; a well in reach shortens it. \
             Click to go to {}.",
            if fires.len() == 1 { "A building is".to_string() } else { format!("{} buildings are", fires.len()) },
            if fires.len() == 1 { "it" } else { "each in turn" }
        );
        let icon = icons.weather.get("fire").map(|t| t.id());
        let (clicked, bottom) =
            town_alert(ctx, "fire_alert", alert_y, icon, &text, egui::Color32::from_rgb(246, 140, 72), &tip);
        alert_y = bottom + 6.0;
        if clicked {
            let (fx, fz) = fires[ui_state.fire_cycle % fires.len()];
            ui_state.fire_cycle = ui_state.fire_cycle.wrapping_add(1);
            rig.target_focus.x = fx;
            rig.target_focus.z = fz;
        }
    }
    if let Some(kind) = game.sim.feast_on() {
        let text = format!("{}, {} left", kind.name(), crate::feast_menu::clock(game.sim.feast.left));
        let tip = format!("{} Click to go to the square.", kind.effect());
        let icon = icons.resources.get(crate::feast_menu::picture(kind)).map(|t| t.id());
        let (clicked, bottom) = town_alert(ctx, "feast_note", alert_y, icon, &text, BRASS_BRIGHT, &tip);
        alert_y = bottom + 6.0;
        if clicked {
            let square = game.sim.buildings.iter().find(|b| b.owner_culture_id.is_none() && b.def_id == "marketplace");
            if let Some((x, z)) = square.map(|b| b.center()) {
                rig.target_focus.x = x;
                rig.target_focus.z = z;
            }
        }
    }
    let sick: Vec<(f32, f32)> = game
        .sim
        .buildings
        .iter()
        .filter(|b| b.fever > 0.0 && b.owner_culture_id.is_none())
        .map(|b| b.center())
        .collect();
    if !sick.is_empty() {
        let text = if sick.len() == 1 {
            "Fever in one house".to_string()
        } else {
            format!("Fever in {} houses", sick.len())
        };
        let tip = format!(
            "{} down with fever and paying no taxes until {} well. Fever can pass to the houses close by. \
             A physician in reach has a household well in moments; a bathhouse in reach keeps most fevers away. \
             Click to go to {}.",
            if sick.len() == 1 { "A household is".to_string() } else { format!("{} households are", sick.len()) },
            if sick.len() == 1 { "it is" } else { "they are" },
            if sick.len() == 1 { "it" } else { "each in turn" }
        );
        let icon = icons.weather.get("fever").map(|t| t.id());
        let (clicked, bottom) =
            town_alert(ctx, "fever_alert", alert_y, icon, &text, egui::Color32::from_rgb(236, 208, 92), &tip);
        alert_y = bottom + 6.0;
        if clicked {
            let (fx, fz) = sick[ui_state.fever_cycle % sick.len()];
            ui_state.fever_cycle = ui_state.fever_cycle.wrapping_add(1);
            rig.target_focus.x = fx;
            rig.target_focus.z = fz;
        }
    }
    // A pirate ship off the point
    if game.sim.pirates_lurking() {
        if let Some((px, pz)) = game.sim.pirate_ship().map(|u| (u.x, u.y)) {
            let under_guns = game.sim.battery_covers(px, pz);
            let tip = format!(
                "A pirate sloop lies off the point. Every {:.0} seconds she takes a toll of the coasting \
                 trade from the treasury, and trade pacts pay half while she is there. She never fires \
                 on the town. A Harbour Battery, a watchtower or armed ships can drive her off, and the \
                 harbour pays a bounty of {} gold.{} Click to go to her.",
                sim_core::pirates::TOLL_SECS,
                sim_core::pirates::PIRATE_BOUNTY,
                if under_guns { " She is under the battery's guns now." } else { "" }
            );
            let icon = icons.weather.get("pirates").map(|t| t.id());
            let (clicked, _) = town_alert(
                ctx,
                "pirate_alert",
                alert_y,
                icon,
                "Pirates off the point",
                egui::Color32::from_rgb(226, 150, 140),
                &tip,
            );
            if clicked {
                rig.target_focus.x = px;
                rig.target_focus.z = pz;
            }
        }
    }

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

    // Meeting Point (Rally Point) placement guidance banner
    if matches!(ui_state.tool, ToolMode::SetRallyPoint(_)) {
        let max_hint_w = (full_width - 80.0).clamp(260.0, 620.0);
        egui::Area::new(egui::Id::new("rally_hint"))
            .anchor(egui::Align2::CENTER_BOTTOM, [0.0, -310.0])
            .interactable(false)
            .order(egui::Order::Foreground)
            .show(ctx, |ui| {
                let galley = egui::WidgetText::from(
                    egui::RichText::new(
                        "Click open ground (or water for shipyards) to set the Meeting Point — Right-click or Esc to cancel",
                    )
                    .strong()
                    .color(BRASS_BRIGHT),
                )
                .into_galley(
                    ui,
                    Some(egui::TextWrapMode::Wrap),
                    max_hint_w,
                    egui::TextStyle::Body,
                );
                oak_frame()
                    .inner_margin(egui::Margin::symmetric(14, 6))
                    .show(ui, |ui| {
                        ui.add(egui::Label::new(galley).selectable(false));
                    });
            });
    }

    // 2. BOTTOM-LEFT: FRAMED MINIMAP + INSPECTOR / UNIT COMMAND CARD
    egui::Window::new("Settlement & Command")
        .anchor(egui::Align2::LEFT_BOTTOM, [10.0, -10.0])
        .resizable(false)
        .collapsible(false)
        .title_bar(false)
        .frame(oak_frame())
        .show(ctx, |ui| {
            ui.horizontal_top(|ui| {
                // Clickable Minimap with brass frame (auto-scales cleanly from 72x56 up to Huge 192x144!)
                let room = if full_width >= 1080.0 { 184.0 } else { 150.0 };
                let tile_px = (room / game.sim.map.width as f32)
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

                let hostile_on_map = game.sim.hostile_culture_ids();
                for b in &game.sim.buildings {
                    let hostile = b
                        .owner_culture_id
                        .is_some_and(|cid| hostile_on_map.contains(&cid));
                    if !hostile || !game.sim.map.get(b.tile_x, b.tile_y).explored {
                        continue;
                    }
                    mp.rect_filled(
                        egui::Rect::from_min_size(
                            egui::pos2(
                                rect.left() + b.tile_x as f32 * tile_px,
                                rect.top() + b.tile_y as f32 * tile_px,
                            ),
                            egui::vec2(
                                (b.width as f32 * tile_px).max(3.0),
                                (b.height as f32 * tile_px).max(3.0),
                            ),
                        ),
                        0.0,
                        egui::Color32::from_rgb(214, 62, 52),
                    );
                }

                for u in &game.sim.units {
                    let col = match u.faction {
                        UnitFaction::Player => egui::Color32::from_rgb(70, 210, 255),
                        UnitFaction::Raider => egui::Color32::from_rgb(245, 65, 65),
                        UnitFaction::Culture(cid) if hostile_on_map.contains(&cid) => {
                            egui::Color32::from_rgb(245, 65, 65)
                        }
                        UnitFaction::Culture(_) => egui::Color32::from_rgb(
                            (u.color[0] * 255.0) as u8,
                            (u.color[1] * 255.0) as u8,
                            (u.color[2] * 255.0) as u8,
                        ),
                    };
                    if u.faction != UnitFaction::Player {
                        let ux = (u.x.max(0.0) as u16).min(game.sim.map.width - 1);
                        let uy = (u.y.max(0.0) as u16).min(game.sim.map.height - 1);
                        if !game.sim.map.get(ux, uy).explored {
                            continue;
                        }
                    }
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

                ui.add_space(10.0);

                // Inspector Card (expands cleanly so every field is visible with zero clipping!)
                // On a small screen it leaves room for the build menu beside it.
                let (insp_min_w, insp_max_w) = if full_width >= 1220.0 {
                    (345.0, 400.0)
                } else if full_width >= 1080.0 {
                    (295.0, 340.0)
                } else {
                    (220.0, 236.0)
                };
                ui.vertical(|ui| {
                    ui.set_min_width(insp_min_w);
                    ui.set_max_width(insp_max_w);

                    if !ui_state.selected_unit_ids.is_empty() {
                        let count = ui_state.selected_unit_ids.len();
                        ui.label(
                            egui::RichText::new(format!("{} Unit(s) Selected", count))
                                .size(16.5)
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
                                ui.label(egui::RichText::new(label).size(14.0).color(PARCHMENT));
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
                                        .size(14.0)
                                        .color(BRASS_BRIGHT),
                                    );
                                    for p in &u.embarked_units {
                                        ui.label(
                                            egui::RichText::new(format!("  • {}", p.name))
                                                .size(13.5)
                                                .color(PARCHMENT_DIM),
                                        );
                                    }
                                }
                                if let Some((ref cargo, amt)) = u.ship_cargo {
                                    ui.label(
                                        egui::RichText::new(format!("Cargo Hold: {} {}", amt, cargo))
                                            .size(13.5)
                                            .color(egui::Color32::from_rgb(138, 214, 248)),
                                    );
                                }
                                if let Some(prof) = &u.profile {
                                    draw_npc_profile_card(ui, &game.sim, &mut npc_mind, true, u.id, prof);
                                }
                            }
                        }
                        ui.separator();
                        if count >= 2 {
                            ui.horizontal_wrapped(|ui| {
                                ui.label(
                                    egui::RichText::new("Formation:")
                                        .size(13.5)
                                        .strong()
                                        .color(BRASS_BRIGHT),
                                );
                                for form in [
                                    FormationKind::Box,
                                    FormationKind::Line,
                                    FormationKind::Wedge,
                                    FormationKind::Staggered,
                                ] {
                                    let active = game.sim.unit_formation == form;
                                    if ui
                                        .selectable_label(
                                            active,
                                            egui::RichText::new(form.label()).size(13.5),
                                        )
                                        .on_hover_text(
                                            "Arrange selected units into this formation now and on future move orders",
                                        )
                                        .clicked()
                                    {
                                        sound.play(SoundEffect::UiClick);
                                        let unit_ids: Vec<u32> =
                                            ui_state.selected_unit_ids.iter().copied().collect();
                                        let _ = game.sim.issue_command(
                                            SimCommand::ArrangeUnitsFormation {
                                                unit_ids,
                                                formation: form,
                                            },
                                        );
                                    }
                                }
                            });
                        }
                        ui.label(
                            egui::RichText::new(
                                "Right-click land/water to Move in formation (Aircraft fly anywhere!).\nFishing Boats: right-click water to fish.\nTroops: right-click Transport to board; right-click shore to land.",
                            )
                            .size(13.0)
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
                                        ui.image((tex.id(), egui::vec2(38.0, 38.0)));
                                    }
                                    ui.vertical(|ui| {
                                        ui.label(
                                            egui::RichText::new(&def.name)
                                                .size(16.5)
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

                                // Fire: whether it burns now, and what would fight it.
                                if b.owner_culture_id.is_none() {
                                    let watch = game.sim.fire_cover(&b, "fire_watch");
                                    let well = game.sim.fire_cover(&b, "well");
                                    if b.burning > 0.0 {
                                        let help = if watch {
                                            "The Fire Watch is putting it out."
                                        } else if well {
                                            "The well's bucket chain is fighting it. A Fire Watch in reach would have it out in moments."
                                        } else {
                                            "It does no work while it burns and may spread. A Fire Watch in reach would put it out."
                                        };
                                        ui.label(
                                            egui::RichText::new(format!("On fire. {}", help))
                                                .size(13.5)
                                                .strong()
                                                .color(egui::Color32::from_rgb(246, 140, 72)),
                                        );
                                    } else if game.sim.fire_risk(&b) > 0.0 {
                                        let cover = match (watch, well) {
                                            (true, _) => "Covered by a Fire Watch.",
                                            (false, true) => "A well in reach; no Fire Watch.",
                                            _ => "Can catch fire; no Fire Watch in reach.",
                                        };
                                        ui.label(egui::RichText::new(cover).size(12.0).color(PARCHMENT_DIM));
                                    }
                                }

                                // The square, where the town holds its feasts.
                                if b.owner_culture_id.is_none() && b.def_id == "marketplace" {
                                    if crate::feast_menu::feast_line(ui, &game.sim) {
                                        sound.play(SoundEffect::UiClick);
                                        ui_state.show_feasts = true;
                                    }
                                }

                                // Beauty: how pleasant the street is, or what an ornament gives.
                                if b.owner_culture_id.is_none() {
                                    if let Some(h) = &b.house {
                                        if h.beauty > 0.01 {
                                            ui.label(
                                                egui::RichText::new(format!(
                                                    "A pleasant street: taxes +{:.0}%.",
                                                    h.beauty * sim_core::economy::BEAUTY_TAX_BONUS * 100.0
                                                ))
                                                .size(12.5)
                                                .color(egui::Color32::from_rgb(150, 206, 132)),
                                            );
                                        } else {
                                            ui.label(
                                                egui::RichText::new(
                                                    "A plain street. Trees, flowers or a fountain in reach would raise its taxes.",
                                                )
                                                .size(12.0)
                                                .color(PARCHMENT_DIM),
                                            );
                                        }
                                    } else if let Some(def) = game.sim.registry.buildings.get(&b.def_id) {
                                        if def.behavior_id.as_deref() == Some("battery_defense") {
                                            ui.label(
                                                egui::RichText::new(format!(
                                                    "Fires on pirate ships and raiders within {:.0} tiles.",
                                                    def.influence_radius
                                                ))
                                                .size(12.5)
                                                .color(egui::Color32::from_rgb(214, 186, 150)),
                                            );
                                            let (bx, by) = b.center();
                                            let firing = game.sim.pirate_ship().is_some_and(|u| {
                                                (u.x - bx).powi(2) + (u.y - by).powi(2) <= def.influence_radius.powi(2)
                                            });
                                            if firing && game.sim.pirates_lurking() {
                                                ui.label(
                                                    egui::RichText::new("Firing on the pirate sloop.")
                                                        .size(12.5)
                                                        .color(egui::Color32::from_rgb(236, 150, 110)),
                                                );
                                            }
                                        }
                                        if def.beauty > 0.0 {
                                            ui.label(
                                                egui::RichText::new(format!(
                                                    "Makes the houses within {:.0} tiles pleasanter.",
                                                    def.influence_radius
                                                ))
                                                .size(12.5)
                                                .color(egui::Color32::from_rgb(150, 206, 132)),
                                            );
                                        }
                                        if def.service_tags.iter().any(|t| t == "fire_watch") {
                                            let (wx, wy) = b.center();
                                            let r2 = def.influence_radius.powi(2);
                                            let mut guarded = 0usize;
                                            let mut fighting = 0usize;
                                            for o in &game.sim.buildings {
                                                if o.id == b.id || o.owner_culture_id.is_some() {
                                                    continue;
                                                }
                                                let (ox, oy) = o.center();
                                                if (ox - wx).powi(2) + (oy - wy).powi(2) <= r2 {
                                                    if game.sim.fire_risk(o) > 0.0 {
                                                        guarded += 1;
                                                    }
                                                    if o.burning > 0.0 {
                                                        fighting += 1;
                                                    }
                                                }
                                            }
                                            ui.label(
                                                egui::RichText::new(format!(
                                                    "Puts out fires within {:.0} tiles in moments and stops them spreading.",
                                                    def.influence_radius
                                                ))
                                                .size(12.5)
                                                .color(egui::Color32::from_rgb(214, 186, 150)),
                                            );
                                            let (status, col) = if b.paused {
                                                (
                                                    "Watch paused — brigade off duty.".to_string(),
                                                    egui::Color32::from_rgb(236, 150, 110),
                                                )
                                            } else if fighting > 0 {
                                                (
                                                    format!(
                                                        "Brigade in action: dousing {} {} in reach!",
                                                        fighting,
                                                        if fighting == 1 { "fire" } else { "fires" }
                                                    ),
                                                    egui::Color32::from_rgb(246, 150, 82),
                                                )
                                            } else if guarded > 0 {
                                                (
                                                    format!(
                                                        "Guarding {} flammable {} in reach.",
                                                        guarded,
                                                        if guarded == 1 { "building" } else { "buildings" }
                                                    ),
                                                    egui::Color32::from_rgb(150, 206, 132),
                                                )
                                            } else {
                                                (
                                                    format!(
                                                        "No flammable buildings within {:.0} tiles — build closer to houses or workshops.",
                                                        def.influence_radius
                                                    ),
                                                    PARCHMENT_DIM,
                                                )
                                            };
                                            ui.label(egui::RichText::new(status).size(12.0).color(col));
                                        }
                                    }
                                }

                                // A guildhall: the workshops it speeds.
                                if b.owner_culture_id.is_none() && def.behavior_id.as_deref() == Some("guild_aura") {
                                    let (gx, gy) = b.center();
                                    let r2 = def.influence_radius.powi(2);
                                    let n = game
                                        .sim
                                        .buildings
                                        .iter()
                                        .filter(|o| o.owner_culture_id.is_none() && o.island_id == b.island_id)
                                        .filter(|o| {
                                            game.sim
                                                .registry
                                                .buildings
                                                .get(&o.def_id)
                                                .is_some_and(|od| !od.inputs.is_empty() && !od.outputs.is_empty())
                                        })
                                        .filter(|o| {
                                            let (ox, oy) = o.center();
                                            (ox - gx).powi(2) + (oy - gy).powi(2) <= r2
                                        })
                                        .count();
                                    ui.label(
                                        egui::RichText::new(format!(
                                            "Workshops within {:.0} tiles work {:.0}% faster.",
                                            def.influence_radius,
                                            sim_core::plugin::GUILD_SPEED_BONUS * 100.0
                                        ))
                                        .size(12.5)
                                        .color(egui::Color32::from_rgb(214, 186, 150)),
                                    );
                                    let (txt, col) = match n {
                                        0 => ("No workshops in reach yet.".to_string(), PARCHMENT_DIM),
                                        1 => ("1 workshop in reach.".to_string(), egui::Color32::from_rgb(150, 206, 132)),
                                        n => (format!("{} workshops in reach.", n), egui::Color32::from_rgb(150, 206, 132)),
                                    };
                                    ui.label(egui::RichText::new(txt).size(12.0).color(col));
                                }

                                // A monument raised in stages: how far the masons have got, and the next stage.
                                if b.owner_culture_id.is_none() && !def.stages.is_empty() {
                                    let (done, total) = sim_core::monuments::stage_progress(&b, &def);
                                    ui.add_space(4.0);
                                    for (i, st) in def.stages.iter().enumerate() {
                                        let (mark, col) = if i < done {
                                            ("Done", egui::Color32::from_rgb(150, 206, 132))
                                        } else if i == done && b.raising > 0.0 {
                                            ("Building", egui::Color32::from_rgb(236, 200, 120))
                                        } else {
                                            ("To come", PARCHMENT_DIM)
                                        };
                                        ui.horizontal(|ui| {
                                            ui.label(egui::RichText::new(format!("{}.", i + 1)).size(12.0).color(PARCHMENT_DIM));
                                            ui.label(egui::RichText::new(&st.name).size(12.5).color(col));
                                            ui.label(egui::RichText::new(mark).size(11.0).color(col));
                                        });
                                    }
                                    if done >= total {
                                        ui.label(
                                            egui::RichText::new(format!(
                                                "Finished. A chapel for every house within {:.0} tiles, and the streets around it are the finer for it.",
                                                def.influence_radius
                                            ))
                                            .size(12.5)
                                            .color(egui::Color32::from_rgb(150, 206, 132)),
                                        );
                                    } else if b.raising > 0.0 {
                                        let st = &def.stages[done];
                                        let frac = 1.0 - (b.raising / st.seconds.max(1.0)).clamp(0.0, 1.0);
                                        ui.add(
                                            egui::ProgressBar::new(frac)
                                                .desired_width(220.0)
                                                .text(format!("The masons are at work: {:.0}s left", b.raising.ceil())),
                                        );
                                    } else {
                                        let st = &def.stages[done];
                                        let mut cost = vec![format!("{} Gold", st.gold_cost)];
                                        for (res, amt) in &st.resource_cost {
                                            let name = game
                                                .sim
                                                .registry
                                                .resources
                                                .get(res)
                                                .map(|r| r.name.clone())
                                                .unwrap_or_else(|| res.clone());
                                            cost.push(format!("{} {}", amt, name));
                                        }
                                        let ready = game.sim.next_stage(b.id);
                                        let btn = egui::Button::new(
                                            egui::RichText::new(format!("Begin {}", st.name.to_lowercase())).size(13.0),
                                        );
                                        if ui.add_enabled(ready.is_ok(), btn).clicked() {
                                            match game.sim.issue_command(SimCommand::RaiseStage { building_id: b.id }) {
                                                Ok(()) => sound.play(SoundEffect::BuildPlace),
                                                Err(e) => ui_state.status_banner = Some((e, 4.0)),
                                            }
                                        }
                                        ui.label(egui::RichText::new(cost.join(" · ")).size(12.0).color(BRASS));
                                        if let Err(why) = ready {
                                            ui.label(egui::RichText::new(why).size(12.0).color(egui::Color32::from_rgb(236, 150, 110)));
                                        }
                                    }
                                    if done < total {
                                        ui.label(
                                            egui::RichText::new(
                                                "It serves as a chapel once it is finished. Each stage makes the streets around it a little pleasanter.",
                                            )
                                            .size(12.0)
                                            .color(PARCHMENT_DIM),
                                        );
                                    }
                                }

                                // Fever: whether the household is sick now, and what would help.
                                if b.owner_culture_id.is_none() && b.house.is_some() {
                                    let physician = game.sim.fire_cover(&b, "physician");
                                    let bathhouse = game.sim.fire_cover(&b, "bathhouse");
                                    if b.fever > 0.0 {
                                        let help = if physician {
                                            "The physician is with them."
                                        } else {
                                            "No taxes until it is well, and it may pass to the houses close by. A physician in reach would see to it."
                                        };
                                        ui.label(
                                            egui::RichText::new(format!("Down with fever. {}", help))
                                                .size(13.5)
                                                .strong()
                                                .color(egui::Color32::from_rgb(236, 208, 92)),
                                        );
                                    } else if game.sim.fever_risk(&b) > 0.0 {
                                        let cover = match (physician, bathhouse) {
                                            (true, true) => "A physician and a bathhouse in reach.",
                                            (true, false) => "A physician in reach; no bathhouse.",
                                            (false, true) => "A bathhouse in reach; no physician.",
                                            _ => "Can fall ill with fever; no physician in reach.",
                                        };
                                        ui.label(egui::RichText::new(cover).size(12.0).color(PARCHMENT_DIM));
                                    }
                                }

                                if let Some(house) = &b.house {
                                    if let Some(warn) = b.connectivity_warning {
                                        let wcol = if warn.is_territory_issue() {
                                            egui::Color32::from_rgb(245, 108, 94)
                                        } else {
                                            egui::Color32::from_rgb(245, 176, 86)
                                        };
                                        ui.label(
                                            egui::RichText::new(format!("! {}", warn.message()))
                                                .size(13.5)
                                                .strong()
                                                .color(wcol),
                                        );
                                    }
                                    crate::house_card::draw_house(ui, &game.sim, &icons, house);
                                } else {
                                    if !def.inputs.is_empty() || !def.outputs.is_empty() {
                                        ui.label(
                                            egui::RichText::new(format!(
                                                "Speed: {:.0}% | Upkeep: -{:.0}g/m",
                                                b.speed_multiplier * 100.0,
                                                def.upkeep_per_min
                                            ))
                                            .size(13.5)
                                            .color(PARCHMENT_DIM),
                                        );
                                        if let Some(recipe) =
                                            format_building_recipe(&game.sim.registry, &def, false)
                                        {
                                            ui.label(
                                                egui::RichText::new(recipe)
                                                    .size(13.5)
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
                                        ui.label(egui::RichText::new(diag).size(13.5).color(col));
                                    } else if !b.connected_to_market {
                                        ui.label(
                                            egui::RichText::new("! Outside Market Radius")
                                                .size(13.5)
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
                                            ui.label(
                                                egui::RichText::new(format!(
                                                    "Awaiting Cart: {}",
                                                    buf.join(", ")
                                                ))
                                                .size(14.0)
                                                .color(PARCHMENT),
                                            );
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
                                                .size(13.5)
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

                                if !def.trainable_units.is_empty() && b.owner_culture_id.is_none() {
                                    ui.separator();
                                    ui.horizontal_wrapped(|ui| {
                                        ui.label(
                                            egui::RichText::new("Train Units")
                                                .size(14.5)
                                                .strong()
                                                .color(BRASS_BRIGHT),
                                        );
                                        ui.label(
                                            egui::RichText::new(format!(
                                                "(Queue: {}/{})",
                                                b.train_queue.len(),
                                                sim_core::MAX_TRAIN_QUEUE
                                            ))
                                            .size(13.0)
                                            .color(PARCHMENT_DIM),
                                        );
                                    });
                                    let shift_held = ui.input(|i| i.modifiers.shift);
                                    ui.horizontal_wrapped(|ui| {
                                        for uid in &def.trainable_units {
                                            if let Some(prof) =
                                                game.sim.registry.professions.get(uid).cloned()
                                            {
                                                let cost_txt: Vec<String> = prof
                                                    .train_cost
                                                    .iter()
                                                    .map(|(k, v)| format!("{} {}", v, k))
                                                    .collect();
                                                if ui
                                                    .button(format!("+ {}", prof.name))
                                                    .on_hover_text(format!(
                                                        "{}\nCost: {}\nClick: queue 1 · Shift+Click: queue 5",
                                                        prof.description,
                                                        cost_txt.join(", ")
                                                    ))
                                                    .clicked()
                                                {
                                                    sound.play(SoundEffect::UiClick);
                                                    let batch = if shift_held { 5 } else { 1 };
                                                    let mut queued = 0usize;
                                                    let mut last_err: Option<String> = None;
                                                    for _ in 0..batch {
                                                        match game.sim.issue_command(
                                                            SimCommand::TrainUnit {
                                                                building_id: b.id,
                                                                profession_id: uid.clone(),
                                                            },
                                                        ) {
                                                            Ok(()) => queued += 1,
                                                            Err(err) => {
                                                                last_err = Some(err);
                                                                break;
                                                            }
                                                        }
                                                    }
                                                    if queued == 0 {
                                                        if let Some(err) = last_err {
                                                            ui_state.status_banner =
                                                                Some((err, 3.0));
                                                        }
                                                    } else if batch > 1 {
                                                        ui_state.status_banner = Some((
                                                            format!(
                                                                "Queued {} × {}!",
                                                                queued, prof.name
                                                            ),
                                                            2.5,
                                                        ));
                                                    }
                                                }
                                            }
                                        }
                                    });

                                    // Meeting Point (Rally Point) controls
                                    let is_setting_rally =
                                        ui_state.tool == ToolMode::SetRallyPoint(b.id);
                                    ui.horizontal_wrapped(|ui| {
                                        let rally_btn_txt = if is_setting_rally {
                                            egui::RichText::new("Click Map for Meeting Point...")
                                                .strong()
                                                .color(egui::Color32::from_rgb(138, 226, 248))
                                        } else {
                                            egui::RichText::new("Set Meeting Point")
                                                .color(BRASS_BRIGHT)
                                        };
                                        if ui
                                            .selectable_label(is_setting_rally, rally_btn_txt)
                                            .on_hover_text(
                                                "Choose where newly trained units march & form up (or Right-click the map directly while this building is selected)",
                                            )
                                            .clicked()
                                        {
                                            sound.play(SoundEffect::UiClick);
                                            ui_state.tool = if is_setting_rally {
                                                ToolMode::Select
                                            } else {
                                                ToolMode::SetRallyPoint(b.id)
                                            };
                                        }
                                        if let Some((rx, ry)) = b.rally_point {
                                            ui.label(
                                                egui::RichText::new(format!(
                                                    "({:.0}, {:.0})",
                                                    rx, ry
                                                ))
                                                .size(13.0)
                                                .color(egui::Color32::from_rgb(142, 232, 165)),
                                            );
                                            if ui.small_button("Clear").clicked() {
                                                sound.play(SoundEffect::UiClick);
                                                let _ = game.sim.issue_command(
                                                    SimCommand::ClearBuildingRallyPoint {
                                                        building_id: b.id,
                                                    },
                                                );
                                            }
                                        } else {
                                            ui.label(
                                                egui::RichText::new("(or Right-click ground)")
                                                    .size(12.5)
                                                    .color(PARCHMENT_DIM),
                                            );
                                        }
                                    });

                                    // Live Training Progress + Full Click-to-Cancel Backlog
                                    if !b.train_queue.is_empty() {
                                        let (ref active_pid, active_rem) = b.train_queue[0];
                                        let active_prof =
                                            game.sim.registry.professions.get(active_pid);
                                        let active_name = active_prof
                                            .map(|p| p.name.as_str())
                                            .unwrap_or(active_pid.as_str());
                                        let total_time = active_prof
                                            .map(|p| p.train_time.max(0.1))
                                            .unwrap_or(4.0);
                                        let frac = (1.0 - active_rem / total_time).clamp(0.0, 1.0);
                                        let more = b.train_queue.len().saturating_sub(1);
                                        let bar_txt = if more > 0 {
                                            format!(
                                                "Training {} ({:.1}s) · +{} queued",
                                                active_name, active_rem, more
                                            )
                                        } else {
                                            format!("Training {} ({:.1}s)", active_name, active_rem)
                                        };
                                        ui.add(
                                            egui::ProgressBar::new(frac)
                                                .desired_height(21.0)
                                                .text(bar_txt),
                                        );

                                        ui.horizontal_wrapped(|ui| {
                                            let mut cancel_idx: Option<usize> = None;
                                            for (qi, (qpid, _)) in b.train_queue.iter().enumerate()
                                            {
                                                let qname = game
                                                    .sim
                                                    .registry
                                                    .professions
                                                    .get(qpid)
                                                    .map(|p| p.name.as_str())
                                                    .unwrap_or(qpid.as_str());
                                                let lbl = format!("{}. {} ×", qi + 1, qname);
                                                if ui
                                                    .small_button(lbl)
                                                    .on_hover_text(
                                                        "Click to cancel & refund 100% of cost",
                                                    )
                                                    .clicked()
                                                {
                                                    cancel_idx = Some(qi);
                                                }
                                            }
                                            if let Some(qi) = cancel_idx {
                                                sound.play(SoundEffect::UiClick);
                                                let _ = game.sim.issue_command(
                                                    SimCommand::CancelQueuedUnit {
                                                        building_id: b.id,
                                                        queue_index: qi,
                                                    },
                                                );
                                            }
                                        });
                                    }
                                }
                            }
                        }
                    } else if crate::chronicle_ui::draw_milestone_tracker(ui, &game.sim) {
                        ui_state.show_chronicle = true;
                        ui_state.chronicle_tab = 1;
                    }
                });
            });
        });

    // 3. THE BUILD MENU
    if build_menu::draw_build_menu(ctx, &game.sim, &mut ui_state, &icons) {
        sound.play(SoundEffect::UiClick);
    }

    // 4. THE GAME MENU
    if ui_state.show_game_menu {
        refresh_saves_cache(&mut ui_state, &mut autosave, false);
    }
    if let Some(what) = game_menu::draw_game_menu(ctx, &mut game.sim, &mut ui_state, &mut sound, (win_w, win_h)) {
        sound.play(SoundEffect::UiClick);
        ui_state.show_game_menu = false;
        match what {
            MenuAction::Save => save_under_current_name(&game.sim, &mut ui_state, &mut autosave),
            MenuAction::Saves => {
                refresh_saves_cache(&mut ui_state, &mut autosave, true);
                ui_state.save_name_input = current_save_name(&game.sim, &ui_state);
                ui_state.show_saves_modal = true;
            }
            MenuAction::WhatsNew => ui_state.show_whats_new = true,
            MenuAction::Title => {
                ui_state.show_title = true;
                ui_state.title_from_game = true;
                ui_state.title_page = crate::title::PAGE_MAIN;
            }
            MenuAction::Quit => {
                app_exit.write(AppExit::Success);
            }
            MenuAction::Packs => {
                ui_state.pending_pack_selection = game.sim.registry.enabled_pack_ids.iter().cloned().collect();
                ui_state.show_packs_modal = true;
            }
            MenuAction::Minds => ui_state.show_npc_panel = true,
            MenuAction::Updates => ui_state.show_updater_modal = true,
        }
    }

    // 5. THE STORES
    if stores::draw_stores(ctx, &game.sim, &mut ui_state, &icons) {
        sound.play(SoundEffect::UiClick);
    }

    // 6. RESEARCH
    if crate::research::draw_research(ctx, &mut game.sim, &mut ui_state, &icons) {
        sound.play(SoundEffect::UiClick);
    }

    // 7. PLUG-AND-PLAY PACKS & REGISTRY INSPECTOR MODAL
    if ui_state.show_packs_modal {
        let mut open = ui_state.show_packs_modal;
        egui::Window::new("Content packs")
            .open(&mut open)
            .frame(oak_frame())
            .collapsible(false)
            .default_pos(kit::desk(ctx).min + egui::vec2(4.0, 4.0))
            .constrain_to(kit::desk(ctx))
            .default_width(580.0)
            .show(ctx, |ui| {
                ui.set_max_width(580.0);
                ui.label("Every age is a pack. Turn one off and the ages built on it go too. A folder of your own in data/packs, with the same files as the others, appears here.");
                ui.separator();
                let base_pack_id = game.sim.registry.base_pack_id().map(str::to_string);
                for pack in &game.sim.registry.discovered_packs {
                    let mut checked = ui_state.pending_pack_selection.contains(&pack.id);
                    let locked = base_pack_id.as_deref() == Some(pack.id.as_str());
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
                    if !pack.requires.is_empty() {
                        let names: Vec<String> = pack
                            .requires
                            .iter()
                            .map(|r| {
                                game.sim
                                    .registry
                                    .discovered_packs
                                    .iter()
                                    .find(|p| &p.id == r)
                                    .map(|p| p.name.clone())
                                    .unwrap_or_else(|| r.clone())
                            })
                            .collect();
                        ui.label(
                            egui::RichText::new(format!("Needs: {}", names.join(", ")))
                                .small()
                                .color(PARCHMENT_DIM),
                        );
                    }
                    if let Some((_, missing)) =
                        game.sim.registry.skipped_packs.iter().find(|(p, _)| p == &pack.id)
                    {
                        ui.label(
                            egui::RichText::new(format!(
                                "Not loaded in this world: it needs the '{}' pack switched on.",
                                missing
                            ))
                            .small()
                            .color(egui::Color32::from_rgb(224, 168, 60)),
                        );
                    }
                }
                ui.separator();
                if ui
                    .button("Found a new realm with these packs")
                    .on_hover_text("Your present realm is autosaved first.")
                    .clicked()
                {
                    let mut ids: Vec<String> =
                        ui_state.pending_pack_selection.iter().cloned().collect();
                    if let Some(base) = &base_pack_id {
                        if !ids.contains(base) {
                            ids.push(base.clone());
                        }
                    }
                    let before = std::mem::replace(&mut game.enabled_pack_ids, ids);
                    let (seed, peaceful) = (game.sim.seed.wrapping_add(1), game.sim.peaceful_mode);
                    let charter = game.sim.chronicle.charter;
                    ui_state.new_realm_name.clear();
                    if found_new_realm(
                        &mut commands,
                        &mut game,
                        &mut ui_state,
                        &mut rig,
                        &mut world_cache,
                        &mut vis_map,
                        &mut autosave,
                        MapSizePreset::Standard,
                        seed,
                        peaceful,
                        charter,
                    ) {
                        ui_state.show_packs_modal = false;
                    } else {
                        game.enabled_pack_ids = before;
                    }
                }
                ui.separator();
                ui.collapsing(
                    format!("Population Tiers ({})", game.sim.registry.tier_order.len()),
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
        egui::Window::new("Updates")
            .open(&mut open)
            .frame(oak_frame())
            .collapsible(false)
            .constrain_to(kit::desk(ctx))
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
                            .button("Found a new realm with them")
                            .on_hover_text("Your present realm is autosaved first.")
                            .clicked()
                        {
                            if let Some(new_dir) = synced_packs_override_dir() {
                                let before = std::mem::replace(&mut game.packs_dir, new_dir);
                                let (seed, peaceful) = (game.sim.seed.wrapping_add(1), game.sim.peaceful_mode);
                                let charter = game.sim.chronicle.charter;
                                ui_state.new_realm_name.clear();
                                if found_new_realm(
                                    &mut commands,
                                    &mut game,
                                    &mut ui_state,
                                    &mut rig,
                                    &mut world_cache,
                                    &mut vis_map,
                                    &mut autosave,
                                    MapSizePreset::Standard,
                                    seed,
                                    peaceful,
                                    charter,
                                ) {
                                    updater.clear_packs_pending_apply();
                                } else {
                                    game.packs_dir = before;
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
                            if let Some(url) = &snap.remote_release_notes_url {
                                ui.hyperlink_to(format!("Open Release {} Notes on GitHub", tag), url);
                            }
                        } else {
                            if let Some((label, asset_url)) = &snap.remote_platform_asset {
                                ui.hyperlink_to(format!("{} ({})", label, tag), asset_url);
                            }
                            if let Some(url) = &snap.remote_release_notes_url {
                                ui.hyperlink_to(format!("Open Release {} on GitHub", tag), url);
                            }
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

    // 10. TRADE AT THE CONTOR
    match crate::trade::draw_trade(ctx, &game.sim, &mut ui_state, &icons) {
        Some(crate::trade::TradeAction::Deal(id, n)) => {
            try_trade_resource(&mut game, &mut ui_state, &sound, &id, n);
        }
        Some(crate::trade::TradeAction::Guide(id)) => {
            sound.play(SoundEffect::UiClick);
            ui_state.resource_guide_id = Some(id);
        }
        None => {}
    }

    // 11. NPC MINDS & MINI-LLM FREEWILL WINDOW
    draw_npc_minds_window(ctx, &game, &mut ui_state, &mut rig, &mut npc_mind, &sound);

    // 13. AUTONOMOUS CULTURES & DIPLOMACY WINDOW
    draw_diplomacy_window(ctx, &mut game, &mut ui_state, &mut rig, &sound);

    // 14. SAVE AND LOAD
    draw_saves_menu(
        ctx,
        &mut commands,
        &mut game,
        &mut ui_state,
        &mut rig,
        &mut world_cache,
        &mut vis_map,
        &mut autosave,
        &sound,
    );

    // 14a. CHOOSING A FEAST
    if let Some(kind) = crate::feast_menu::draw_feast_menu(ctx, &game.sim, &mut ui_state, &icons) {
        if let Err(err) = game.sim.issue_command(SimCommand::HoldFeast(kind)) {
            ui_state.status_banner = Some((err, 3.5));
        }
    }

    // 14b. THE CHRONICLE: the letter on the desk and the Chronicle window
    // A new age is proclaimed before any letter about it is opened.
    let proclaiming = ui_state.new_ages.front().cloned().filter(|_| !ui_state.show_whats_new);
    if let Some(tier_id) = &proclaiming {
        if let Some(what) = crate::new_age::draw_new_age(ctx, &game.sim, &icons, tier_id) {
            sound.play(SoundEffect::UiClick);
            ui_state.new_ages.pop_front();
            if let crate::new_age::AgeAction::Build(cat) = what {
                ui_state.build_category = cat;
            }
        }
    }
    let on_desk = proclaiming.is_some() || ui_state.suppress_letters || ui_state.show_whats_new;
    let verdict_up = game.sim.chronicle.verdict_pending && !on_desk;
    if verdict_up {
        match crate::chronicle_ui::draw_verdict(ctx, &game.sim) {
            Some(crate::chronicle_ui::VerdictAction::BuildOn) => {
                sound.play(SoundEffect::UiClick);
                game.sim.chronicle.verdict_pending = false;
            }
            Some(crate::chronicle_ui::VerdictAction::ToTitle) => {
                sound.play(SoundEffect::UiClick);
                game.sim.chronicle.verdict_pending = false;
                ui_state.show_title = true;
                ui_state.title_from_game = true;
                ui_state.title_page = crate::title::PAGE_MAIN;
            }
            None => {}
        }
    }
    let letter_id = game.sim.chronicle.open_letter.clone();
    if letter_id.is_some()
        && !verdict_up
        && !on_desk
        && ui_state.letter_set_aside != letter_id
    {
        match crate::chronicle_ui::draw_letter(ctx, &game.sim) {
            Some(crate::chronicle_ui::LetterAction::Choose(story_id, choice)) => {
                sound.play(SoundEffect::UiClick);
                match game.sim.issue_command(SimCommand::ChooseStoryOption { story_id, choice }) {
                    Ok(()) => {
                        if let Some(e) = game.sim.chronicle.entries.last() {
                            ui_state.status_banner = Some((e.text.clone(), 6.0));
                        }
                    }
                    Err(e) => ui_state.status_banner = Some((e, 4.0)),
                }
            }
            Some(crate::chronicle_ui::LetterAction::SetAside(id)) => {
                ui_state.letter_set_aside = Some(id);
            }
            None => {}
        }
    }
    {
        let mut open = ui_state.show_chronicle;
        let mut tab = ui_state.chronicle_tab;
        if let Some(kind) = crate::chronicle_ui::draw_chronicle_window(ctx, &game.sim, &mut open, &mut tab) {
            sound.play(SoundEffect::UiClick);
            game.sim.take_charter(kind);
            let goal = game.sim.charter_goal(kind);
            ui_state.status_banner = Some((format!("{}: {}", kind.title(), goal), 6.0));
        }
        ui_state.show_chronicle = open;
        ui_state.chronicle_tab = tab;
    }

    // 15. WHAT'S NEW (first launch of a new version, or from the Game Menu)
    if ui_state.show_whats_new && !crate::whats_new::draw_whats_new(ctx, env!("CARGO_PKG_VERSION")) {
        ui_state.close_whats_new();
    }

    ui_state.pointer_over_ui = ctx.egui_wants_pointer_input() || ctx.is_pointer_over_egui();
    ui_state.keyboard_captured_by_ui = ctx.egui_wants_keyboard_input();
    if !ui_state.pointer_over_ui && !ui_state.keyboard_captured_by_ui {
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

fn resource_category_label(cat: ResourceCategory) -> &'static str {
    match cat {
        ResourceCategory::Raw => "raw material",
        ResourceCategory::Processed => "worked material",
        ResourceCategory::Food => "food",
        ResourceCategory::Consumer => "for the households",
        ResourceCategory::Strategic => "for building and arms",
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
                    format!("Gathers {} from {}", outputs.join(", "), src)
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
            format!("Turns {} into {}", inputs.join(" and "), outputs.join(" and "))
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
    let desk = kit::desk(ctx);
    // The window keeps its place while the good in it changes.
    egui::Window::new(res_def.name.clone())
        .id(egui::Id::new("goods_guide"))
        .open(&mut open)
        .frame(oak_frame())
        .collapsible(false)
        .resizable(false)
        .default_width(600.0)
        .default_pos(egui::pos2(desk.center().x - 300.0, desk.top() + 30.0))
        .constrain_to(desk)
        .show(ctx, |ui| {
            ui.set_width(600.0);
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
                            "{}, {}",
                            res_def.name,
                            resource_category_label(res_def.category)
                        ))
                        .size(16.0)
                        .strong()
                        .color(BRASS_BRIGHT),
                    );
                    ui.label(
                        egui::RichText::new(format!(
                            "{} in store",
                            stockpile_amt
                        ))
                        .small()
                        .color(PARCHMENT_DIM),
                    );
                });
                if has_contor {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui
                            .button(format!("Sell 1 for {} gold", sell_price))
                            .on_hover_text("To the visiting merchant at your Coastal Contor")
                            .clicked()
                        {
                            try_trade_resource(game, ui_state, sound, &active_res_id, -1);
                        }
                        if ui
                            .button(format!("Buy 1 for {} gold", buy_price))
                            .on_hover_text("From the visiting merchant at your Coastal Contor")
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
                                "To make {} you need:",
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
                                                        "{}. {}, in {}",
                                                        idx + 1,
                                                        bdef.name,
                                                        build_menu::tab_label(bdef.category)
                                                    ))
                                                    .strong()
                                                    .color(PARCHMENT),
                                                );
                                                if built_count > 0 {
                                                    ui.label(
                                                        egui::RichText::new(format!(
                                                            "{} built",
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
                                                        egui::RichText::new("Uses")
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
                                                            "{} {} ({} in store)",
                                                            need, rname, have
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
                                                                "Click to see how {} is made",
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

                                            let mut cost_parts = vec![format!("{} gold", bdef.gold_cost)];
                                            for (r, amt) in &bdef.resource_cost {
                                                cost_parts.push(format!(
                                                    "{} {}",
                                                    amt,
                                                    res_display_name(&game.sim.registry, r)
                                                ));
                                            }
                                            ui.label(
                                                egui::RichText::new(format!(
                                                    "Costs {}",
                                                    cost_parts.join(", ")
                                                ))
                                                .small()
                                                .color(PARCHMENT_DIM),
                                            );

                                            if let Err(ref reason) = unlocked {
                                                ui.label(
                                                    egui::RichText::new(format!(
                                                        "{}",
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
                                                        "{}",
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
                                                    "Build"
                                                } else {
                                                    "Build another"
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
                        egui::RichText::new("Used by")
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
                            egui::RichText::new(format!("{} (for {})", c.name, outs.join(", ")))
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
                .size(16.5)
                .strong()
                .color(BRASS_BRIGHT),
        );
        ui.label(
            egui::RichText::new(format!("({})", prof.role_title))
                .size(14.0)
                .color(PARCHMENT_DIM),
        );
    });
    ui.label(
        egui::RichText::new(format!(
            "Traits: {} · Mood: {} · {}",
            prof.traits.join(", "),
            prof.mood,
            if prof.llm_driven { "Mini-LLM" } else { "Micro-Mind" }
        ))
        .size(13.5)
        .color(PARCHMENT),
    );
    ui.label(
        egui::RichText::new(format!("Freewill: {}", prof.intent.label()))
            .size(13.5)
            .color(egui::Color32::from_rgb(138, 224, 165)),
    );
    ui.add(
        egui::ProgressBar::new(prof.energy.clamp(0.0, 1.0))
            .desired_height(21.0)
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
    let mut lonely_bar = egui::ProgressBar::new(prof.loneliness.clamp(0.0, 1.0))
        .desired_height(21.0)
        .text(lonely_text);
    if prof.is_lonely() {
        lonely_bar = lonely_bar.fill(egui::Color32::from_rgb(205, 132, 62));
    }
    ui.add(lonely_bar);
    if !prof.complaints.is_empty() {
        ui.label(
            egui::RichText::new(format!("Complaints: {}", prof.complaints.join(" · ")))
                .size(13.5)
                .strong()
                .color(egui::Color32::from_rgb(245, 178, 108)),
        );
    }
    ui.label(
        egui::RichText::new(format!("\"{}\"", prof.thought))
            .size(14.0)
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
            egui::ScrollArea::vertical()
                .id_salt(("npc_json_scroll", entity_id))
                .max_height(150.0)
                .show(ui, |ui| {
                    ui.label(
                        egui::RichText::new(pretty)
                            .monospace()
                            .size(12.5)
                            .color(PARCHMENT_DIM),
                    );
                });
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
    egui::Window::new("Villager minds")
        .open(&mut open)
        .frame(oak_frame())
        .collapsible(false)
        .default_pos(kit::desk(ctx).min + egui::vec2(4.0, 4.0))
        .constrain_to(kit::desk(ctx))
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

/// The mixer, music source and radio, drawn into the Sound settings. Returns whether a setting
/// changed and should be kept.
pub(crate) fn audio_mixer_body(ui: &mut egui::Ui, ui_state: &mut UiState, sound: &mut SoundSystem) -> bool {
    let mut changed = false;
            // Master Controls
            ui.horizontal(|ui| {
                changed |= ui
                    .checkbox(&mut sound.settings.master_muted, "Silence everything")
                    .changed();
                ui.add_space(10.0);
                ui.label(egui::RichText::new("Volume").color(PARCHMENT));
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
            kit::heading(ui, "What you hear");
            ui.add_space(4.0);

            egui::Grid::new("audio_channels_grid")
                .num_columns(3)
                .spacing([10.0, 6.0])
                .show(ui, |ui| {
                    // 1. Ocean Ambience
                    changed |= ui
                        .checkbox(&mut sound.settings.ocean_enabled, "The sea")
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
                        .checkbox(&mut sound.settings.music_enabled, "Music and radio")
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
                            "Clicks and building",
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
                            "Coins at the market stalls",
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
                            "Milestones and raid horns",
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
                egui::RichText::new("The music")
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
                        if ui.button("◀ Last tune").clicked() {
                            sound.prev_track();
                        }
                        if ui.button("Next tune ▶").clicked() {
                            sound.next_track();
                        }
                        ui.label(
                            egui::RichText::new(format!(
                                "{} tunes",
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
    changed
}

pub(crate) fn clear_visual_caches(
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
    for (_, ent) in vis_map.rubble.drain() {
        commands.entity(ent).despawn();
    }
    for (_, (ent, _)) in vis_map.paused_badges.drain() {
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
    egui::Window::new("Our neighbours")
        .open(&mut open)
        .constrain_to(kit::desk(ctx))
        .frame(oak_frame())
        .default_pos(kit::desk(ctx).min + egui::vec2(4.0, 4.0))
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
            kit::note(
                ui,
                match total - discovered.len() {
                    0 => "We have met every people who shares these waters.".to_string(),
                    1 => "One more people lives somewhere on these waters.".to_string(),
                    n => format!("{} more peoples live somewhere on these waters.", n),
                },
            );
            ui.separator();
            if discovered.is_empty() {
                ui.label(
                    egui::RichText::new(
                        "No other settlement has been sighted yet. Train a ship at the Shipyard and send it to the edge of the chart.",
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
                        DiplomaticRelation::Vassal => egui::Color32::from_rgb(224, 168, 60),
                    };
                    let status_label = if c.defeated {
                        "Annexed"
                    } else if c.capitulated {
                        "Surrendered"
                    } else {
                        c.relation.label()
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
                                    egui::RichText::new(status_label)
                                        .strong()
                                        .color(rel_col),
                                );
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    if ui.small_button("Show me").clicked() {
                                        sound.play(SoundEffect::UiClick);
                                        rig.target_focus.x = c.hub_tile.0 as f32;
                                        rig.target_focus.z = c.hub_tile.1 as f32;
                                    }
                                });
                            });
                            let tier_name = game
                                .sim
                                .registry
                                .tiers
                                .get(&c.tier_id)
                                .map(|t| t.name.clone())
                                .unwrap_or_else(|| c.tier_id.clone());
                            ui.label(
                                egui::RichText::new(format!(
                                    "{} · \"{}\" · {} people, {} · {} towards us ({} of 100)",
                                    c.leader_name,
                                    c.motto,
                                    c.population,
                                    tier_name,
                                    c.attitude_label(),
                                    c.attitude
                                ))
                                .small()
                                .color(PARCHMENT_DIM),
                            );
                            ui.label(
                                egui::RichText::new(format!(
                                    "Sells {} 22% below the usual price. Pays 30% more for {}.",
                                    res_display_name(&game.sim.registry, &c.specialty_export),
                                    res_display_name(&game.sim.registry, &c.desired_import),
                                ))
                                .small()
                                .color(PARCHMENT),
                            );
                            if c.defeated {
                                ui.label(
                                    egui::RichText::new(
                                        "This island is yours now. Its town answers to your Marketplace and Contor.",
                                    )
                                    .small()
                                    .color(PARCHMENT_DIM),
                                );
                            } else if c.capitulated {
                                ui.label(
                                    egui::RichText::new(
                                        "Their Contor has fallen and they await your terms.",
                                    )
                                    .color(BRASS_BRIGHT),
                                );
                                ui.horizontal_wrapped(|ui| {
                                    let tribute = (60.0 + c.population as f32 * 0.2).min(200.0) as i32;
                                    if ui
                                        .button(format!("Demand tribute, {} gold a minute", tribute))
                                        .on_hover_text(
                                            "They keep their island as your vassal, pay tribute every minute and trade with you.",
                                        )
                                        .clicked()
                                    {
                                        sound.play(SoundEffect::CoinChime);
                                        if let Err(err) = game.sim.issue_command(
                                            SimCommand::DiplomacyResolveCapitulation {
                                                culture_id: c.id,
                                                annex: false,
                                            },
                                        ) {
                                            ui_state.status_banner = Some((err, 3.0));
                                        }
                                    }
                                    if ui
                                        .button(
                                            egui::RichText::new("Annex the Island")
                                                .color(egui::Color32::from_rgb(245, 115, 105)),
                                        )
                                        .on_hover_text(
                                            "Their buildings and treasury become yours and the culture is gone for good. Other cultures will think less of you.",
                                        )
                                        .clicked()
                                    {
                                        sound.play(SoundEffect::TierUpgrade);
                                        if let Err(err) = game.sim.issue_command(
                                            SimCommand::DiplomacyResolveCapitulation {
                                                culture_id: c.id,
                                                annex: true,
                                            },
                                        ) {
                                            ui_state.status_banner = Some((err, 3.0));
                                        }
                                    }
                                });
                            } else if c.relation == DiplomaticRelation::War {
                                let standing = game
                                    .sim
                                    .buildings
                                    .iter()
                                    .filter(|b| b.owner_culture_id == Some(c.id))
                                    .count();
                                let garrison = game
                                    .sim
                                    .units
                                    .iter()
                                    .filter(|u| {
                                        u.faction == UnitFaction::Culture(c.id)
                                            && !u.is_ship
                                            && !u.is_flying
                                    })
                                    .count();
                                ui.label(
                                    egui::RichText::new(format!(
                                        "At war: {} buildings standing, {} defenders. Select soldiers and right-click a building to attack it. Take their Contor to force a surrender.",
                                        standing, garrison
                                    ))
                                    .small()
                                    .color(egui::Color32::from_rgb(245, 150, 135)),
                                );
                            } else if matches!(c.relation, DiplomaticRelation::TradePact | DiplomaticRelation::Alliance) {
                                let fleet = game.sim.fleet_trade_multiplier();
                                let base = if c.relation == DiplomaticRelation::Alliance { 88.0 } else { 48.0 };
                                let note = if game.sim.pirates_lurking() {
                                    " Pirates off the point halve it until they are driven off.".to_string()
                                } else if fleet > 1.001 {
                                    format!(" Your East Indiamen raise it {:.1} times.", fleet)
                                } else {
                                    " East Indiamen in your fleet would raise it.".to_string()
                                };
                                ui.label(
                                    egui::RichText::new(format!(
                                        "Trade brings {} gold a minute.{}",
                                        (base * fleet).round() as i32,
                                        note
                                    ))
                                    .small()
                                    .color(BRASS_BRIGHT),
                                );
                            } else if c.relation == DiplomaticRelation::Vassal {
                                ui.label(
                                    egui::RichText::new(format!(
                                        "They pay {} gold in tribute every minute.",
                                        c.tribute_per_min as i32
                                    ))
                                    .small()
                                    .color(BRASS_BRIGHT),
                                );
                            }
                            ui.horizontal_wrapped(|ui| {
                                if c.defeated || c.capitulated {
                                    return;
                                }
                                if ui.button("Send a gift, 100 gold").on_hover_text("They will think better of us.").clicked() {
                                    sound.play(SoundEffect::UiClick);
                                    if let Err(err) = game.sim.issue_command(SimCommand::DiplomacyOfferGift {
                                        culture_id: c.id,
                                        gold: 100,
                                    }) {
                                        ui_state.status_banner = Some((err, 3.0));
                                    }
                                }
                                if c.relation == DiplomaticRelation::Neutral
                                    && ui.button("Sign a trade pact").clicked()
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
                                    && ui.button("Form an alliance").clicked()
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
                                    DiplomaticRelation::TradePact
                                        | DiplomaticRelation::Alliance
                                        | DiplomaticRelation::Vassal
                                ) {
                                    if ui
                                        .button(format!("Buy 5 {}", res_display_name(&game.sim.registry, &c.specialty_export)))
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
                                        .button(format!("Sell 5 {}", res_display_name(&game.sim.registry, &c.desired_import)))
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
                                    let reparations = (120 + c.war_damage_taken / 8).min(3000);
                                    if ui
                                        .button(format!("Negotiate Peace ({}g)", reparations))
                                        .on_hover_text(
                                            "Reparations grow with the damage your soldiers have done.",
                                        )
                                        .clicked()
                                    {
                                        sound.play(SoundEffect::UiClick);
                                        if let Err(err) = game.sim.issue_command(SimCommand::DiplomacySetRelation {
                                            culture_id: c.id,
                                            relation: DiplomaticRelation::Neutral,
                                        }) {
                                            ui_state.status_banner = Some((err, 3.0));
                                        }
                                    }
                                } else if ui
                                    .button(egui::RichText::new("Declare war").color(egui::Color32::from_rgb(245, 115, 105)))
                                    .on_hover_text(
                                        "Trade and tribute stop. Your soldiers may attack their buildings, their towers fire on you and they muster defenders. Taking their Contor forces a surrender. Other cultures lose trust in you.",
                                    )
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


fn refresh_saves_cache(ui_state: &mut UiState, autosave: &mut AutosaveState, force: bool) {
    let rev = autosave.effective_revision();
    if force || !ui_state.saves_cache_loaded || ui_state.saves_cache_revision != rev {
        ui_state.saves_cache = list_saves();
        ui_state.saves_cache_revision = rev;
        ui_state.saves_cache_loaded = true;
    }
    if !autosave.backfill_started {
        autosave.backfill_started = true;
        spawn_backfill(&ui_state.saves_cache, autosave.disk_revision.clone());
    }
}

/// The name the next save goes under: the last one used, or one made from the realm's own.
fn current_save_name(sim: &Simulation, ui_state: &UiState) -> String {
    ui_state
        .active_save_name
        .clone()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| suggest_save_name(sim, &ui_state.saves_cache))
}

fn save_under_current_name(sim: &Simulation, ui_state: &mut UiState, autosave: &mut AutosaveState) {
    let name = current_save_name(sim, ui_state);
    save_named_world(&name, sim, ui_state, autosave);
}

fn save_named_world(raw_name: &str, sim: &Simulation, ui_state: &mut UiState, autosave: &mut AutosaveState) {
    let (dest, display_name, stem) = match resolve_named_save(raw_name) {
        Ok(found) => found,
        Err(err) => {
            ui_state.status_banner = Some((err, 4.0));
            return;
        }
    };
    let meta = spawn_player_save(sim, dest.clone(), display_name.clone(), autosave.disk_revision.clone());
    autosave.saved_at_sim_time = sim.sim_time;
    ui_state.active_save_name = Some(display_name.clone());
    ui_state.save_name_input = display_name.clone();
    // Show it in the list at once, while it is still being written.
    let entry = SaveEntry {
        path: dest,
        stem,
        display_name: display_name.clone(),
        is_autosave: false,
        is_legacy: false,
        modified_unix_secs: meta.saved_unix_secs,
        meta: Some(meta),
    };
    ui_state.saves_cache.retain(|e| e.path != entry.path);
    ui_state.saves_cache.insert(0, entry);
    ui_state.saves_cache_loaded = true;
    autosave.saves_revision = autosave.saves_revision.wrapping_add(1);
    ui_state.saves_cache_revision = autosave.effective_revision();
    ui_state.status_banner = Some((format!("Saved as \"{}\".", display_name), 3.5));
}

/// Autosaves the realm on screen before another takes its place, so nothing is lost by loading.
/// `spare` is the file being loaded, which must not be written over.
fn set_realm_aside(game: &GameSim, ui_state: &UiState, autosave: &mut AutosaveState, spare: Option<std::path::PathBuf>) {
    let moved_on = (game.sim.sim_time - autosave.saved_at_sim_time).abs() > 1.0;
    if ui_state.realm_in_play && autosave.enabled && !ui_state.ui_settings.autosave_off && moved_on {
        spawn_autosave(&game.sim, spare, autosave.disk_revision.clone());
    }
}

/// Settles the interface on a realm that has just been loaded or founded.
fn realm_on_screen(game: &GameSim, ui_state: &mut UiState, autosave: &mut AutosaveState) {
    ui_state.realm_in_play = true;
    ui_state.rubble.clear();
    ui_state.new_ages.clear();
    ui_state.letter_set_aside = None;
    ui_state.selected_building_id = None;
    ui_state.selected_actor_id = None;
    ui_state.selected_unit_ids.clear();
    ui_state.tool = ToolMode::Select;
    ui_state.show_game_menu = false;
    ui_state.show_saves_modal = false;
    ui_state.rename_target_path = None;
    ui_state.delete_confirm_path = None;
    autosave.saved_at_sim_time = game.sim.sim_time;
    autosave.timer = crate::autosave::AUTOSAVE_INTERVAL_SECS;
}

/// Renames or deletes a save from either list.
fn edit_save(edit: SaveAction, ui_state: &mut UiState, autosave: &mut AutosaveState, sound: &SoundSystem) {
    let done = match &edit {
        SaveAction::Load(_) => return,
        SaveAction::Rename(path, name) => rename_save(path, name).map(|(_, display)| {
            let was_active = ui_state
                .saves_cache
                .iter()
                .any(|e| e.path == *path && Some(&e.display_name) == ui_state.active_save_name.as_ref());
            if was_active {
                ui_state.active_save_name = Some(display.clone());
                ui_state.save_name_input = display.clone();
            }
            ui_state.rename_target_path = None;
            ui_state.rename_draft.clear();
            format!("Kept as \"{}\".", display)
        }),
        SaveAction::Delete(path) => delete_save(path).map(|()| {
            ui_state.delete_confirm_path = None;
            "The save is deleted.".to_string()
        }),
    };
    match done {
        Ok(text) => {
            sound.play(SoundEffect::UiClick);
            refresh_saves_cache(ui_state, autosave, true);
            ui_state.status_banner = Some((text, 3.0));
        }
        Err(err) => ui_state.status_banner = Some((err, 4.5)),
    }
}

#[allow(clippy::too_many_arguments)]
fn load_save_entry(
    entry: &SaveEntry,
    commands: &mut Commands,
    game: &mut GameSim,
    ui_state: &mut UiState,
    rig: &mut CameraRig,
    world_cache: &mut WorldVisualCache,
    vis_map: &mut EntityVisualMap,
    autosave: &mut AutosaveState,
) -> bool {
    let json = match std::fs::read_to_string(&entry.path) {
        Ok(s) => s,
        Err(_) => {
            ui_state.status_banner = Some((
                "Save file is still writing or unavailable — try again in a moment.".into(),
                4.0,
            ));
            return false;
        }
    };
    match Simulation::load_json(&json) {
        Ok(mut loaded) => {
            // Saves embed the content definitions they were created with. Rebind them to the
            // installed packs so older saves show current names, descriptions and balance.
            let rebind_note = match loaded.rebind_registry(&game.packs_dir) {
                Ok(()) => {
                    game.enabled_pack_ids = loaded.registry.enabled_pack_ids.clone();
                    String::new()
                }
                Err(err) => {
                    warn!("Keeping the save's embedded content definitions: {err}");
                    " — using the content stored in the save".to_string()
                }
            };
            let map_changed = loaded.map.width != game.sim.map.width
                || loaded.map.height != game.sim.map.height
                || loaded.seed != game.sim.seed;
            let (hx, hy) = loaded.map.starter_hub_tile;
            let size_label = map_size_short_name(loaded.map.width, loaded.map.height);
            if loaded.realm_name.trim().is_empty() {
                // Saves from before realms had names take the one the player gave the save.
                loaded.realm_name = name_for_realm(&ui_state.saves_cache, realm_key(&loaded)).unwrap_or_default();
            }
            set_realm_aside(game, ui_state, autosave, Some(entry.path.clone()));
            game.sim = loaded;
            clear_visual_caches(commands, world_cache, vis_map);
            realm_on_screen(game, ui_state, autosave);
            if map_changed {
                rig.focus = Vec3::new(hx as f32 + 2.5, 0.0, hy as f32 - 2.5);
                rig.target_focus = rig.focus;
            }
            if !entry.is_autosave && !entry.is_legacy {
                ui_state.active_save_name = Some(entry.display_name.clone());
                ui_state.save_name_input = entry.display_name.clone();
            } else {
                ui_state.active_save_name = None;
                ui_state.save_name_input = suggest_save_name(&game.sim, &ui_state.saves_cache);
            }
            ui_state.status_banner = Some((
                format!("Loaded \"{}\" ({}){}", entry.display_name, size_label, rebind_note),
                4.5,
            ));
            true
        }
        Err(err) => {
            ui_state.status_banner = Some((format!("Could not load save: {}", err), 5.0));
            false
        }
    }
}

/// Makes a new world and puts it on screen, under the given charter.
#[allow(clippy::too_many_arguments)]
fn found_new_realm(
    commands: &mut Commands,
    game: &mut GameSim,
    ui_state: &mut UiState,
    rig: &mut CameraRig,
    world_cache: &mut WorldVisualCache,
    vis_map: &mut EntityVisualMap,
    autosave: &mut AutosaveState,
    size: MapSizePreset,
    seed: u64,
    peaceful: bool,
    charter: CharterKind,
) -> bool {
    let (mw, mh) = size.dimensions();
    let mut new_sim = match Simulation::new_with_size(
        game.packs_dir.clone(),
        Some(&game.enabled_pack_ids),
        seed,
        peaceful,
        mw,
        mh,
    ) {
        Ok(sim) => sim,
        Err(err) => {
            ui_state.status_banner = Some((format!("Could not make the isles: {}", err), 5.0));
            return false;
        }
    };
    let kind = if new_sim.charter_available(charter) { charter } else { CharterKind::Free };
    new_sim.take_charter(kind);
    new_sim.realm_name = match ui_state.new_realm_name.trim() {
        "" => crate::title::name_for_seed(seed),
        name => name.to_string(),
    };
    let (hx, hy) = new_sim.map.starter_hub_tile;
    set_realm_aside(game, ui_state, autosave, None);
    game.sim = new_sim;
    clear_visual_caches(commands, world_cache, vis_map);
    realm_on_screen(game, ui_state, autosave);
    // Nothing of a new realm has been saved yet.
    autosave.saved_at_sim_time = -10.0;
    rig.focus = Vec3::new(hx as f32 + 2.5, 0.0, hy as f32 - 2.5);
    rig.target_focus = rig.focus;
    ui_state.active_save_name = None;
    refresh_saves_cache(ui_state, autosave, true);
    ui_state.save_name_input = suggest_save_name(&game.sim, &ui_state.saves_cache);
    let terms = if kind == CharterKind::Free {
        "a free charter".to_string()
    } else {
        format!("the charter \"{}\"", kind.title())
    };
    ui_state.status_banner = Some((format!("{} is founded under {}.", game.sim.realm_name, terms), 6.0));
    true
}

/// Save and Load, over the game: a line for saving this realm, then every save there is.
#[allow(clippy::too_many_arguments)]
fn draw_saves_menu(
    ctx: &egui::Context,
    commands: &mut Commands,
    game: &mut GameSim,
    ui_state: &mut UiState,
    rig: &mut CameraRig,
    world_cache: &mut WorldVisualCache,
    vis_map: &mut EntityVisualMap,
    autosave: &mut AutosaveState,
    sound: &SoundSystem,
) {
    if !ui_state.show_saves_modal {
        return;
    }
    refresh_saves_cache(ui_state, autosave, false);
    const W: f32 = 680.0;
    let mut action = None;
    let mut do_save = false;
    let max_h = (ctx.content_rect().height() - 300.0).max(180.0);
    let open = kit::menu(ctx, "saves_menu", "Save and Load", W, |ui| {
        let resolved = resolve_named_save(&ui_state.save_name_input);
        let taken = resolved.as_ref().ok().and_then(|(p, _, _)| ui_state.saves_cache.iter().find(|e| e.path == *p)).cloned();
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("Save this realm as").color(PARCHMENT));
            let edit = ui.add(
                egui::TextEdit::singleline(&mut ui_state.save_name_input)
                    .hint_text("A name for this save")
                    .char_limit(60)
                    .desired_width(320.0),
            );
            let label = if taken.is_some() { "Save over it" } else { "Save" };
            let pressed = ui
                .add_enabled(resolved.is_ok(), egui::Button::new(egui::RichText::new(label).color(BRASS_BRIGHT)))
                .clicked();
            let enter = edit.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            do_save = resolved.is_ok() && (pressed || enter);
        });
        let other_realm = taken.as_ref().is_some_and(|e| e.realm_key().is_some_and(|k| k != realm_key(&game.sim)));
        match (&resolved, &taken) {
            (Err(err), _) => {
                ui.label(egui::RichText::new(err).size(12.5).color(kit::BAD));
            }
            (_, Some(_)) if other_realm => {
                ui.label(
                    egui::RichText::new("That name belongs to a save of another realm, which this would replace.")
                        .size(12.5)
                        .color(kit::WARN),
                );
            }
            (_, Some(e)) => kit::note(
                ui,
                format!("Replaces your save from {}.", crate::autosave::format_relative_age(e.modified_unix_secs)),
            ),
            _ => kit::note(ui, "A new save. Your others stay as they are."),
        }
        ui.separator();
        if ui_state.saves_cache.is_empty() {
            kit::note(ui, "Nothing is saved yet.");
        } else {
            let playing = (realm_key(&game.sim), game.sim.realm_name.trim().to_string());
            action = saves_ui::draw_shelves(ui, ui_state, Some(playing), W, max_h);
            ui.add_space(2.0);
            saves_ui::legend(ui);
        }
    });
    if do_save {
        sound.play(SoundEffect::UiClick);
        let name = ui_state.save_name_input.clone();
        save_named_world(&name, &game.sim, ui_state, autosave);
    }
    match action {
        Some(SaveAction::Load(entry)) => {
            sound.play(SoundEffect::UiClick);
            load_save_entry(&entry, commands, game, ui_state, rig, world_cache, vis_map, autosave);
            return;
        }
        Some(edit) => edit_save(edit, ui_state, autosave, sound),
        None => {}
    }
    if !open {
        ui_state.show_saves_modal = false;
        ui_state.rename_target_path = None;
        ui_state.delete_confirm_path = None;
    }
}

/// Keys for the clock and the panels: P and 1 to 3, then G, T and C.
fn panel_keys(ctx: &egui::Context, sim: &mut Simulation) -> Option<BarAction> {
    ctx.input(|i| {
        if i.modifiers.any() {
            return None;
        }
        if i.key_pressed(egui::Key::P) {
            sim.paused = !sim.paused;
        }
        for (key, speed) in [(egui::Key::Num1, 1.0), (egui::Key::Num2, 2.0), (egui::Key::Num3, 4.0)] {
            if i.key_pressed(key) {
                sim.paused = false;
                sim.speed_multiplier = speed;
            }
        }
        [
            (egui::Key::G, BarAction::Stores),
            (egui::Key::T, BarAction::Trade),
            (egui::Key::C, BarAction::Chronicle),
        ]
        .into_iter()
        .find(|(key, _)| i.key_pressed(*key))
        .map(|(_, what)| what)
    })
}

/// A small clickable alert under the top bar (a fire, a fever). Returns whether it was clicked
/// and where its bottom edge is, so the next alert can sit beneath it.
fn town_alert(
    ctx: &egui::Context,
    id: &str,
    y: f32,
    icon: Option<egui::TextureId>,
    text: &str,
    color: egui::Color32,
    tip: &str,
) -> (bool, f32) {
    let mut go = false;
    let resp = egui::Area::new(egui::Id::new(id))
        .fixed_pos(egui::pos2(12.0, y))
        .order(egui::Order::Foreground)
        .show(ctx, |ui| {
            oak_frame().inner_margin(egui::Margin::symmetric(10, 5)).show(ui, |ui| {
                ui.horizontal(|ui| {
                    if let Some(tex) = icon {
                        go |= ui
                            .add(egui::Image::new((tex, egui::vec2(22.0, 22.0))).sense(egui::Sense::click()))
                            .on_hover_text(tip)
                            .clicked();
                    }
                    go |= ui
                        .add(
                            egui::Label::new(egui::RichText::new(text).size(13.5).strong().color(color))
                                .sense(egui::Sense::click()),
                        )
                        .on_hover_text(tip)
                        .clicked();
                });
            });
        });
    (go, resp.response.rect.bottom())
}
