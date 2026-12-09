use crate::autosave::{AutosaveState, latest_save_path, manual_save_path, spawn_background_save};
use crate::entity_render::EntityVisualMap;
use crate::sound::SoundSystem;
use crate::state::{CameraRig, GameSim, ToolMode, UiState};
use crate::ui_art::{BRASS, BRASS_BRIGHT, OAK_CARD, OAK_PANEL, PARCHMENT, PARCHMENT_DIM, UiIconBank, apply_anno_theme, oak_frame};
use crate::updater::{
    APP_VERSION, BUILD_GIT_SHORT, UpdaterHandle, current_appimage_path, synced_packs_override_dir,
};
use crate::world_render::WorldVisualCache;
use bevy::app::AppExit;
use bevy::prelude::*;
use bevy_egui::{EguiContexts, egui};
use sim_core::{BuildingCategory, PlacementResult, SimCommand, Simulation, TerrainKind, UnitFaction};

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
                        ui.separator();

                        // Illustrated Stockpile Badges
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
                        ];
                        for (id, label) in quick_res {
                            if let Some(res_def) = game.sim.registry.resources.get(id) {
                                let amt = *game.sim.stockpile.get(id).unwrap_or(&0);
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 3.0;
                                    if let Some(tex) = icons.resources.get(id) {
                                        ui.image((tex.id(), egui::vec2(20.0, 20.0)));
                                    }
                                    ui.label(
                                        egui::RichText::new(format!("{}", amt))
                                            .size(14.0)
                                            .strong()
                                            .color(PARCHMENT),
                                    );
                                })
                                .response
                                .on_hover_text(format!("{}: {} ({})", res_def.name, amt, label));
                            }
                        }
                        if ui.button("All Goods").clicked() {
                            ui_state.show_full_stockpile = !ui_state.show_full_stockpile;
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

                        let snd_lbl = if sound.enabled { "SFX:On" } else { "SFX:Off" };
                        if ui.button(snd_lbl).clicked() {
                            sound.enabled = !sound.enabled;
                            sound.sync_toggles();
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
        egui::Area::new(egui::Id::new("status_banner"))
            .anchor(egui::Align2::CENTER_TOP, [0.0, 50.0])
            .show(ctx, |ui| {
                oak_frame()
                    .inner_margin(egui::Margin::symmetric(16, 7))
                    .show(ui, |ui| {
                        ui.label(egui::RichText::new(msg).size(14.0).color(BRASS_BRIGHT));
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
            egui::Area::new(egui::Id::new("place_hint"))
                .anchor(egui::Align2::CENTER_BOTTOM, [0.0, -310.0])
                .show(ctx, |ui| {
                    egui::Frame::new()
                        .fill(egui::Color32::from_rgba_unmultiplied(115, 28, 22, 232))
                        .stroke(egui::Stroke::new(1.2, egui::Color32::from_rgb(230, 120, 100)))
                        .corner_radius(4.0)
                        .inner_margin(egui::Margin::symmetric(12, 5))
                        .show(ui, |ui| {
                            ui.label(egui::RichText::new(err).strong().color(egui::Color32::WHITE));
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
                // Clickable Minimap with brass frame
                let mw = game.sim.map.width as f32 * 2.2;
                let mh = game.sim.map.height as f32 * 2.2;
                let (rect, resp) =
                    ui.allocate_exact_size(egui::vec2(mw, mh), egui::Sense::click_and_drag());
                let mp = ui.painter_at(rect);
                mp.rect_filled(rect, 3.0, egui::Color32::from_rgb(12, 28, 46));

                for t in &game.sim.map.tiles {
                    if t.terrain.is_water() && t.explored {
                        continue;
                    }
                    let col = if !t.explored {
                        egui::Color32::from_rgb(10, 14, 20)
                    } else if t.building_id.is_some() {
                        egui::Color32::from_rgb(235, 195, 95)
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
                            _ => egui::Color32::from_rgb(20, 56, 92),
                        }
                    };
                    let px = rect.left() + t.x as f32 * 2.2;
                    let py = rect.top() + t.y as f32 * 2.2;
                    mp.rect_filled(
                        egui::Rect::from_min_size(egui::pos2(px, py), egui::vec2(2.4, 2.4)),
                        0.0,
                        col,
                    );
                }

                for u in &game.sim.units {
                    let col = if u.faction == UnitFaction::Player {
                        egui::Color32::from_rgb(70, 210, 255)
                    } else {
                        egui::Color32::from_rgb(245, 65, 65)
                    };
                    mp.circle_filled(
                        egui::pos2(rect.left() + u.x * 2.2, rect.top() + u.y * 2.2),
                        2.5,
                        col,
                    );
                }

                mp.circle_stroke(
                    egui::pos2(
                        rect.left() + rig.focus.x * 2.2,
                        rect.top() + rig.focus.z * 2.2,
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
                        let nx = ((pos.x - rect.left()) / 2.2)
                            .clamp(2.0, game.sim.map.width as f32 - 2.0);
                        let nz = ((pos.y - rect.top()) / 2.2)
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
                                ui.label(format!("• {} (HP {}/{})", u.name, u.hp, u.max_hp));
                            }
                        }
                        ui.separator();
                        ui.label(
                            egui::RichText::new(
                                "Right-click land/water to Move.\nVillagers: Right-click trees/stone/iron to Gather.\nRight-click Raiders to Attack!",
                            )
                            .small()
                            .color(PARCHMENT_DIM),
                        );
                    } else if let Some(bid) = ui_state.selected_building_id {
                        if let Some(b) = game.sim.buildings.iter().find(|b| b.id == bid).cloned() {
                            if let Some(def) = game.sim.registry.buildings.get(&b.def_id).cloned() {
                                ui.horizontal(|ui| {
                                    if let Some(tex) = icons.buildings.get(&def.archetype) {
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

                                if !b.connected_to_market {
                                    ui.label(
                                        egui::RichText::new("! Outside Market Radius")
                                            .color(egui::Color32::from_rgb(245, 100, 90)),
                                    );
                                }

                                if let Some(house) = &b.house {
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
                                    }
                                    if !b.output_buffer.is_empty() {
                                        let buf: Vec<String> = b
                                            .output_buffer
                                            .iter()
                                            .filter(|(_, v)| **v > 0)
                                            .map(|(k, v)| format!("{}: {}", k, v))
                                            .collect();
                                        if !buf.is_empty() {
                                            ui.label(format!("Awaiting Cart: {}", buf.join(", ")));
                                        }
                                    }
                                    if !def.sells_resources.is_empty() {
                                        ui.label(
                                            egui::RichText::new(format!(
                                                "Sells: {}",
                                                def.sells_resources.join(", ")
                                            ))
                                            .small()
                                            .color(BRASS_BRIGHT),
                                        );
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
                                "WASD: Pan | Q/E: Rotate | Wheel: Zoom\nLeft-drag: Box-select units | Esc: Menu\nStart with Marketplace, Houses & Woodcutter!",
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
                .max_height(215.0)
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
                                        ui.set_min_size(egui::vec2(176.0, 56.0));
                                        ui.set_max_size(egui::vec2(182.0, 56.0));
                                        ui.horizontal(|ui| {
                                            if let Some(tex) = icons.buildings.get(&def.archetype) {
                                                ui.image((tex.id(), egui::vec2(42.0, 42.0)));
                                            }
                                            ui.vertical(|ui| {
                                                ui.spacing_mut().item_spacing.y = 2.0;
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
                                                            .size(11.5)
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
                                            });
                                        });
                                    });

                                let interact = ui.interact(
                                    frame_resp.response.rect,
                                    egui::Id::new(("bld_card", &def_id)),
                                    egui::Sense::click(),
                                );
                                let tip = match unlocked {
                                    Ok(()) => format!(
                                        "{} [Pack: {}]\n{}",
                                        def.name, pack_src, def.description
                                    ),
                                    Err(ref reason) => {
                                        format!("{}\nLocked: {}", def.description, reason)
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
                    if ui.button("Spawn Test Corsair Raid").clicked() {
                        let _ = game.sim.issue_command(SimCommand::SpawnRaiderWave);
                        ui_state.show_game_menu = false;
                    }
                    if ui.button("New Random Archipelago").clicked() {
                        let new_seed = game.sim.seed.wrapping_add(17);
                        if let Ok(new_sim) = Simulation::new(
                            game.packs_dir.clone(),
                            Some(&game.enabled_pack_ids),
                            new_seed,
                            game.sim.peaceful_mode,
                        ) {
                            game.sim = new_sim;
                            clear_visual_caches(&mut commands, &mut world_cache, &mut vis_map);
                            ui_state.selected_building_id = None;
                            ui_state.selected_unit_ids.clear();
                            ui_state.show_game_menu = false;
                            ui_state.status_banner =
                                Some((format!("Generated archipelago seed {}", new_seed), 4.0));
                        }
                    }

                    ui.separator();
                    if ui
                        .checkbox(&mut sound.enabled, "Enable Coastal Soundscape & SFX")
                        .changed()
                    {
                        sound.sync_toggles();
                    }
                    if ui
                        .checkbox(&mut sound.music_enabled, "Enable Medieval Lute & Folk Music")
                        .changed()
                    {
                        sound.sync_toggles();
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

    // 5. OPTIONAL FULL STOCKPILE POPOVER
    if ui_state.show_full_stockpile {
        let mut open = ui_state.show_full_stockpile;
        egui::Window::new("Island Stockpile (All Registered Resources)")
            .open(&mut open)
            .show(ctx, |ui| {
                egui::Grid::new("stock_grid").striped(true).show(ui, |ui| {
                    for (id, def) in &game.sim.registry.resources {
                        let amt = *game.sim.stockpile.get(id).unwrap_or(&0);
                        let pack = game
                            .sim
                            .registry
                            .source_pack_of_resource
                            .get(id)
                            .map(|s| s.as_str())
                            .unwrap_or("");
                        if let Some(tex) = icons.resources.get(id) {
                            ui.image((tex.id(), egui::vec2(20.0, 20.0)));
                        } else {
                            ui.label("");
                        }
                        ui.label(&def.name);
                        ui.label(format!("{}", amt));
                        ui.label(format!("{}g/unit", def.market_price));
                        ui.label(egui::RichText::new(pack).small().weak());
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

    ui_state.pointer_over_ui = ctx.egui_wants_pointer_input() || ctx.is_pointer_over_egui();
    Ok(())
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
