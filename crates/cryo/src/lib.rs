//! The public interface for Cryo.
//!
//! This crate provides high-level APIs for developing TDS macros. It handles
//! game interaction, match orchestration, and state tracking, allowing
//! strategies to be written using semantic operations instead of raw input.

#[cfg(not(target_os = "windows"))]
compile_error!("Cryo only supports Windows");

mod load;
mod session;
mod player;
mod camera;
mod lobby;
mod map_select;
mod match_start;
mod match_end;
mod cash;
mod game;
mod strategy;
mod run;

pub use cryo_io::{Button, Scroll, Key, Kbm, Image, Monitor, duration, sleep, mouse, key};
pub use cryo_log::{debug, info, warn, error};
pub use cryo_tds::{Modifier, Map, Difficulty, Goal, Tower, UpgradePath, gui};
pub use anyhow::{Result, Error, bail, anyhow};

pub use self::{
    load::wait_for_load,
    session::{join, leave, rejoin},
    player::respawn,
    camera::calibrate_camera,
    lobby::{claim_login_reward, enter_match},
    map_select::{select_modifiers, select_map},
    match_start::ready_up,
    match_end::{restart_match, play_again, return_to_lobby, wait_for_match_end},
    cash::{wait_for_cash, read_upgrade_cost},
    game::{Spot, PlacedTower, Game},
    strategy::Strategy,
    run::{run, enable_exit_hotkey},
};