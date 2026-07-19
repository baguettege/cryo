use crate::{Result, Button, Key, sleep, mouse, key};

/// Calibrates the camera to face down and be fully zoomed out.
///
/// It is recommended to use maximum sensitivity for this to work reliably.
pub fn calibrate_camera() -> Result<()> {
    mouse!(move to (1920 / 2, 1080 / 2))?;
    sleep!(40 ms);

    mouse!(down Button::Right)?;
    sleep!(40 ms);

    for dy in (0..(1920 / 2)).step_by(10) {
        mouse!(move by (0, dy))?;
        sleep!(5 ms);
    }

    sleep!(40 ms);
    mouse!(up Button::Right)?;
    sleep!(40 ms);

    key!(hold Key::O, for 750 ms)?;
    Ok(())
}