mod config;

use anyhow::Context;
use chrono::Local;
use clap::Parser;
use rumqttc::{AsyncClient, Event, Incoming, MqttOptions, QoS};
use serde::Deserialize;
use std::fs::{File, OpenOptions};
use std::io::Write;
use tokio::time::{Duration, MissedTickBehavior, interval};

#[derive(Parser)]
#[command(about = "MQTT thermistor data logger")]
struct Args {
    /// Path to config file
    #[arg(short, long, default_value = "config.toml")]
    config: std::path::PathBuf,

    /// Interval between SendData commands, in seconds
    #[arg(short, long)]
    interval: u64,
}

#[derive(Deserialize)]
struct AdcData {
    adc0: i16,
    adc1: i16,
    adc2: i16,
}

fn open_csv(log_dir: &str, date: chrono::NaiveDate) -> anyhow::Result<File> {
    std::fs::create_dir_all(log_dir)?;
    let path = format!("{}/{}.csv", log_dir, date.format("%Y-%m-%d"));
    let exists = std::path::Path::new(&path).exists();
    let mut file = OpenOptions::new().create(true).append(true).open(&path)?;
    if !exists {
        writeln!(file, "timestamp,adc0,adc1,adc2")?;
    }
    Ok(file)
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();

    let args = Args::parse();
    let cfg = config::load(&args.config)
        .with_context(|| format!("Failed to load {}", args.config.display()))?;

    let mut opts = MqttOptions::new(&cfg.device_id, &cfg.mqtt_host, cfg.mqtt_port);
    opts.set_keep_alive(Duration::from_secs(30));
    if !cfg.mqtt_user.is_empty() {
        opts.set_credentials(&cfg.mqtt_user, &cfg.mqtt_pass);
    }

    log::info!("─── moon_temp_logger ───────────────────────────");
    log::info!("  config   : {}", args.config.display());
    log::info!("  broker   : {}:{}", cfg.mqtt_host, cfg.mqtt_port);
    log::info!("  device   : {}", cfg.device_id);
    log::info!("  sensor   : {}", cfg.sensor_id);
    log::info!("  log dir  : {}", cfg.log_dir);
    log::info!("  interval : {}s", args.interval);
    log::info!("────────────────────────────────────────────────");

    let (client, mut eventloop) = AsyncClient::new(opts, 32);

    let data_topic = format!("{}/data", cfg.sensor_id);
    let cmd_topic  = format!("{}/cmd",  cfg.sensor_id);

    client.subscribe(&data_topic, QoS::AtMostOnce).await?;
    log::info!("Subscribed  → {data_topic}");

    let mut ticker = interval(Duration::from_secs(args.interval));
    ticker.set_missed_tick_behavior(MissedTickBehavior::Skip);

    let mut current_date = Local::now().date_naive();
    let mut csv = open_csv(&cfg.log_dir, current_date)?;

    loop {
        tokio::select! {
            _ = ticker.tick() => {
                log::info!("TX  → {}  {{\"cmd\":\"SendData\"}}", cmd_topic);
                if let Err(e) = client
                    .publish(&cmd_topic, QoS::AtMostOnce, false, r#"{"cmd":"SendData"}"#)
                    .await
                {
                    log::error!("Publish error: {e}");
                }
            }
            event = eventloop.poll() => {
                match event {
                    Ok(Event::Incoming(Incoming::Publish(p))) => {
                        let now   = Local::now();
                        let today = now.date_naive();
                        if today != current_date {
                            current_date = today;
                            csv = open_csv(&cfg.log_dir, current_date)?;
                            log::info!("Rolled over to new log file for {today}");
                        }
                        match serde_json::from_slice::<AdcData>(&p.payload) {
                            Ok(data) => {
                                let ts = now.format("%Y-%m-%d %H:%M:%S");
                                log::info!("RX  ← {}  adc0={}  adc1={}  adc2={}", p.topic, data.adc0, data.adc1, data.adc2);
                                writeln!(csv, "{ts},{},{},{}", data.adc0, data.adc1, data.adc2)?;
                                csv.flush()?;
                            }
                            Err(e) => log::warn!("RX  ← {}  bad JSON: {e}", p.topic),
                        }
                    }
                    Ok(_)    => {}
                    Err(e)   => log::error!("MQTT error: {e}"),
                }
            }
        }
    }
}
