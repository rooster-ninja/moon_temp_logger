<p align="center">
  <img src="Logo_Goose.png" width="160" alt="Goose logo"/>
</p>

<h1 align="center">moon_temp_logger</h1>

<p align="center">
  Async Rust MQTT data logger — polls a three-channel NTC thermistor node and writes daily rolling CSV logs.
</p>

---

## Overview

`moon_temp_logger` is a Tokio async Rust binary that runs on any host (macOS / Linux) and acts as the data collection side of the moon temp sensor system. It periodically commands an `moon_temp_ads1115` ESP32-C3 node to send a reading, receives the ADC counts over MQTT, and appends them to a daily CSV file that rolls over at midnight.

- **MQTT-driven** — sends `{"cmd":"SendData"}` on a configurable interval, subscribes to the device's data topic
- **Daily rolling CSV logs** — one file per day, auto-created, header written once
- **Zero downtime rollover** — seamlessly switches to a new file at midnight without restarting
- **Simple TOML config** — broker, credentials, device IDs, log directory

## Related Projects

| Repo | Role |
|---|---|
| [`moon_temp_ads1115`](https://github.com/rooster-ninja/moon_temp_ads1115) | ESP32-C3 firmware — reads ADS1115, publishes data over MQTT |
| [`Moon_Temp_Calibration_Jupyter`](https://github.com/rooster-ninja/Moon_Temp_Calibration_Jupyter) | Offset calibration analysis notebook |

## MQTT Topics

`{sensor_id}` = `sensor_id` from `config.toml`.

| Direction | Topic | Payload |
|---|---|---|
| Publish | `{sensor_id}/cmd` | `{"cmd":"SendData"}` |
| Subscribe | `{sensor_id}/data` | `{"adc0":12832,"adc1":12737,"adc2":12825}` |

## Log Format

One CSV per day in `log_dir`, named `YYYY-MM-DD.csv`:

```
timestamp,adc0,adc1,adc2
2026-05-29 00:00:52,12784,12784,12784
2026-05-29 00:01:52,12784,12784,12800
...
```

## Configuration

Edit `config.toml`:

```toml
mqtt_host = "10.0.0.50"
mqtt_port = 1883
mqtt_user = ""
mqtt_pass = ""
device_id = "moon_temp"       # MQTT client ID
sensor_id = "moon-temp-001"   # topic prefix — must match firmware device_id
log_dir   = "./moon_temp/logs"
```

## Usage

```bash
# Build
cargo build --release

# Run with default config.toml, polling every 60 seconds
./target/release/moon_temp_logger --interval 60

# Custom config path and interval
./target/release/moon_temp_logger --config /etc/moon/config.toml --interval 30
```

```
Options:
  -c, --config <FILE>      Path to config file [default: config.toml]
  -i, --interval <SECS>    Interval between SendData commands, in seconds
  -h, --help               Print help
```

## Dependencies

| Crate | Role |
|---|---|
| `tokio` | Async runtime |
| `rumqttc` | MQTT 3.1.1 client |
| `chrono` | Timestamps and date rollover |
| `serde` / `serde_json` | JSON payload parsing |
| `toml` | Config file parsing |
| `clap` | CLI argument parsing |
| `anyhow` | Error handling |

## License

MIT
