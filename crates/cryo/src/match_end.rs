use crate::{
    Result, Difficulty, Map, Modifier, Monitor, Button, calibrate_camera, respawn, wait_for_load,
    rejoin, enter_match, select_modifiers, select_map, mouse, info, warn,
    gui::match_end::{RESTART_MATCH, PLAY_AGAIN, RETURN_TO_LOBBY},
};
use std::time::Duration;

/// Restarts the current match. This assumes the player is currently at the
/// `YOU LOST` menu.
///
/// Returns immediately after clicking the `Restart Match` button. It does not
/// wait for the new match to load.
pub fn restart_match() -> Result<()> {
    info!("restarting match");
    mouse!(click Button::Left, at RESTART_MATCH)
}

/// Replays the current match. This assumes the player is currently at the
/// `TRIUMPH` menu.
///
/// Waits for the game to load into the survival map selection lobby, rejoining
/// if needed. It then selects the specified modifiers and map, returning after the
/// map has been selected. It does not wait for the map to load in.
pub fn play_again(
    difficulty: Difficulty,
    map: Map,
    modifiers: &[Modifier],
    monitor: &Monitor,
    timeout: Duration,
    max_attempts: u32,
) -> Result<()> {
    info!("playing match again");
    mouse!(click Button::Left, at PLAY_AGAIN)?;

    loop {
        if wait_for_load(monitor, timeout)? { break; }
        warn!("failed to load into map selection lobby, rejoining");

        rejoin(monitor, timeout, max_attempts)?;
        enter_match(difficulty)?;
    }

    respawn()?;
    calibrate_camera()?;

    select_modifiers(modifiers)?;
    select_map(map)?;

    Ok(())
}

/// Returns to the lobby after a match. This assumes the player is either at the
/// `YOU LOST` or `TRIUMPH` menu.
///
/// Waits for the game to load into the lobby, rejoining if needed.
pub fn return_to_lobby(monitor: &Monitor, timeout: Duration, max_attempts: u32) -> Result<()> {
    info!("returning to lobby");
    mouse!(click Button::Left, at RETURN_TO_LOBBY)?;

    if !wait_for_load(monitor, timeout)? {
        warn!("failed to return to lobby, rejoining");
        rejoin(monitor, timeout, max_attempts)?;
    }

    Ok(())
}