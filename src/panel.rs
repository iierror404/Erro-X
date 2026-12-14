//! Settings panel document generation, control defs, HUD toasts and document caching.

use mod_api::player_mod::cinnabar::extension::hud;

use crate::config::*;
use crate::input::CaptureTarget;
use crate::state::State;

pub(crate) const PANEL_WIDTH: u32 = 940;
pub(crate) const PANEL_HEIGHT: u32 = 560;
pub(crate) const COL_W: f64 = 210.0;
pub(crate) const COL_GAP: f64 = 10.0;
pub(crate) const COL_X0: f64 = 30.0;
pub(crate) const COL_TOP: f64 = 36.0;
pub(crate) const COL_HEADER_H: f64 = 30.0;
pub(crate) const COL_ROW_Y: f64 = 8.0;
pub(crate) const COL_ROW_PITCH: f64 = 50.0;
pub(crate) const COL_BODY_H: f64 = PANEL_HEIGHT as f64 - COL_TOP - COL_HEADER_H - 14.0 - 92.0;
pub(crate) const COLLAPSE_FIRST: usize = 41;
pub(crate) const EXCLUDE_DEL_FIRST: usize = 45;
pub(crate) const PANEL_TITLE: &str = "Erro X v0.6.0";
pub(crate) const COLOR_PANEL: [f64; 4] = [0.10, 0.11, 0.14, 0.72];
pub(crate) const COLOR_ROW: [f64; 4] = [0.17, 0.18, 0.21, 0.85];
pub(crate) const COLOR_ROW_HOVER: [f64; 4] = [0.25, 0.27, 0.31, 0.9];
pub(crate) const COLOR_ROW_PRESSED: [f64; 4] = [0.12, 0.13, 0.16, 0.9];
pub(crate) const COLOR_BUTTON: [f64; 4] = [0.16, 0.38, 0.72, 0.95];
pub(crate) const COLOR_BUTTON_HOVER: [f64; 4] = [0.23, 0.49, 0.86, 0.95];
pub(crate) const COLOR_BUTTON_PRESSED: [f64; 4] = [0.12, 0.30, 0.60, 0.95];
pub(crate) const COLOR_BORDER: [f64; 4] = [0.42, 0.52, 0.72, 0.9];
pub(crate) const COLOR_LABEL: [f64; 4] = [0.94, 0.95, 0.97, 1.0];
pub(crate) const COLOR_VALUE: [f64; 4] = [0.72, 0.80, 0.95, 1.0];
pub(crate) const COLOR_DESC: [f64; 4] = [0.52, 0.56, 0.62, 1.0];
pub(crate) const COLOR_TITLE: [f64; 4] = [0.30, 0.62, 0.95, 1.0];
pub(crate) const COLOR_TRACK: [f64; 4] = [0.07, 0.08, 0.10, 0.85];
pub(crate) const COLOR_TRACK_ON: [f64; 4] = [0.15, 0.45, 0.30, 0.9];
pub(crate) const COLOR_TRACK_OFF: [f64; 4] = [0.16, 0.18, 0.22, 0.9];
pub(crate) const COLOR_KNOB: [f64; 4] = [0.96, 0.97, 0.99, 1.0];
pub(crate) const COLOR_ACCENT: [f64; 4] = [0.30, 0.62, 0.95, 0.95];
pub(crate) const TOAST_GREEN: [f64; 4] = [0.35, 0.90, 0.50, 1.0];
pub(crate) const TOAST_BLUE: [f64; 4] = [0.45, 0.70, 1.00, 1.0];
pub(crate) const TOAST_ORANGE: [f64; 4] = [1.00, 0.65, 0.30, 1.0];
pub(crate) const TOAST_GRAY: [f64; 4] = [0.75, 0.78, 0.85, 1.0];

/// One row of the settings panel: a muted description under its live control.
pub(crate) struct Row {
    pub(crate) kind: &'static str,
    pub(crate) description: &'static str,
    pub(crate) button: bool,
    pub(crate) bordered: bool,
    pub(crate) group: u8,
}

pub(crate) const fn rowg(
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

pub(crate) const ROWS: &[Row] = &[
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
pub(crate) fn num(v: f32) -> String {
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

pub(crate) fn def_toggle(id: &str, label: &str, value: bool) -> String {
    format!(
        "{{\"kind\":\"toggle\",\"id\":\"{id}\",\"label\":\"{label}\",\"value\":{}}}",
        if value { "true" } else { "false" }
    )
}

pub(crate) fn def_slider(id: &str, label: &str, value: f32, min: f32, max: f32, step: f32) -> String {
    format!(
        "{{\"kind\":\"slider\",\"id\":\"{id}\",\"label\":\"{label}\",\"value\":{},\"min\":{},\"max\":{},\"step\":{}}}",
        num(value),
        num(min),
        num(max),
        num(step)
    )
}

pub(crate) fn def_button(id: &str, label: &str) -> String {
    format!("{{\"kind\":\"button\",\"id\":\"{id}\",\"label\":\"{label}\"}}")
}

pub(crate) fn def_keybind(id: &str, label: &str, key: &str) -> String {
    format!(
        "{{\"kind\":\"keybind\",\"id\":\"{id}\",\"label\":\"{label}\",\"key\":\"{}\",\"capturing\":false}}",
        escape_json(key)
    )
}

/// The controls array as one JSON string; order is the control index contract.
pub(crate) fn control_defs_json(config: &Config) -> String {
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

pub(crate) fn rounded(size: [f64; 2], offset: [f64; 2], radius: f64, color: [f64; 4]) -> serde_json::Value {
    serde_json::json!({
        "type":"custom","renderer":"cinnabar_rounded_rectangle",
        "size":size,"offset":offset,
        "anchor_from":"top_left","anchor_to":"top_left",
        "radius":radius,"color":color
    })
}

pub(crate) fn label(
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

pub(crate) fn static_label(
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
pub(crate) fn bound_rounded(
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

pub(crate) const ROW_CELL_WIDTH: f64 = 44.0;

/// The on/off switch drawn on toggle rows from the host's per-control bindings.
pub(crate) fn switch_node(index: usize, width: f64) -> serde_json::Value {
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
pub(crate) fn slider_node(index: usize, width: f64) -> serde_json::Value {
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

pub(crate) fn row_node(index: usize, x: f64, y: f64, width: f64, row: &Row) -> serde_json::Value {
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
pub(crate) struct ColumnDef {
    pub(crate) title: &'static str,
    pub(crate) first: usize,
    pub(crate) count: usize,
}

pub(crate) const COLUMNS: &[ColumnDef] = &[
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

pub(crate) fn col_x(col: usize) -> f64 {
    COL_X0 + col as f64 * (COL_W + COL_GAP)
}

pub(crate) fn column_collapsed(config: &Config, col: usize) -> bool {
    match col {
        0 => config.combat_collapsed,
        1 => config.visuals_collapsed,
        2 => config.misc_collapsed,
        _ => config.config_collapsed,
    }
}

/// Clickable header bar: title left, expand/collapse glyph right.
pub(crate) fn column_header(col: usize, title: &str, collapsed: bool) -> serde_json::Value {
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
pub(crate) fn column_node(col: usize, collapsed: bool) -> serde_json::Value {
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
pub(crate) fn jnum(v: f64) -> String {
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

pub(crate) fn jpair(v: [f64; 2]) -> String {
    format!("[{},{}]", jnum(v[0]), jnum(v[1]))
}

pub(crate) fn jcolor(c: [f64; 4]) -> String {
    format!(
        "[{},{},{},{}]",
        jnum(c[0]),
        jnum(c[1]),
        jnum(c[2]),
        jnum(c[3])
    )
}

/// `rounded` as a JSON string; identical shape to the serde version.
pub(crate) fn card_rounded(size: [f64; 2], offset: [f64; 2], radius: f64, color: [f64; 4]) -> String {
    format!(
        "{{\"type\":\"custom\",\"renderer\":\"cinnabar_rounded_rectangle\",\"size\":{},\"offset\":{},\"anchor_from\":\"top_left\",\"anchor_to\":\"top_left\",\"radius\":{},\"color\":{}}}",
        jpair(size),
        jpair(offset),
        jnum(radius),
        jcolor(color)
    )
}

/// `static_label` as a JSON string; `align` is the text_alignment value.
pub(crate) fn card_label(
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
pub(crate) fn excluded_card(config: &Config) -> String {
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
pub(crate) const ROW_BG: &str = "{\"bg\":{\"type\":\"custom\",\"renderer\":\"cinnabar_rounded_rectangle\",\"size\":[198.0,13.0],\"offset\":[0.0,0.0],\"anchor_from\":\"top_left\",\"anchor_to\":\"top_left\",\"radius\":4.0,\"color\":[0.17,0.18,0.21,0.85]}}";
pub(crate) const ROW_BG_HOVER: &str = "{\"bg_hover\":{\"type\":\"custom\",\"renderer\":\"cinnabar_rounded_rectangle\",\"size\":[198.0,13.0],\"offset\":[0.0,0.0],\"anchor_from\":\"top_left\",\"anchor_to\":\"top_left\",\"radius\":4.0,\"color\":[0.25,0.27,0.31,0.9]}}";
pub(crate) const ROW_BG_PRESSED: &str = "{\"bg_pressed\":{\"type\":\"custom\",\"renderer\":\"cinnabar_rounded_rectangle\",\"size\":[198.0,13.0],\"offset\":[0.0,0.0],\"anchor_from\":\"top_left\",\"anchor_to\":\"top_left\",\"radius\":4.0,\"color\":[0.12,0.13,0.16,0.9]}}";
pub(crate) const ROW_NAME_PRE: &str = "{\"name\":{\"type\":\"label\",\"text\":\"";
pub(crate) const ROW_NAME_POST: &str = "\",\"size\":[168.0,10.0],\"offset\":[8.0,1.5],\"anchor_from\":\"top_left\",\"anchor_to\":\"top_left\",\"text_alignment\":\"left\",\"color\":[0.94,0.95,0.97,1.0],\"shadow\":false,\"clip_children\":true,\"hide_hyphen\":true,\"localize\":false,\"font_scale_factor\":0.55}}";
pub(crate) const ROW_GLYPH: &str = ",{\"glyph\":{\"type\":\"label\",\"text\":\"x\",\"size\":[14.0,11.0],\"offset\":[181.0,1.0],\"anchor_from\":\"top_left\",\"anchor_to\":\"top_left\",\"text_alignment\":\"center\",\"color\":[0.52,0.56,0.62,1.0],\"shadow\":false,\"clip_children\":true,\"hide_hyphen\":true,\"localize\":false,\"font_scale_factor\":0.75}}";

/// A name row that is itself the delete button; emits `exclude_del_{index}`.
pub(crate) fn exclude_del_button(index: usize, name: &str) -> String {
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
pub(crate) fn show_toast(state: &mut State, text: &str, color: [f64; 4]) {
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
pub(crate) struct DocCache {
    pub(crate) head: Option<String>,
    pub(crate) columns: [[Option<String>; 2]; 4],
    pub(crate) defs: String,
    pub(crate) defs_sig: Option<u64>,
    pub(crate) card: Option<(u64, String)>,
}

/// Escapes one string the way `serde_json` does when embedding it as a JSON string value.
/// Byte-wise: multi-byte UTF-8 passes through unchanged, keeping frame fuel low.
pub(crate) fn escape_json(input: &str) -> String {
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
pub(crate) fn head(&mut self) -> &str {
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
pub(crate) fn column(&mut self, col: usize, collapsed: bool) -> &str {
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
pub(crate) fn warm(&mut self) {
        let _ = self.head();
        for col in 0..COLUMNS.len() {
            for collapsed in [false, true] {
                let _ = self.column(col, collapsed);
            }
        }
    }

    /// Rebuilds the control defs only when a def-relevant config field changed;
    /// collapse and exclude-list edits reuse the cached string.
pub(crate) fn refresh_defs(&mut self, config: &Config) {
        let sig = defs_signature(config);
        if self.defs_sig != Some(sig) {
            self.defs = control_defs_json(config);
            self.defs_sig = Some(sig);
        }
    }

    /// The escaped `{"excluded":...}` card entry, rebuilt only when the list changes.
pub(crate) fn card_entry(&mut self, config: &Config) -> &str {
        let sig = excluded_signature(&config.excluded);
        if self.card.as_ref().map(|(s, _)| *s) != Some(sig) {
            self.card = Some((sig, escape_json(&excluded_card(config))));
        }
        &self.card.as_ref().expect("card just built").1
    }
}

/// Cheap signature over the ordered exclude list.
pub(crate) fn excluded_signature(names: &[String]) -> u64 {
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
pub(crate) fn defs_signature(c: &Config) -> u64 {
pub(crate) fn mix(h: &mut u64, bits: u64) {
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

pub(crate) fn close_node() -> serde_json::Value {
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

pub(crate) fn title_node() -> serde_json::Value {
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
pub(crate) fn panel_document(config: &Config, cache: &mut DocCache) -> String {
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

pub(crate) fn panel_json(config: &Config, cache: &mut DocCache) -> String {
    let document = panel_document(config, cache);
    cache.refresh_defs(config);
    let defs = &cache.defs;
    format!(
        "{{\"surface\":{{\"screen\":\"errox.main\",\"document\":\"{document}\",\"bindings\":{{\"#title\":\"{PANEL_TITLE}\"}}}},\"reference_size\":[{PANEL_WIDTH},{PANEL_HEIGHT}],\"controls\":{defs},\"capture_key\":false,\"show_gameplay_hud\":false,\"motion\":true}}"
    )
}

pub(crate) fn refresh_patch(state: &State) -> String {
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

