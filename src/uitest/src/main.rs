//! `uitest` — record raw touchscreen events and replay them.
//!
//! Recording uses `getevent -t` on the device (no root), so it captures
//! exactly what the user did, including multi-touch and swipes. Replay sends
//! the same evdev events back through `sendevent`. Both halves are
//! device-local: the recorded `/dev/input/eventN` path and the touchscreen
//! driver must match, which is why the flow keeps the device path.

use std::fs;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

use anyhow::{bail, Context, Result};
use clap::{Parser, Subcommand};
use serde::{Deserialize, Serialize};

use adbkit::{pick_serial, Adb};

#[derive(Parser, Debug)]
#[command(
	name = "uitest",
	about = "Record and replay UI touch flows on a connected Android device",
	version
)]
struct Cli {
	/// adb serial; default: the single connected device.
	#[arg(short, long, global = true)]
	serial: Option<String>,

	#[command(subcommand)]
	cmd: Cmd,
}

#[derive(Subcommand, Debug)]
enum Cmd {
	/// Record touchscreen events for a fixed number of seconds.
	Record {
		/// Where to write the JSON flow.
		#[arg(short, long, value_name = "FILE")]
		output: PathBuf,
		/// Recording length in seconds.
		#[arg(long, default_value_t = 15, value_parser = clap::value_parser!(u64).range(1..))]
		duration: u64,
		/// Input device, e.g. `/dev/input/event3`; auto-detected by default.
		#[arg(long, value_name = "PATH")]
		device: Option<String>,
	},
	/// Replay a recorded flow.
	Replay {
		/// Flow JSON produced by `uitest record`.
		#[arg(value_name = "FILE")]
		flow: PathBuf,
		/// Input device override, e.g. after moving to another device.
		#[arg(long, value_name = "PATH")]
		device: Option<String>,
		/// Multiply all waits; 2.0 replays half as fast.
		#[arg(long, default_value_t = 1.0, value_parser = clap::value_parser!(f64))]
		scale: f64,
		/// Print what would be sent without touching the device.
		#[arg(long)]
		dry_run: bool,
	},
}

#[derive(Debug, Serialize, Deserialize, PartialEq)]
struct Flow {
	version: u32,
	serial: String,
	device: String,
	duration_ms: u64,
	events: Vec<Event>,
}

#[derive(Debug, Serialize, Deserialize, PartialEq)]
struct Event {
	at_ms: u64,
	#[serde(rename = "type")]
	type_: u16,
	code: u16,
	value: i32,
}

fn main() -> Result<()> {
	let cli = Cli::parse();
	match cli.cmd {
		Cmd::Record { output, duration, device } => {
			let serial = pick_serial(cli.serial.as_deref())?;
			let dev = Adb::new(&serial);
			record(&dev, &serial, device, Duration::from_secs(duration), &output)
		}
		Cmd::Replay { flow, device, scale, dry_run } => {
			let flow = load_flow(&flow)?;
			if flow.version != 1 {
				bail!("unsupported flow version {} (expected 1)", flow.version);
			}
			if dry_run {
				println!(
					"{} events, {:.2}s, device {}",
					flow.events.len(),
					flow.duration_ms as f64 / 1000.0,
					flow.device
				);
				return Ok(());
			}
			if !scale.is_finite() || scale <= 0.0 {
				bail!("--scale must be greater than zero");
			}
			let serial = pick_serial(cli.serial.as_deref())?;
			let dev = Adb::new(&serial);
			replay(&dev, &flow, device.as_deref(), scale)
		}
	}
}

fn record(
	dev: &Adb,
	serial: &str,
	device: Option<String>,
	duration: Duration,
	output: &Path,
) -> Result<()> {
	let device = match device {
		Some(device) => {
			check_device(&device)?;
			device
		}
		None => detect_touchscreen(dev)?,
	};
	let mut child = dev
		.command()
		.args(["shell", "getevent", "-t", &device])
		.stdout(Stdio::piped())
		.stderr(Stdio::null())
		.spawn()
		.with_context(|| format!("start getevent on {device}"))?;
	let stdout = child.stdout.take().context("getevent produced no stdout")?;
	let (tx, rx) = mpsc::channel();
	let reader = thread::spawn(move || {
		for line in BufReader::new(stdout).lines() {
			match line {
				Ok(line) => {
					if tx.send(line).is_err() {
						break;
					}
				}
				Err(_) => break,
			}
		}
	});

	let started = Instant::now();
	let deadline = started + duration;
	let mut events = Vec::new();
	loop {
		let left = deadline.saturating_duration_since(Instant::now());
		if left.is_zero() {
			break;
		}
		match rx.recv_timeout(left) {
			Ok(line) => {
				if let Some(event) = parse_event_line(&line) {
					events.push(event);
				}
			}
			Err(_) => break,
		}
	}
	let _ = child.kill();
	let _ = child.wait();
	let _ = reader.join();

	if events.is_empty() {
		bail!("no touch events recorded on {device}; is it the touchscreen?");
	}
	rebase(&mut events);
	let flow = Flow {
		version: 1,
		serial: serial.to_string(),
		device,
		duration_ms: events.last().map_or(0, |event| event.at_ms),
		events,
	};
	fs::write(output, serde_json::to_string_pretty(&flow)?)
		.with_context(|| format!("write {}", output.display()))?;
	println!("recorded {} events to {}", flow.events.len(), output.display());
	Ok(())
}

/// First event at 0, the rest relative to it.
fn rebase(events: &mut [Event]) {
	let Some(base) = events.first().map(|event| event.at_ms) else {
		return;
	};
	for event in events {
		event.at_ms = event.at_ms.saturating_sub(base);
	}
}

fn replay(dev: &Adb, flow: &Flow, device: Option<&str>, scale: f64) -> Result<()> {
	if flow.events.is_empty() {
		bail!("flow has no events");
	}
	let device = device.unwrap_or(&flow.device);
	let script = replay_script(flow, device, scale)?;
	dev.shell(&[script.as_str()])
		.with_context(|| format!("replay {} events on {device}", flow.events.len()))?;
	println!("replayed {} events in {}", flow.events.len(), device);
	Ok(())
}

fn replay_script(flow: &Flow, device: &str, scale: f64) -> Result<String> {
	check_device(device)?;
	let mut script = String::from("set -e\n");
	let mut elapsed = 0u64;
	for event in &flow.events {
		let at = (event.at_ms as f64 * scale) as u64;
		if at > elapsed {
			script.push_str(&format!("sleep {:.3}\n", (at - elapsed) as f64 / 1000.0));
			elapsed = at;
		}
		script.push_str(&format!(
			"sendevent {device} {} {} {}\n",
			event.type_, event.code, event.value
		));
	}
	Ok(script)
}

fn load_flow(path: &Path) -> Result<Flow> {
	let text = fs::read_to_string(path).with_context(|| format!("read flow {}", path.display()))?;
	serde_json::from_str(&text).with_context(|| format!("parse flow {}", path.display()))
}

fn check_device(device: &str) -> Result<()> {
	if !device.starts_with("/dev/input/")
		|| device.len() > 64
		|| !device.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '/' | '.' | '_' | '-'))
	{
		bail!("not an input device path: {device:?}");
	}
	Ok(())
}

fn detect_touchscreen(dev: &Adb) -> Result<String> {
	let listing = dev.shell(&["getevent", "-pl"]).context("list input devices")?;
	let devices = parse_input_devices(&listing);
	let Some(best) = devices.into_iter().max_by_key(|d| d.1) else {
		bail!("no touchscreen found; pass --device /dev/input/eventN");
	};
	if best.1 < 2 {
		bail!("no touchscreen found; pass --device /dev/input/eventN");
	}
	Ok(best.0)
}

/// `getevent -pl` blocks, scored by touch-related capabilities. Multi-touch
/// X/Y scores highest; single-touch X/Y + BTN_TOUCH is still accepted.
fn parse_input_devices(text: &str) -> Vec<(String, u32)> {
	let mut devices: Vec<(String, u32)> = Vec::new();
	let mut current: Option<(String, u32)> = None;
	for line in text.lines() {
		if let Some(rest) = line.strip_prefix("add device") {
			if let Some(device) = current.take() {
				devices.push(device);
			}
			if let Some((_, path)) = rest.split_once(':') {
				current = Some((path.trim().to_string(), 0));
			}
			continue;
		}
		let Some((_, score)) = current.as_mut() else {
			continue;
		};
		let trimmed = line.trim_start();
		let lower = line.to_ascii_lowercase();
		if lower.contains("name:") && lower.contains("touch") {
			*score += 3;
		}
		if trimmed.starts_with("0035") || line.contains("ABS_MT_POSITION_X") {
			*score += 2;
		}
		if trimmed.starts_with("0036") || line.contains("ABS_MT_POSITION_Y") {
			*score += 2;
		}
		if trimmed.starts_with("0030") || line.contains("ABS_X") {
			*score += 1;
		}
		if trimmed.starts_with("0031") || line.contains("ABS_Y") {
			*score += 1;
		}
		if line.contains("BTN_TOUCH") {
			*score += 1;
		}
	}
	if let Some(device) = current {
		devices.push(device);
	}
	devices
}

/// One `getevent -t` line: `[  123.456789] 0003 0035 00000123`.
fn parse_event_line(line: &str) -> Option<Event> {
	let line = line.trim();
	let close = line.find(']')?;
	let seconds: f64 = line.get(1..close)?.trim().parse().ok()?;
	let mut fields = line.get(close + 1..)?.split_whitespace();
	let type_ = u16::from_str_radix(fields.next()?, 16).ok()?;
	let code = u16::from_str_radix(fields.next()?, 16).ok()?;
	let raw = i64::from_str_radix(fields.next()?, 16).ok()?;
	Some(Event { at_ms: (seconds * 1000.0).round() as u64, type_, code, value: raw as i32 })
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn event_line_parses_timestamp_and_hex() {
		let event = parse_event_line("[  123.456789] 0003 0035 00000123").unwrap();
		assert_eq!(event.at_ms, 123_457);
		assert_eq!(event.type_, 3);
		assert_eq!(event.code, 53);
		assert_eq!(event.value, 0x123);
		assert!(parse_event_line("not an event").is_none());
	}

	#[test]
	fn event_line_keeps_negative_values() {
		let event = parse_event_line("[1.000000] 0003 0039 ffffffff").unwrap();
		assert_eq!(event.value, -1);
	}

	#[test]
	fn input_device_scoring_prefers_multitouch() {
		let listing = "\
add device 1: /dev/input/event2
  name: \"gpio-keys\"
  events:
    KEY (0001): 0072
add device 2: /dev/input/event3
  name: \"touchscreen\"
  events:
    ABS (0003): 0035  : value 0, min 0, max 1079
                0036  : value 0, min 0, max 2399
";
		let devices = parse_input_devices(listing);
		assert_eq!(devices.last().unwrap().0, "/dev/input/event3");
		assert!(devices.last().unwrap().1 >= 2);
	}

	#[test]
	fn replay_script_inserts_sleeps_and_sendevent() {
		let flow = Flow {
			version: 1,
			serial: "SER".into(),
			device: "/dev/input/event3".into(),
			duration_ms: 500,
			events: vec![
				Event { at_ms: 0, type_: 3, code: 57, value: 1 },
				Event { at_ms: 120, type_: 3, code: 53, value: 500 },
				Event { at_ms: 120, type_: 0, code: 0, value: 0 },
			],
		};
		let script = replay_script(&flow, &flow.device, 1.0).unwrap();
		assert!(script.starts_with("set -e\n"));
		assert!(script.contains("sleep 0.120\n"));
		assert!(script.contains("sendevent /dev/input/event3 3 57 1\n"));
		assert!(script.contains("sendevent /dev/input/event3 0 0 0\n"));
	}

	#[test]
	fn rebase_makes_the_first_event_zero() {
		let mut events = vec![
			Event { at_ms: 10_000, type_: 3, code: 57, value: 1 },
			Event { at_ms: 10_012, type_: 3, code: 53, value: 291 },
		];
		rebase(&mut events);
		assert_eq!(events[0].at_ms, 0);
		assert_eq!(events[1].at_ms, 12);
	}

	#[test]
	fn device_paths_cannot_carry_shell_syntax() {
		assert!(check_device("/dev/input/event3").is_ok());
		assert!(check_device("/dev/input/event3; reboot").is_err());
		assert!(check_device("/tmp/event3").is_err());
	}
}
