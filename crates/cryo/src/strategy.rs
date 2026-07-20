use crate::{Result, Tower, Difficulty, Map, Modifier, Goal, Game};
use std::time::Duration;

/// A complete survival strategy for TDS.
///
/// `run` is called once per match with a fresh [`Game`], built using `loadout`.
/// It is expected to place, upgrade, and sell towers according to `difficulty`,
/// `map`, and `modifiers`.
///
/// The match lifecycle is managed by Cryo. [`Strategy`]s should only contain the
/// gameplay logic and should not handle joining, loading, or match end detection.
#[derive(Debug, Clone, Copy)]
pub struct Strategy {
    /// The name of this strategy.
    pub name: &'static str,
    /// The tower loadout available to `run`.
    pub loadout: [Option<Tower>; 5],
    /// The difficulty to select before entering a match.
    pub difficulty: Difficulty,
    /// The map to select before entering a match.
    pub map: Map,
    /// The modifiers to select before entering a match.
    pub modifiers: &'static [Modifier],
    /// The goal of this strategy.
    pub goal: Goal,
    /// The strategy logic itself, ran once per match.
    ///
    /// This should only contain gameplay logic. It does not need to handle
    /// waiting for the match to end and replaying.
    pub run: fn(&mut Game) -> Result<()>,
    /// The maximum time to wait for the match to end after `run` completes.
    pub match_end_timeout: Duration,
}