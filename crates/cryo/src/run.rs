use crate::{
    Result, Strategy, Goal, Monitor, Game, Difficulty, Map, Modifier, calibrate_camera, respawn,
    wait_for_load, join, rejoin, claim_login_reward, enter_match, select_modifiers, select_map,
    ready_up, wait_for_match_end, restart_match, play_again, sleep, info, error, bail,
};
use std::{time::Duration, thread, process};
use rdev::EventType;

/// The entry point for Cryo.
///
/// Runs a farming loop:
/// - joins TDS
/// - enters a match with the specified configuration
/// - readies up
/// - runs `strategy.run`
/// - replays or restarts the match depending on `goal`
/// - repeats
///
/// Recovers automatically from stuck loads at every stage, but does not explicitly
/// handle unexpected disconnects.
///
/// This function does not return under normal operation - it loops indefinitely
/// until an error occurs. It is recommended to call [`enable_exit_hotkey`] before
/// calling this.
///
/// # Notes
///
/// This assumes:
/// - the player has VIP
/// - the players loadout matches `strategy.loadout`
/// - the player has all the modifiers in `strategy.modifiers` unlocked
pub fn run(
    strategy: Strategy,
    monitor: &Monitor,
    load_timeout: Duration,
    max_join_attempts: u32,
) -> Result<()> {
    join_match(
        strategy.difficulty,
        strategy.map,
        strategy.modifiers,
        monitor,
        load_timeout,
        max_join_attempts,
    )?;

    loop {
        calibrate_camera()?;
        sleep!(1 s);
        ready_up()?;
        sleep!(1 s);

        let inflation = strategy.modifiers.iter().any(|&m| m == Modifier::Inflation);
        let mut game = Game::new(monitor.clone(), strategy.loadout, inflation);
        (strategy.run)(&mut game)?;

        info!("waiting for match to end");
        if !wait_for_match_end(monitor, strategy.match_end_timeout)? {
            bail!(
                "timed out waiting for match to end after {:.2}s",
                strategy.match_end_timeout.as_secs_f64(),
            );
        }

        match strategy.goal {
            Goal::Triumph => play_again(
                strategy.difficulty,
                strategy.map,
                strategy.modifiers,
                monitor,
                load_timeout,
                max_join_attempts,
            )?,
            Goal::Lose => restart_match()?,
        }

        sleep!(10 s);
    }
}

/// Enables the F8 exit hotkey.
///
/// Spawns a background thread that listens for F8 key presses and terminates
/// the process when pressed.
pub fn enable_exit_hotkey() {
    thread::spawn(|| {
        info!("F8 to exit");

        let result = rdev::listen(|event| {
            if let EventType::KeyPress(rdev::Key::F8) = event.event_type {
                process::exit(0);
            }
        });

        if let Err(e) = result {
            error!("error listening for events: {e:?}");
            // Exit now, as we don't want the macro to run without being able to freely exit.
            process::exit(1);
        }
    });
}

/// Joins a match with the specified configuration.
///
/// Joins TDS and enters a match, returning once the map has been selected, fully
/// loaded, and the match is ready to start.
fn join_match(
    difficulty: Difficulty,
    map: Map,
    modifiers: &[Modifier],
    monitor: &Monitor,
    load_timeout: Duration,
    max_join_attempts: u32,
) -> Result<()> {
    join(monitor, load_timeout, max_join_attempts)?;

    loop {
        sleep!(5 s);
        claim_login_reward()?;

        enter_match(difficulty)?;
        if wait_for_load(monitor, load_timeout)? { break; }

        rejoin(monitor, load_timeout, max_join_attempts)?;
    }

    sleep!(2500 ms);

    respawn()?;
    calibrate_camera()?;

    select_modifiers(modifiers)?;
    sleep!(500 ms);
    select_map(map)?;
    sleep!(10 s);

    Ok(())
}