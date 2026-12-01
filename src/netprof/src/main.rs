//! `netprof` — sample `/proc/net/dev` on the device and report throughput.
//!
//! This is interface-level traffic (Wi-Fi, cellular, loopback), not a
//! per-application breakdown: that would require `dumpsys netstats` parsing.

use std::thread;
use std::time::{Duration, Instant};

use adbkit::{pick_serial, Adb};
use anyhow::{bail, Context, Result};
use clap::Parser;
use serde::Serialize;

const PREFERRED: &[&str] = &["wlan0", "rmnet_data0", "eth0", "radio0"];

#[derive(Parser, Debug)]
#[command(
	name = "netprof",
	about = "Sample network throughput on the connected Android device",
	version
)]
struct Cli {
	/// Interface to sample (auto-picked from wlan0/rmnet_data0/eth0/radio0).
	#[arg(long)]
	interface: Option<String>,
	/// Sampling interval in milliseconds.
	#[arg(long, default_value_t = 1000)]
	interval_ms: u64,
	/// Total sampling time in seconds.
	#[arg(long, default_value_t = 10)]
	duration: u64,
	/// adb serial (auto-picked when a single device is connected).
	#[arg(short, long)]
	serial: Option<String>,
	/// Machine-readable summary on stdout.
	#[arg(long)]
	json: bool,
	/// Print the command without touching a device.
	#[arg(long)]
	dry_run: bool,
}

#[derive(Debug, Clone, Copy)]
struct Counters {
	rx: u64,
	tx: u64,
}

#[derive(Serialize)]
struct SampleJson {
	elapsed_ms: u64,
	rx_bytes: u64,
	tx_bytes: u64,
	rx_bps: f64,
	tx_bps: f64,
}

#[derive(Serialize)]
struct Report {
	interface: String,
	duration_ms: u64,
	samples: Vec<SampleJson>,
	rx_total: u64,
	tx_total: u64,
	rx_bps: f64,
	tx_bps: f64,
	rx_peak_bps: f64,
	tx_peak_bps: f64,
}

fn main() {
	if let Err(e) = run() {
		eprintln!("netprof: {e:#}");
		std::process::exit(2);
	}
}

fn run() -> Result<()> {
	let cli = Cli::parse();
	if cli.duration == 0 {
		bail!("--duration must be at least 1 second");
	}
	if cli.interval_ms == 0 {
		bail!("--interval-ms must be greater than 0");
	}
	if let Some(interface) = &cli.interface {
		validate_interface(interface)?;
	}
	let serial = if cli.dry_run {
		cli.serial.clone().unwrap_or_else(|| "<serial>".to_string())
	} else {
		pick_serial(cli.serial.as_deref())?
	};
	if cli.dry_run {
		let interface = cli.interface.as_deref().unwrap_or("<auto>");
		println!("adb -s {serial} shell cat /proc/net/dev   # interface {interface}");
		return Ok(());
	}

	let dev = Adb::new(&serial);
	let interface = match &cli.interface {
		Some(interface) => interface.clone(),
		None => pick_interface(&read_net_dev(&dev)?)
			.context("no non-loopback interface in /proc/net/dev")?,
	};
	sample(&dev, &interface, &cli)
}

fn sample(dev: &Adb, interface: &str, cli: &Cli) -> Result<()> {
	let started = Instant::now();
	let mut previous = counters(&read_net_dev(dev)?, interface)
		.with_context(|| format!("interface {interface} not found"))?;
	let mut samples =
		vec![SampleJson { elapsed_ms: 0, rx_bytes: 0, tx_bytes: 0, rx_bps: 0.0, tx_bps: 0.0 }];
	let mut rx_total = 0u64;
	let mut tx_total = 0u64;
	let mut rx_peak = 0.0f64;
	let mut tx_peak = 0.0f64;
	let end = Duration::from_secs(cli.duration);
	let interval = Duration::from_millis(cli.interval_ms);

	while started.elapsed() < end {
		let remaining = end.saturating_sub(started.elapsed());
		thread::sleep(interval.min(remaining));
		let now = counters(&read_net_dev(dev)?, interface)
			.with_context(|| format!("interface {interface} disappeared"))?;
		let elapsed_ms = started.elapsed().as_millis() as u64;
		let seconds = elapsed_ms as f64 / 1000.0;
		let rx = now.rx.saturating_sub(previous.rx);
		let tx = now.tx.saturating_sub(previous.tx);
		let rx_bps = rx as f64 / seconds;
		let tx_bps = tx as f64 / seconds;
		rx_total = rx_total.saturating_add(rx);
		tx_total = tx_total.saturating_add(tx);
		rx_peak = rx_peak.max(rx_bps);
		tx_peak = tx_peak.max(tx_bps);
		samples.push(SampleJson { elapsed_ms, rx_bytes: rx, tx_bytes: tx, rx_bps, tx_bps });
		previous = now;
	}

	let seconds = started.elapsed().as_secs_f64().max(0.001);
	let report = Report {
		interface: interface.to_string(),
		duration_ms: started.elapsed().as_millis() as u64,
		samples,
		rx_total,
		tx_total,
		rx_bps: rx_total as f64 / seconds,
		tx_bps: tx_total as f64 / seconds,
		rx_peak_bps: rx_peak,
		tx_peak_bps: tx_peak,
	};
	if cli.json {
		println!("{}", serde_json::to_string_pretty(&report)?);
	} else {
		print_human(&report);
	}
	Ok(())
}

fn print_human(report: &Report) {
	println!(
		"{} over {:.1}s ({} samples)",
		report.interface,
		report.duration_ms as f64 / 1000.0,
		report.samples.len()
	);
	println!(
		"rx: {} total, {}/s average, {}/s peak",
		bytes(report.rx_total),
		rate(report.rx_bps),
		rate(report.rx_peak_bps)
	);
	println!(
		"tx: {} total, {}/s average, {}/s peak",
		bytes(report.tx_total),
		rate(report.tx_bps),
		rate(report.tx_peak_bps)
	);
}

fn read_net_dev(dev: &Adb) -> Result<String> {
	dev.shell(&["cat", "/proc/net/dev"])
}

fn counters(text: &str, interface: &str) -> Option<Counters> {
	text.lines().find_map(|line| {
		let (name, rest) = line.split_once(':')?;
		if name.trim() != interface {
			return None;
		}
		let fields: Vec<u64> = rest.split_whitespace().filter_map(|f| f.parse().ok()).collect();
		if fields.len() < 16 {
			return None;
		}
		Some(Counters { rx: fields[0], tx: fields[8] })
	})
}

fn pick_interface(text: &str) -> Option<String> {
	let names: Vec<&str> = text
		.lines()
		.filter_map(|line| line.split_once(':').map(|(name, _)| name.trim()))
		.filter(|name| !name.is_empty() && *name != "lo")
		.collect();
	PREFERRED
		.iter()
		.find(|preferred| names.contains(preferred))
		.map(|name| name.to_string())
		.or_else(|| names.first().map(|name| name.to_string()))
}

fn validate_interface(interface: &str) -> Result<()> {
	if interface.is_empty()
		|| !interface.chars().all(|c| c.is_ascii_alphanumeric() || "_-.+:".contains(c))
	{
		bail!("invalid interface name {interface:?}");
	}
	Ok(())
}

fn bytes(n: u64) -> String {
	const UNITS: [&str; 4] = ["B", "KiB", "MiB", "GiB"];
	let mut value = n as f64;
	let mut unit = 0;
	while value >= 1024.0 && unit < UNITS.len() - 1 {
		value /= 1024.0;
		unit += 1;
	}
	if unit == 0 {
		format!("{n} B")
	} else {
		format!("{value:.1} {}", UNITS[unit])
	}
}

fn rate(n: f64) -> String {
	format!("{}/s", bytes(n.round() as u64))
}

#[cfg(test)]
mod tests {
	use super::*;

	const NET_DEV: &str = "\
Inter-|   Receive                                                |  Transmit
 face |bytes    packets errs drop fifo frame compressed multicast|bytes    packets errs drop fifo colls carrier compressed
    lo: 1000 10 0 0 0 0 0 0 1000 10 0 0 0 0 0 0
 wlan0: 5000 20 0 0 0 0 0 0 7000 30 0 0 0 0 0 0
rmnet_data0: 1 1 0 0 0 0 0 0 2 1 0 0 0 0 0 0
";

	#[test]
	fn parses_rx_and_tx_counters() {
		let c = counters(NET_DEV, "wlan0").unwrap();
		assert_eq!(c.rx, 5000);
		assert_eq!(c.tx, 7000);
		assert!(counters(NET_DEV, "missing").is_none());
	}

	#[test]
	fn prefers_wifi_over_cellular() {
		assert_eq!(pick_interface(NET_DEV).as_deref(), Some("wlan0"));
		let cellular = NET_DEV.replace("wlan0", "dummy0");
		assert_eq!(pick_interface(&cellular).as_deref(), Some("rmnet_data0"));
	}

	#[test]
	fn rejects_shell_syntax_in_interface_names() {
		assert!(validate_interface("wlan0").is_ok());
		assert!(validate_interface("wlan0; rm -rf /").is_err());
	}

	#[test]
	fn formats_rates() {
		assert_eq!(rate(2048.0), "2.0 KiB/s");
	}
}
