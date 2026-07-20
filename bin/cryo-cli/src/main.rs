//! Command-line interface for Cryo.
//!
//! `cryo-cli` is the executable distributed with Cryo. It loads `config.json`,
//! initializes the specified monitor, and runs the selected strategy using
//! the Cryo runtime.

mod config;

use self::config::{Config, MonitorKind};
use cryo::{Result, Monitor, info, error, sleep, bail};

fn main() -> Result<()> {
    let _ = dotenv::dotenv();
    let config = match Config::load() {
        Ok(config) => config,
        Err(e) => bail!("failed to read `config.json`: {e}"),
    };
    
    cryo::enable_exit_hotkey();
    loop {
        if let Err(e) = run(&config) {
            error!("{e}");
            info!("restarting");
            sleep!(5 s);
        }
    }
}

/// Runs a singular session of Cryo with the specified config.
fn run(config: &Config) -> Result<()> {
    let monitor = match config.monitor {
        MonitorKind::Primary => Monitor::primary()?,
        MonitorKind::Index { index } => Monitor::nth(index)?,
    };

    info!("using monitor `{}`", monitor.name()?);
    info!("running strategy: {}", config.strategy.name);

    cryo::run(
        config.strategy,
        &monitor,
        config.load_timeout,
        config.max_join_attempts,
    )
}