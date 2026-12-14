//! errox: a retained settings panel (K by default) for a customizable attack reach.

#![recursion_limit = "512"]

use std::cell::RefCell;

use mod_api::player_mod::cinnabar::extension::{
    camera, gameplay, hud, input, item_use, panel, player_state, render, settings, terrain,
};
use mod_api::player_mod::cinnabar::world_draw::drawing as world_draw;
use mod_api::{PlayerMod, control_key_valid};

const REACH_MIN: f32 = 0.5;
const CHANCE_MAX: f32 = 100.0;
const SECONDS_MIN: f32 = 0.1;
const SECONDS_MAX: f32 = 10.0;
const CPS_MIN: f32 = 1.0;
const CPS_MAX: f32 = 20.0;
const HUE_MAX: f32 = 360.0;
const CAPTURE_SECONDS: f32 = 3.0;
const PANEL_WIDTH: u32 = 940;
const PANEL_HEIGHT: u32 = 560;
const COL_W: f64 = 210.0;
const COL_GAP: f64 = 10.0;
const COL_X0: f64 = 30.0;
const COL_TOP: f64 = 36.0;
const COL_HEADER_H: f64 = 30.0;
const COL_ROW_Y: f64 = 8.0;
const COL_ROW_PITCH: f64 = 50.0;
const COL_BODY_H: f64 = PANEL_HEIGHT as f64 - COL_TOP - COL_HEADER_H - 14.0 - 92.0;
const VERSION: &str = "0.6.0";
const COLLAPSE_FIRST: usize = 41;
const EXCLUDE_DEL_FIRST: usize = 45;
const PANEL_TITLE: &str = "Erro X v0.6.0";
const ESP_GROUP: &str = "errox.world";
const MAX_ESP_ACTORS: usize = 32;

const COLOR_PANEL: [f64; 4] = [0.10, 0.11, 0.14, 0.72];
const COLOR_ROW: [f64; 4] = [0.17, 0.18, 0.21, 0.85];
const COLOR_ROW_HOVER: [f64; 4] = [0.25, 0.27, 0.31, 0.9];
const COLOR_ROW_PRESSED: [f64; 4] = [0.12, 0.13, 0.16, 0.9];
const COLOR_BUTTON: [f64; 4] = [0.16, 0.38, 0.72, 0.95];
const COLOR_BUTTON_HOVER: [f64; 4] = [0.23, 0.49, 0.86, 0.95];
const COLOR_BUTTON_PRESSED: [f64; 4] = [0.12, 0.30, 0.60, 0.95];
const COLOR_BORDER: [f64; 4] = [0.42, 0.52, 0.72, 0.9];
const COLOR_LABEL: [f64; 4] = [0.94, 0.95, 0.97, 1.0];
const COLOR_VALUE: [f64; 4] = [0.72, 0.80, 0.95, 1.0];
const COLOR_DESC: [f64; 4] = [0.52, 0.56, 0.62, 1.0];
const COLOR_TITLE: [f64; 4] = [0.30, 0.62, 0.95, 1.0];
const COLOR_TRACK: [f64; 4] = [0.07, 0.08, 0.10, 0.85];
const COLOR_TRACK_ON: [f64; 4] = [0.15, 0.45, 0.30, 0.9];
const COLOR_TRACK_OFF: [f64; 4] = [0.16, 0.18, 0.22, 0.9];
const COLOR_KNOB: [f64; 4] = [0.96, 0.97, 0.99, 1.0];
const COLOR_ACCENT: [f64; 4] = [0.30, 0.62, 0.95, 0.95];
const TOAST_GREEN: [f64; 4] = [0.35, 0.90, 0.50, 1.0];
const TOAST_BLUE: [f64; 4] = [0.45, 0.70, 1.00, 1.0];
const TOAST_ORANGE: [f64; 4] = [1.00, 0.65, 0.30, 1.0];
const TOAST_GRAY: [f64; 4] = [0.75, 0.78, 0.85, 1.0];

#[derive(Clone)]
struct Config {
    enabled: bool,
    reach_enabled: bool,
    reach: f32,
    chance_enabled: bool,
    chance: f32,
    chance_seconds: f32,
    left_enabled: bool,
    left_min_cps: f32,
    left_max_cps: f32,
    right_enabled: bool,
    right_min_cps: f32,
    right_max_cps: f32,
    player_esp: bool,
    esp_hue: f32,
    esp_width: f32,
    // Combat.
    jitter_enabled: bool,
    jitter_amount: f32,
    jitter_chance: f32,
    wtap_enabled: bool,
    wtap_random: f32,
    stap_enabled: bool,
    stap_random: f32,
    // Combat: smooth aim assist.
    aim_enabled: bool,
    aim_range: f32,
    aim_fov: f32,
    aim_smooth: f32,
    aim_on_attack: bool,
    // Combat: teams / exclude list.
    teams_enabled: bool,
    excluded: Vec<String>,
    // Visual.
    xray_enabled: bool,
    chest_enabled: bool,
    chest_width: f32,
    trail_enabled: bool,
    trail_hue: f32,
    trail_width: f32,
    esp_distance: f32,
    // Misc.
    antiafk_enabled: bool,
    antiafk_seconds: f32,
    // Config.
    open_key: String,
    // Column collapse state (Combat, Visual, Misc, Config).
    combat_collapsed: bool,
    visuals_collapsed: bool,
    misc_collapsed: bool,
    config_collapsed: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            enabled: true,
            reach_enabled: false,
            reach: 3.0,
            chance_enabled: false,
            chance: 100.0,
            chance_seconds: 1.0,
            left_enabled: false,
            left_min_cps: 6.0,
            left_max_cps: 12.0,
            right_enabled: false,
            right_min_cps: 6.0,
            right_max_cps: 12.0,
            player_esp: false,
            esp_hue: 0.0,
            esp_width: 1.0,
            jitter_enabled: false,
            jitter_amount: 30.0,
            jitter_chance: 100.0,
            wtap_enabled: false,
            wtap_random: 30.0,
            stap_enabled: false,
            stap_random: 30.0,
            aim_enabled: false,
            aim_range: 8.0,
            aim_fov: 60.0,
            aim_smooth: 35.0,
            aim_on_attack: true,
            teams_enabled: true,
            excluded: Vec::new(),
            xray_enabled: false,
            chest_enabled: false,
            chest_width: 2.0,
            trail_enabled: false,
            trail_hue: 200.0,
            trail_width: 0.14,
            esp_distance: 64.0,
            antiafk_enabled: false,
            antiafk_seconds: 60.0,
            open_key: "KeyK".to_owned(),
            combat_collapsed: false,
            visuals_collapsed: false,
            misc_collapsed: false,
            config_collapsed: false,
        }
    }
}

/// One player binding chord projected for action resolution.
#[derive(Clone)]
struct Chord {
    key: String,
    spec: u32,
    attack: bool,
    item_use: bool,
    shift: bool,
    control: bool,
    alt: bool,
    super_key: bool,
}

impl Chord {
    fn groups_held(&self, admitted: &[String]) -> bool {
        let group = |names: &[&str]| names.iter().any(|name| admitted.iter().any(|k| k == name));
        (!self.shift || group(&["ShiftLeft", "ShiftRight"]))
            && (!self.control || group(&["ControlLeft", "ControlRight"]))
            && (!self.alt || group(&["AltLeft", "AltRight"]))
            && (!self.super_key || group(&["SuperLeft", "SuperRight", "MetaLeft", "MetaRight"]))
    }
}

/// Paged player-binding cache; `offset` below `total` means a collection is in flight.
#[derive(Default)]
struct Bindings {
    revision: u64,
    total: u32,
    offset: u32,
    chords: Vec<Chord>,
}

/// Which keybind row is recording a new key.
#[derive(Clone, Copy, PartialEq, Eq)]
enum CaptureTarget {
    OpenKey,
}

/// Countdown state while a keybind row records a new binding.
struct Capture {
    target: CaptureTarget,
    seconds_left: f32,
    shown: u32,
}

struct State {
    config: Config,
    rng: u64,
    reach_seconds_left: f32,
    capture: Option<Capture>,
    attack_held: bool,
    left_next: f32,
    right_next: f32,
    bindings: Bindings,
    esp_geometry: Option<world_draw::Handle>,
    geometries_ready: bool,
    // Jitter and strafe clocks.
    jitter_time: f32,
    rand: u32,
    // W/S-Tap: remaining suppression seconds after an attack edge.
    wtap_left: f32,
    stap_left: f32,
    // Middle mouse held state for the teams toggle edge.
    middle_held: bool,
    // Panel content changed while closed; rebuild on next open.
    panel_stale: bool,
    panel_open_prev: bool,
    // Colored HUD toast: seconds left and whether the surface is posted.
    toast_left: f32,
    toast_shown: bool,
    // Anti-AFK accumulated seconds since the last pulse.
    afk_seconds: f32,
    // Terrain scan results and dimension for world-space outlines.
    scan_dimension: i32,
    // Trail: sampled eye positions.
    trail: Vec<(f32, f32, f32)>,
    trail_acc: f32,
    // Cached world scans, refreshed on a timer.
    found_ores: Vec<(i32, i32, i32)>,
    found_chests: Vec<(u8, i32, i32, i32)>,
    // Cached panel document fragments; rebuilding the whole document costs
    // more fuel than a frame allows, so only the excluded card regenerates.
    doc_cache: DocCache,
}

impl State {
    fn load() -> Self {
        let mut config = Config::default();
        if let Ok(saved) = settings::load() {
            apply_settings(&mut config, &saved);
        }
        normalize(&mut config);
        Self {
            config,
            rng: 0x9e37_79b9_7f4a_7c15,
            reach_seconds_left: 0.0,
            capture: None,
            attack_held: false,
            left_next: 0.0,
            right_next: 0.0,
            bindings: Bindings::default(),
            esp_geometry: None,
            geometries_ready: false,
            jitter_time: 0.0,
            rand: 0x9E3779B9,
            wtap_left: 0.0,
            stap_left: 0.0,
            middle_held: false,
            panel_stale: false,
            panel_open_prev: false,
            toast_left: 0.0,
            toast_shown: false,
            afk_seconds: 0.0,
            trail: Vec::new(),
            trail_acc: 0.0,
            scan_dimension: 0,
            found_ores: Vec::new(),
            found_chests: Vec::new(),
            doc_cache: DocCache::default(),
        }
    }

    fn roll(&mut self) -> f32 {
        self.rng = self
            .rng
            .wrapping_add(0x9e37_79b9_7f4a_7c15)
            .wrapping_mul(0xbf58_476d_1ce4_e5b9);
        let mixed = (self.rng ^ (self.rng >> 29)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((mixed >> 40) as f32) / ((1u64 << 24) as f32)
    }

    /// Seconds until the next randomized click at a CPS range, uniform in interval space.
    fn cps_wait(&mut self, min_cps: f32, max_cps: f32) -> f32 {
        let slow = 1.0 / min_cps.min(max_cps).max(0.1);
        let fast = 1.0 / max_cps.max(min_cps).max(0.1);
        fast + self.roll() * (slow - fast)
    }
}

thread_local! {
    static STATE: RefCell<Option<State>> = const { RefCell::new(None) };
}

fn with_state<R>(f: impl FnOnce(&mut State) -> R) -> R {
    STATE.with(|cell| {
        let mut state = cell.borrow_mut();
        if state.is_none() {
            *state = Some(State::load());
        }
        f(state.as_mut().expect("state initialized"))
    })
}

struct Errox;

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

/// Advances the paged binding read by at most one page per frame.
fn poll_bindings(state: &mut State) {
    use mod_api::player_mod::cinnabar::extension::input::BindingContext;

    let bindings = &mut state.bindings;
    let collecting = bindings.revision != 0 && bindings.offset < bindings.total;
    let (after, offset) = if collecting {
        (None, bindings.offset)
    } else {
        (Some(bindings.revision).filter(|revision| *revision != 0), 0)
    };
    let Ok(Some(page)) =
        input::read_bindings(after, offset, mod_api::MAX_INPUT_BINDINGS_PER_READ as u32)
    else {
        return;
    };
    if !collecting || page.revision != bindings.revision {
        bindings.revision = page.revision;
        bindings.offset = 0;
        bindings.total = page.total;
        bindings.chords.clear();
    }
    for entry in &page.entries {
        if entry.context != BindingContext::Gameplay {
            continue;
        }
        let modifiers = &entry.modifiers;
        bindings.chords.push(Chord {
            spec: u32::from(modifiers.shift)
                + u32::from(modifiers.control)
                + u32::from(modifiers.alt)
                + u32::from(modifiers.super_key),
            attack: entry.action == "attack",
            item_use: entry.action == "use",
            shift: modifiers.shift,
            control: modifiers.control,
            alt: modifiers.alt,
            super_key: modifiers.super_key,
            key: entry.key.clone(),
        });
    }
    bindings.offset += page.entries.len() as u32;
    if bindings.offset >= bindings.total {
        bindings.chords.shrink_to_fit();
    }
}

/// Resolves the player's attack and use holds from admitted keys and their chords.
fn actions_held(chords: &[Chord], admitted: &[String]) -> (bool, bool) {
    let mut winners: Vec<(&str, u32, bool, bool)> = Vec::new();
    for chord in chords {
        if !admitted.iter().any(|key| *key == chord.key) || !chord.groups_held(admitted) {
            continue;
        }
        match winners
            .iter_mut()
            .find(|(key, _, _, _)| *key == chord.key.as_str())
        {
            Some(winner) if chord.spec > winner.1 => {
                winner.1 = chord.spec;
                winner.2 = chord.attack;
                winner.3 = chord.item_use;
            }
            Some(winner) if chord.spec == winner.1 => {
                winner.2 |= chord.attack;
                winner.3 |= chord.item_use;
            }
            Some(_) => {}
            None => winners.push((chord.key.as_str(), chord.spec, chord.attack, chord.item_use)),
        }
    }
    winners.iter().fold((false, false), |mut held, winner| {
        held.0 |= winner.2;
        held.1 |= winner.3;
        held
    })
}

fn set_key(config: &mut Config, key: String) {
    config.open_key = if key.eq_ignore_ascii_case("none") || !control_key_valid(&key) {
        String::new()
    } else {
        key
    };
    normalize(config);
}

fn apply_settings(config: &mut Config, json: &str) {
    let Ok(value) = serde_json::from_str::<serde_json::Value>(json) else {
        return;
    };
    let Some(object) = value.as_object() else {
        return;
    };
    if let Some(value) = object.get("enabled").and_then(|v| v.as_bool()) {
        config.enabled = value;
    }
    if let Some(value) = object.get("reach_enabled").and_then(|v| v.as_bool()) {
        config.reach_enabled = value;
    }
    if let Some(value) = object.get("reach").and_then(|v| v.as_f64()) {
        config.reach = value as f32;
    }
    if let Some(value) = object.get("chance_enabled").and_then(|v| v.as_bool()) {
        config.chance_enabled = value;
    }
    if let Some(value) = object.get("chance").and_then(|v| v.as_f64()) {
        config.chance = value as f32;
    }
    if let Some(value) = object.get("chance_seconds").and_then(|v| v.as_f64()) {
        config.chance_seconds = value as f32;
    } else if let Some(value) = object.get("reach_frames").and_then(|v| v.as_f64()) {
        config.chance_seconds = (value as f32 / 20.0).clamp(SECONDS_MIN, SECONDS_MAX);
    }
    if let Some(value) = object.get("left_enabled").and_then(|v| v.as_bool()) {
        config.left_enabled = value;
    }
    if let Some(value) = object.get("left_min_cps").and_then(|v| v.as_f64()) {
        config.left_min_cps = value as f32;
    }
    if let Some(value) = object.get("left_max_cps").and_then(|v| v.as_f64()) {
        config.left_max_cps = value as f32;
    }
    if let Some(value) = object.get("right_enabled").and_then(|v| v.as_bool()) {
        config.right_enabled = value;
    }
    if let Some(value) = object.get("right_min_cps").and_then(|v| v.as_f64()) {
        config.right_min_cps = value as f32;
    }
    if let Some(value) = object.get("right_max_cps").and_then(|v| v.as_f64()) {
        config.right_max_cps = value as f32;
    }
    if let Some(value) = object.get("player_esp").and_then(|v| v.as_bool()) {
        config.player_esp = value;
    }
    if let Some(value) = object.get("esp_hue").and_then(|v| v.as_f64()) {
        config.esp_hue = value as f32;
    }
    if let Some(value) = object.get("esp_width").and_then(|v| v.as_f64()) {
        config.esp_width = value as f32;
    }
    if let Some(value) = object.get("jitter_enabled").and_then(|v| v.as_bool()) {
        config.jitter_enabled = value;
    }
    if let Some(value) = object.get("jitter_amount").and_then(|v| v.as_f64()) {
        config.jitter_amount = value as f32;
    }
    if let Some(value) = object.get("jitter_chance").and_then(|v| v.as_f64()) {
        config.jitter_chance = value as f32;
    }
    if let Some(value) = object.get("wtap_random").and_then(|v| v.as_f64()) {
        config.wtap_random = value as f32;
    }
    if let Some(value) = object.get("stap_random").and_then(|v| v.as_f64()) {
        config.stap_random = value as f32;
    }
    if let Some(value) = object.get("wtap_enabled").and_then(|v| v.as_bool()) {
        config.wtap_enabled = value;
    }
    if let Some(value) = object.get("stap_enabled").and_then(|v| v.as_bool()) {
        config.stap_enabled = value;
    }
    if let Some(value) = object.get("aim_enabled").and_then(|v| v.as_bool()) {
        config.aim_enabled = value;
    }
    if let Some(value) = object.get("aim_on_attack").and_then(|v| v.as_bool()) {
        config.aim_on_attack = value;
    }
    if let Some(value) = object.get("teams_enabled").and_then(|v| v.as_bool()) {
        config.teams_enabled = value;
    }
    if let Some(value) = object.get("excluded").and_then(|v| v.as_array()) {
        config.excluded = value
            .iter()
            .filter_map(|name| name.as_str().map(str::to_owned))
            .collect();
    }
    for (key, field) in [
        ("aim_range", &mut config.aim_range),
        ("aim_fov", &mut config.aim_fov),
        ("aim_smooth", &mut config.aim_smooth),
    ] {
        if let Some(value) = object.get(key).and_then(|v| v.as_f64()) {
            *field = value as f32;
        }
    }
    if let Some(value) = object.get("xray_enabled").and_then(|v| v.as_bool()) {
        config.xray_enabled = value;
    }
    if let Some(value) = object.get("chest_enabled").and_then(|v| v.as_bool()) {
        config.chest_enabled = value;
    }
    if let Some(value) = object.get("chest_width").and_then(|v| v.as_f64()) {
        config.chest_width = value as f32;
    }
    for (key, field) in [
        ("trail_hue", &mut config.trail_hue),
        ("esp_distance", &mut config.esp_distance),
        ("trail_width", &mut config.trail_width),
    ] {
        if let Some(value) = object.get(key).and_then(|v| v.as_f64()) {
            *field = value as f32;
        }
    }
    if let Some(value) = object.get("trail_enabled").and_then(|v| v.as_bool()) {
        config.trail_enabled = value;
    }
    if let Some(value) = object.get("antiafk_enabled").and_then(|v| v.as_bool()) {
        config.antiafk_enabled = value;
    }
    if let Some(value) = object.get("antiafk_seconds").and_then(|v| v.as_f64()) {
        config.antiafk_seconds = value as f32;
    }
    if let Some(value) = object.get("open_key").and_then(|v| v.as_str()) {
        config.open_key = value.to_owned();
    }
    if let Some(value) = object.get("combat_collapsed").and_then(|v| v.as_bool()) {
        config.combat_collapsed = value;
    }
    if let Some(value) = object.get("visuals_collapsed").and_then(|v| v.as_bool()) {
        config.visuals_collapsed = value;
    }
    if let Some(value) = object.get("misc_collapsed").and_then(|v| v.as_bool()) {
        config.misc_collapsed = value;
    }
    if let Some(value) = object.get("config_collapsed").and_then(|v| v.as_bool()) {
        config.config_collapsed = value;
    }
}

fn settings_json(config: &Config) -> String {
    serde_json::json!({
        "version": VERSION,
        "enabled": config.enabled,
        "reach_enabled": config.reach_enabled,
        "reach": config.reach,
        "chance_enabled": config.chance_enabled,
        "chance": config.chance,
        "chance_seconds": config.chance_seconds,
        "left_enabled": config.left_enabled,
        "left_min_cps": config.left_min_cps,
        "left_max_cps": config.left_max_cps,
        "right_enabled": config.right_enabled,
        "right_min_cps": config.right_min_cps,
        "right_max_cps": config.right_max_cps,
        "player_esp": config.player_esp,
        "esp_hue": config.esp_hue,
        "esp_width": config.esp_width,
        "jitter_enabled": config.jitter_enabled,
        "jitter_amount": config.jitter_amount,
        "jitter_chance": config.jitter_chance,
        "wtap_random": config.wtap_random,
        "stap_random": config.stap_random,
        "wtap_enabled": config.wtap_enabled,
        "stap_enabled": config.stap_enabled,
        "aim_enabled": config.aim_enabled,
        "aim_range": config.aim_range,
        "aim_fov": config.aim_fov,
        "aim_smooth": config.aim_smooth,
        "aim_on_attack": config.aim_on_attack,
        "teams_enabled": config.teams_enabled,
        "excluded": config.excluded,
        "xray_enabled": config.xray_enabled,
        "chest_enabled": config.chest_enabled,
        "chest_width": config.chest_width,
        "trail_hue": config.trail_hue,
        "trail_width": config.trail_width,
        "esp_distance": config.esp_distance,
        "trail_enabled": config.trail_enabled,
        "antiafk_enabled": config.antiafk_enabled,
        "antiafk_seconds": config.antiafk_seconds,
        "open_key": config.open_key.as_str(),
        "combat_collapsed": config.combat_collapsed,
        "visuals_collapsed": config.visuals_collapsed,
        "misc_collapsed": config.misc_collapsed,
        "config_collapsed": config.config_collapsed,
    })
    .to_string()
}

fn save_config(config: &Config) {
    let _ = settings::save(&settings_json(config));
}

fn normalize(config: &mut Config) {
    config.reach = config
        .reach
        .clamp(REACH_MIN, mod_api::MAX_ENTITY_REACH_BLOCKS);
    config.chance = config.chance.clamp(0.0, CHANCE_MAX);
    config.chance_seconds = config.chance_seconds.clamp(SECONDS_MIN, SECONDS_MAX);
    config.left_min_cps = config.left_min_cps.clamp(CPS_MIN, CPS_MAX);
    config.left_max_cps = config.left_max_cps.clamp(CPS_MIN, CPS_MAX);
    config.right_min_cps = config.right_min_cps.clamp(CPS_MIN, CPS_MAX);
    config.right_max_cps = config.right_max_cps.clamp(CPS_MIN, CPS_MAX);
    if config.open_key.eq_ignore_ascii_case("none") || !control_key_valid(&config.open_key) {
        config.open_key.clear();
    }
    config.esp_hue = config.esp_hue.rem_euclid(360.0);
    config.esp_width = config.esp_width.clamp(0.5, 8.0);
    config.jitter_amount = config.jitter_amount.clamp(0.0, 100.0);
    config.jitter_chance = config.jitter_chance.clamp(0.0, 100.0);
    config.wtap_random = config.wtap_random.clamp(0.0, 100.0);
    config.stap_random = config.stap_random.clamp(0.0, 100.0);
    config.aim_range = config.aim_range.clamp(1.0, 64.0);
    config.aim_fov = config.aim_fov.clamp(5.0, 180.0);
    config.aim_smooth = config.aim_smooth.clamp(1.0, 100.0);
    config.excluded.truncate(32);
    for name in &mut config.excluded {
        name.truncate(24);
    }
    let mut seen = std::collections::HashSet::new();
    config
        .excluded
        .retain(|name| seen.insert(name.to_lowercase()));
    config.chest_width = config.chest_width.clamp(0.5, 8.0);
    config.trail_hue = config.trail_hue.rem_euclid(360.0);
    config.trail_width = config.trail_width.clamp(0.02, 1.0);
    config.esp_distance = config.esp_distance.clamp(16.0, 128.0);
    config.antiafk_seconds = config.antiafk_seconds.clamp(10.0, 600.0);
}

/// HSV hue (0–360) to a fully saturated unit colour for ESP outlines.
fn hue_rgb(hue: f32) -> (f32, f32, f32) {
    let h = hue.rem_euclid(360.0) / 60.0;
    let x = 1.0 - (h % 2.0 - 1.0).abs();
    match h.floor() as i32 {
        0 => (1.0, x, 0.0),
        1 => (x, 1.0, 0.0),
        2 => (0.0, 1.0, x),
        3 => (0.0, x, 1.0),
        4 => (x, 0.0, 1.0),
        _ => (1.0, 0.0, x),
    }
}

const BOX_CORNERS: [(f32, f32, f32); 8] = [
    (-0.5, -0.5, -0.5),
    (0.5, -0.5, -0.5),
    (0.5, 0.5, -0.5),
    (-0.5, 0.5, -0.5),
    (-0.5, -0.5, 0.5),
    (0.5, -0.5, 0.5),
    (0.5, 0.5, 0.5),
    (-0.5, 0.5, 0.5),
];

/// One continuous walk covering all twelve cube edges; repeats are harmless overlaps.
const BOX_WALK: [usize; 17] = [0, 1, 5, 4, 0, 3, 2, 6, 7, 4, 5, 6, 2, 1, 0, 3, 7];

fn polyline_vertex(x: f32, y: f32, z: f32) -> world_draw::Vertex {
    world_draw::Vertex {
        position: (x, y, z),
        color: (1.0, 1.0, 1.0, 1.0),
        uv: (0.0, 0.0),
        data: (0.0, 0.0, 0.0, 0.0),
    }
}

/// The ESP wireframe: a unit-cube outline as one open polyline.
fn box_wire() -> world_draw::Polyline {
    world_draw::Polyline {
        vertices: BOX_WALK
            .iter()
            .map(|index| {
                let (x, y, z) = BOX_CORNERS[*index];
                polyline_vertex(x, y, z)
            })
            .collect(),
        closed: false,
    }
}

fn upload_geometry(spec: world_draw::GeometrySpec) -> Option<world_draw::Handle> {
    world_draw::create_geometry(&spec).ok()
}

/// One world-space line placement shared by ESP boxes and tracers.
fn line_instance(
    handle: world_draw::Handle,
    dimension: i32,
    origin: (f64, f64, f64),
    transform: world_draw::Transform,
    tint: (f32, f32, f32, f32),
    depth: world_draw::Depth,
    width: f32,
) -> world_draw::Instance {
    world_draw::Instance {
        geometry: handle,
        material: None,
        clip: None,
        params: mod_api::materials::Preset::default().0.to_vec(),
        anchor: world_draw::Anchor::World(world_draw::WorldAnchor {
            dimension,
            origin,
        }),
        transform,
        tint,
        depth,
        blend: world_draw::Blend::Premultiplied,
        width,
        width_mode: world_draw::WidthMode::Pixels,
        join: world_draw::Join::Round,
        cap: world_draw::Cap::Round,
    }
}

/// ESP outline fitted to an actor bound: anchor at the bound's minimum corner,
/// unit wire scaled to the bound's extents and shifted by half of them.
fn esp_instance(
    handle: world_draw::Handle,
    dimension: i32,
    bounds: &player_state::Bounds,
    tint: (f32, f32, f32, f32),
    width: f32,
) -> Option<world_draw::Instance> {
    let size = (
        bounds.max.0 - bounds.min.0,
        bounds.max.1 - bounds.min.1,
        bounds.max.2 - bounds.min.2,
    );
    if !size.0.is_finite()
        || !size.1.is_finite()
        || !size.2.is_finite()
        || size.0 <= 0.0
        || size.1 <= 0.0
        || size.2 <= 0.0
        || ![bounds.min.0, bounds.min.1, bounds.min.2, bounds.max.0, bounds.max.1, bounds.max.2]
            .iter()
            .all(|v| v.is_finite())
    {
        return None;
    }
    Some(line_instance(
        handle,
        dimension,
        (
            bounds.min.0 as f64,
            bounds.min.1 as f64,
            bounds.min.2 as f64,
        ),
        world_draw::Transform {
            translation: (size.0 * 0.5, size.1 * 0.5, size.2 * 0.5),
            rotation: (0.0, 0.0, 0.0, 1.0),
            scale: size,
        },
        tint,
        world_draw::Depth::Always,
        width,
    ))
}

/// Ore identifiers for the X-Ray scan (both stone and deepslate variants).
const ORE_IDS: [&str; 8] = [
    "minecraft:coal_ore",
    "minecraft:deepslate_coal_ore",
    "minecraft:iron_ore",
    "minecraft:deepslate_iron_ore",
    "minecraft:gold_ore",
    "minecraft:deepslate_gold_ore",
    "minecraft:diamond_ore",
    "minecraft:deepslate_diamond_ore",
];

/// Container scans: brown wood-type containers share one subscription and
/// ender chests get their own purple group, staying inside the
/// `MAX_TERRAIN_QUERIES` budget shared with the ore scan.
const CHEST_SCANS: [(&str, u8, &[&str]); 2] = [
    (
        "wood",
        0,
        &[
            "minecraft:chest",
            "minecraft:trapped_chest",
            "minecraft:barrel",
            "minecraft:undyed_shulker_box",
            "minecraft:white_shulker_box",
            "minecraft:orange_shulker_box",
            "minecraft:magenta_shulker_box",
            "minecraft:light_blue_shulker_box",
        ],
    ),
    ("ender", 1, &["minecraft:ender_chest"]),
];

const SCAN_RANGE: f32 = 48.0;
const SCAN_LIMIT: u32 = 64;
const MAX_FOUND_DRAW: usize = 96;
const TRAIL_MAX: usize = 60;
const TRAIL_STEP: f32 = 0.12;
const WTAP_SECONDS: f32 = 0.12;
const STAP_SECONDS: f32 = 0.08;
const TAP_REACH: f64 = 8.0;
const TEAMS_REACH: f64 = 48.0;

/// Combat assists and the teams middle-click toggle. Returns true when config changed.
fn update_combat(
    state: &mut State,
    gameplay_active: bool,
    seconds: f32,
    attack_edge: bool,
    attack_now: bool,
) -> bool {
    let config = &state.config;

    // Jitter: a presentation-only view tilt while attacking; each frame rolls
    // against the chance so the shake flickers on and off like a real jitter.
    let jitter_on = config.enabled
        && config.jitter_enabled
        && gameplay_active
        && attack_now
        && rand_f32(&mut state.rand) * 100.0 <= config.jitter_chance;
    if jitter_on {
        state.jitter_time += seconds * 20.0;
    }
    let tilt = if jitter_on {
        let amp = config.jitter_amount * 0.06;
        let t = state.jitter_time;
        Some(camera::ViewTilt {
            roll: t.sin() * amp,
            pitch: (t * 1.7).cos() * amp * 0.5,
            suppress_hurt_shake: false,
        })
    } else {
        None
    };
    let _ = camera::set_view_tilt(tilt);

    // W-Tap / S-Tap pulses on attack edges that land on a player hitbox,
    // with randomized durations.
    if config.enabled
        && gameplay_active
        && attack_edge
        && crosshair_on_player(&config.excluded)
    {
        if config.wtap_enabled {
            state.wtap_left = WTAP_SECONDS * rand_range(&mut state.rand, config.wtap_random);
        }
        if config.stap_enabled {
            state.stap_left = STAP_SECONDS * rand_range(&mut state.rand, config.stap_random);
        }
    }
    state.wtap_left = (state.wtap_left - seconds).max(0.0);
    state.stap_left = (state.stap_left - seconds).max(0.0);

    // Movement vector: W-Tap cuts forward input briefly (keeping strafe),
    // S-Tap holds sneak. Pulses re-arm on every clicker hit.
    let mut vector = None;
    if config.enabled && gameplay_active {
        if state.wtap_left > 0.0 {
            let right = gameplay::read_movement_input()
                .ok()
                .flatten()
                .map(|input| input.right)
                .unwrap_or(0.0);
            vector = Some(gameplay::MovementInput {
                right,
                forward: 0.0,
                jump: false,
                sneak: false,
                sprint: false,
            });
        } else if state.stap_left > 0.0 {
            vector = Some(gameplay::MovementInput {
                right: 0.0,
                forward: 0.5,
                jump: false,
                sneak: true,
                sprint: false,
            });
        }
    }
    let _ = gameplay::set_movement_input(vector);

    update_aimbot(state, gameplay_active, attack_now);
    false
}

/// Smooth aim assist: rotates the real view toward the nearest player inside
/// the configured range and field of view. `gameplay::rotate` deltas share the
/// snapshot's actor YXZ euler (yaw left, pitch up), so aim math stays in that
/// convention; the host clamps each frame's total delta.
fn update_aimbot(state: &mut State, gameplay_active: bool, attack_now: bool) {
    let config = &state.config;
    if !(config.enabled && config.aim_enabled && gameplay_active)
        || (config.aim_on_attack && !attack_now)
    {
        return;
    }
    let Ok(Some(snapshot)) = gameplay::read_frame() else {
        return;
    };
    let Ok(actors) = player_state::read_actors() else {
        return;
    };
    let eye = [
        snapshot.eye.x as f64,
        snapshot.eye.y as f64,
        snapshot.eye.z as f64,
    ];
    let (sy, cy) = snapshot.yaw.sin_cos();
    let (sp, cp) = snapshot.pitch.sin_cos();
    // Forward for the view euler: (-sin yaw * cos pitch, sin pitch, -cos yaw * cos pitch).
    let forward = [-(sy * cp) as f64, sp as f64, -(cy * cp) as f64];
    let range_sq = (config.aim_range as f64) * (config.aim_range as f64);
    let fov_cos = (config.aim_fov as f64).to_radians().cos();
    let mut best: Option<([f64; 3], f64)> = None;
    for actor in actors.iter().filter(|actor| {
        actor.player
            && !actor.invisible
            && actor.dimension == snapshot.dimension
            && !is_excluded(&config.excluded, &actor.name)
    }) {
        // Aim at the upper chest/head of the first hitbox, else body center.
        let (tx, ty, tz) = if let Some(bounds) = actor.boxes.first() {
            let height = bounds.max.1 - bounds.min.1;
            (
                (bounds.min.0 + bounds.max.0) * 0.5,
                bounds.max.1 - height * 0.15,
                (bounds.min.2 + bounds.max.2) * 0.5,
            )
        } else {
            (actor.position.0, actor.position.1 + 1.5, actor.position.2)
        };
        let d = [tx as f64 - eye[0], ty as f64 - eye[1], tz as f64 - eye[2]];
        let dist_sq = d[0] * d[0] + d[1] * d[1] + d[2] * d[2];
        if dist_sq > range_sq || dist_sq < 1e-6 {
            continue;
        }
        let dist = dist_sq.sqrt();
        let dir = [d[0] / dist, d[1] / dist, d[2] / dist];
        let dot = (forward[0] * dir[0] + forward[1] * dir[1] + forward[2] * dir[2])
            .clamp(-1.0, 1.0);
        if dot < fov_cos {
            continue;
        }
        if best.is_none_or(|(_, best_dist)| dist < best_dist) {
            best = Some(([dir[0], dir[1], dir[2]], dist));
        }
    }
    let Some(([dx, dy, dz], _)) = best else {
        return;
    };
    let horizontal = (dx * dx + dz * dz).sqrt();
    let yaw_des = (-dx).atan2(-dz);
    let pitch_des = dy.atan2(horizontal);
    let mut delta_yaw = yaw_des - snapshot.yaw as f64;
    while delta_yaw > std::f64::consts::PI {
        delta_yaw -= std::f64::consts::TAU;
    }
    while delta_yaw < -std::f64::consts::PI {
        delta_yaw += std::f64::consts::TAU;
    }
    let delta_pitch = pitch_des - snapshot.pitch as f64;
    let smooth = (config.aim_smooth / 100.0).clamp(0.01, 1.0) as f64;
    // Stay inside the host's per-frame camera delta bound.
    let limit = mod_api::MAX_CAMERA_DELTA_RADIANS as f64 * 0.95;
    let dyaw = (delta_yaw * smooth).clamp(-limit, limit) as f32;
    let dpitch = (delta_pitch * smooth).clamp(-limit, limit) as f32;
    if dyaw != 0.0 || dpitch != 0.0 {
        let _ = gameplay::rotate(dyaw, dpitch);
    }
}

/// xorshift32 PRNG state advanced per call; returns [0,1).
fn rand_f32(rand: &mut u32) -> f32 {
    *rand ^= *rand << 13;
    *rand ^= *rand >> 17;
    *rand ^= *rand << 5;
    (*rand as f32) / (u32::MAX as f32)
}

/// Random pulse-duration multiplier: 1 ± percent/100 * 0.5.
fn rand_range(rand: &mut u32, percent: f32) -> f32 {
    1.0 + (rand_f32(rand) * 2.0 - 1.0) * (percent / 100.0) * 0.5
}

/// Name of the remote player under the crosshair, for the teams toggle.
fn crosshair_player_name() -> Option<String> {
    let (origin, dirs) = crosshair_ray()?;
    let actors = player_state::read_actors().ok()?;
    actors
        .iter()
        .filter(|actor| actor.player)
        .find(|actor| actor_on_ray(actor, origin, &dirs, TEAMS_REACH))
        .map(|actor| actor.name.clone())
}

/// True when the view ray passes through a remote player's hitbox, skipping
/// anyone on the teams exclude list.
fn crosshair_on_player(excluded: &[String]) -> bool {
    crosshair_ray()
        .and_then(|(origin, dirs)| {
            player_state::read_actors()
                .ok()
                .map(|actors| (origin, dirs, actors))
        })
        .is_some_and(|(origin, dirs, actors)| {
            actors
                .iter()
                .filter(|actor| actor.player && !is_excluded(excluded, &actor.name))
                .any(|actor| actor_on_ray(actor, origin, &dirs, TAP_REACH))
        })
}

/// Eye origin and candidate view directions for the snapshot's YXZ euler.
fn crosshair_ray() -> Option<([f64; 3], [[f64; 3]; 2])> {
    let snapshot = gameplay::read_frame().ok()??;
    // Verified view-forward for the snapshot's YXZ euler: pitch positive looks
    // up. The pitch sign is still probed both ways as a safety margin.
    let (sy, cy) = snapshot.yaw.sin_cos();
    let (sp, cp) = snapshot.pitch.sin_cos();
    let dirs = [
        [(-sy * cp) as f64, (sp) as f64, (-cy * cp) as f64],
        [(-sy * cp) as f64, (-sp) as f64, (-cy * cp) as f64],
    ];
    Some((
        [
            snapshot.eye.x as f64,
            snapshot.eye.y as f64,
            snapshot.eye.z as f64,
        ],
        dirs,
    ))
}

/// True when any candidate ray enters one of the actor's boxes (or body fallback).
fn actor_on_ray(
    actor: &player_state::Actor,
    origin: [f64; 3],
    dirs: &[[f64; 3]; 2],
    reach: f64,
) -> bool {
    if actor.boxes.is_empty() {
        let (x, y, z) = actor.position;
        let fallback = player_state::Bounds {
            min: (x - 0.3, y, z - 0.3),
            max: (x + 0.3, y + 1.8, z + 0.3),
        };
        return dirs.iter().any(|dir| {
            ray_hits_box(
                origin,
                *dir,
                [fallback.min.0, fallback.min.1, fallback.min.2],
                [fallback.max.0, fallback.max.1, fallback.max.2],
                reach,
            )
        });
    }
    actor.boxes.iter().any(|bounds| {
        dirs.iter().any(|dir| {
            ray_hits_box(
                origin,
                *dir,
                [bounds.min.0, bounds.min.1, bounds.min.2],
                [bounds.max.0, bounds.max.1, bounds.max.2],
                reach,
            )
        })
    })
}

/// Case-insensitive membership in the persisted exclude list.
fn is_excluded(excluded: &[String], name: &str) -> bool {
    excluded.iter().any(|entry| entry.eq_ignore_ascii_case(name))
}

/// Slab test: does the ray from `origin` along `dir` enter the box within reach?
fn ray_hits_box(
    origin: [f64; 3],
    dir: [f64; 3],
    min: [f32; 3],
    max: [f32; 3],
    reach: f64,
) -> bool {
    let mut near = 0.0f64;
    let mut far = reach;
    for axis in 0..3 {
        let (o, d) = (origin[axis], dir[axis] as f64);
        let (mn, mx) = (min[axis] as f64, max[axis] as f64);
        if d.abs() < 1e-9 {
            if o < mn || o > mx {
                return false;
            }
            continue;
        }
        let mut a = (mn - o) / d;
        let mut b = (mx - o) / d;
        if a > b {
            std::mem::swap(&mut a, &mut b);
        }
        near = near.max(a);
        far = far.min(b);
        if near > far {
            return false;
        }
    }
    true
}

/// Refreshes terrain find-blocks subscriptions and per-frame visual state.
fn update_visuals(
    state: &mut State,
    gameplay_active: bool,
    seconds: f32,
    attack_now: bool,
    use_now: bool,
) {
    let config_enabled = state.config.enabled;

    // Terrain scans: one ore subscription plus chest subscriptions,
    // the full MAX_TERRAIN_QUERIES budget.
    state.found_ores.clear();
    state.found_chests.clear();
    if config_enabled && gameplay_active {
        if let Ok(Some(snapshot)) = gameplay::read_frame() {
            state.scan_dimension = snapshot.dimension;
        }
        if state.config.xray_enabled {
            let ids: Vec<String> = ORE_IDS.iter().map(|id| id.to_string()).collect();
            if let Ok(positions) = terrain::find_blocks(&ids, SCAN_RANGE, SCAN_LIMIT) {
                state.found_ores = positions
                    .iter()
                    .map(|p| (p.x, p.y, p.z))
                    .collect();
            }
        }
        if state.config.chest_enabled {
            for (_name, kind, ids) in CHEST_SCANS {
                let ids: Vec<String> = ids.iter().map(|id| id.to_string()).collect();
                if let Ok(positions) = terrain::find_blocks(&ids, SCAN_RANGE, SCAN_LIMIT) {
                    for p in positions.iter().take(MAX_FOUND_DRAW) {
                        state.found_chests.push((kind, p.x, p.y, p.z));
                    }
                }
            }
        }
    }

    // Trail: sample the eye position into a bounded history.
    if config_enabled && state.config.trail_enabled && gameplay_active {
        state.trail_acc += seconds;
        if state.trail_acc >= TRAIL_STEP {
            state.trail_acc = 0.0;
            if let Ok(Some(snapshot)) = gameplay::read_frame() {
                state.trail.push((
                    snapshot.eye.x,
                    snapshot.eye.y - 0.25,
                    snapshot.eye.z,
                ));
                if state.trail.len() > TRAIL_MAX {
                    state.trail.remove(0);
                }
            }
        }
    } else if !state.config.trail_enabled {
        state.trail.clear();
    }
    let _ = (attack_now, use_now);
}

/// Movement assists: Anti-AFK jump pulses.
fn update_movement(state: &mut State, gameplay_active: bool, seconds: f32) {
    let config = &state.config;

    // Anti-AFK: a jump pulse on the configured interval while in gameplay.
    if config.enabled && config.antiafk_enabled && gameplay_active {
        state.afk_seconds += seconds;
        if state.afk_seconds >= config.antiafk_seconds {
            state.afk_seconds = 0.0;
            let _ = gameplay::pulse_jump();
        }
    } else {
        state.afk_seconds = 0.0;
    }
}

/// Per-frame entry point for every non-drawing module.
fn update_modules(
    state: &mut State,
    gameplay_active: bool,
    seconds: f32,
    attack_edge: bool,
    attack_now: bool,
    use_now: bool,
) -> bool {
    let dirty = update_combat(
        state,
        gameplay_active,
        seconds,
        attack_edge,
        attack_now,
    );
    update_visuals(state, gameplay_active, seconds, attack_now, use_now);
    update_movement(state, gameplay_active, seconds);
    dirty
}

/// Rebuilds this frame's ESP outlines; an empty group clears them.
fn draw_world(state: &mut State) {
    if !state.geometries_ready {
        state.geometries_ready = state
            .esp_geometry
            .is_some_and(|h| matches!(world_draw::geometry_status(h), Ok(world_draw::GeometryState::Ready)));
    }
    let esp_on = state.config.enabled && state.config.player_esp;
    let mut instances = Vec::new();
    let eye = gameplay::read_frame()
        .ok()
        .flatten()
        .map(|snapshot| (snapshot.eye.x, snapshot.eye.y, snapshot.eye.z));
    if esp_on {
        if let Ok(actors) = player_state::read_actors() {
            let (er, eg, eb) = hue_rgb(state.config.esp_hue);
            let esp_tint = (er, eg, eb, 0.7);
            for actor in actors
                .iter()
                .filter(|actor| actor.player)
                .filter(|actor| {
                    eye.is_none_or(|(ex, ey, ez)| {
                        let dx = actor.position.0 - ex;
                        let dy = actor.position.1 - ey;
                        let dz = actor.position.2 - ez;
                        (dx * dx + dy * dy + dz * dz).sqrt() <= state.config.esp_distance
                    })
                })
                .take(MAX_ESP_ACTORS)
            {
                if state.geometries_ready {
                    if let Some(handle) = state.esp_geometry {
                        instances.extend(
                            actor
                                .boxes
                                .iter()
                                .filter_map(|bounds| {
                                    esp_instance(
                                        handle,
                                        actor.dimension,
                                        bounds,
                                        esp_tint,
                                        state.config.esp_width,
                                    )
                                }),
                        );
                    }
                }
            }
        }
    }
    // X-Ray ore outlines and ChestFinder boxes from the terrain scans.
    if state.geometries_ready {
        if let Some(handle) = state.esp_geometry {
            let dimension = state.scan_dimension;
            let width = state.config.chest_width;
            if state.config.enabled && state.config.xray_enabled {
                let (r, g, b) = hue_rgb(state.config.esp_hue);
                for &(x, y, z) in state.found_ores.iter().take(MAX_FOUND_DRAW) {
                    instances.push(block_instance(
                        handle,
                        dimension,
                        x,
                        y,
                        z,
                        (r, g, b, 0.75),
                        width,
                    ));
                }
            }
            if state.config.enabled && state.config.chest_enabled {
                for &(kind, x, y, z) in state.found_chests.iter() {
                    // Fixed palette: wood containers brown, ender chest purple.
                    let (r, g, b) = if kind == 1 {
                        (0.62, 0.32, 0.85)
                    } else {
                        (0.48, 0.32, 0.16)
                    };
                    instances.push(block_instance(
                        handle,
                        dimension,
                        x,
                        y,
                        z,
                        (r, g, b, 0.75),
                        width,
                    ));
                }
            }
        }
    }
    let _ = world_draw::replace_frame_group(ESP_GROUP, &instances);
    draw_ribbons(state);
}

/// One world-space outline around a single terrain block.
fn block_instance(
    handle: world_draw::Handle,
    dimension: i32,
    x: i32,
    y: i32,
    z: i32,
    tint: (f32, f32, f32, f32),
    width: f32,
) -> world_draw::Instance {
    line_instance(
        handle,
        dimension,
        (x as f64, y as f64, z as f64),
        world_draw::Transform {
            translation: (0.5, 0.5, 0.5),
            rotation: (0.0, 0.0, 0.0, 1.0),
            scale: (1.04, 1.04, 1.04),
        },
        tint,
        world_draw::Depth::Always,
        width,
    )
}

/// Trail line as a camera-facing ribbon.
fn draw_ribbons(state: &State) {
    let mut ribbons = Vec::new();
    let trail_on = state.config.enabled && state.config.trail_enabled && state.trail.len() >= 2;
    if trail_on {
        let (r, g, b) = hue_rgb(state.config.trail_hue);
        ribbons.push(render::Ribbon {
            points: state
                .trail
                .iter()
                .map(|&(x, y, z)| gameplay::Vector3 { x, y, z })
                .collect(),
            width: state.config.trail_width,
            color: render::Rgba {
                r,
                g,
                b,
                a: 0.55,
            },
        });
    }
    let _ = render::draw(&render::Primitives {
        decals: Vec::new(),
        ribbons,
        beams: Vec::new(),
        billboards: Vec::new(),
    });
}


/// One row of the settings panel: a muted description under its live control.
struct Row {
    kind: &'static str,
    description: &'static str,
    button: bool,
    bordered: bool,
    group: u8,
}

const fn rowg(
    kind: &'static str,
    description: &'static str,
    button: bool,
    bordered: bool,
    group: u8,
) -> Row {
    Row {
        kind,
        description,
        button,
        bordered,
        group,
    }
}

const ROWS: &[Row] = &[
    // Column 0: Combat.
    rowg("toggle", "Custom attack reach distance.", false, true, 1),
    rowg("slider", "Attack distance in blocks.", false, true, 1),
    rowg("toggle", "Boost reach on random presses.", false, true, 1),
    rowg("slider", "Percent of presses boosted.", false, true, 1),
    rowg("slider", "Seconds the boost lasts.", false, true, 1),
    rowg("toggle", "Auto attack clicks while held.", false, true, 2),
    rowg("slider", "Slowest left-click rate (CPS).", false, true, 2),
    rowg("slider", "Fastest left-click rate (CPS).", false, true, 2),
    rowg("toggle", "Auto use clicks while held.", false, true, 2),
    rowg("slider", "Slowest right-click rate (CPS).", false, true, 2),
    rowg("slider", "Fastest right-click rate (CPS).", false, true, 2),
    rowg("toggle", "Screen shake while attacking.", false, true, 3),
    rowg("slider", "Shake strength.", false, true, 3),
    rowg("slider", "Chance jitter procs.", false, true, 3),
    rowg("toggle", "Sprint-reset after hits.", false, true, 4),
    rowg("slider", "W-Tap timing random.", false, true, 4),
    rowg("toggle", "Sneak-tap after hits.", false, true, 4),
    rowg("slider", "S-Tap timing random.", false, true, 4),
    rowg("toggle", "Smooth aim at players.", false, true, 5),
    rowg("slider", "Aim range in blocks.", false, true, 5),
    rowg("slider", "Aim field of view.", false, true, 5),
    rowg("slider", "Aim smoothing speed.", false, true, 5),
    rowg("toggle", "Aim only while attacking.", false, true, 5),
    rowg("toggle", "Middle-click exclude list.", false, true, 6),
    rowg("button", "Clear excluded players.", true, false, 6),
    // Column 1: Visual.
    rowg("toggle", "Draw boxes around other players.", false, true, 1),
    rowg("slider", "ESP outline color (hue).", false, true, 1),
    rowg("slider", "ESP outline thickness.", false, true, 1),
    rowg("slider", "ESP render distance.", false, true, 1),
    rowg("toggle", "Highlight ore blocks.", false, true, 2),
    rowg("toggle", "Highlight containers.", false, true, 3),
    rowg("slider", "Container outline thickness.", false, true, 3),
    rowg("toggle", "Line trail behind you.", false, true, 4),
    rowg("slider", "Trail color (hue).", false, true, 4),
    rowg("slider", "Trail width.", false, true, 4),
    // Column 2: Misc.
    rowg("toggle", "Periodic jump anti-AFK.", false, true, 1),
    rowg("slider", "Seconds between jumps.", false, true, 1),
    // Column 3: Config.
    rowg("toggle", "Master switch for the whole mod.", false, true, 1),
    rowg("keybind", "Click, then press a key.", false, false, 2),
    rowg("button", "Write settings to disk now.", true, false, 3),
    rowg("button", "Restore every default.", true, false, 3),
];

/// Formats a slider value as a plain JSON number. Fixed-point arithmetic keeps the
/// per-rebuild cost low: Rust's float `Display` is far too expensive for frame fuel.
fn num(v: f32) -> String {
    if !v.is_finite() {
        return "0.0".to_owned();
    }
    let scaled = (v * 1000.0).round() as i64;
    let int = scaled.div_euclid(1000);
    let frac = scaled.rem_euclid(1000);
    if frac == 0 {
        format!("{int}.0")
    } else {
        format!("{int}.{frac:03}")
    }
}

fn def_toggle(id: &str, label: &str, value: bool) -> String {
    format!(
        "{{\"kind\":\"toggle\",\"id\":\"{id}\",\"label\":\"{label}\",\"value\":{}}}",
        if value { "true" } else { "false" }
    )
}

fn def_slider(id: &str, label: &str, value: f32, min: f32, max: f32, step: f32) -> String {
    format!(
        "{{\"kind\":\"slider\",\"id\":\"{id}\",\"label\":\"{label}\",\"value\":{},\"min\":{},\"max\":{},\"step\":{}}}",
        num(value),
        num(min),
        num(max),
        num(step)
    )
}

fn def_button(id: &str, label: &str) -> String {
    format!("{{\"kind\":\"button\",\"id\":\"{id}\",\"label\":\"{label}\"}}")
}

fn def_keybind(id: &str, label: &str, key: &str) -> String {
    format!(
        "{{\"kind\":\"keybind\",\"id\":\"{id}\",\"label\":\"{label}\",\"key\":\"{}\",\"capturing\":false}}",
        escape_json(key)
    )
}

/// The controls array as one JSON string; order is the control index contract.
fn control_defs_json(config: &Config) -> String {
    let c = config;
    let hue = |id: &str, label: &str, value: f32| {
        def_slider(id, label, value, 0.0, HUE_MAX, 1.0)
    };
    let mut defs = vec![
        // Column 0: Combat.
        def_toggle("reach_enabled", "Reach boost", c.reach_enabled),
        def_slider("reach", "Attack reach", c.reach, REACH_MIN, mod_api::MAX_ENTITY_REACH_BLOCKS, 0.1),
        def_toggle("chance_enabled", "Chance mode", c.chance_enabled),
        def_slider("chance", "Chance (%)", c.chance, 0.0, CHANCE_MAX, 1.0),
        def_slider("chance_seconds", "Chance duration", c.chance_seconds, SECONDS_MIN, SECONDS_MAX, 0.1),
        def_toggle("left_enabled", "Left clicker", c.left_enabled),
        def_slider("left_min_cps", "Left min CPS", c.left_min_cps, CPS_MIN, CPS_MAX, 0.5),
        def_slider("left_max_cps", "Left max CPS", c.left_max_cps, CPS_MIN, CPS_MAX, 0.5),
        def_toggle("right_enabled", "Right clicker", c.right_enabled),
        def_slider("right_min_cps", "Right min CPS", c.right_min_cps, CPS_MIN, CPS_MAX, 0.5),
        def_slider("right_max_cps", "Right max CPS", c.right_max_cps, CPS_MIN, CPS_MAX, 0.5),
        def_toggle("jitter_enabled", "Jitter", c.jitter_enabled),
        def_slider("jitter_amount", "Jitter strength", c.jitter_amount, 0.0, 100.0, 1.0),
        def_slider("jitter_chance", "Jitter chance", c.jitter_chance, 0.0, 100.0, 1.0),
        def_toggle("wtap_enabled", "W-Tap", c.wtap_enabled),
        def_slider("wtap_random", "W-Tap random", c.wtap_random, 0.0, 100.0, 1.0),
        def_toggle("stap_enabled", "S-Tap", c.stap_enabled),
        def_slider("stap_random", "S-Tap random", c.stap_random, 0.0, 100.0, 1.0),
        def_toggle("aim_enabled", "Aimbot", c.aim_enabled),
        def_slider("aim_range", "Aim range", c.aim_range, 1.0, 64.0, 0.5),
        def_slider("aim_fov", "Aim FOV", c.aim_fov, 5.0, 180.0, 5.0),
        def_slider("aim_smooth", "Aim speed", c.aim_smooth, 1.0, 100.0, 1.0),
        def_toggle("aim_on_attack", "Aim on attack", c.aim_on_attack),
        def_toggle("teams_enabled", "Teams", c.teams_enabled),
        def_button("clear_excludes", "Clear list"),
        // Column 1: Visual.
        def_toggle("player_esp", "Player ESP", c.player_esp),
        hue("esp_hue", "ESP color", c.esp_hue),
        def_slider("esp_width", "ESP width", c.esp_width, 0.5, 8.0, 0.5),
        def_slider("esp_distance", "ESP distance", c.esp_distance, 16.0, 128.0, 4.0),
        def_toggle("xray_enabled", "X-Ray", c.xray_enabled),
        def_toggle("chest_enabled", "ChestFinder", c.chest_enabled),
        def_slider("chest_width", "Chest width", c.chest_width, 0.5, 8.0, 0.5),
        def_toggle("trail_enabled", "Trail", c.trail_enabled),
        hue("trail_hue", "Trail color", c.trail_hue),
        def_slider("trail_width", "Trail width", c.trail_width, 0.02, 1.0, 0.02),
        // Column 2: Misc.
        def_toggle("antiafk_enabled", "Anti-AFK", c.antiafk_enabled),
        def_slider("antiafk_seconds", "AFK interval", c.antiafk_seconds, 10.0, 600.0, 5.0),
        // Column 3: Config.
        def_toggle("enabled", "Mod enabled", c.enabled),
        def_keybind("open_key", "Open key", &c.open_key),
        def_button("save", "Save"),
        def_button("reset", "Reset defaults"),
        // Stateless collapse buttons behind the column headers.
        def_button("collapse_0", "Toggle combat column"),
        def_button("collapse_1", "Toggle visual column"),
        def_button("collapse_2", "Toggle misc column"),
        def_button("collapse_3", "Toggle config column"),
    ];
    // Per-name delete buttons inside the scrollable excluded-names card.
    for index in 0..32 {
        defs.push(def_button(
            &format!("exclude_del_{index}"),
            &format!("Remove excluded player {}", index + 1),
        ));
    }
    format!("[{}]", defs.join(","))
}

fn rounded(size: [f64; 2], offset: [f64; 2], radius: f64, color: [f64; 4]) -> serde_json::Value {
    serde_json::json!({
        "type":"custom","renderer":"cinnabar_rounded_rectangle",
        "size":size,"offset":offset,
        "anchor_from":"top_left","anchor_to":"top_left",
        "radius":radius,"color":color
    })
}

fn label(
    name: &str,
    text: &str,
    size: [f64; 2],
    offset: [f64; 2],
    color: [f64; 4],
    scale: f64,
) -> serde_json::Value {
    serde_json::json!({
        "type":"label","text":text,"size":size,"offset":offset,
        "anchor_from":"top_left","anchor_to":"top_left",
        "text_alignment":"left","color":color,"shadow":false,
        "clip_children":true,"hide_hyphen":true,"localize":false,
        "font_scale_factor":scale,
        "bindings":[{"binding_name":name}]
    })
}

fn static_label(
    text: &str,
    size: [f64; 2],
    offset: [f64; 2],
    color: [f64; 4],
    scale: f64,
) -> serde_json::Value {
    let mut node = label("#unused", text, size, offset, color, scale);
    node.as_object_mut()
        .expect("label object")
        .remove("bindings");
    node
}

/// A rounded rect whose single scalar property tracks a `#row_i_*` data binding.
fn bound_rounded(
    size: [f64; 2],
    offset: [f64; 2],
    radius: f64,
    color: [f64; 4],
    binding: &str,
    override_: &str,
) -> serde_json::Value {
    let mut node = rounded(size, offset, radius, color);
    node["bindings"] = serde_json::json!([{
        "binding_name":binding,"binding_name_override":override_
    }]);
    node
}

const ROW_CELL_WIDTH: f64 = 44.0;

/// The on/off switch drawn on toggle rows from the host's per-control bindings.
fn switch_node(index: usize, width: f64) -> serde_json::Value {
    serde_json::json!({"switch":{
        "type":"panel","size":[22,13],"offset":[width - 30.0,15.0],
        "anchor_from":"top_left","anchor_to":"top_left",
        "controls":[
            {"frame":rounded([24.0,15.0],[-1.0,-1.0],7.0,COLOR_BORDER)},
            {"track_off":bound_rounded([22.0,13.0],[0.0,0.0],6.5,COLOR_TRACK_OFF,
                &format!("#row_{index}_toggle_disabled"),"#visible")},
            {"track_on":bound_rounded([22.0,13.0],[0.0,0.0],6.5,COLOR_TRACK_ON,
                &format!("#row_{index}_toggle_enabled"),"#visible")},
            {"knob":bound_rounded([9.0,9.0],[1.5,2.0],4.5,COLOR_KNOB,
                &format!("#row_{index}_knob_offset"),"#offset")}
        ]
    }})
}

/// The outlined track and fill bar drawn on slider rows from `#row_i_fill`.
fn slider_node(index: usize, width: f64) -> serde_json::Value {
    let track = width - 16.0;
    serde_json::json!({"slider":{
        "type":"panel","size":[track,11],"offset":[8,31],
        "anchor_from":"top_left","anchor_to":"top_left",
        "controls":[
            {"frame":rounded([track + 2.0,13.0],[-1.0,-1.0],6.5,COLOR_BORDER)},
            {"track":rounded([track,11.0],[0.0,0.0],5.5,COLOR_TRACK)},
            {"fill_area":{"type":"panel","size":[track,11],"offset":[0,0],
                "anchor_from":"top_left","anchor_to":"top_left",
                "controls":[{"fill":bound_rounded(
                    [track,11.0],[0.0,0.0],5.5,COLOR_ACCENT,
                    &format!("#row_{index}_fill"),"#size_binding_x"
                )}]
            }}
        ]
    }})
}

fn row_node(index: usize, x: f64, y: f64, width: f64, row: &Row) -> serde_json::Value {
    let label_name = format!("#row_{index}_label");
    let value_name = format!("#row_{index}_value");
    let (background, hover, pressed) = if row.button {
        (COLOR_BUTTON, COLOR_BUTTON_HOVER, COLOR_BUTTON_PRESSED)
    } else {
        (COLOR_ROW, COLOR_ROW_HOVER, COLOR_ROW_PRESSED)
    };
    let mut children = Vec::new();
    if row.bordered {
        children.push(serde_json::json!({
            "frame":rounded([width + 2.0, ROW_CELL_WIDTH + 2.0], [-1.0, -1.0], 7.0, COLOR_BORDER)
        }));
    }
    for (name, color) in [
        ("bg", background),
        ("bg_hover", hover),
        ("bg_pressed", pressed),
    ] {
        children.push(serde_json::json!({
            name:rounded([width, ROW_CELL_WIDTH], [0.0, 0.0], 6.0, color)
        }));
    }
    match row.kind {
        "toggle" => children.push(switch_node(index, width)),
        "slider" => children.push(slider_node(index, width)),
        _ => {}
    }
    let label_width = if row.kind == "toggle" {
        width - 40.0
    } else {
        width - 72.0
    };
    let label_scale = if row.kind == "toggle" { 0.72 } else { 0.6 };
    children.push(serde_json::json!({
        "label":label(&label_name, &label_name, [label_width, 11.0], [8.0, 4.0], COLOR_LABEL, label_scale)
    }));
    if row.kind != "toggle" {
        children.push(serde_json::json!({
            "value":label(&value_name, &value_name, [56.0, 11.0], [width - 64.0, 4.0], COLOR_VALUE, 0.72)
        }));
    }
    children.push(serde_json::json!({
        "description":static_label(row.description, [width - 16.0, 10.0], [8.0, 20.0], COLOR_DESC, 0.62)
    }));
    serde_json::json!({
        "type":"button",
        "size":[width,ROW_CELL_WIDTH],
        "offset":[x,y],
        "anchor_from":"top_left",
        "anchor_to":"top_left",
        "default_control":"bg",
        "hover_control":"bg_hover",
        "pressed_control":"bg_pressed",
        "button_mappings":[{"from_button_id":"button.menu_select","to_button_id":format!("mod.control:{index}"),"mapping_type":"pressed"}],
        "controls":children
    })
}

/// A titled band of rows; `first..first+count` indexes into ROWS/control_defs.
struct ColumnDef {
    title: &'static str,
    first: usize,
    count: usize,
}

const COLUMNS: &[ColumnDef] = &[
    ColumnDef {
        title: "Combat",
        first: 0,
        count: 25,
    },
    ColumnDef {
        title: "Visual",
        first: 25,
        count: 10,
    },
    ColumnDef {
        title: "Misc",
        first: 35,
        count: 2,
    },
    ColumnDef {
        title: "Config",
        first: 37,
        count: 4,
    },
];

fn col_x(col: usize) -> f64 {
    COL_X0 + col as f64 * (COL_W + COL_GAP)
}

fn column_collapsed(config: &Config, col: usize) -> bool {
    match col {
        0 => config.combat_collapsed,
        1 => config.visuals_collapsed,
        2 => config.misc_collapsed,
        _ => config.config_collapsed,
    }
}

/// Clickable header bar: title left, expand/collapse glyph right.
fn column_header(col: usize, title: &str, collapsed: bool) -> serde_json::Value {
    let indicator = if collapsed { "+" } else { "–" };
    let mut glyph = static_label(
        indicator,
        [24.0, 16.0],
        [COL_W - 32.0, 7.0],
        COLOR_VALUE,
        0.95,
    );
    glyph["text_alignment"] = serde_json::json!("center");
    serde_json::json!({
        "type":"button","size":[COL_W,COL_HEADER_H],"offset":[0.0,0.0],
        "anchor_from":"top_left","anchor_to":"top_left",
        "default_control":"bg","hover_control":"bg_hover","pressed_control":"bg_pressed",
        "button_mappings":[{"from_button_id":"button.menu_select",
            "to_button_id":format!("mod.control:{}", COLLAPSE_FIRST + col),
            "mapping_type":"pressed"}],
        "controls":[
            {"bg":rounded([COL_W, COL_HEADER_H], [0.0, 0.0], 8.0, COLOR_ROW)},
            {"bg_hover":rounded([COL_W, COL_HEADER_H], [0.0, 0.0], 8.0, COLOR_ROW_HOVER)},
            {"bg_pressed":rounded([COL_W, COL_HEADER_H], [0.0, 0.0], 8.0, COLOR_ROW_PRESSED)},
            {"title":static_label(title, [COL_W - 44.0, 16.0], [10.0, 7.0], COLOR_TITLE, 0.8)},
            {"glyph":glyph}
        ]
    })
}

/// One floating card: rounded background, clickable header, then a scrollable row list.
fn column_node(col: usize, collapsed: bool) -> serde_json::Value {
    let def = &COLUMNS[col];
    let height = if collapsed {
        COL_HEADER_H + 8.0
    } else {
        COL_HEADER_H + COL_BODY_H + 14.0
    };
    let mut controls = vec![
        serde_json::json!({"card":rounded([COL_W, height], [0.0, 0.0], 8.0, COLOR_PANEL)}),
        serde_json::json!({"header":column_header(col, def.title, collapsed)}),
    ];
    if !collapsed {
        let inner_w = COL_W - 16.0;
        let content_h = COL_ROW_Y + def.count as f64 * COL_ROW_PITCH + 8.0;
        let mut rows = Vec::with_capacity(def.count + 8);
        // Group frames behind each run of rows sharing a nonzero group id.
        let mut slot = 0usize;
        while slot < def.count {
            let group = ROWS[def.first + slot].group;
            if group == 0 {
                slot += 1;
                continue;
            }
            let start = slot;
            while slot < def.count && ROWS[def.first + slot].group == group {
                slot += 1;
            }
            let run = slot - start;
            let y = COL_ROW_Y + start as f64 * COL_ROW_PITCH - 5.0;
            let h = run as f64 * COL_ROW_PITCH + ROW_CELL_WIDTH - COL_ROW_PITCH + 10.0;
            rows.push(serde_json::json!({format!("group_{group}"):rounded(
                [inner_w + 8.0, h], [-4.0, y], 9.0, [0.13, 0.15, 0.19, 0.55])}));
        }
        for slot in 0..def.count {
            let index = def.first + slot;
            let mut entry = serde_json::Map::new();
            entry.insert(
                format!("row_{index}"),
                row_node(index, 0.0, COL_ROW_Y + slot as f64 * COL_ROW_PITCH, inner_w, &ROWS[index]),
            );
            rows.push(serde_json::Value::Object(entry));
        }
        controls.push(serde_json::json!({"body":{
            "type":"scroll_view","size":[inner_w, COL_BODY_H],"offset":[8.0, COL_HEADER_H + 4.0],
            "anchor_from":"top_left","anchor_to":"top_left","clip_children":true,
            "scroll_speed":24.0,"scroll_content":"content","scroll_view_port":"viewport",
            "scrollbar_track":"track","scrollbar_box":"thumb",
            "scroll_box_and_track_panel":"bar",
            "controls":[
                {"viewport":{"type":"panel","size":[inner_w, COL_BODY_H],
                    "anchor_from":"top_left","anchor_to":"top_left","clip_children":true,
                    "controls":[{"content":{"type":"panel","size":[inner_w, content_h],
                        "anchor_from":"top_left","anchor_to":"top_left","controls":rows}}]}},
                {"bar":{"type":"panel","size":[4.0, COL_BODY_H],
                    "anchor_from":"top_right","anchor_to":"top_right",
                    "controls":[
                        {"track":{"type":"scroll_track","size":[4.0, COL_BODY_H],
                            "anchor_from":"top_left","anchor_to":"top_left","controls":[]}},
                        {"thumb":{"type":"scrollbar_box","size":[4.0,20.0],"draggable":"vertical",
                            "anchor_from":"top_left","anchor_to":"top_left","controls":[
                                {"fill":{"type":"custom","renderer":"cinnabar_rounded_rectangle",
                                    "size":["100%","100%"],"radius":1.0,
                                    "color":[0.6,0.62,0.6,0.5]}}
                            ]}}
                    ]}}
            ]
        }}));
    }
    serde_json::json!({
        "type":"panel","size":[COL_W,height],"offset":[col_x(col),COL_TOP],
        "anchor_from":"top_left","anchor_to":"top_left","clip_children":true,
        "controls":controls
    })
}

/// Cheap `f64` → JSON number for hand-built document fragments; fixed-point
/// avoids Rust's expensive float formatting under frame fuel.
fn jnum(v: f64) -> String {
    if !v.is_finite() {
        return "0.0".to_owned();
    }
    let scaled = (v * 1000.0).round() as i64;
    let int = scaled.div_euclid(1000);
    let frac = scaled.rem_euclid(1000);
    if frac == 0 {
        format!("{int}.0")
    } else {
        format!("{int}.{frac:03}")
    }
}

fn jpair(v: [f64; 2]) -> String {
    format!("[{},{}]", jnum(v[0]), jnum(v[1]))
}

fn jcolor(c: [f64; 4]) -> String {
    format!(
        "[{},{},{},{}]",
        jnum(c[0]),
        jnum(c[1]),
        jnum(c[2]),
        jnum(c[3])
    )
}

/// `rounded` as a JSON string; identical shape to the serde version.
fn card_rounded(size: [f64; 2], offset: [f64; 2], radius: f64, color: [f64; 4]) -> String {
    format!(
        "{{\"type\":\"custom\",\"renderer\":\"cinnabar_rounded_rectangle\",\"size\":{},\"offset\":{},\"anchor_from\":\"top_left\",\"anchor_to\":\"top_left\",\"radius\":{},\"color\":{}}}",
        jpair(size),
        jpair(offset),
        jnum(radius),
        jcolor(color)
    )
}

/// `static_label` as a JSON string; `align` is the text_alignment value.
fn card_label(
    text: &str,
    size: [f64; 2],
    offset: [f64; 2],
    color: [f64; 4],
    scale: f64,
    align: &str,
) -> String {
    format!(
        "{{\"type\":\"label\",\"text\":\"{}\",\"size\":{},\"offset\":{},\"anchor_from\":\"top_left\",\"anchor_to\":\"top_left\",\"text_alignment\":\"{}\",\"color\":{},\"shadow\":false,\"clip_children\":true,\"hide_hyphen\":true,\"localize\":false,\"font_scale_factor\":{}}}",
        escape_json(text),
        jpair(size),
        jpair(offset),
        align,
        jcolor(color),
        jnum(scale)
    )
}

/// Bottom-right card listing the persisted teams exclude list; scrolls when full.
fn excluded_card(config: &Config) -> String {
    let mut entries: Vec<String> = vec![
        format!("{{\"card\":{}}}", card_rounded([210.0, 84.0], [0.0, 0.0], 8.0, COLOR_PANEL)),
        format!(
            "{{\"title\":{}}}",
            card_label(
                &format!("Excluded ({})", config.excluded.len()),
                [190.0, 12.0],
                [10.0, 4.0],
                COLOR_TITLE,
                0.62,
                "left"
            )
        ),
    ];
    if config.excluded.is_empty() {
        entries.push(format!(
            "{{\"empty\":{}}}",
            card_label(
                "Middle-click players to exclude",
                [190.0, 10.0],
                [10.0, 34.0],
                COLOR_DESC,
                0.55,
                "left"
            )
        ));
    } else {
        let content_h = 6.0 + config.excluded.len() as f64 * 14.0;
        let mut rows = String::new();
        for (index, name) in config.excluded.iter().enumerate() {
            if index > 0 {
                rows.push(',');
            }
            rows.push_str(&format!(
                "{{\"name_{index}\":{}}}",
                exclude_del_button(index, name)
            ));
        }
        let content = format!(
            "{{\"type\":\"panel\",\"size\":[198.0,{}],\"anchor_from\":\"top_left\",\"anchor_to\":\"top_left\",\"controls\":[{}]}}",
            jnum(content_h),
            rows
        );
        let viewport = format!(
            "{{\"viewport\":{{\"type\":\"panel\",\"size\":[198.0,62.0],\"anchor_from\":\"top_left\",\"anchor_to\":\"top_left\",\"clip_children\":true,\"controls\":[{{\"content\":{}}}]}}}}",
            content
        );
        let thumb = "{\"thumb\":{\"type\":\"scrollbar_box\",\"size\":[4.0,20.0],\"draggable\":\"vertical\",\"anchor_from\":\"top_left\",\"anchor_to\":\"top_left\",\"controls\":[{\"fill\":{\"type\":\"custom\",\"renderer\":\"cinnabar_rounded_rectangle\",\"size\":[\"100%\",\"100%\"],\"radius\":1.0,\"color\":[0.6,0.62,0.6,0.5]}}]}}";
        let track = "{\"track\":{\"type\":\"scroll_track\",\"size\":[4.0,62.0],\"anchor_from\":\"top_left\",\"anchor_to\":\"top_left\",\"controls\":[]}}";
        let bar = format!(
            "{{\"bar\":{{\"type\":\"panel\",\"size\":[4.0,62.0],\"anchor_from\":\"top_right\",\"anchor_to\":\"top_right\",\"controls\":[{track},{thumb}]}}}}"
        );
        entries.push(format!(
            "{{\"list\":{{\"type\":\"scroll_view\",\"size\":[198.0,62.0],\"offset\":[6.0,18.0],\"anchor_from\":\"top_left\",\"anchor_to\":\"top_left\",\"clip_children\":true,\"scroll_speed\":24.0,\"scroll_content\":\"content\",\"scroll_view_port\":\"viewport\",\"scrollbar_track\":\"track\",\"scrollbar_box\":\"thumb\",\"scroll_box_and_track_panel\":\"bar\",\"controls\":[{viewport},{bar}]}}}}"
        ));
    }
    format!(
        "{{\"type\":\"panel\",\"size\":[210.0,84.0],\"offset\":[700.0,472.0],\"anchor_from\":\"top_left\",\"anchor_to\":\"top_left\",\"clip_children\":true,\"controls\":[{}]}}",
        entries.join(",")
    )
}

/// Row fragments shared by every exclude-list button; only y, the control id
/// and the name vary, so rows assemble by concatenation instead of formatting.
const ROW_BG: &str = "{\"bg\":{\"type\":\"custom\",\"renderer\":\"cinnabar_rounded_rectangle\",\"size\":[198.0,13.0],\"offset\":[0.0,0.0],\"anchor_from\":\"top_left\",\"anchor_to\":\"top_left\",\"radius\":4.0,\"color\":[0.17,0.18,0.21,0.85]}}";
const ROW_BG_HOVER: &str = "{\"bg_hover\":{\"type\":\"custom\",\"renderer\":\"cinnabar_rounded_rectangle\",\"size\":[198.0,13.0],\"offset\":[0.0,0.0],\"anchor_from\":\"top_left\",\"anchor_to\":\"top_left\",\"radius\":4.0,\"color\":[0.25,0.27,0.31,0.9]}}";
const ROW_BG_PRESSED: &str = "{\"bg_pressed\":{\"type\":\"custom\",\"renderer\":\"cinnabar_rounded_rectangle\",\"size\":[198.0,13.0],\"offset\":[0.0,0.0],\"anchor_from\":\"top_left\",\"anchor_to\":\"top_left\",\"radius\":4.0,\"color\":[0.12,0.13,0.16,0.9]}}";
const ROW_NAME_PRE: &str = "{\"name\":{\"type\":\"label\",\"text\":\"";
const ROW_NAME_POST: &str = "\",\"size\":[168.0,10.0],\"offset\":[8.0,1.5],\"anchor_from\":\"top_left\",\"anchor_to\":\"top_left\",\"text_alignment\":\"left\",\"color\":[0.94,0.95,0.97,1.0],\"shadow\":false,\"clip_children\":true,\"hide_hyphen\":true,\"localize\":false,\"font_scale_factor\":0.55}}";
const ROW_GLYPH: &str = ",{\"glyph\":{\"type\":\"label\",\"text\":\"x\",\"size\":[14.0,11.0],\"offset\":[181.0,1.0],\"anchor_from\":\"top_left\",\"anchor_to\":\"top_left\",\"text_alignment\":\"center\",\"color\":[0.52,0.56,0.62,1.0],\"shadow\":false,\"clip_children\":true,\"hide_hyphen\":true,\"localize\":false,\"font_scale_factor\":0.75}}";

/// A name row that is itself the delete button; emits `exclude_del_{index}`.
fn exclude_del_button(index: usize, name: &str) -> String {
    let mut row = String::with_capacity(1_700);
    row.push_str("{\"type\":\"button\",\"size\":[198.0,13.0],\"offset\":[0.0,");
    row.push_str(&jnum(3.0 + index as f64 * 14.0));
    row.push_str("],\"anchor_from\":\"top_left\",\"anchor_to\":\"top_left\",\"default_control\":\"bg\",\"hover_control\":\"bg_hover\",\"pressed_control\":\"bg_pressed\",\"button_mappings\":[{\"from_button_id\":\"button.menu_select\",\"to_button_id\":\"mod.control:");
    row.push_str(&(EXCLUDE_DEL_FIRST + index).to_string());
    row.push_str("\",\"mapping_type\":\"pressed\"}],\"controls\":[");
    row.push_str(ROW_BG);
    row.push(',');
    row.push_str(ROW_BG_HOVER);
    row.push(',');
    row.push_str(ROW_BG_PRESSED);
    row.push(',');
    row.push_str(ROW_NAME_PRE);
    row.push_str(&escape_json(name));
    row.push_str(ROW_NAME_POST);
    row.push_str(ROW_GLYPH);
    row.push_str("]}");
    row
}

/// Brief colored HUD toast; chat lines and the mod label accept plain text only.
fn show_toast(state: &mut State, text: &str, color: [f64; 4]) {
    let document = serde_json::json!({
        "namespace":"errox",
        "root":{"type":"panel","size":["100%","100%"],"controls":[{
            "wrap":{"type":"panel","size":[380.0,26.0],"offset":[0.0,-52.0],
                "anchor_from":"bottom_middle","anchor_to":"bottom_middle",
                "controls":[
                    {"bg":rounded([380.0,26.0],[0.0,0.0],8.0,[0.05,0.06,0.09,0.6])},
                    {"text":{"type":"label","text":"#toast","size":[368.0,18.0],
                        "offset":[6.0,4.0],
                        "anchor_from":"top_left","anchor_to":"top_left",
                        "color":color,"shadow":true,"clip_children":true,"hide_hyphen":true,
                        "localize":false,"font_scale_factor":1.15,
                        "text_alignment":"center",
                        "bindings":[{"binding_name":"#toast"}]}}
                ]}
        }]}
    })
    .to_string();
    let surface = serde_json::json!({
        "screen":"errox.toast",
        "document":document,
        "bindings":{"#toast":text}
    })
    .to_string();
    if hud::set_surface(&surface).is_ok() {
        state.toast_left = 3.0;
        state.toast_shown = true;
    }
}

/// Lazily built document fragments, stored already JSON-escaped for embedding in the
/// surface's `document` string field. Rows and chrome are static at runtime, so the
/// expensive serde_json trees are built and escaped once; only the small
/// excluded-names card and the control defs regenerate per rebuild.
#[derive(Default)]
struct DocCache {
    head: Option<String>,
    columns: [[Option<String>; 2]; 4],
    defs: String,
    defs_sig: Option<u64>,
    card: Option<(u64, String)>,
}

/// Escapes one string the way `serde_json` does when embedding it as a JSON string value.
/// Byte-wise: multi-byte UTF-8 passes through unchanged, keeping frame fuel low.
fn escape_json(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len() + bytes.len() / 4);
    for &byte in bytes {
        match byte {
            b'"' => out.extend_from_slice(b"\\\""),
            b'\\' => out.extend_from_slice(b"\\\\"),
            b'\n' => out.extend_from_slice(b"\\n"),
            b'\r' => out.extend_from_slice(b"\\r"),
            b'\t' => out.extend_from_slice(b"\\t"),
            0x08 => out.extend_from_slice(b"\\b"),
            0x0C => out.extend_from_slice(b"\\f"),
            0x00..=0x1F => {
                use std::fmt::Write;
                let mut buf = String::new();
                let _ = write!(buf, "\\u{byte:04x}");
                out.extend_from_slice(buf.as_bytes());
            }
            _ => out.push(byte),
        }
    }
    String::from_utf8(out).expect("JSON escaping preserves UTF-8")
}

impl DocCache {
    /// The static close button and title entries, escaped and joined for the controls array.
    fn head(&mut self) -> &str {
        self.head.get_or_insert_with(|| {
            let plain = [
                serde_json::json!({"close":close_node()}),
                serde_json::json!({"title":title_node()}),
            ]
            .iter()
            .map(|node| node.to_string())
            .collect::<Vec<_>>()
            .join(",");
            escape_json(&plain)
        })
    }

    /// One column's `{"col_N": ...}` entry for its current collapse state, escaped.
    fn column(&mut self, col: usize, collapsed: bool) -> &str {
        self.columns[col][collapsed as usize]
            .get_or_insert_with(|| {
                let plain =
                    serde_json::json!({format!("col_{col}"):column_node(col, collapsed)})
                        .to_string();
                escape_json(&plain)
            })
    }

    /// Builds every cached fragment up front. Runtime rebuilds then only concatenate
    /// strings; a frame fuel trap on first use would roll the event back.
    fn warm(&mut self) {
        let _ = self.head();
        for col in 0..COLUMNS.len() {
            for collapsed in [false, true] {
                let _ = self.column(col, collapsed);
            }
        }
    }

    /// Rebuilds the control defs only when a def-relevant config field changed;
    /// collapse and exclude-list edits reuse the cached string.
    fn refresh_defs(&mut self, config: &Config) {
        let sig = defs_signature(config);
        if self.defs_sig != Some(sig) {
            self.defs = control_defs_json(config);
            self.defs_sig = Some(sig);
        }
    }

    /// The escaped `{"excluded":...}` card entry, rebuilt only when the list changes.
    fn card_entry(&mut self, config: &Config) -> &str {
        let sig = excluded_signature(&config.excluded);
        if self.card.as_ref().map(|(s, _)| *s) != Some(sig) {
            self.card = Some((sig, escape_json(&excluded_card(config))));
        }
        &self.card.as_ref().expect("card just built").1
    }
}

/// Cheap signature over the ordered exclude list.
fn excluded_signature(names: &[String]) -> u64 {
    let mut h = 0x8422_2325_cbf2_9ce4u64;
    for name in names {
        for byte in name.bytes() {
            h ^= byte as u64;
            h = h.wrapping_mul(0x0000_0100_0000_01b3);
        }
        h ^= 0xff;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

/// Cheap signature over every config field `control_defs_json` serializes.
fn defs_signature(c: &Config) -> u64 {
    fn mix(h: &mut u64, bits: u64) {
        *h ^= bits;
        *h = h.wrapping_mul(0x0000_0100_0000_01b3);
        *h ^= *h >> 29;
    }
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    macro_rules! f {
        ($v:expr) => {
            mix(&mut h, ($v).to_bits() as u64)
        };
    }
    macro_rules! b {
        ($v:expr) => {
            mix(&mut h, ($v) as u64)
        };
    }
    b!(c.enabled);
    b!(c.reach_enabled);
    f!(c.reach);
    b!(c.chance_enabled);
    f!(c.chance);
    f!(c.chance_seconds);
    b!(c.left_enabled);
    f!(c.left_min_cps);
    f!(c.left_max_cps);
    b!(c.right_enabled);
    f!(c.right_min_cps);
    f!(c.right_max_cps);
    b!(c.jitter_enabled);
    f!(c.jitter_amount);
    f!(c.jitter_chance);
    b!(c.wtap_enabled);
    f!(c.wtap_random);
    b!(c.stap_enabled);
    f!(c.stap_random);
    b!(c.aim_enabled);
    b!(c.aim_on_attack);
    f!(c.aim_range);
    f!(c.aim_fov);
    f!(c.aim_smooth);
    b!(c.teams_enabled);
    b!(c.player_esp);
    f!(c.esp_hue);
    f!(c.esp_width);
    f!(c.esp_distance);
    b!(c.xray_enabled);
    b!(c.chest_enabled);
    f!(c.chest_width);
    b!(c.trail_enabled);
    f!(c.trail_hue);
    f!(c.trail_width);
    b!(c.antiafk_enabled);
    f!(c.antiafk_seconds);
    for byte in c.open_key.bytes() {
        mix(&mut h, byte as u64);
    }
    h
}

fn close_node() -> serde_json::Value {
    serde_json::json!({
        "type":"button","size":[22,22],"offset":[-10,10],
        "anchor_from":"top_right","anchor_to":"top_right",
        "default_control":"bg","hover_control":"bg_hover","pressed_control":"bg_pressed",
        "button_mappings":[{"from_button_id":"button.menu_select","to_button_id":"mod.close","mapping_type":"pressed"}],
        "controls":[
            {"bg":rounded([22.0,22.0],[0.0,0.0],5.0,COLOR_ROW)},
            {"bg_hover":rounded([22.0,22.0],[0.0,0.0],5.0,COLOR_ROW_HOVER)},
            {"bg_pressed":rounded([22.0,22.0],[0.0,0.0],5.0,COLOR_ROW_PRESSED)},
            {"x":{"type":"label","text":"X","size":[22,16],"offset":[0,3],
                "anchor_from":"top_left","anchor_to":"top_left",
                "color":COLOR_LABEL,"shadow":false,"localize":false,
                "text_alignment":"center"}}
        ]
    })
}

fn title_node() -> serde_json::Value {
    serde_json::json!({
        "type":"label","text":"#title","size":[200.0,18.0],
        "offset":[(PANEL_WIDTH as f64 - 200.0) * 0.5, 9.0],
        "anchor_from":"top_left","anchor_to":"top_left",
        "color":COLOR_TITLE,"shadow":false,"clip_children":true,"hide_hyphen":true,
        "localize":false,"font_scale_factor":1.0,"text_alignment":"center",
        "bindings":[{"binding_name":"#title"}]
    })
}

/// The escaped `document` string value: cached fragments joined with the live card.
fn panel_document(config: &Config, cache: &mut DocCache) -> String {
    let mut doc = String::with_capacity(220_000);
    doc.push_str("{\\\"namespace\\\":\\\"errox\\\",\\\"main\\\":{\\\"type\\\":\\\"panel\\\",\\\"size\\\":[\\\"100%\\\",\\\"100%\\\"],\\\"controls\\\":[");
    doc.push_str(cache.head());
    for col in 0..COLUMNS.len() {
        doc.push(',');
        let collapsed = column_collapsed(config, col);
        doc.push_str(cache.column(col, collapsed));
    }
    doc.push_str(",{\\\"excluded\\\":");
    doc.push_str(cache.card_entry(config));
    doc.push_str("}]}}");
    doc
}

fn panel_json(config: &Config, cache: &mut DocCache) -> String {
    let document = panel_document(config, cache);
    cache.refresh_defs(config);
    let defs = &cache.defs;
    format!(
        "{{\"surface\":{{\"screen\":\"errox.main\",\"document\":\"{document}\",\"bindings\":{{\"#title\":\"{PANEL_TITLE}\"}}}},\"reference_size\":[{PANEL_WIDTH},{PANEL_HEIGHT}],\"controls\":{defs},\"capture_key\":false,\"show_gameplay_hud\":false,\"motion\":true}}"
    )
}

fn refresh_patch(state: &State) -> String {
    let config = &state.config;
    let keybind = |id: &str, key: &str, target: CaptureTarget| {
        let capturing = state
            .capture
            .as_ref()
            .is_some_and(|capture| capture.target == target);
        let shown = state.capture.as_ref().map(|capture| capture.shown).unwrap_or(0);
        let label = if capturing {
            format!("Recording {shown}s - press a key")
        } else if id == "open_key" {
            "Open key".to_owned()
        } else {
            "Swap key".to_owned()
        };
        serde_json::json!({"id":id,"key":key,"capturing":capturing,"label":label})
    };
    serde_json::json!({
        "controls":[
            {"id":"enabled","value":config.enabled},
            {"id":"reach_enabled","value":config.reach_enabled},
            {"id":"reach","value":config.reach},
            {"id":"chance_enabled","value":config.chance_enabled},
            {"id":"chance","value":config.chance},
            {"id":"chance_seconds","value":config.chance_seconds},
            {"id":"left_enabled","value":config.left_enabled},
            {"id":"left_min_cps","value":config.left_min_cps},
            {"id":"left_max_cps","value":config.left_max_cps},
            {"id":"right_enabled","value":config.right_enabled},
            {"id":"right_min_cps","value":config.right_min_cps},
            {"id":"right_max_cps","value":config.right_max_cps},
            {"id":"player_esp","value":config.player_esp},
            {"id":"esp_hue","value":config.esp_hue},
            {"id":"esp_width","value":config.esp_width},
            {"id":"jitter_enabled","value":config.jitter_enabled},
            {"id":"jitter_amount","value":config.jitter_amount},
            {"id":"jitter_chance","value":config.jitter_chance},
            {"id":"wtap_enabled","value":config.wtap_enabled},
            {"id":"wtap_random","value":config.wtap_random},
            {"id":"stap_enabled","value":config.stap_enabled},
            {"id":"stap_random","value":config.stap_random},
            {"id":"aim_enabled","value":config.aim_enabled},
            {"id":"aim_range","value":config.aim_range},
            {"id":"aim_fov","value":config.aim_fov},
            {"id":"aim_smooth","value":config.aim_smooth},
            {"id":"aim_on_attack","value":config.aim_on_attack},
            {"id":"teams_enabled","value":config.teams_enabled},
            {"id":"xray_enabled","value":config.xray_enabled},
            {"id":"chest_enabled","value":config.chest_enabled},
            {"id":"chest_width","value":config.chest_width},
            {"id":"trail_enabled","value":config.trail_enabled},
            {"id":"trail_hue","value":config.trail_hue},
            {"id":"trail_width","value":config.trail_width},
            {"id":"esp_distance","value":config.esp_distance},
            {"id":"antiafk_enabled","value":config.antiafk_enabled},
            {"id":"antiafk_seconds","value":config.antiafk_seconds},
            keybind("open_key", config.open_key.as_str(), CaptureTarget::OpenKey)
        ]
    })
    .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn panel_json_validates() {
        for config in [
            Config::default(),
            Config {
                combat_collapsed: true,
                ..Config::default()
            },
            Config {
                visuals_collapsed: true,
                misc_collapsed: true,
                config_collapsed: true,
                ..Config::default()
            },
            Config {
                excluded: vec!["Steve".into(), "Alex".into(), "Herobrine".into(), "Notch".into()],
                ..Config::default()
            },
        ] {
            let json = panel_json(&config, &mut DocCache::default());
            let panel: ui::mod_panel::Panel =
                serde_json::from_str(&json).expect("panel JSON parses");
            panel.validate().expect("panel validates");
        }
    }

    #[test]
    fn dump_excluded_card() {
        let config = Config {
            excluded: vec!["Steve".into(), "Alex".into()],
            ..Config::default()
        };
        let card = excluded_card(&config);
        serde_json::from_str::<serde_json::Value>(&card)
            .unwrap_or_else(|e| panic!("card JSON invalid: {e}"));
        std::fs::write(
            concat!(env!("CARGO_MANIFEST_DIR"), "/card_dump.json"),
            card,
        )
        .unwrap();
    }

    #[test]
    fn dump_panel_json() {
        let config = Config {
            excluded: vec!["Steve".into(), "Alex".into(), "Herobrine".into(), "Notch".into()],
            ..Config::default()
        };
        std::fs::write(
            concat!(env!("CARGO_MANIFEST_DIR"), "/panel_dump.json"),
            panel_json(&config, &mut DocCache::default()),
        )
        .unwrap();
    }
}
