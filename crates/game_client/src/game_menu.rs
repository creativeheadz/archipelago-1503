//! The Game Menu and the settings behind it. While either is open the realm waits.

use crate::autosave::{format_relative_age, map_size_short_name, realm_key};
use crate::kit::{self, choice, heading, note};
use crate::sound::SoundSystem;
use crate::state::UiState;
use crate::title::big_button;
use crate::ui_art::PARCHMENT;
use bevy_egui::egui;
use sim_core::{SimCommand, Simulation};

pub const PAGE_MAIN: u8 = 0;
pub const PAGE_SETTINGS: u8 = 1;

pub const TAB_DISPLAY: u8 = 0;
pub const TAB_SOUND: u8 = 1;
pub const TAB_REALM: u8 = 2;
pub const TAB_MORE: u8 = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuAction {
    Save,
    Saves,
    WhatsNew,
    Title,
    Quit,
    Packs,
    Minds,
    Updates,
}

/// Draws the menu; returns what was chosen.
pub fn draw_game_menu(
    ctx: &egui::Context,
    sim: &mut Simulation,
    ui_state: &mut UiState,
    sound: &mut SoundSystem,
    window: (f32, f32),
) -> Option<MenuAction> {
    if !ui_state.show_game_menu {
        return None;
    }
    let mut action = None;
    let settings = ui_state.menu_page == PAGE_SETTINGS;
    let (title, width) = if settings { ("Settings".to_string(), 540.0) } else { (realm_title(sim), 380.0) };
    let open = kit::menu(ctx, "game_menu", &title, width, |ui| {
        if settings {
            draw_settings(ui, sim, ui_state, sound, window, &mut action);
        } else {
            draw_main(ui, sim, ui_state, &mut action);
        }
    });
    if !open {
        ui_state.show_game_menu = false;
    }
    action
}

pub fn realm_title(sim: &Simulation) -> String {
    match sim.realm_name.trim() {
        "" => "Your Realm".to_string(),
        name => name.to_string(),
    }
}

fn draw_main(ui: &mut egui::Ui, sim: &Simulation, ui_state: &mut UiState, action: &mut Option<MenuAction>) {
    ui.spacing_mut().item_spacing.y = 7.0;
    if big_button(ui, "Resume", None, true).clicked() {
        ui_state.show_game_menu = false;
    }
    let key = realm_key(sim);
    let last = ui_state.saves_cache.iter().find(|e| !e.is_autosave && e.realm_key() == Some(key));
    let auto = ui_state.saves_cache.iter().find(|e| e.is_autosave && e.realm_key() == Some(key));
    let name = ui_state
        .active_save_name
        .clone()
        .filter(|n| !n.trim().is_empty())
        .unwrap_or_else(|| crate::autosave::suggest_save_name(sim, &ui_state.saves_cache));
    let ago = match last {
        Some(e) => format!("As \"{}\". Last saved {}", name, format_relative_age(e.modified_unix_secs)),
        None => format!("As \"{}\". Not saved yet", name),
    };
    if big_button(ui, "Save", Some(&ago), true).on_hover_text("Also F5").clicked() {
        *action = Some(MenuAction::Save);
    }
    if big_button(ui, "Save and Load", Some("Save under another name, or open a saved realm"), true).clicked() {
        *action = Some(MenuAction::Saves);
    }
    if big_button(ui, "Settings", Some("Display, sound, how the realm runs"), true).clicked() {
        ui_state.menu_page = PAGE_SETTINGS;
    }
    if big_button(ui, "What's New", None, true).clicked() {
        *action = Some(MenuAction::WhatsNew);
    }
    if big_button(ui, "Title Screen", Some("Found another realm; this one waits for you"), true).clicked() {
        *action = Some(MenuAction::Title);
    }
    let leaving = if ui_state.ui_settings.autosave_off {
        "Autosave is off: anything since your last save is lost"
    } else {
        "Your realm is saved on the way out"
    };
    if big_button(ui, "Leave the Isles", Some(leaving), true).clicked() {
        *action = Some(MenuAction::Quit);
    }
    let found = sim.map.secrets.iter().filter(|s| s.claimed).count();
    let mut line = format!(
        "{} · seed {} · {} of {} secrets found",
        map_size_short_name(sim.map.width, sim.map.height),
        sim.seed,
        found,
        sim.map.secrets.len()
    );
    if let Some(a) = auto {
        line.push_str(&format!("\nLast autosave {}", format_relative_age(a.modified_unix_secs)));
    }
    note(ui, line);
}

fn draw_settings(
    ui: &mut egui::Ui,
    sim: &mut Simulation,
    ui_state: &mut UiState,
    sound: &mut SoundSystem,
    window: (f32, f32),
    action: &mut Option<MenuAction>,
) {
    ui.horizontal(|ui| {
        for (tab, label) in [(TAB_DISPLAY, "Display"), (TAB_SOUND, "Sound"), (TAB_REALM, "The realm"), (TAB_MORE, "More")] {
            if choice(ui, ui_state.settings_tab == tab, label) {
                ui_state.settings_tab = tab;
            }
        }
    });
    ui.separator();
    let max_h = (ui.ctx().content_rect().height() - 220.0).max(260.0);
    egui::ScrollArea::vertical().id_salt(("settings", ui_state.settings_tab)).max_height(max_h).show(ui, |ui| {
        ui.set_width(540.0);
        ui.set_min_height(300.0);
        match ui_state.settings_tab {
            TAB_SOUND => {
                if crate::hud::audio_mixer_body(ui, ui_state, sound) {
                    sound.sync_and_save();
                }
            }
            TAB_REALM => draw_realm_tab(ui, sim, ui_state),
            TAB_MORE => draw_more_tab(ui, action),
            _ => draw_display_tab(ui, ui_state, window),
        }
    });
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        if ui.button("Back to the menu").clicked() {
            ui_state.menu_page = PAGE_MAIN;
        }
        if ui.button("Close").clicked() {
            ui_state.show_game_menu = false;
        }
    });
}

fn draw_display_tab(ui: &mut egui::Ui, ui_state: &mut UiState, (w, h): (f32, f32)) {
    let s = &mut ui_state.ui_settings;
    let mut changed = false;
    heading(ui, "Size of the interface");
    ui.horizontal_wrapped(|ui| {
        let auto = format!("Automatic ({:.0}%)", crate::state::UiSettings::auto_scale(w, h) * 100.0);
        if choice(ui, s.ui_scale.is_none(), &auto) {
            s.ui_scale = None;
            changed = true;
        }
        for val in [1.0_f32, 1.15, 1.25, 1.5, 1.75, 2.0] {
            let on = s.ui_scale.is_some_and(|c| (c - val).abs() < 0.02);
            if choice(ui, on, &format!("{:.0}%", val * 100.0)) {
                s.ui_scale = Some(val);
                changed = true;
            }
        }
    });
    note(ui, "Ctrl and + or − change it at any time; Ctrl and 0 make it automatic again.");
    ui.add_space(10.0);
    heading(ui, "Light");
    changed |= ui.checkbox(&mut s.hold_afternoon, "Hold the afternoon light").changed();
    note(ui, "No dusk and no night. The realm's clock runs on as usual.");
    ui.add_space(10.0);
    heading(ui, "Build menu");
    changed |= ui.checkbox(&mut s.show_later_ages, "Show the buildings of every age").changed();
    note(ui, "Off, the menu shows what the realm knows so far and names what the next people bring.");
    if changed {
        s.save();
    }
}

fn draw_realm_tab(ui: &mut egui::Ui, sim: &mut Simulation, ui_state: &mut UiState) {
    heading(ui, "Name of the realm");
    let mut name = sim.realm_name.clone();
    if ui
        .add(egui::TextEdit::singleline(&mut name).desired_width(300.0).hint_text("Give your realm a name").char_limit(40))
        .changed()
    {
        sim.realm_name = name;
    }
    note(ui, "Its saves and autosaves are listed under this name.");
    ui.add_space(10.0);
    heading(ui, "Raiders");
    ui.horizontal(|ui| {
        if choice(ui, sim.peaceful_mode, "Peaceful builder") {
            let _ = sim.issue_command(SimCommand::SetPeacefulMode(true));
        }
        if choice(ui, !sim.peaceful_mode, "Skirmish with raiders") {
            let _ = sim.issue_command(SimCommand::SetPeacefulMode(false));
        }
    });
    note(ui, "In a skirmish corsairs land from time to time, and the realm needs its guard.");
    ui.add_space(10.0);
    heading(ui, "Carts");
    ui.horizontal(|ui| {
        if choice(ui, sim.strict_roads, "Keep to the roads") {
            let _ = sim.issue_command(SimCommand::SetStrictRoads(true));
        }
        if choice(ui, !sim.strict_roads, "Cross open ground") {
            let _ = sim.issue_command(SimCommand::SetStrictRoads(false));
        }
    });
    note(ui, "Kept to the roads, a workshop without one sends nothing to the Contor.");
    ui.add_space(10.0);
    heading(ui, "Autosave");
    let mut on = !ui_state.ui_settings.autosave_off;
    if ui.checkbox(&mut on, "Save by itself every 90 seconds, and on leaving").changed() {
        ui_state.ui_settings.autosave_off = !on;
        ui_state.ui_settings.save();
    }
    note(ui, "The last three of each realm are kept, spread over about half an hour. Your own saves are never touched.");
}

fn draw_more_tab(ui: &mut egui::Ui, action: &mut Option<MenuAction>) {
    let mut row = |ui: &mut egui::Ui, title: &str, text: &str, button: &str, what: MenuAction| {
        heading(ui, title);
        note(ui, text);
        if ui.button(egui::RichText::new(button).color(PARCHMENT)).clicked() {
            *action = Some(what);
        }
        ui.add_space(10.0);
    };
    row(ui, "Content packs", "Every age of the game is a pack. Turn ages off, or add packs of your own.", "Content packs...", MenuAction::Packs);
    row(ui, "Villager minds", "What the people are thinking, and an optional language model of your own to think for them.", "Villager minds...", MenuAction::Minds);
    row(ui, "Updates", "Look for a newer version, and choose whether the game looks by itself.", "Updates...", MenuAction::Updates);
}
