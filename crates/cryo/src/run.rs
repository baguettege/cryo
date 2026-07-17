use crate::{
    Result, Difficulty, Map, Modifier, Goal, Monitor, Game, Placement,
    calibrate_camera, respawn, wait_for_load, join, rejoin, claim_login_reward, enter_match,
    select_modifiers, select_map, ready_up, restart_match, play_again, sleep, info, error,
};
use std::{time::Duration, thread, process};
use rdev::EventType;

/// The entry point for Cryo.
///
/// Runs a farming loop:
/// - joins TDS
/// - enters a match with the specified configuration
/// - readies up
/// - runs `strategy`
/// - replays or restarts the match depending on `goal`
/// - repeats
///
/// Recovers automatically from stuck loads at every stage, but does not explicitly
/// handle unexpected disconnects.
///
/// This function does not return under normal operation - it loops indefinitely
/// until an error occurs. Pressing `F8` can be used to exit the process.
pub fn run<P, S>(
    difficulty: Difficulty,
    map: Map,
    modifiers: &[Modifier],
    goal: Goal,
    strategy: S,
    monitor: &Monitor,
    join_timeout: Duration,
    max_join_attempts: u32,
) -> Result<()>
where
    P: Placement,
    S: Fn(&mut Game<P>) -> Result<()>,
{
    exit_on_f8();

    join(monitor, join_timeout, max_join_attempts)?;
    sleep!(5 s);
    claim_login_reward()?;

    loop {
        enter_match(difficulty)?;
        if wait_for_load(monitor, join_timeout)? { break ;}
        rejoin(monitor, join_timeout, max_join_attempts)?;
    }

    sleep!(2500 ms);

    respawn()?;
    calibrate_camera()?;

    select_modifiers(modifiers)?;
    sleep!(500 ms);
    select_map(map)?;
    sleep!(10 s);

    loop {
        calibrate_camera()?;
        ready_up()?;
        strategy(&mut Game::new())?;

        match goal {
            Goal::Triumph => play_again(
                difficulty,
                map,
                modifiers,
                monitor,
                join_timeout,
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