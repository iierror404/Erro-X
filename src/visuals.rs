//! World-space drawing: ESP outlines, x-ray/chest/trail scans and found-block lists.

use mod_api::player_mod::cinnabar::extension::{gameplay, player_state, render, terrain};
use mod_api::player_mod::cinnabar::world_draw::drawing as world_draw;

use crate::state::State;

pub(crate) const ESP_GROUP: &str = "errox.world";
pub(crate) const MAX_ESP_ACTORS: usize = 32;
/// HSV hue (0–360) to a fully saturated unit colour for ESP outlines.
pub(crate) fn hue_rgb(hue: f32) -> (f32, f32, f32) {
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

pub(crate) const BOX_CORNERS: [(f32, f32, f32); 8] = [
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
pub(crate) const BOX_WALK: [usize; 17] = [0, 1, 5, 4, 0, 3, 2, 6, 7, 4, 5, 6, 2, 1, 0, 3, 7];

pub(crate) fn polyline_vertex(x: f32, y: f32, z: f32) -> world_draw::Vertex {
    world_draw::Vertex {
        position: (x, y, z),
        color: (1.0, 1.0, 1.0, 1.0),
        uv: (0.0, 0.0),
        data: (0.0, 0.0, 0.0, 0.0),
    }
}

/// The ESP wireframe: a unit-cube outline as one open polyline.
pub(crate) fn box_wire() -> world_draw::Polyline {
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

pub(crate) fn upload_geometry(spec: world_draw::GeometrySpec) -> Option<world_draw::Handle> {
    world_draw::create_geometry(&spec).ok()
}

/// One world-space line placement shared by ESP boxes and tracers.
pub(crate) fn line_instance(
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
pub(crate) fn esp_instance(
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
pub(crate) const ORE_IDS: [&str; 8] = [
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
pub(crate) const CHEST_SCANS: [(&str, u8, &[&str]); 2] = [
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

pub(crate) const SCAN_RANGE: f32 = 48.0;
pub(crate) const SCAN_LIMIT: u32 = 64;
pub(crate) const MAX_FOUND_DRAW: usize = 96;
pub(crate) const TRAIL_MAX: usize = 60;
pub(crate) const TRAIL_STEP: f32 = 0.12;

/// Refreshes terrain find-blocks subscriptions and per-frame visual state.
pub(crate) fn update_visuals(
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


/// Rebuilds this frame's ESP outlines; an empty group clears them.
pub(crate) fn draw_world(state: &mut State) {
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
pub(crate) fn block_instance(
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
pub(crate) fn draw_ribbons(state: &State) {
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


