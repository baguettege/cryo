mod load;

#[cfg(not(target_os = "windows"))]
compile_error!("Cryo only supports Windows");

pub use cryo_io::{Button, Scroll, Key, Kbm, Image, Monitor, duration, sleep};
pub use cryo_log::{debug, info, warn, error};
pub use cryo_tds::{Modifier, Map, Difficulty, gui};
pub use anyhow::{Result, Error, bail, anyhow};