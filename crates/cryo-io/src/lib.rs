//! I/O primitives for Cryo.

#[cfg(not(target_os = "windows"))]
compile_error!("Cryo only supports Windows");

mod macros;
mod kbm;
mod image;
mod monitor;

pub use self::{
    kbm::{Button, Scroll, Key, Kbm},
    image::Image,
    monitor::Monitor,
};