//! Player input bindings: paged chord collection and held-action resolution.

use mod_api::player_mod::cinnabar::extension::input;

use crate::state::State;

/// One player binding chord projected for action resolution.
#[derive(Clone)]
pub(crate) struct Chord {
    pub(crate) key: String,
    pub(crate) spec: u32,
    pub(crate) attack: bool,
    pub(crate) item_use: bool,
    pub(crate) shift: bool,
    pub(crate) control: bool,
    pub(crate) alt: bool,
    pub(crate) super_key: bool,
}

impl Chord {
pub(crate) fn groups_held(&self, admitted: &[String]) -> bool {
        let group = |names: &[&str]| names.iter().any(|name| admitted.iter().any(|k| k == name));
        (!self.shift || group(&["ShiftLeft", "ShiftRight"]))
            && (!self.control || group(&["ControlLeft", "ControlRight"]))
            && (!self.alt || group(&["AltLeft", "AltRight"]))
            && (!self.super_key || group(&["SuperLeft", "SuperRight", "MetaLeft", "MetaRight"]))
    }
}

/// Paged player-binding cache; `offset` below `total` means a collection is in flight.
#[derive(Default)]
pub(crate) struct Bindings {
    pub(crate) revision: u64,
    pub(crate) total: u32,
    pub(crate) offset: u32,
    pub(crate) chords: Vec<Chord>,
}

/// Which keybind row is recording a new key.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum CaptureTarget {
    OpenKey,
}

/// Countdown state while a keybind row records a new binding.
pub(crate) struct Capture {
    pub(crate) target: CaptureTarget,
    pub(crate) seconds_left: f32,
    pub(crate) shown: u32,
}
/// Advances the paged binding read by at most one page per frame.
pub(crate) fn poll_bindings(state: &mut State) {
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
pub(crate) fn actions_held(chords: &[Chord], admitted: &[String]) -> (bool, bool) {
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
