<img width="1919" height="1024" alt="image" src="https://github.com/user-attachments/assets/9e84e9c9-37d7-4821-a761-b302588f89f8" />

# Erro X

A utility mod for **Cinnabar** — combat assistance, visual overlays, and movement helpers in one package.

## Features

### Combat
- **Aimbot** — smooth aim assistance with configurable FOV, speed, and targeting rules
- **W-Tap** — automatic sprint reset on hit for extra knockback
- **AutoStrafe** — directional strafing while airborne
- **Jitter** — aim jitter to look more human
- **Teams** — teammate awareness so the aimbot and W-Tap ignore allies
- **AntiBot** — filters out server-side bot players from targeting

### Visuals
- **X-Ray** — see ores and hidden blocks through walls
- **Chest Finder** — highlights nearby chests and containers
- **Drop ESP** — marks nearby item drops
- **Trail ESP** — draws trails behind players
- **Trajectory ESP** — shows projectile paths

### Movement & Misc
- **AutoSneak** — automatically sneaks at block edges
- **AntiAFK** — prevents idle kicks

### Panel & Exclude List
- **Collapsible module panel** (press `K`) — five columns of toggles, sliders, and keybinds
- **Scrollable exclude list** — middle-click any player in-game to toggle them off (aimbot, W-Tap, ESP); excluded players can be removed individually or cleared at once
- **HUD feedback** — colored toasts and chat confirmations for exclude/unexclude actions

## Installation

1. Download `errox.wasm` from the [Releases](../../releases) page.
2. Open the **Mods** library in Cinnabar and import the file.
3. Approve the requested permissions (`hud`, `player_state`, `world`, `input`, `draw`) when prompted.

> The prebuilt `.wasm` is not included in this repository — it is attached to each release.

## Usage

| Input | Action |
| --- | --- |
| `K` | Open / close the module panel |
| Middle-click (in-game) | Exclude / re-include the player under your crosshair |

Excluding a player removes them from aimbot targeting, W-Tap, and ESP overlays. Excluded names appear in the panel's Excluded card, where each row can be clicked to remove it.

## Building from source

Erro X is a Rust WebAssembly component built against the Cinnabar mod API.

```sh
# From the cinnabar-dev workspace root
cargo build -p errox-mod --release --target wasm32-unknown-unknown

# Pack into an installable .wasm with metadata, grants and icon
cargo run -p pack-tool --release -- \
    target/wasm32-unknown-unknown/release/errox.wasm errox.wasm \
    --grants examples/mods/errox/grants.json \
    --icon <path-to-icon.png> \
    --name "Erro X" --version 0.6.0 \
    --description "Combat and visual utility mod" --authors "iierror404"
```

## Project layout

```
├── Cargo.toml      # Crate manifest (wasm component target)
├── grants.json     # Declared mod permissions
└── src/
    ├── lib.rs      # Crate root and module map
    ├── config.rs   # Persisted settings, defaults, normalization
    ├── input.rs    # Player binding chords and action resolution
    ├── state.rs    # Per-instance mod state
    ├── frame.rs    # Per-frame driver: input, panel events, updates
    ├── gameplay.rs # Combat, movement and crosshair ray helpers
    ├── visuals.rs  # World drawing: ESP, x-ray, chest/trail scans
    ├── panel.rs    # Settings panel document, controls, toasts, cache
    └── tests.rs    # Panel document validation and fixtures
```

Settings are persisted through the mod's own storage and restored on load.

## License

All rights reserved.
