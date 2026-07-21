use crate::{Result, Monitor, UpgradePath, duration, sleep, debug, bail};
use std::time::{Duration, Instant};

/// The number of consecutive successful reads required to confirm a value.
const STREAK_THRESHOLD: u32 = 2;
/// The interval at which to poll the screen at.
const POLL_INTERVAL: Duration = duration!(500 ms);
/// The maximum plausible amount of cash that a player can gain between polls.
const MAX_PLAUSIBLE_DELTA: u32 = 20_000;

/// Waits for the player's cash to reach `target` or `timeout` to elapse.
///
/// Cash is assumed to only increase.
///
/// Returns `Ok(true)` once a plausible reading meets or exceeds `target`, or
/// `Ok(false)` if `timeout` elapses first.
pub fn wait_for_cash(monitor: &Monitor, timeout: Duration, target: u32) -> Result<bool> {
    let start = Instant::now();
    let mut last_cash: Option<u32> = None;
    let mut streak = 0u32;

    while start.elapsed() < timeout {
        sleep!(POLL_INTERVAL);

        let capture = monitor.capture_region(1212, 1005, 72, 20)?;
        let Ok(lines) = capture.text() else { continue; };

        debug!("current_cash_lines=[{}]", lines.join(", "));

        let cash = lines
            .iter()
            .find_map(|line| parse_cash(line));
        let Some(cash) = cash else { continue; };

        let plausible = match last_cash {
            None => true,
            Some(last) => cash >= last && cash - last <= MAX_PLAUSIBLE_DELTA,
        };

        debug!("current_cash={cash}, plausible={plausible}");

        // Set the baseline regardless if the current read was plausible or not, so
        // we don't get stuck forever because of a one-off bad read.
        last_cash = Some(cash);

        if !plausible {
            streak = 0;
            continue;
        }

        streak = if cash >= target { streak + 1 } else { 0 };
        if streak >= STREAK_THRESHOLD {
            return Ok(true);
        }
    }

    Ok(false)
}

/// Reads the currently selected tower's upgrade cost.
///
/// Returns [`Err`] if a stable reading cannot be obtained before `timeout` elapses.
pub fn read_upgrade_cost(monitor: &Monitor, timeout: Duration, path: UpgradePath) -> Result<u32> {
    let start = Instant::now();
    let mut last_cost: Option<u32> = None;
    let mut streak = 0u32;

    while start.elapsed() < timeout {
        sleep!(POLL_INTERVAL);

        let capture = match path {
            UpgradePath::Single | UpgradePath::Top => monitor.capture_region(106, 610, 108, 26)?,
            UpgradePath::Bottom => monitor.capture_region(106, 735, 108, 26)?,
        };
        let lines = capture.text()?;

        debug!("upgrade_cost_lines=[{}]", lines.join(", "));

        let cost = lines
            .iter()
            .find_map(|line| parse_cash(line));
        let Some(cost) = cost else { continue; };

        debug!("upgrade_cost={cost}");

        // The first reading sets the initial previous cost but does not contribute to the streak.
        if let Some(last) = last_cost {
            streak = if last == cost { streak + 1 } else { 0 };

            if streak >= STREAK_THRESHOLD {
                return Ok(cost);
            }
        }

        last_cost = Some(cost);
    }

    bail!("failed to read upgrade price after {:.2}s", start.elapsed().as_secs_f64());
}

/// Parses a raw screen capture string into a cash value.
///
/// Strips anything resembling a `$` from the beginning and normalizes common OCR
/// character substitutions before parsing. Returns [`None`] if validating `input`'s
/// structure fails.
fn parse_cash(input: &str) -> Option<u32> {
    let input = input.trim();
    if input.is_empty() { return None; }

    let number = if matches!(input.chars().next()?, '$' | '5' | 'S' | 's') {
        let mut chars = input.chars();
        chars.next();
        chars.as_str()
    } else {
        input
    };

    let normalized: String = number
        .chars()
        .filter_map(|c| match c {
            '0'..='9' => Some(c),
            'O' | 'o' | 'Q' | 'D' => Some('0'),
            'I' | 'i' | 'l' | 'L' => Some('1'),
            'Z' | 'z' => Some('2'),
            'S' | 's' => Some('5'),
            'G' => Some('6'),
            'B' => Some('8'),
            _ => None,
        })
        .collect();
    if normalized.is_empty() { return None; }

    normalized.parse::<u32>().ok()
}