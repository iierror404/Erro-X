//! Per-instance mod state, loaded once from persisted settings.

use std::cell::RefCell;

use mod_api::player_mod::cinnabar::extension::settings;
use mod_api::player_mod::cinnabar::world_draw::drawing as world_draw;

use crate::config::{apply_settings, normalize, Config};
use crate::input::{Bindings, Capture};
use crate::panel::DocCache;

pub(crate) struct State {
    pub(crate) config: Config,
    pub(crate) rng: u64,
    pub(crate) reach_seconds_left: f32,
    pub(crate) capture: Option<Capture>,
    pub(crate) attack_held: bool,
    pub(crate) left_next: f32,
    pub(crate) right_next: f32,
    pub(crate) bindings: Bindings,
    pub(crate) esp_geometry: Option<world_draw::Handle>,
    pub(crate) geometries_ready: bool,
    // Jitter and strafe clocks.
    pub(crate) jitter_time: f32,
    pub(crate) rand: u32,
    // W/S-Tap: remaining suppression seconds after an attack edge.
    pub(crate) wtap_left: f32,
    pub(crate) stap_left: f32,
    // Middle mouse held state for the teams toggle edge.
    pub(crate) middle_held: bool,
    // Panel content changed while closed; rebuild on next open.
    pub(crate) panel_stale: bool,
    pub(crate) panel_open_prev: bool,
    // Colored HUD toast: seconds left and whether the surface is posted.
    pub(crate) toast_left: f32,
    pub(crate) toast_shown: bool,
    // Anti-AFK accumulated seconds since the last pulse.
    pub(crate) afk_seconds: f32,
    // Terrain scan results and dimension for world-space outlines.
    pub(crate) scan_dimension: i32,
    // Trail: sampled eye positions.
    pub(crate) trail: Vec<(f32, f32, f32)>,
    pub(crate) trail_acc: f32,
    // Cached world scans, refreshed on a timer.
    pub(crate) found_ores: Vec<(i32, i32, i32)>,
    pub(crate) found_chests: Vec<(u8, i32, i32, i32)>,
    // Cached panel document fragments; rebuilding the whole document costs
    // more fuel than a frame allows, so only the excluded card regenerates.
    pub(crate) doc_cache: DocCache,
}

impl State {
pub(crate) fn load() -> Self {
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

pub(crate) fn roll(&mut self) -> f32 {
        self.rng = self
            .rng
            .wrapping_add(0x9e37_79b9_7f4a_7c15)
            .wrapping_mul(0xbf58_476d_1ce4_e5b9);
        let mixed = (self.rng ^ (self.rng >> 29)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((mixed >> 40) as f32) / ((1u64 << 24) as f32)
    }

    /// Seconds until the next randomized click at a CPS range, uniform in interval space.
pub(crate) fn cps_wait(&mut self, min_cps: f32, max_cps: f32) -> f32 {
        let slow = 1.0 / min_cps.min(max_cps).max(0.1);
        let fast = 1.0 / max_cps.max(min_cps).max(0.1);
        fast + self.roll() * (slow - fast)
    }
}

thread_local! {
    static STATE: RefCell<Option<State>> = const { RefCell::new(None) };
}

pub(crate) fn with_state<R>(f: impl FnOnce(&mut State) -> R) -> R {
    STATE.with(|cell| {
        let mut state = cell.borrow_mut();
        if state.is_none() {
            *state = Some(State::load());
        }
        f(state.as_mut().expect("state initialized"))
    })
}
