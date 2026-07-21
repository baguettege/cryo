use crate::{
    Result, Difficulty, Map, Modifier, Monitor, Button, calibrate_camera, respawn, wait_for_load,
    rejoin, enter_match, select_modifiers, select_map, mouse, debug, info, warn, duration, sleep,
    gui::match_end::{RESTART_MATCH, PLAY_AGAIN, RETURN_TO_LOBBY},
};
use std::time::{Duration, Instant};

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

/// The number of successful `"Return To Lobby"` reads to confirm the match has ended.
const STREAK_THRESHOLD: u32 = 3;
/// The interval at which to poll the screen.
const POLL_INTERVAL: Duration = duration!(500 ms);
/// The minimum similarity required to consider detected text a match.
const TEXT_SIMILARITY_THRESHOLD: f64 = 0.85;

/// Waits for the match end screen to appear, indicating the match has ended.
///
/// Returns `Ok(true)` once the match has ended, or `Ok(false)` if timed out.
pub fn wait_for_match_end(monitor: &Monitor, timeout: Duration) -> Result<bool> {
    // We use OCR instead of template matching to detect "Return To Lobby" because
    // template matching was found to be unreliable for text detection, making it
    // difficult to distinguish the button text reliably.

    let start = Instant::now();
    let mut streak = 0u32;

    while start.elapsed() < timeout {
        sleep!(POLL_INTERVAL);

        let capture = monitor.capture_region(1000, 820, 218, 28)?;
        let lines = capture.text()?;

        let found = lines.iter().any(|s| is_match_end_text(s));

        debug!("match-end_found={found}, match_end_lines=[{}]", lines.join(", "));

        streak = if found { streak + 1 } else { 0 };
        if streak >= STREAK_THRESHOLD {
            return Ok(true);
        }
    }

    Ok(false)
}

/// Returns whether `input` is similar enough to the match end menu text.
fn is_match_end_text(input: &str) -> bool {
    let input = normalize_text(input);
    let distance = strsim::normalized_levenshtein(&input, "return to lobby");
    distance >= TEXT_SIMILARITY_THRESHOLD
}

/// Normalizes `input` by:
/// - lowercasing
/// - removing non-alphanumeric characters with spaces
/// - collapsing whitespaces
fn normalize_text(input: &str) -> String {
    input
        .to_ascii_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { ' ' })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}