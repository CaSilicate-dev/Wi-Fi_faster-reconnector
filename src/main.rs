mod func;
mod structs;

use chrono::Local;
use env_logger::{Builder, Env};
use log::{error, info, warn};
use std::fs;
use std::io::Write;
use std::time::Duration;
use structs::*;
use tokio::time::{MissedTickBehavior, interval};

#[cfg(target_os = "windows")]
compile_error!("This crate does not support Windows.");

#[tokio::main]
async fn main() {
    let f = fs::read_to_string("config.json").expect("Failed to read config.json");
    let config: AppConfig = serde_json::from_str(f.as_str()).expect("Failed to parse config.json");

    Builder::from_env(Env::default().default_filter_or("warn"))
        .format(|buf, record| {
            let now = Local::now().format("%Y-%m-%d %H:%M:%S%.3f");
            writeln!(buf, "[{} | {}] {}", now, record.level(), record.args())
        })
        .init();

    let address = config.address;
    let max_fault = config.max_fault;
    let cd_ms = config.cd_ms;
    let interval_ms = config.interval_ms;

    if address.is_empty() {
        error!("Address must not be empty");
    }
    if max_fault <= 0 {
        error!("Maximum fault must be greater than 0");
    }
    if cd_ms <= 0 {
        error!("Cooldown Must be greater than 0");
    }
    if interval_ms <= 0 {
        error!("Interval must be greater than 0");
    }

    let mut fault = FaultCounter::new(0);
    let payload = [0; 8];

    let mut ticker = interval(Duration::from_millis(interval_ms as u64));
    ticker.set_missed_tick_behavior(MissedTickBehavior::Skip);

    loop {
        ticker.tick().await;

        info!("faults: {}", fault.count());
        match surge_ping::ping(address.parse().expect("Invalid address"), &payload).await {
            Ok(_) => {
                fault.decrement();
            }
            Err(e) => {
                warn!("Failed to ping: {}", e);
                fault.increment();
            }
        };
        if fault.count() > max_fault {
            warn!("faults reached the max fault limit");
            info!(
                "trying to execute reconnect command: {}",
                config.reconnect_command
            );
            match func::execute_command(config.reconnect_command.as_str()) {
                Ok(_) => {
                    info!("Executed {}", config.reconnect_command);
                }
                Err(e) => {
                    error!("Failed to execute: {}", e);
                }
            };
            info!("sleeping {} ms", config.cd_ms);
            tokio::time::sleep(Duration::from_millis(cd_ms as u64)).await;
            info!("reset faults counter");
            fault.set_count(0);
        }
    }
}
