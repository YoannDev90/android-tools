//! `devstate` — one-shot snapshot of a connected Android device.
//!
//! Every value comes from a read-only shell command. Parsing is pure and
//! unit-tested; the only adb access is in [`collect`].

use std::collections::HashMap;

use anyhow::{Context, Result};
use clap::Parser;
use serde::Serialize;

use adbkit::{list_serials, pick_serial, Adb};

#[derive(Parser, Debug)]
#[command(
	name = "devstate",
	about = "Snapshot a connected Android device: build, battery, memory, storage, screen and foreground app",
	version
)]
struct Cli {
	/// adb serial; repeatable. Default: the single connected device.
	#[arg(short, long, global = true)]
	serial: Vec<String>,

	/// Snapshot every connected device.
	#[arg(long, global = true, conflicts_with = "serial")]
	all: bool,

	/// Machine-readable JSON on stdout.
	#[arg(long, global = true)]
	json: bool,
}

#[derive(Debug, Serialize, PartialEq)]
struct State {
	serial: String,
	manufacturer: Option<String>,
	model: Option<String>,
	android: Option<String>,
	api: Option<u32>,
	abi: Option<String>,
	build_type: Option<String>,
	battery_pct: Option<u8>,
	battery_status: Option<String>,
	battery_temp_c: Option<f64>,
	memory_total_kb: Option<u64>,
	memory_available_kb: Option<u64>,
	storage_total_kb: Option<u64>,
	storage_available_kb: Option<u64>,
	screen_width: Option<u32>,
	screen_height: Option<u32>,
	density_dpi: Option<u32>,
	foreground: Option<String>,
	screen_awake: Option<bool>,
	thermal_status: Option<String>,
	debuggable: Option<bool>,
	rooted: Option<bool>,
}

fn main() -> Result<()> {
	let cli = Cli::parse();
	let serials = targets(&cli)?;
	let mut states = Vec::with_capacity(serials.len());
	for serial in serials {
		states.push(collect(&serial).with_context(|| format!("snapshot {serial}"))?);
	}

	if cli.json {
		if cli.all {
			println!("{}", serde_json::to_string_pretty(&states)?);
		} else {
			println!("{}", serde_json::to_string_pretty(&states[0])?);
		}
	} else {
		for (i, state) in states.iter().enumerate() {
			if i > 0 {
				println!();
			}
			print_human(state);
		}
	}
	Ok(())
}

fn targets(cli: &Cli) -> Result<Vec<String>> {
	if cli.all {
		let serials = list_serials()?;
		if serials.is_empty() {
			anyhow::bail!("no adb device connected");
		}
		return Ok(serials);
	}
	if !cli.serial.is_empty() {
		return Ok(cli.serial.clone());
	}
	Ok(vec![pick_serial(None)?])
}

fn collect(serial: &str) -> Result<State> {
	let dev = Adb::new(serial);
	let props = parse_props(&dev.shell(&["getprop"])?);
	let battery = parse_battery(&dev.shell_opt(&["dumpsys", "battery"]).unwrap_or_default());
	let meminfo = parse_meminfo(&dev.shell_opt(&["cat", "/proc/meminfo"]).unwrap_or_default());
	let storage = parse_df(&dev.shell_opt(&["df", "-k", "/data"]).unwrap_or_default());
	let size = parse_wm_size(&dev.shell_opt(&["wm", "size"]).unwrap_or_default());
	let density = parse_density(&dev.shell_opt(&["wm", "density"]).unwrap_or_default());
	let awake = parse_power(&dev.shell_opt(&["dumpsys", "power"]).unwrap_or_default());
	let foreground = parse_foreground(
		&dev.shell_opt(&["dumpsys", "activity", "activities"]).unwrap_or_default(),
	);
	let thermal = parse_thermal(&dev.shell_opt(&["dumpsys", "thermalservice"]).unwrap_or_default());
	let uid = dev.shell_opt(&["id", "-u"]).unwrap_or_default();

	Ok(State {
		serial: serial.to_string(),
		manufacturer: prop(&props, "ro.product.manufacturer"),
		model: prop(&props, "ro.product.model"),
		android: prop(&props, "ro.build.version.release"),
		api: prop(&props, "ro.build.version.sdk").and_then(|s| s.parse().ok()),
		abi: prop(&props, "ro.product.cpu.abi"),
		build_type: prop(&props, "ro.build.type"),
		battery_pct: battery.level,
		battery_status: battery.status,
		battery_temp_c: battery.temp_c,
		memory_total_kb: meminfo.total_kb,
		memory_available_kb: meminfo.available_kb,
		storage_total_kb: storage.total_kb,
		storage_available_kb: storage.available_kb,
		screen_width: size.map(|(w, _)| w),
		screen_height: size.map(|(_, h)| h),
		density_dpi: density,
		foreground,
		screen_awake: awake,
		thermal_status: thermal,
		debuggable: prop(&props, "ro.debuggable").map(|v| v == "1"),
		rooted: Some(uid.trim() == "0"),
	})
}

fn prop(props: &HashMap<String, String>, key: &str) -> Option<String> {
	props.get(key).cloned().filter(|v| !v.is_empty())
}

fn print_human(s: &State) {
	println!("{}", s.serial);
	let model = [s.manufacturer.as_deref(), s.model.as_deref()]
		.into_iter()
		.flatten()
		.collect::<Vec<_>>()
		.join(" ");
	if !model.is_empty() {
		println!("  device      {model}");
	}
	match (&s.android, s.api) {
		(Some(android), Some(api)) => println!("  android     {android} (API {api})"),
		(Some(android), None) => println!("  android     {android}"),
		(None, Some(api)) => println!("  android     API {api}"),
		_ => {}
	}
	if let Some(abi) = &s.abi {
		println!("  abi         {abi}");
	}
	if let Some(build) = &s.build_type {
		println!("  build       {build}");
	}
	if let Some(pct) = s.battery_pct {
		let status = s.battery_status.as_deref().unwrap_or("unknown");
		let temp = s.battery_temp_c.map(|t| format!(" {t:.1}°C")).unwrap_or_default();
		println!("  battery     {pct}% {status}{temp}");
	}
	if let (Some(total), Some(available)) = (s.memory_total_kb, s.memory_available_kb) {
		println!("  memory      {} free / {}", gib(available), gib(total));
	}
	if let (Some(total), Some(available)) = (s.storage_total_kb, s.storage_available_kb) {
		println!("  storage     {} free / {}", gib(available), gib(total));
	}
	if let (Some(w), Some(h)) = (s.screen_width, s.screen_height) {
		let density = s.density_dpi.map(|d| format!(" @ {d} dpi")).unwrap_or_default();
		let awake = match s.screen_awake {
			Some(true) => ", awake",
			Some(false) => ", asleep",
			None => "",
		};
		println!("  screen      {w}x{h}{density}{awake}");
	}
	if let Some(fg) = &s.foreground {
		println!("  foreground  {fg}");
	}
	if let Some(thermal) = &s.thermal_status {
		println!("  thermal     {thermal}");
	}
	let mut flags = Vec::new();
	if s.debuggable == Some(true) {
		flags.push("debuggable");
	}
	if s.rooted == Some(true) {
		flags.push("rooted");
	}
	if !flags.is_empty() {
		println!("  flags       {}", flags.join(", "));
	}
}

fn gib(kb: u64) -> String {
	format!("{:.1} GiB", kb as f64 / 1024.0 / 1024.0)
}

#[derive(Debug, Default, PartialEq)]
struct Battery {
	level: Option<u8>,
	status: Option<String>,
	temp_c: Option<f64>,
}

fn parse_battery(text: &str) -> Battery {
	let mut out = Battery::default();
	for line in text.lines() {
		let Some((key, value)) = line.split_once(':') else {
			continue;
		};
		let key = key.trim();
		let value = value.trim();
		match key {
			"level" => out.level = value.parse().ok(),
			"status" => out.status = battery_status(value),
			"temperature" => out.temp_c = value.parse::<f64>().ok().map(|tenths| tenths / 10.0),
			_ => {}
		}
	}
	out
}

fn battery_status(value: &str) -> Option<String> {
	let status = match value {
		"1" => "unknown",
		"2" => "charging",
		"3" => "discharging",
		"4" => "not charging",
		"5" => "full",
		_ => return None,
	};
	Some(status.to_string())
}

#[derive(Debug, Default, PartialEq)]
struct MemInfo {
	total_kb: Option<u64>,
	available_kb: Option<u64>,
}

fn parse_meminfo(text: &str) -> MemInfo {
	let mut out = MemInfo::default();
	for line in text.lines() {
		let Some((key, value)) = line.split_once(':') else {
			continue;
		};
		let Some(kb) = value.split_whitespace().next().and_then(|v| v.parse().ok()) else {
			continue;
		};
		match key.trim() {
			"MemTotal" => out.total_kb = Some(kb),
			"MemAvailable" => out.available_kb = Some(kb),
			_ => {}
		}
	}
	out
}

#[derive(Debug, Default, PartialEq)]
struct Df {
	total_kb: Option<u64>,
	available_kb: Option<u64>,
}

fn parse_df(text: &str) -> Df {
	let Some(line) = text.lines().rfind(|l| !l.trim().is_empty()) else {
		return Df::default();
	};
	let fields: Vec<&str> = line.split_whitespace().collect();
	if fields.len() < 6 {
		return Df::default();
	}
	Df { total_kb: fields[1].parse().ok(), available_kb: fields[3].parse().ok() }
}

fn parse_wm_size(text: &str) -> Option<(u32, u32)> {
	let mut physical = None;
	let mut over = None;
	for line in text.lines() {
		let Some((_, value)) = line.split_once(':') else {
			continue;
		};
		let value = value.trim();
		let size = value
			.split_once('x')
			.and_then(|(w, h)| Some((w.trim().parse().ok()?, h.trim().parse().ok()?)));
		if line.starts_with("Override size:") {
			over = size;
		} else if line.starts_with("Physical size:") {
			physical = size;
		}
	}
	over.or(physical)
}

fn parse_density(text: &str) -> Option<u32> {
	adbkit::parse_wm_density(text)
}

fn parse_power(text: &str) -> Option<bool> {
	for line in text.lines() {
		if let Some(value) = line.trim().strip_prefix("mWakefulness=") {
			return Some(matches!(value.trim(), "Awake" | "Dreaming"));
		}
	}
	None
}

fn parse_foreground(text: &str) -> Option<String> {
	for line in text.lines() {
		if !(line.contains("mResumedActivity") || line.contains("topResumedActivity")) {
			continue;
		}
		for token in line.split_whitespace() {
			let token = token.trim_matches(|c| c == '{' || c == '}');
			if let Some((package, _)) = token.split_once('/') {
				if package.contains('.') {
					return Some(package.to_string());
				}
			}
		}
	}
	None
}

fn parse_thermal(text: &str) -> Option<String> {
	for line in text.lines() {
		let Some((key, value)) = line.split_once(':') else {
			continue;
		};
		if !key.trim().eq_ignore_ascii_case("thermal status") {
			continue;
		}
		let status = match value.trim().parse::<u8>().ok()? {
			0 => "none",
			1 => "light",
			2 => "moderate",
			3 => "severe",
			4 => "critical",
			5 => "emergency",
			6 => "shutdown",
			_ => "unknown",
		};
		return Some(status.to_string());
	}
	None
}

fn parse_props(text: &str) -> HashMap<String, String> {
	let mut props = HashMap::new();
	for line in text.lines() {
		let line = line.trim();
		if let Some(rest) = line.strip_prefix('[') {
			if let Some((key, value)) = rest.split_once("]: [") {
				props.insert(key.to_string(), value.trim_end_matches(']').to_string());
			}
		}
	}
	props
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn props_parses_getprop_output() {
		let props = parse_props(
			"[ro.product.model]: [Pixel 8]\n[ro.build.version.sdk]: [35]\n[empty]: []\n",
		);
		assert_eq!(props["ro.product.model"], "Pixel 8");
		assert_eq!(props["ro.build.version.sdk"], "35");
		assert_eq!(props["empty"], "");
	}

	#[test]
	fn battery_level_status_and_temperature() {
		let b = parse_battery("level: 82\nstatus: 2\ntemperature: 315\n");
		assert_eq!(b.level, Some(82));
		assert_eq!(b.status.as_deref(), Some("charging"));
		assert_eq!(b.temp_c, Some(31.5));
	}

	#[test]
	fn meminfo_keeps_kb_values() {
		let m = parse_meminfo("MemTotal:       8000000 kB\nMemAvailable:   3000000 kB\n");
		assert_eq!(m.total_kb, Some(8_000_000));
		assert_eq!(m.available_kb, Some(3_000_000));
	}

	#[test]
	fn df_uses_total_and_available_columns() {
		let d = parse_df(
			"Filesystem       1K-blocks     Used Available Use% Mounted on\n\
             /dev/block/dm-4   100000000 40000000  60000000  40% /data\n",
		);
		assert_eq!(d.total_kb, Some(100_000_000));
		assert_eq!(d.available_kb, Some(60_000_000));
	}

	#[test]
	fn wm_size_prefers_override() {
		assert_eq!(parse_wm_size("Physical size: 1080x2400\n"), Some((1080, 2400)));
		assert_eq!(
			parse_wm_size("Physical size: 1080x2400\nOverride size: 720x1600\n"),
			Some((720, 1600))
		);
	}

	#[test]
	fn power_and_foreground_are_parsed() {
		assert_eq!(parse_power("mWakefulness=Awake\n"), Some(true));
		assert_eq!(parse_power("mWakefulness=Asleep\n"), Some(false));
		assert_eq!(
			parse_foreground(
				"mResumedActivity: ActivityRecord{abc u0 com.example/.MainActivity t1}"
			),
			Some("com.example".to_string())
		);
		assert_eq!(parse_foreground("no activity here"), None);
	}

	#[test]
	fn thermal_status_maps_the_framework_value() {
		assert_eq!(parse_thermal("Thermal Status: 2\n").as_deref(), Some("moderate"));
		assert_eq!(parse_thermal("Thermal Status: 9\n").as_deref(), Some("unknown"));
	}
}
