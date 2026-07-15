use crate::Image;
use image::DynamicImage;
use anyhow::{Result, bail};

thread_local! {
    static MONITORS: Vec<Monitor> = xcap::Monitor::all()
        .expect("failed to enumerate monitors")
        .into_iter()
        .map(|monitor| Monitor::new(monitor))
        .collect();
}

thread_local! {
    static PRIMARY: Option<Monitor> = MONITORS.with(|monitors| {
        monitors
            .iter()
            .find(|monitor| monitor.monitor.is_primary().unwrap_or(false))
            .map(Monitor::clone)
    });
}

/// A display monitor.
#[derive(Clone)]
pub struct Monitor {
    monitor: xcap::Monitor,
}

impl Monitor {
    /// Creates a new [`Monitor`] from `monitor`.
    pub fn new(monitor: xcap::Monitor) -> Self {
        Self { monitor }
    }

    /// Runs `f` with the `n`th monitor, enumerated once and cached.
    ///
    /// Returns [`Err`] if the `n`th monitor does not exist.
    pub fn with<F, R>(n: usize, f: F) -> Result<R>
    where
        F: FnOnce(&Self) -> R,
    {
        MONITORS.with(|monitors| {
            match monitors.get(n) {
                None => bail!("monitor {n} not found"),
                Some(monitor) => Ok(f(monitor)),
            }
        })
    }

    /// Runs `f` with the primary monitor, enumerated once and cached.
    ///
    /// Returns [`Err`] if the primary monitor does not exist.
    pub fn with_primary<F, R>(f: F) -> Result<R>
    where
        F: FnOnce(&Self) -> R,
    {
        PRIMARY.with(|monitor| {
            match monitor {
                None => bail!("primary monitor not found"),
                Some(monitor) => Ok(f(monitor)),
            }
        })
    }
}

impl Monitor {
    /// Captures the entire monitor into an [`Image`].
    pub fn capture(&self) -> Result<Image> {
        let image = DynamicImage::ImageRgba8(self.monitor.capture_image()?);
        Ok(Image::new(image))
    }

    /// Captures the specified region on the monitor into an [`Image`].
    pub fn capture_region(&self, x: u32, y: u32, width: u32, height: u32) -> Result<Image> {
        let image = DynamicImage::ImageRgba8(self.monitor.capture_region(x, y, width, height)?);
        Ok(Image::new(image))
    }
}