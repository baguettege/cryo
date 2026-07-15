//! I/O primitives for Cryo.
//!
//! This crate provides abstractions for keyboard, mouse, monitor, and image
//! operations used by Cryo.

mod macros;
mod kbm;
mod image;
mod monitor;

pub use self::{
    kbm::{Button, Scroll, Key, Kbm},
    image::Image,
    monitor::Monitor,
};