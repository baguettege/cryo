use crate::{Result, Monitor, wait_for_load, sleep, info, warn, bail};
use std::{time::Duration, process::{Command, Stdio}};

/// Attempts to join TDS, blocking until it succeeds. This will wait for the game
/// to fully load before returning.
///
/// Each attempt waits up to `load_timeout` for the game to fully load before
/// retrying.
///
/// Returns [`Err`] if all join attempts fail or an unexpected error occurs.
pub fn join(monitor: &Monitor, load_timeout: Duration, max_attempts: u32) -> Result<()> {
    for attempt in 1..=max_attempts {
        info!("joining: attempt {attempt}");
        start_process()?;

        if wait_for_load(monitor, load_timeout)? {
            info!("joined in {attempt} attempts");
            return Ok(());
        }

        warn!("joining: timed out");
        leave()?;
        sleep!(2 s);
    }

    bail!("failed to join after {max_attempts} attempts");
}

/// Kills the Roblox process.
///
/// Returns [`Err`] if an unexpected error occurs. It will not return an error
/// if the process was not killed.
pub fn leave() -> Result<()> {
    kill_process()?;
    info!("left");
    Ok(())
}

/// Rejoins TDS. This is the same as calling [`leave`] followed by [`join`].
pub fn rejoin(monitor: &Monitor, timeout: Duration, max_attempts: u32) -> Result<()> {
    leave()?;
    sleep!(2 s); // Allow Roblox to fully terminate before launching a new instance.
    join(monitor, timeout, max_attempts)?;
    Ok(())
}

const TDS_URI: &str = "roblox://placeId=3260590327";

fn start_process() -> Result<()> {
    Command::new("cmd")
        .args(["/C", "start", "", TDS_URI])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()?;
    Ok(())
}

const ROBLOX_PROCESS: &str = "RobloxPlayerBeta.exe";

fn kill_process() -> Result<()> {
    Command::new("taskkill")
        .args(["/IM", ROBLOX_PROCESS, "/F"])
        .spawn()?;
    Ok(())
}