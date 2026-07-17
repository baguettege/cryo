/// Creates a new [`Duration`](std::time::Duration).
///
/// - `duration!(10 ms)` - milliseconds
/// - `duration!(10 s)` - seconds
/// - `duration!(10 m)` - minutes
#[macro_export]
macro_rules! duration {
    ($n:literal ms) => { ::std::time::Duration::from_millis($n) };
    ($n:literal s) => { ::std::time::Duration::from_secs($n) };
    ($n:literal m) => { ::std::time::Duration::from_mins($n) };
}

/// Sleeps the current thread for the given duration.
///
/// - `sleep!(Duration::from_secs(4))` - pre-existing [`Duration`](std::time::Duration)
/// - `sleep!(10 s)` - see [`duration`](crate::duration)
#[macro_export]
macro_rules! sleep {
    ($duration:expr) => { ::std::thread::sleep($duration) };
    ($duration:literal $unit:ident) => { ::std::thread::sleep($crate::duration!($duration $unit)) };
}