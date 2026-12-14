//! Per-frame driver: input handling, panel events, module updates and world drawing.

use mod_api::player_mod::cinnabar::extension::{
    gameplay, hud, input, item_use, panel,
};
use mod_api::player_mod::cinnabar::world_draw::drawing as world_draw;
use mod_api::PlayerMod;

use crate::config::*;
use crate::gameplay::*;
use crate::input::*;
use crate::panel::*;
use crate::state::*;
use crate::visuals::*;

pub(crate) struct Errox;

impl PlayerMod for Errox {
fn init() {
        with_state(|state| {
            state.doc_cache.warm();
            let _ = panel::set_content(&panel_json(&state.config, &mut state.doc_cache));
            save_config(&state.config);
            state.esp_geometry = upload_geometry(world_draw::GeometrySpec::Line(box_wire()));
        });
    }

fn frame() {
        let Ok(controls) = input::read_controls() else {
            return;
        };
        let native_editing = input::read_native_editing().unwrap_or(false);

        let mut dirty = false;
        let mut refresh = false;
        let mut rebuild_panel = false;
        let mut capture_started = false;

        with_state(|state| {
            if !controls.panel_open {
                if state.capture.take().is_some() {
                    refresh = true;
                }
            }

            if state.capture.is_none()
                && !state.config.open_key.is_empty()
                && controls
                    .keys_pressed
                    .iter()
                    .any(|key| key == &state.config.open_key)
            {
                let _ = panel::toggle();
            }

            // Teams: middle-click the crosshair player to toggle their exclusion.
            // Held-state debounce: keys-held carries pointer buttons even when the
            // pressed-edge list drops them.
            let middle_now = controls
                .keys_held
                .iter()
                .chain(controls.keys_pressed.iter())
                .any(|key| key == "MouseMiddle");
            let middle_click = middle_now && !state.middle_held;
            state.middle_held = middle_now;
            if middle_click
                && state.config.enabled
                && state.config.teams_enabled
                && controls.gameplay
                && !controls.panel_open
            {
                match crosshair_player_name().map(|name| name.trim().to_owned()) {
                    Some(name) if !name.is_empty() => {
                        match state
                            .config
                            .excluded
                            .iter()
                            .position(|entry| entry.eq_ignore_ascii_case(&name))
                        {
                            Some(index) => {
                                state.config.excluded.remove(index);
                                let _ = hud::local_message(&format!("ErroX: {name} back on enemies"));
                                show_toast(state, &format!("ErroX: {name} back on enemies"), TOAST_BLUE);
                            }
                            None => {
                                state.config.excluded.push(name.clone());
                                let _ = hud::local_message(&format!("ErroX: {name} excluded"));
                                show_toast(state, &format!("ErroX: {name} excluded"), TOAST_GREEN);
                            }
                        }
                        dirty = true;
                        rebuild_panel = true;
                    }
                    _ => {
                        let _ = hud::local_message("ErroX: no player under crosshair");
                        show_toast(state, "ErroX: no player under crosshair", TOAST_GRAY);
                    }
                }
            }

            for event in &controls.events {
                match event.id.as_str() {
                    "enabled" => {
                        let value = event.value != 0.0;
                        if state.config.enabled != value {
                            state.config.enabled = value;
                            dirty = true;
                        }
                    }
                    "reach_enabled" => {
                        let value = event.value != 0.0;
                        if state.config.reach_enabled != value {
                            state.config.reach_enabled = value;
                            dirty = true;
                        }
                    }
                    "reach" => {
                        let value = event
                            .value
                            .clamp(REACH_MIN, mod_api::MAX_ENTITY_REACH_BLOCKS);
                        if state.config.reach != value {
                            state.config.reach = value;
                            dirty = true;
                        }
                    }
                    "chance_enabled" => {
                        let value = event.value != 0.0;
                        if state.config.chance_enabled != value {
                            state.config.chance_enabled = value;
                            dirty = true;
                        }
                    }
                    "chance" => {
                        let value = event.value.clamp(0.0, CHANCE_MAX);
                        if state.config.chance != value {
                            state.config.chance = value;
                            dirty = true;
                        }
                    }
                    "chance_seconds" => {
                        let value = event.value.clamp(SECONDS_MIN, SECONDS_MAX);
                        if state.config.chance_seconds != value {
                            state.config.chance_seconds = value;
                            dirty = true;
                        }
                    }
                    "left_enabled" => {
                        let value = event.value != 0.0;
                        if state.config.left_enabled != value {
                            state.config.left_enabled = value;
                            dirty = true;
                        }
                    }
                    "left_min_cps" => {
                        let value = event.value.clamp(CPS_MIN, CPS_MAX);
                        if state.config.left_min_cps != value {
                            state.config.left_min_cps = value;
                            dirty = true;
                        }
                    }
                    "left_max_cps" => {
                        let value = event.value.clamp(CPS_MIN, CPS_MAX);
                        if state.config.left_max_cps != value {
                            state.config.left_max_cps = value;
                            dirty = true;
                        }
                    }
                    "right_enabled" => {
                        let value = event.value != 0.0;
                        if state.config.right_enabled != value {
                            state.config.right_enabled = value;
                            dirty = true;
                        }
                    }
                    "right_min_cps" => {
                        let value = event.value.clamp(CPS_MIN, CPS_MAX);
                        if state.config.right_min_cps != value {
                            state.config.right_min_cps = value;
                            dirty = true;
                        }
                    }
                    "right_max_cps" => {
                        let value = event.value.clamp(CPS_MIN, CPS_MAX);
                        if state.config.right_max_cps != value {
                            state.config.right_max_cps = value;
                            dirty = true;
                        }
                    }
                    "player_esp" => {
                        let value = event.value != 0.0;
                        if state.config.player_esp != value {
                            state.config.player_esp = value;
                            dirty = true;
                        }
                    }
                    "esp_hue" | "trail_hue" => {
                        let value = event.value.rem_euclid(360.0);
                        let field = match event.id.as_str() {
                            "esp_hue" => &mut state.config.esp_hue,
                            _ => &mut state.config.trail_hue,
                        };
                        if *field != value {
                            *field = value;
                            dirty = true;
                        }
                    }
                    "jitter_amount" | "jitter_chance" | "wtap_random" | "stap_random"
                    | "esp_distance" | "trail_width" => {
                        let (min, max) = match event.id.as_str() {
                            "jitter_amount" => (0.0, 100.0),
                            "jitter_chance" => (0.0, 100.0),
                            "wtap_random" | "stap_random" => (0.0, 100.0),
                            "esp_distance" => (16.0, 128.0),
                            _ => (0.02, 1.0),
                        };
                        let value = event.value.clamp(min, max);
                        let field = match event.id.as_str() {
                            "jitter_amount" => &mut state.config.jitter_amount,
                            "jitter_chance" => &mut state.config.jitter_chance,
                            "wtap_random" => &mut state.config.wtap_random,
                            "stap_random" => &mut state.config.stap_random,
                            "esp_distance" => &mut state.config.esp_distance,
                            _ => &mut state.config.trail_width,
                        };
                        if *field != value {
                            *field = value;
                            dirty = true;
                        }
                    }
                    "chest_width" => {
                        let value = event.value.clamp(0.5, 8.0);
                        if state.config.chest_width != value {
                            state.config.chest_width = value;
                            dirty = true;
                        }
                    }
                    "antiafk_seconds" => {
                        let value = event.value.clamp(10.0, 600.0);
                        if state.config.antiafk_seconds != value {
                            state.config.antiafk_seconds = value;
                            dirty = true;
                        }
                    }
                    "aim_range" | "aim_fov" | "aim_smooth" => {
                        let (min, max) = match event.id.as_str() {
                            "aim_range" => (1.0, 64.0),
                            "aim_fov" => (5.0, 180.0),
                            _ => (1.0, 100.0),
                        };
                        let value = event.value.clamp(min, max);
                        let field = match event.id.as_str() {
                            "aim_range" => &mut state.config.aim_range,
                            "aim_fov" => &mut state.config.aim_fov,
                            _ => &mut state.config.aim_smooth,
                        };
                        if *field != value {
                            *field = value;
                            dirty = true;
                        }
                    }
                    "jitter_enabled" | "wtap_enabled" | "stap_enabled"
                    | "aim_enabled" | "aim_on_attack" | "teams_enabled"
                    | "xray_enabled" | "chest_enabled" | "trail_enabled"
                    | "antiafk_enabled" => {
                        let value = event.value != 0.0;
                        let field = match event.id.as_str() {
                            "jitter_enabled" => &mut state.config.jitter_enabled,
                            "wtap_enabled" => &mut state.config.wtap_enabled,
                            "stap_enabled" => &mut state.config.stap_enabled,
                            "aim_enabled" => &mut state.config.aim_enabled,
                            "aim_on_attack" => &mut state.config.aim_on_attack,
                            "teams_enabled" => &mut state.config.teams_enabled,
                            "xray_enabled" => &mut state.config.xray_enabled,
                            "chest_enabled" => &mut state.config.chest_enabled,
                            "trail_enabled" => &mut state.config.trail_enabled,
                            _ => &mut state.config.antiafk_enabled,
                        };
                        if *field != value {
                            *field = value;
                            dirty = true;
                        }
                    }
                    "esp_width" => {
                        let value = event.value.clamp(0.5, 8.0);
                        if state.config.esp_width != value {
                            state.config.esp_width = value;
                            dirty = true;
                        }
                    }
                    "open_key" if event.value != 0.0 && !native_editing => {
                        state.capture = Some(Capture {
                            target: CaptureTarget::OpenKey,
                            seconds_left: CAPTURE_SECONDS,
                            shown: CAPTURE_SECONDS as u32,
                        });
                        capture_started = true;
                        refresh = true;
                    }
                    "collapse_0" | "collapse_1" | "collapse_2" | "collapse_3" if event.value != 0.0 =>
                    {
                        let field = match event.id.as_str() {
                            "collapse_0" => &mut state.config.combat_collapsed,
                            "collapse_1" => &mut state.config.visuals_collapsed,
                            "collapse_2" => &mut state.config.misc_collapsed,
                            _ => &mut state.config.config_collapsed,
                        };
                        *field = !*field;
                        dirty = true;
                        rebuild_panel = true;
                    }
                    "save" if event.value != 0.0 => dirty = true,
                    "clear_excludes" if event.value != 0.0 => {
                        if !state.config.excluded.is_empty() {
                            state.config.excluded.clear();
                            dirty = true;
                            rebuild_panel = true;
                            show_toast(state, "ErroX: exclude list cleared", TOAST_GRAY);
                        }
                    }
                    _ if event.id.starts_with("exclude_del_") && event.value != 0.0 => {
                        if let Ok(index) = event.id["exclude_del_".len()..].parse::<usize>() {
                            if index < state.config.excluded.len() {
                                let name = state.config.excluded.remove(index);
                                let _ = hud::local_message(&format!("ErroX: {name} removed"));
                                show_toast(state, &format!("ErroX: {name} removed"), TOAST_ORANGE);
                                dirty = true;
                                rebuild_panel = true;
                            }
                        }
                    }
                    "reset" if event.value != 0.0 => {
                        state.config = Config::default();
                        normalize(&mut state.config);
                        state.reach_seconds_left = 0.0;
                        state.capture = None;
                        state.attack_held = false;
                        state.left_next = 0.0;
                        state.right_next = 0.0;
                        state.trail.clear();
                        state.wtap_left = 0.0;
                        state.stap_left = 0.0;
                        state.afk_seconds = 0.0;
                        dirty = true;
                    }
                    _ => {}
                }
            }

            if state.capture.is_some() && !native_editing && !capture_started {
                if let Some(key) = controls
                    .keys_pressed
                    .iter()
                    .find(|key| !key.starts_with("Mouse"))
                {
                    match key.as_str() {
                        "Escape" => {
                            state.capture = None;
                            refresh = true;
                        }
                        "Delete" | "Backspace" => {
                            set_key(&mut state.config, String::new());
                            state.capture = None;
                            dirty = true;
                            refresh = true;
                        }
                        _ => {
                            set_key(&mut state.config, key.clone());
                            state.capture = None;
                            dirty = true;
                            refresh = true;
                        }
                    }
                }
            }

            let mut capture_expired = false;
            if let Some(capture) = state.capture.as_mut() {
                capture.seconds_left -= controls.seconds;
                let shown = capture.seconds_left.ceil().max(0.0) as u32;
                if shown != capture.shown {
                    capture.shown = shown;
                    refresh = true;
                }
                capture_expired = capture.seconds_left <= 0.0;
            }
            if capture_expired {
                state.capture = None;
                refresh = true;
            }

            if state.toast_shown {
                state.toast_left -= controls.seconds;
                if state.toast_left <= 0.0 {
                    state.toast_shown = false;
                    let _ = hud::set_surface("");
                }
            }

            // Bindings feed every attack/use-synced module, not only the clickers.
            if state.config.enabled && controls.gameplay {
                poll_bindings(state);
            }

            let need_attack = state.config.chance_enabled
                || state.config.left_enabled
                || state.config.jitter_enabled
                || state.config.wtap_enabled
                || state.config.stap_enabled
                || (state.config.aim_enabled && state.config.aim_on_attack);
            let need_use = state.config.right_enabled;
            let (mut attack_now, mut use_now) = (false, false);
            if state.config.enabled && controls.gameplay && (need_attack || need_use) {
                let held = actions_held(&state.bindings.chords, &controls.keys_admitted);
                attack_now = need_attack && held.0;
                use_now = need_use && held.1;
            }
            let attack_edge = attack_now && !state.attack_held;
            state.attack_held = attack_now;

            let active = state.config.enabled && controls.gameplay;
            if active && state.config.left_enabled && attack_now {
                state.left_next -= controls.seconds;
                if state.left_next <= 0.0 {
                    let _ = gameplay::pulse_attack();
                    // Each clicker hit also counts as an attack edge for W/S-Tap.
                    if (state.config.wtap_enabled || state.config.stap_enabled)
                        && crosshair_on_player(&state.config.excluded)
                    {
                        if state.config.wtap_enabled {
                            state.wtap_left = WTAP_SECONDS
                                * rand_range(&mut state.rand, state.config.wtap_random);
                        }
                        if state.config.stap_enabled {
                            state.stap_left = STAP_SECONDS
                                * rand_range(&mut state.rand, state.config.stap_random);
                        }
                    }
                    let (min, max) = (state.config.left_min_cps, state.config.left_max_cps);
                    state.left_next = state.cps_wait(min, max);
                }
            } else {
                state.left_next = 0.0;
            }
            if active && state.config.right_enabled && use_now {
                state.right_next -= controls.seconds;
                if state.right_next <= 0.0 {
                    let _ = item_use::pulse_use();
                    let (min, max) = (state.config.right_min_cps, state.config.right_max_cps);
                    state.right_next = state.cps_wait(min, max);
                }
            } else {
                state.right_next = 0.0;
            }

            let mut reach = None;
            if state.config.enabled && state.config.reach_enabled && controls.gameplay {
                if state.config.chance_enabled {
                    if attack_edge && state.roll() * 100.0 <= state.config.chance {
                        state.reach_seconds_left = state.config.chance_seconds;
                    }
                    state.reach_seconds_left =
                        (state.reach_seconds_left - controls.seconds).max(0.0);
                }
                if !state.config.chance_enabled || state.reach_seconds_left > 0.0 {
                    reach = Some(
                        state
                            .config
                            .reach
                            .clamp(REACH_MIN, mod_api::MAX_ENTITY_REACH_BLOCKS),
                    );
                }
            } else {
                state.reach_seconds_left = 0.0;
            }
            let _ = gameplay::set_attack_reach(reach);

            if update_modules(
                state,
                controls.gameplay,
                controls.seconds,
                attack_edge,
                attack_now,
                use_now,
            ) {
                dirty = true;
            }
            draw_world(state);

            let mut reserved: Vec<String> = Vec::new();
            if !state.config.open_key.is_empty() {
                reserved.push(state.config.open_key.clone());
            }
            let _ = input::reserve_keys(&reserved);

            if dirty {
                save_config(&state.config);
            }
            // Panel rebuilds are the priciest guest work in a frame; while the
            // panel is closed only mark the content stale and rebuild on open.
            let panel_open = controls.panel_open;
            let just_opened = panel_open && !state.panel_open_prev;
            state.panel_open_prev = panel_open;
            if rebuild_panel {
                if panel_open {
                    state.panel_stale = false;
                    let _ = panel::set_content(&panel_json(&state.config, &mut state.doc_cache));
                } else {
                    state.panel_stale = true;
                }
            } else if just_opened && state.panel_stale {
                state.panel_stale = false;
                let _ = panel::set_content(&panel_json(&state.config, &mut state.doc_cache));
            } else if panel_open && (dirty || refresh) {
                let patch = refresh_patch(state);
                let _ = panel::update_content(&patch);
            } else if dirty || refresh {
                state.panel_stale = true;
            }
        });
    }
}

mod_api::export_player_mod!(Errox);

