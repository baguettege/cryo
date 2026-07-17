//! Utility for calibrating the player's camera to develop macros for TDS with
//! Cryo.
//!
//! Controls
//!
//! - `F8` to exit
//! - `F7` to calibrate the camera

use std::process;
use cryo::calibrate_camera;
use rdev::{EventType, Key};

fn main() {
    println!("F8 to exit");

    let result = rdev::listen(|event| {
        match event.event_type {
            EventType::KeyPress(Key::F8) => {
                process::exit(0);
            }
            EventType::KeyPress(Key::F7) => {
                if let Err(e) = calibrate_camera() {
                    eprintln!("error calibrating camera: {e}");
                }
            }
            _ => {}
        }
    });

    if let Err(e) = result {
        eprintln!("error listening for events: {e:?}");
        process::exit(1);
    }
}