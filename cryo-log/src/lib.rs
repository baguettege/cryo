//! Logging utilities for Cryo.

use std::fmt::{Display, Formatter, Arguments};
use chrono::Local;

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

#[doc(hidden)]
pub fn log(args: Arguments, level: Level) {
    let time = Local::now().format("%H:%M:%S");
    let log = format_args!("{level} {time}: {args}");

    match level {
        Level::Debug | Level::Info => println!("{log}"),
        Level::Warn | Level::Error => eprintln!("{log}"),
    }
}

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