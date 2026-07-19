//! Logging utilities for Cryo.

mod terminal;
mod file;

use std::{sync::LazyLock, fmt::{Display, Formatter, Arguments}};
use chrono::{Local, DateTime};

/// Logs to the console at the `debug` level with the current system time prepended.
#[macro_export]
macro_rules! debug {
    ($($arg:tt)*) => {
        $crate::log(format_args!($($arg)*), $crate::Level::Debug)
    };
}

/// Logs to the console at the `info` level with the current system time prepended.
#[macro_export]
macro_rules! info {
    ($($arg:tt)*) => {
        $crate::log(format_args!($($arg)*), $crate::Level::Info)
    };
}

/// Logs to the console at the `warn` level with the current system time prepended.
#[macro_export]
macro_rules! warn {
    ($($arg:tt)*) => {
        $crate::log(format_args!($($arg)*), $crate::Level::Warn)
    };
}

/// Logs to the console at the `error` level with the current system time prepended.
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

    let time = Local::now();
    let log = Log { level, time, args };
    
    terminal::log(log);
    file::log(log);
}