//! errox: a retained settings panel (K by default) for a customizable attack reach.
//!
//! Modules: [`config`] persisted settings, [`input`] player bindings,
//! [`state`] per-instance state, [`frame`] the per-frame driver,
//! [`gameplay`] combat/movement updates, [`visuals`] world drawing,
//! [`panel`] the JSON-UI settings document.

#![recursion_limit = "512"]

mod config;
mod frame;
mod gameplay;
mod input;
mod panel;
mod state;
mod visuals;

#[cfg(test)]
mod tests;
