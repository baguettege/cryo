use crate::{Result, Button, Key, sleep, mouse, key};

/// Calibrates the camera to face down and be fully zoomed out.
pub fn calibrate_camera() -> Result<()> {
    mouse!(move to (1920 / 2, 1080 / 2))?;
    sleep!(20 ms);

    mouse!(down Button::Right)?;
    sleep!(20 ms);

    for dy in (0..(1920 / 2)).step_by(10) {
        mouse!(move by (0, dy))?;
    }

    sleep!(20 ms);
    mouse!(up Button::Right)?;

    key!(hold Key::O, for 750 ms)?;
    Ok(())
}