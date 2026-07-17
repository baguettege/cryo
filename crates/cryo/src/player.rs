use crate::{Result, Key, sleep, key};

/// Respawns the player's character, blocking until the respawn completes.
pub fn respawn() -> Result<()> {
    key!(press Key::Esc)?;
    sleep!(200 ms);
    key!(press Key::R)?;
    sleep!(200 ms);
    key!(press Key::Enter)?;
    sleep!(6 s);
    Ok(())
}