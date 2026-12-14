//! Persisted settings: the config record, its defaults, normalization and JSON (de)serialization.

use mod_api::control_key_valid;
use mod_api::player_mod::cinnabar::extension::settings;

pub(crate) const REACH_MIN: f32 = 0.5;
pub(crate) const CHANCE_MAX: f32 = 100.0;
pub(crate) const SECONDS_MIN: f32 = 0.1;
pub(crate) const SECONDS_MAX: f32 = 10.0;
pub(crate) const CPS_MIN: f32 = 1.0;
pub(crate) const CPS_MAX: f32 = 20.0;
pub(crate) const HUE_MAX: f32 = 360.0;
pub(crate) const CAPTURE_SECONDS: f32 = 3.0;
pub(crate) const VERSION: &str = "0.6.0";
#[derive(Clone)]
pub(crate) struct Config {
    pub(crate) enabled: bool,
    pub(crate) reach_enabled: bool,
    pub(crate) reach: f32,
    pub(crate) chance_enabled: bool,
    pub(crate) chance: f32,
    pub(crate) chance_seconds: f32,
    pub(crate) left_enabled: bool,
    pub(crate) left_min_cps: f32,
    pub(crate) left_max_cps: f32,
    pub(crate) right_enabled: bool,
    pub(crate) right_min_cps: f32,
    pub(crate) right_max_cps: f32,
    pub(crate) player_esp: bool,
    pub(crate) esp_hue: f32,
    pub(crate) esp_width: f32,
    // Combat.
    pub(crate) jitter_enabled: bool,
    pub(crate) jitter_amount: f32,
    pub(crate) jitter_chance: f32,
    pub(crate) wtap_enabled: bool,
    pub(crate) wtap_random: f32,
    pub(crate) stap_enabled: bool,
    pub(crate) stap_random: f32,
    // Combat: smooth aim assist.
    pub(crate) aim_enabled: bool,
    pub(crate) aim_range: f32,
    pub(crate) aim_fov: f32,
    pub(crate) aim_smooth: f32,
    pub(crate) aim_on_attack: bool,
    // Combat: teams / exclude list.
    pub(crate) teams_enabled: bool,
    pub(crate) excluded: Vec<String>,
    // Visual.
    pub(crate) xray_enabled: bool,
    pub(crate) chest_enabled: bool,
    pub(crate) chest_width: f32,
    pub(crate) trail_enabled: bool,
    pub(crate) trail_hue: f32,
    pub(crate) trail_width: f32,
    pub(crate) esp_distance: f32,
    // Misc.
    pub(crate) antiafk_enabled: bool,
    pub(crate) antiafk_seconds: f32,
    // Config.
    pub(crate) open_key: String,
    // Column collapse state (Combat, Visual, Misc, Config).
    pub(crate) combat_collapsed: bool,
    pub(crate) visuals_collapsed: bool,
    pub(crate) misc_collapsed: bool,
    pub(crate) config_collapsed: bool,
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
pub(crate) fn set_key(config: &mut Config, key: String) {
    config.open_key = if key.eq_ignore_ascii_case("none") || !control_key_valid(&key) {
        String::new()
    } else {
        key
    };
    normalize(config);
}

pub(crate) fn apply_settings(config: &mut Config, json: &str) {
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

pub(crate) fn settings_json(config: &Config) -> String {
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

pub(crate) fn save_config(config: &Config) {
    let _ = settings::save(&settings_json(config));
}

pub(crate) fn normalize(config: &mut Config) {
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
