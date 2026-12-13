use crate::sound::{SoundEffect, SoundSystem};
use crate::state::{CameraRig, GameSim, ToolMode, UiState};
use bevy::input::mouse::MouseWheel;
use bevy::prelude::*;
use sim_core::{SimCommand, TerrainKind, UnitFaction};

pub fn update_camera_and_cursor(
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut wheel: MessageReader<MouseWheel>,
    time: Res<Time>,
    windows: Query<&Window>,
    mut rig: ResMut<CameraRig>,
    mut cam_q: Query<(&mut Transform, &Camera, &GlobalTransform), With<Camera3d>>,
    mut ui: ResMut<UiState>,
    game: Res<GameSim>,
) {
    let dt = time.delta_secs();
    let Ok((mut cam_tf, camera, cam_gt)) = cam_q.single_mut() else {
        return;
    };

    let forward = Vec3::new(-rig.yaw.sin(), 0.0, -rig.yaw.cos()).normalize();
    let right = Vec3::new(rig.yaw.cos(), 0.0, -rig.yaw.sin()).normalize();
    let pan_speed = rig.target_distance * 0.95 * dt;

    if !ui.keyboard_captured_by_ui {
        if keys.pressed(KeyCode::KeyW) || keys.pressed(KeyCode::ArrowUp) {
            rig.target_focus += forward * pan_speed;
        }
        if keys.pressed(KeyCode::KeyS) || keys.pressed(KeyCode::ArrowDown) {
            rig.target_focus -= forward * pan_speed;
        }
        if keys.pressed(KeyCode::KeyA) || keys.pressed(KeyCode::ArrowLeft) {
            rig.target_focus -= right * pan_speed;
        }
        if keys.pressed(KeyCode::KeyD) || keys.pressed(KeyCode::ArrowRight) {
            rig.target_focus += right * pan_speed;
        }
        if keys.pressed(KeyCode::KeyQ) {
            rig.target_yaw -= 1.45 * dt;
        }
        if keys.pressed(KeyCode::KeyE) {
            rig.target_yaw += 1.45 * dt;
        }
        if keys.pressed(KeyCode::KeyR) {
            rig.target_pitch = (rig.target_pitch + 0.75 * dt).clamp(0.36, 1.25);
        }
        if keys.pressed(KeyCode::KeyF) {
            rig.target_pitch = (rig.target_pitch - 0.75 * dt).clamp(0.36, 1.25);
        }
    }

    let Ok(win) = windows.single() else {
        return;
    };
    let cursor = win.cursor_position();

    // Middle-mouse drag OR Space + Left-drag to pan smoothly
    let space_pan =
        !ui.keyboard_captured_by_ui && keys.pressed(KeyCode::Space) && mouse.pressed(MouseButton::Left);
    if space_pan && !ui.pointer_over_ui {
        ui.space_pan_active = true;
    }
    let drag_pan = mouse.pressed(MouseButton::Middle) || space_pan;
    if drag_pan && !ui.pointer_over_ui {
        if let (Some(prev), Some(cur)) = (rig.last_cursor, cursor) {
            let delta = cur - prev;
            let scale = rig.target_distance * 0.0022;
            rig.target_focus -= right * delta.x * scale;
            rig.target_focus += forward * delta.y * scale;
        }
    }
    rig.last_cursor = cursor;

    if !ui.pointer_over_ui {
        for ev in wheel.read() {
            rig.target_distance = (rig.target_distance - ev.y * 2.6).clamp(7.5, 135.0);
        }
    } else {
        wheel.clear();
    }

    rig.target_focus.x = rig.target_focus.x.clamp(2.0, game.sim.map.width as f32 - 2.0);
    rig.target_focus.z = rig.target_focus.z.clamp(2.0, game.sim.map.height as f32 - 2.0);

    // Smooth camera damping
    let smooth = (dt * 11.0).min(1.0);
    rig.focus = rig.focus.lerp(rig.target_focus, smooth);
    rig.yaw += (rig.target_yaw - rig.yaw) * smooth;
    rig.pitch += (rig.target_pitch - rig.pitch) * smooth;
    rig.distance += (rig.target_distance - rig.distance) * smooth;

    let offset = Vec3::new(
        rig.yaw.sin() * rig.pitch.cos(),
        rig.pitch.sin(),
        rig.yaw.cos() * rig.pitch.cos(),
    ) * rig.distance;
    cam_tf.translation = rig.focus + offset;
    cam_tf.look_at(rig.focus, Vec3::Y);

    // Raycast cursor onto ground plane
    ui.hovered_tile = None;
    let Some(cursor_pos) = cursor else {
        return;
    };
    if let Ok(ray) = camera.viewport_to_world(cam_gt, cursor_pos) {
        if ray.direction.y.abs() > 0.001 {
            let t = (0.25 - ray.origin.y) / ray.direction.y;
            if t > 0.0 {
                let hit = ray.origin + ray.direction * t;
                let tx = hit.x.floor() as i32;
                let ty = hit.z.floor() as i32;
                if game.sim.map.in_bounds(tx, ty) {
                    ui.hovered_tile = Some((tx as u16, ty as u16));
                }
            }
        }
    }

    if keys.just_pressed(KeyCode::Escape) {
        if ui.rename_target_path.is_some() {
            ui.rename_target_path = None;
            ui.rename_draft.clear();
        } else if ui.delete_confirm_path.is_some() {
            ui.delete_confirm_path = None;
        } else if ui.show_saves_modal {
            ui.show_saves_modal = false;
        } else if ui.tool != ToolMode::Select {
            ui.tool = ToolMode::Select;
            ui.drag_select_start = None;
            ui.drag_select_current = None;
        } else if !ui.keyboard_captured_by_ui {
            ui.show_game_menu = !ui.show_game_menu;
        }
    }
    if !ui.keyboard_captured_by_ui
        && keys.just_pressed(KeyCode::KeyX)
        && !ui.show_game_menu
        && !ui.show_saves_modal
    {
        ui.tool = ToolMode::Demolish;
    }
}

pub fn handle_world_clicks(
    mouse: Res<ButtonInput<MouseButton>>,
    keys: Res<ButtonInput<KeyCode>>,
    windows: Query<&Window>,
    cam_q: Query<(&Camera, &GlobalTransform), With<Camera3d>>,
    mut game: ResMut<GameSim>,
    mut ui: ResMut<UiState>,
    sound: Res<SoundSystem>,
) {
    if ui.pointer_over_ui {
        return;
    }

    if keys.pressed(KeyCode::Space) || ui.space_pan_active {
        ui.drag_select_start = None;
        ui.drag_select_current = None;
        if !mouse.pressed(MouseButton::Left) && !mouse.just_released(MouseButton::Left) {
            ui.space_pan_active = false;
        }
        return;
    }

    let Ok(win) = windows.single() else {
        return;
    };
    let cursor = win.cursor_position();

    if mouse.just_pressed(MouseButton::Right) {
        if ui.tool != ToolMode::Select {
            ui.tool = ToolMode::Select;
            return;
        }
        if !ui.selected_unit_ids.is_empty() {
            if let Some((tx, ty)) = ui.hovered_tile {
                let wx = tx as f32 + 0.5;
                let wy = ty as f32 + 0.5;
                let unit_ids: Vec<u32> = ui.selected_unit_ids.iter().copied().collect();

                let war_cultures: std::collections::HashSet<u32> = game
                    .sim
                    .cultures
                    .iter()
                    .filter(|c| c.relation == sim_core::DiplomaticRelation::War)
                    .map(|c| c.id)
                    .collect();
                let target_enemy = game
                    .sim
                    .units
                    .iter()
                    .find(|u| {
                        let is_enemy = match u.faction {
                            UnitFaction::Raider => true,
                            UnitFaction::Culture(cid) => war_cultures.contains(&cid),
                            UnitFaction::Player => false,
                        };
                        is_enemy && ((u.x - wx).powi(2) + (u.y - wy).powi(2)) < 1.3
                    })
                    .map(|u| u.id);

                if let Some(tid) = target_enemy {
                    let _ = game.sim.issue_command(SimCommand::CommandUnitsAttack {
                        unit_ids,
                        target_unit_id: tid,
                    });
                    sound.play(SoundEffect::UiClick);
                    return;
                }

                // Right-click a friendly Troop Transport with land units selected -> Board!
                let target_transport = game
                    .sim
                    .units
                    .iter()
                    .find(|u| {
                        u.faction == UnitFaction::Player
                            && u.transport_capacity > 0
                            && ((u.x - wx).powi(2) + (u.y - wy).powi(2)) < 1.5
                    })
                    .map(|u| u.id);
                let has_land_unit = unit_ids.iter().any(|id| {
                    game.sim
                        .units
                        .iter()
                        .any(|u| u.id == *id && !u.is_ship && !u.is_flying)
                });
                if let (Some(ship_id), true) = (target_transport, has_land_unit) {
                    if let Err(err) = game.sim.issue_command(SimCommand::CommandUnitsBoard {
                        unit_ids,
                        ship_id,
                    }) {
                        ui.status_banner = Some((err, 3.0));
                    }
                    sound.play(SoundEffect::UiClick);
                    return;
                }

                let tile = game.sim.map.get(tx, ty);
                // Right-click water with Fishing Boat(s) -> Fish offshore!
                let has_fisher_boat = unit_ids.iter().any(|id| {
                    game.sim
                        .units
                        .iter()
                        .any(|u| u.id == *id && u.profession_id == "fishing_boat")
                });
                if tile.terrain.is_water() && has_fisher_boat {
                    let _ = game.sim.issue_command(SimCommand::CommandShipFish {
                        ship_ids: unit_ids,
                        x: wx,
                        y: wy,
                    });
                    sound.play(SoundEffect::UiClick);
                    return;
                }

                // Right-click walkable land with loaded Troop Transport -> Disembark troops!
                if tile.terrain.is_walkable_land() {
                    if let Some(ship_id) = unit_ids.iter().copied().find(|id| {
                        game.sim.units.iter().any(|u| {
                            u.id == *id
                                && u.transport_capacity > 0
                                && !u.embarked_units.is_empty()
                        })
                    }) {
                        if let Err(err) = game.sim.issue_command(SimCommand::CommandShipDisembark {
                            ship_id,
                            land_x: tx,
                            land_y: ty,
                        }) {
                            ui.status_banner = Some((err, 3.0));
                        }
                        sound.play(SoundEffect::UiClick);
                        return;
                    }
                }

                let is_gatherable = matches!(
                    tile.terrain,
                    TerrainKind::Forest
                        | TerrainKind::StoneDeposit
                        | TerrainKind::IronDeposit
                        | TerrainKind::SaltDeposit
                );
                let has_villager = unit_ids.iter().any(|id| {
                    game.sim
                        .units
                        .iter()
                        .any(|u| u.id == *id && u.profession_id == "villager")
                });
                if is_gatherable && has_villager {
                    let _ = game.sim.issue_command(SimCommand::CommandUnitsGather {
                        unit_ids,
                        tile_x: tx,
                        tile_y: ty,
                    });
                    sound.play(SoundEffect::UiClick);
                    return;
                }

                let _ = game.sim.issue_command(SimCommand::CommandUnitsMove {
                    unit_ids,
                    x: wx,
                    y: wy,
                });
                sound.play(SoundEffect::UiClick);
            }
        } else if let (Some(bid), Some((tx, ty))) = (ui.selected_building_id, ui.hovered_tile) {
            // AoE2-style shortcut: right-click anywhere while a training building is selected to set its Meeting Point
            let can_train = game
                .sim
                .buildings
                .iter()
                .find(|b| b.id == bid && b.owner_culture_id.is_none())
                .and_then(|b| game.sim.registry.buildings.get(&b.def_id))
                .map(|def| !def.trainable_units.is_empty())
                .unwrap_or(false);
            if can_train {
                let wx = tx as f32 + 0.5;
                let wy = ty as f32 + 0.5;
                match game.sim.issue_command(SimCommand::SetBuildingRallyPoint {
                    building_id: bid,
                    x: wx,
                    y: wy,
                }) {
                    Ok(()) => sound.play(SoundEffect::UiClick),
                    Err(msg) => ui.status_banner = Some((msg, 3.0)),
                }
            }
        }
        return;
    }

    match ui.tool.clone() {
        ToolMode::Build(def_id) => {
            let paint_road = def_id == "road" && mouse.pressed(MouseButton::Left);
            if mouse.just_pressed(MouseButton::Left) || paint_road {
                if let Some((tx, ty)) = ui.hovered_tile {
                    match game.sim.issue_command(SimCommand::PlaceBuilding {
                        def_id: def_id.clone(),
                        tile_x: tx,
                        tile_y: ty,
                    }) {
                        Ok(()) => {
                            if def_id != "road" || mouse.just_pressed(MouseButton::Left) {
                                sound.play(SoundEffect::BuildPlace);
                            }
                            if !keys.pressed(KeyCode::ShiftLeft)
                                && def_id != "road"
                                && def_id != "pioneer_house"
                            {
                                ui.tool = ToolMode::Select;
                            }
                        }
                        Err(msg) => {
                            if mouse.just_pressed(MouseButton::Left) {
                                ui.status_banner = Some((msg, 3.0));
                            }
                        }
                    }
                }
            }
        }
        ToolMode::SetRallyPoint(bid) => {
            if mouse.just_pressed(MouseButton::Left) {
                if let Some((tx, ty)) = ui.hovered_tile {
                    let wx = tx as f32 + 0.5;
                    let wy = ty as f32 + 0.5;
                    match game.sim.issue_command(SimCommand::SetBuildingRallyPoint {
                        building_id: bid,
                        x: wx,
                        y: wy,
                    }) {
                        Ok(()) => {
                            sound.play(SoundEffect::UiClick);
                            ui.tool = ToolMode::Select;
                        }
                        Err(msg) => ui.status_banner = Some((msg, 3.0)),
                    }
                }
            }
        }
        ToolMode::Demolish => {
            if mouse.just_pressed(MouseButton::Left) {
                if let Some((tx, ty)) = ui.hovered_tile {
                    match game.sim.issue_command(SimCommand::DemolishBuilding {
                        tile_x: tx,
                        tile_y: ty,
                    }) {
                        Ok(()) => sound.play(SoundEffect::Demolish),
                        Err(msg) => ui.status_banner = Some((msg, 3.0)),
                    }
                }
            }
        }
        ToolMode::Select => {
            if mouse.just_pressed(MouseButton::Left) {
                ui.drag_select_start = cursor;
                ui.drag_select_current = cursor;
            }
            if mouse.pressed(MouseButton::Left) {
                ui.drag_select_current = cursor;
            }
            if mouse.just_released(MouseButton::Left) {
                let start = ui.drag_select_start.take();
                let end = ui.drag_select_current.take();
                let is_box = match (start, end) {
                    (Some(a), Some(b)) => a.distance(b) > 12.0,
                    _ => false,
                };

                if is_box {
                    if let (Some(a), Some(b), Ok((camera, cam_gt))) = (start, end, cam_q.single()) {
                        let min_x = a.x.min(b.x);
                        let max_x = a.x.max(b.x);
                        let min_y = a.y.min(b.y);
                        let max_y = a.y.max(b.y);

                        ui.selected_unit_ids.clear();
                        ui.selected_building_id = None;
                        ui.selected_actor_id = None;
                        for u in &game.sim.units {
                            if u.faction != UnitFaction::Player {
                                continue;
                            }
                            if let Ok(vp) =
                                camera.world_to_viewport(cam_gt, Vec3::new(u.x, 0.35, u.y))
                            {
                                if vp.x >= min_x
                                    && vp.x <= max_x
                                    && vp.y >= min_y
                                    && vp.y <= max_y
                                {
                                    ui.selected_unit_ids.insert(u.id);
                                }
                            }
                        }
                    }
                } else if let Some((tx, ty)) = ui.hovered_tile {
                    let wx = tx as f32 + 0.5;
                    let wy = ty as f32 + 0.5;
                    let clicked_unit = game
                        .sim
                        .units
                        .iter()
                        .find(|u| {
                            u.faction == UnitFaction::Player
                                && ((u.x - wx).powi(2) + (u.y - wy).powi(2)) < 0.9
                        })
                        .map(|u| u.id);

                    if let Some(uid) = clicked_unit {
                        if !keys.pressed(KeyCode::ShiftLeft) {
                            ui.selected_unit_ids.clear();
                        }
                        ui.selected_unit_ids.insert(uid);
                        ui.selected_building_id = None;
                        ui.selected_actor_id = None;
                        sound.play(SoundEffect::UiClick);
                    } else if let Some(aid) = game
                        .sim
                        .actors
                        .iter()
                        .filter(|a| a.profile.is_some())
                        .find(|a| ((a.x - wx).powi(2) + (a.y - wy).powi(2)) < 0.72)
                        .map(|a| a.id)
                    {
                        ui.selected_unit_ids.clear();
                        ui.selected_building_id = None;
                        ui.selected_actor_id = Some(aid);
                        sound.play(SoundEffect::UiClick);
                    } else if let Some(bid) = game.sim.map.get(tx, ty).building_id {
                        ui.selected_unit_ids.clear();
                        ui.selected_actor_id = None;
                        ui.selected_building_id = Some(bid);
                        sound.play(SoundEffect::UiClick);
                    } else {
                        ui.selected_unit_ids.clear();
                        ui.selected_actor_id = None;
                        ui.selected_building_id = None;
                    }
                }
            }
        }
    }
}
