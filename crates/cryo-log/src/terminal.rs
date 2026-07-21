use super::{Log, Level};

/// Writes `log` to the terminal.
/// 
/// Uses `stdout` for debug and informational logs and `stderr` for warnings and errors.
pub(crate) fn log(log: Log) {
    match log.level {
        Level::Debug | Level::Info => println!("{log}"),
        Level::Warn | Level::Error => eprintln!("{log}"),
    }
}