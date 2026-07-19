use super::{Log, Level, terminal};
use std::{sync::{LazyLock, Mutex}, fs::{File, OpenOptions}, io::Write};
use chrono::Local;

/// The latest log file.
///
/// Writes are not buffered because the process may exit without running
/// destructors to flush pending logs.
static FILE: LazyLock<Option<Mutex<File>>> = LazyLock::new(|| {
    let file = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open("latest.log");

    match file {
        Ok(file) => Some(Mutex::new(file)),
        Err(e) => {
            let log = Log {
                level: Level::Error,
                time: Local::now(),
                args: format_args!("failed to open `latest.log`: {e}; file logging disabled"),
            };
            terminal::log(log);
            None
        }
    }
});

/// Writes a log message to the log file.
///
/// Errors encountered while writing are logged to the terminal and do not panic.
pub(super) fn log(log: Log) {
    if let Some(file) = &*FILE {
        if let Err(e) = writeln!(file.lock().unwrap(), "{log}") {
            let log = Log {
                level: Level::Error,
                time: Local::now(),
                args: format_args!("error writing to `latest.log`: {e}"),
            };
            terminal::log(log);
        }
    }
}