use crate::{Result, Button, mouse, info, gui::match_start::READY};

/// Readies up for the match. This assumes the player is currently on a map
/// before the match has begun.
pub fn ready_up() -> Result<()> {
    info!("starting match");
    mouse!(click Button::Left, at READY)
}