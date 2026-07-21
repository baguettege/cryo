use super::{Log, Level, terminal, file};
use std::{sync::{LazyLock, mpsc::{self, SyncSender}}, fmt::Arguments, thread};
use cryo_io::Webhook;

/// The maximum number of queued webhook log messages before [`log`] starts dropping
/// new ones rather than blocking.
const CHANNEL_BOUND: usize = 100;

/// The webhook sender, if a webhook is configured via `DISCORD_WEBHOOK_URL`.
///
/// [`None`] if the environment variable is unset or the URL is invalid. In both
/// cases, [`log`] silently does nothing rather than failing.
static WEBHOOK: LazyLock<Option<SyncSender<String>>> = LazyLock::new(|| {
    let url = std::env::var("DISCORD_WEBHOOK_URL").ok()?;

    let webhook = match Webhook::new(url) {
        Ok(webhook) => webhook,
        Err(e) => {
            log_error(format_args!("invalid webhook url: {e}"));
            return None;
        }
    };

    let (tx, rx) = mpsc::sync_channel::<String>(CHANNEL_BOUND);

    thread::spawn(move || {
        while let Ok(message) = rx.recv() {
            if let Err(e) = webhook.send(message) {
                log_error(format_args!("error sending to discord webhook: {e}"))
            }
        }
    });

    Some(tx)
});

/// Logs to the terminal and the log file with the error level.
fn log_error(args: Arguments) {
    let log = Log::new(Level::Error, args);
    terminal::log(log);
    file::log(log);
}

/// Logs to Discord, if a webhook URL is configured.
///
/// Debug logs are never sent. Sending never blocks, if the queue is full, this log is
/// dropped and a failure is logged locally.
pub(crate) fn log(log: Log) {
    if log.level == Level::Debug { return; }

    if let Some(webhook) = &*WEBHOOK
        && let Err(e) = webhook.try_send(log.to_string())
    {
        log_error(format_args!("failed to queue webhook log: {e}"));
    }
}