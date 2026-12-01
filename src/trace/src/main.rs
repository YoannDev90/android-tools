//! `trace` — start `atrace`, wait, stop it, and save the trace on the host.

use std::path::PathBuf;
use std::thread;
use std::time::Duration;

use adbkit::{pick_serial, Adb};
use anyhow::{bail, Context, Result};
use clap::Parser;

const CATEGORIES: &[&str] = &[
	"sched",
	"freq",
	"idle",
	"gfx",
	"view",
	"wm",
	"am",
	"input",
	"binder_driver",
	"hal",
	"res",
	"dalvik",
	"camera",
	"memory",
	"power",
	"network",
	"disk",
	"sync",
];

#[derive(Parser, Debug)]
#[command(
	name = "trace",
	about = "Capture an Android atrace trace from the connected device",
	version
)]
struct Cli {
	/// Seconds to record.
	#[arg(long, default_value_t = 5)]
	duration: u64,
	/// atrace ring buffer size in KiB.
	#[arg(long, default_value_t = 16384)]
	buffer_kb: u32,
	/// atrace categories, comma/space separated (repeatable).
	#[arg(long, value_delimiter = ',', num_args = 1..)]
	category: Vec<String>,
	/// Host file for the trace text.
	#[arg(long, default_value = "trace.txt")]
	out: PathBuf,
	/// adb serial (auto-picked when a single device is connected).
	#[arg(short, long)]
	serial: Option<String>,
	/// Print the commands without touching a device.
	#[arg(long)]
	dry_run: bool,
	/// List known atrace categories and exit.
	#[arg(long)]
	list: bool,
}

fn main() {
	if let Err(e) = run() {
		eprintln!("trace: {e:#}");
		std::process::exit(2);
	}
}

fn run() -> Result<()> {
	let cli = Cli::parse();
	if cli.list {
		println!("{}", CATEGORIES.join("\n"));
		return Ok(());
	}
	if cli.duration == 0 {
		bail!("--duration must be at least 1 second");
	}
	if cli.buffer_kb < 256 {
		bail!("--buffer-kb must be at least 256");
	}
	let categories = categories(&cli.category)?;
	let serial = if cli.dry_run {
		cli.serial.clone().unwrap_or_else(|| "<serial>".to_string())
	} else {
		pick_serial(cli.serial.as_deref())?
	};
	let remote = format!("/data/local/tmp/android-tools-trace-{}.txt", std::process::id());
	let buffer = cli.buffer_kb.to_string();
	let start: Vec<&str> = ["atrace", "--async_start", "-b", &buffer]
		.into_iter()
		.chain(categories.iter().map(String::as_str))
		.collect();
	let stop = ["atrace", "--async_stop", "-z", "-b", &buffer, "-o", &remote];
	if cli.dry_run {
		println!("adb -s {serial} shell {}", start.join(" "));
		println!("sleep {}", cli.duration);
		println!("adb -s {serial} shell {}", stop.join(" "));
		println!("adb -s {serial} exec-out cat {remote} > {}", cli.out.display());
		return Ok(());
	}

	let dev = Adb::new(&serial);
	dev.shell(&start)?;
	thread::sleep(Duration::from_secs(cli.duration));
	if let Err(e) = dev.shell(&stop) {
		dev.shell_quiet(&["atrace", "--async_stop"]);
		return Err(e);
	}
	match dev.exec_out(&["cat", &remote]) {
		Ok(bytes) => {
			std::fs::write(&cli.out, &bytes)
				.with_context(|| format!("write {}", cli.out.display()))?;
			println!("wrote {} bytes to {}", bytes.len(), cli.out.display());
		}
		Err(e) => {
			dev.shell_quiet(&["rm", "-f", &remote]);
			return Err(e);
		}
	}
	dev.shell_quiet(&["rm", "-f", &remote]);
	Ok(())
}

fn categories(requested: &[String]) -> Result<Vec<String>> {
	let mut out: Vec<String> = if requested.is_empty() {
		["sched", "freq", "idle", "gfx", "view", "wm", "am", "input"]
			.iter()
			.map(|s| s.to_string())
			.collect()
	} else {
		requested.to_vec()
	};
	for category in &out {
		if !CATEGORIES.contains(&category.as_str()) {
			bail!("unknown atrace category {category:?}; run `trace --list`");
		}
	}
	out.sort();
	out.dedup();
	Ok(out)
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn rejects_unknown_categories() {
		assert!(categories(&["sched;rm".to_string()]).is_err());
		assert!(categories(&["sched".to_string(), "nope".to_string()]).is_err());
	}

	#[test]
	fn defaults_are_sorted_and_deduplicated() {
		let got = categories(&["wm".to_string(), "sched".to_string(), "wm".to_string()]).unwrap();
		assert_eq!(got, ["sched", "wm"]);
		assert!(categories(&[]).unwrap().contains(&"gfx".to_string()));
	}
}
