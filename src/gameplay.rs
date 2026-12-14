//! Combat, visual-state and movement module updates plus crosshair ray helpers.

use mod_api::player_mod::cinnabar::extension::{camera, gameplay, player_state};

use crate::state::State;
use crate::visuals::update_visuals;

pub(crate) const WTAP_SECONDS: f32 = 0.12;
pub(crate) const STAP_SECONDS: f32 = 0.08;
pub(crate) const TAP_REACH: f64 = 8.0;
pub(crate) const TEAMS_REACH: f64 = 48.0;

/// Combat assists and the teams middle-click toggle. Returns true when config changed.
pub(crate) fn update_combat(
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
pub(crate) fn update_aimbot(state: &mut State, gameplay_active: bool, attack_now: bool) {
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
pub(crate) fn rand_f32(rand: &mut u32) -> f32 {
    *rand ^= *rand << 13;
    *rand ^= *rand >> 17;
    *rand ^= *rand << 5;
    (*rand as f32) / (u32::MAX as f32)
}

/// Random pulse-duration multiplier: 1 ± percent/100 * 0.5.
pub(crate) fn rand_range(rand: &mut u32, percent: f32) -> f32 {
    1.0 + (rand_f32(rand) * 2.0 - 1.0) * (percent / 100.0) * 0.5
}

/// Name of the remote player under the crosshair, for the teams toggle.
pub(crate) fn crosshair_player_name() -> Option<String> {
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
pub(crate) fn crosshair_on_player(excluded: &[String]) -> bool {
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
pub(crate) fn crosshair_ray() -> Option<([f64; 3], [[f64; 3]; 2])> {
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
pub(crate) fn actor_on_ray(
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
pub(crate) fn is_excluded(excluded: &[String], name: &str) -> bool {
    excluded.iter().any(|entry| entry.eq_ignore_ascii_case(name))
}

/// Slab test: does the ray from `origin` along `dir` enter the box within reach?
pub(crate) fn ray_hits_box(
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
/// Movement assists: Anti-AFK jump pulses.
pub(crate) fn update_movement(state: &mut State, gameplay_active: bool, seconds: f32) {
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
pub(crate) fn update_modules(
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
