//! A collection of strategies built with Cryo.

pub mod easy_dead_ahead_gso;
pub mod easy_dead_ahead_gso_crook_boss;

use cryo::Strategy;

/// Returns all available strategies.
///
/// All developed strategies must be included in this registry.
pub fn strategies() -> &'static [Strategy] {
    &[
        easy_dead_ahead_gso::STRATEGY,
        easy_dead_ahead_gso_crook_boss::STRATEGY,
    ]
}

/// Returns the strategy with the specified name.
///
/// Strategy names are used by Cryo configuration files to select which strategy
/// to run.
pub fn get(name: &str) -> Option<Strategy> {
    strategies()
        .iter()
        .find(|s| s.name == name)
        .copied()
}