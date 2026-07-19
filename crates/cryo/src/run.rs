use crate::{
    Result, Strategy, Goal, Monitor, Game, Difficulty, Map, Modifier, calibrate_camera, respawn,
    wait_for_load, join, leave, rejoin, claim_login_reward, enter_match, select_modifiers, select_map,
    ready_up, wait_for_match_end, restart_match, play_again, sleep, info, warn, error,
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
/// until an error occurs. Pressing `F8` can be used to exit the process.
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
    exit_on_f8();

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

        let mut game = Game::new(monitor.clone(), strategy.loadout);
        (strategy.run)(&mut game)?;

        info!("waiting for match to end");

        // If waiting for the match to end fails, rejoin instead of bailing to stop
        // a genuine failure to read the screen from crashing the program.
        if !wait_for_match_end(monitor, strategy.match_end_timeout)? {
            warn!(
                "timed out waiting for match to end after {:.2}s, rejoining",
                strategy.match_end_timeout.as_secs_f64(),
            );

            leave()?;
            join_match(
                strategy.difficulty,
                strategy.map,
                strategy.modifiers,
                monitor,
                load_timeout,
                max_join_attempts,
            )?;

            continue;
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

fn exit_on_f8() {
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