//! Logging utilities for Cryo.
//!
//! Currently, supports logging to:
//! - terminal
//! - file
//! - webhook

mod terminal;
mod file;
mod webhook;

use std::{sync::LazyLock, fmt::{Display, Formatter, Arguments}};
use chrono::{Local, DateTime};

/// Logs at the `debug` level with the current system time prepended.
#[macro_export]
macro_rules! debug {
    ($($arg:tt)*) => {
        $crate::log(format_args!($($arg)*), $crate::Level::Debug)
    };
}

/// Logs at the `info` level with the current system time prepended.
#[macro_export]
macro_rules! info {
    ($($arg:tt)*) => {
        $crate::log(format_args!($($arg)*), $crate::Level::Info)
    };
}

/// Logs at the `warn` level with the current system time prepended.
#[macro_export]
macro_rules! warn {
    ($($arg:tt)*) => {
        $crate::log(format_args!($($arg)*), $crate::Level::Warn)
    };
}

/// Logs at the `error` level with the current system time prepended.
#[macro_export]
macro_rules! error {
    ($($arg:tt)*) => {
        $crate::log(format_args!($($arg)*), $crate::Level::Error)
    };
}

#[doc(hidden)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Level {
    Debug,
    Info,
    Warn,
    Error,
}

impl Display for Level {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", match self {
            Level::Debug => "debug",
            Level::Info => "info",
            Level::Warn => "warn",
            Level::Error => "error",
        })
    }
}

/// Represents a single log message.
#[derive(Debug, Clone, Copy)]
struct Log<'a> {
    level: Level,
    time: DateTime<Local>,
    args: Arguments<'a>,
}

impl<'a> Log<'a> {
    /// Creates a new [`Log`] with the current local time.
    fn new(level: Level, args: Arguments<'a>) -> Self {
        Self { level, time: Local::now(), args }
    }
}

impl Display for Log<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{} {}: {}",
            self.level,
            self.time.format("%H:%M:%S"),
            self.args,
        )
    }
}

/// Whether debug logging is enabled through the `DEBUG` environment variable.
///
/// Enabled when `DEBUG` is set to `"true"` (case-insensitive).
static DEBUG: LazyLock<bool> = LazyLock::new(|| {
    std::env::var("DEBUG").is_ok_and(|s| s.eq_ignore_ascii_case("true"))
});

#[doc(hidden)]
pub fn log(args: Arguments, level: Level) {
    if level == Level::Debug && !*DEBUG { return; }
    let log = Log::new(level, args);

    terminal::log(log);
    file::log(log);
    webhook::log(log);
}