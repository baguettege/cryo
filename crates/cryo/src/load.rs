use crate::{Result, Image, Monitor, sleep, duration, debug};
use std::{sync::LazyLock, time::{Duration, Instant}};

/// The reference photo used to detect the loading screen.
///
/// Captured at:
/// - `1920x1080`
/// - Fullscreen
/// - Top-left coordinate `(900, 650)`
/// - `100x100`
///
/// The template image must be:
/// - Top-left coordinate `(910, 660)`
/// - `80x80`
static LOAD_REFERENCE: LazyLock<Image> = LazyLock::new(|| {
    Image::from_bytes(include_bytes!("../../../resources/load.png"))
        .expect("embedded load image is corrupt")
});

/// See [`Image::matches`].
const MATCH_THRESHOLD: f32 = 0.95;
/// The number of successful captures in a row to confirm a state change.
///
/// A higher value may result in more accurate captures, but can cause a failed
/// detection if the loading screen is present for a short length of time.
const STREAK_THRESHOLD: u32 = 3;
/// The interval at which to poll the screen.
///
/// A lower value may result in faster detection, but can cause a performance
/// hit.
const POLL_INTERVAL: Duration = duration!(250 ms);

enum State {
    NotLoading,
    Loading,
}

/// Waits for the loading screen to appear and disappear, indicating the
/// game has finished loading.
///
/// Returns `Ok(true)` once loading has finished, or `Ok(false)` if timed out.
pub fn wait_for_load(monitor: &Monitor, timeout: Duration) -> Result<bool> {
    let start = Instant::now();
    let mut state = State::NotLoading;
    let mut streak: u32 = 0;

    while start.elapsed() < timeout {
        sleep!(POLL_INTERVAL);

        let capture = monitor.capture_region(910, 660, 80, 80)?;
        let matches = LOAD_REFERENCE.matches(&capture, MATCH_THRESHOLD);

        debug!("load_matches={matches}");

        match state {
            State::NotLoading => {
                streak = if matches { streak + 1 } else { 0 };

                if streak >= STREAK_THRESHOLD {
                    state = State::Loading;
                    streak = 0;
                }
            }
            State::Loading => {
                streak = if matches { 0 } else { streak + 1 };

                if streak >= STREAK_THRESHOLD {
                    return Ok(true);
                }
            }
        }
    }

    Ok(false)
}