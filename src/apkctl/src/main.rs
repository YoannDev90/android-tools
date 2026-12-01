//! `apkctl` — the app-lifecycle actions of IntelliJ's adb-idea, as a
//! CLI that also works on every connected device at once.

mod cmds;

use std::time::Duration;

use anyhow::{bail, Context, Result};
use clap::{Parser, Subcommand};

use adbkit::{list_serials, pick_serial, resolve_launcher, Adb};

use cmds::{argv, line, start_argv, Action};

/// Every device command gets a deadline: `pm clear --cache-only` stalls
/// outright on some builds (seen on API 35) — the cache path falls back to
/// `run-as`, but nothing should hang the CLI forever.
const SHELL_TIMEOUT: Duration = Duration::from_secs(10);

#[derive(Parser, Debug)]
#[command(
	name = "apkctl",
	about = "App lifecycle over adb — clear data/cache, restart, kill, uninstall, deep links",
	version
)]
struct Cli {
	/// adb serial; repeatable. Default: the single connected device.
	#[arg(short, long, global = true)]
	serial: Vec<String>,

	/// Run on every connected device.
	#[arg(long, global = true, conflicts_with = "serial")]
	all: bool,

	/// Machine-readable JSON report on stdout.
	#[arg(long, global = true)]
	json: bool,

	#[command(subcommand)]
	cmd: Cmd,
}

#[derive(Subcommand, Debug)]
enum Cmd {
	/// Clear the app's data and cache (`pm clear`).
	ClearData { package: String },
	/// Clear only the app's cache (`pm clear --cache-only`, API 33+).
	ClearCache {
		/// Package to clear; omit with `--global`.
		#[arg(required_unless_present = "global")]
		package: Option<String>,
		/// Trim every app's cache instead of one package's
		/// (`pm trim-caches 128G`). Device-wide, not per-app.
		#[arg(long, conflicts_with = "package")]
		global: bool,
	},
	/// Force-stop the app (not running is a success, not an error).
	Kill { package: String },
	/// Force-stop, then relaunch it on its launcher activity.
	Restart { package: String },
	/// Uninstall the package.
	Uninstall { package: String },
	/// Open the app's page in Settings — App info, where the cache can
	/// also be cleared by hand.
	Settings { package: String },
	/// Open a deep link (`am start -a VIEW -d <uri>`).
	Open { uri: String },
}

impl Cmd {
	fn action(&self) -> Action {
		match self {
			Cmd::ClearData { .. } => Action::ClearData,
			Cmd::ClearCache { .. } => Action::ClearCache,
			Cmd::Kill { .. } => Action::Kill,
			Cmd::Restart { .. } => Action::Restart,
			Cmd::Uninstall { .. } => Action::Uninstall,
			Cmd::Settings { .. } => Action::Settings,
			Cmd::Open { .. } => Action::Open,
		}
	}

	fn arg(&self) -> &str {
		match self {
			Cmd::ClearData { package }
			| Cmd::Kill { package }
			| Cmd::Restart { package }
			| Cmd::Uninstall { package }
			| Cmd::Settings { package } => package,
			Cmd::ClearCache { package, .. } => package.as_deref().unwrap_or_default(),
			Cmd::Open { uri } => uri,
		}
	}

	fn name(&self) -> &'static str {
		match self {
			Cmd::ClearData { .. } => "clear-data",
			Cmd::ClearCache { .. } => "clear-cache",
			Cmd::Kill { .. } => "kill",
			Cmd::Restart { .. } => "restart",
			Cmd::Uninstall { .. } => "uninstall",
			Cmd::Settings { .. } => "settings",
			Cmd::Open { .. } => "open",
		}
	}

	fn target(&self) -> &str {
		match self {
			Cmd::ClearCache { global: true, .. } => "*",
			_ => self.arg(),
		}
	}
}

#[derive(Debug, serde::Serialize)]
struct DeviceResult {
	serial: String,
	ok: bool,
	#[serde(skip_serializing_if = "Option::is_none")]
	detail: Option<String>,
	#[serde(skip_serializing_if = "Option::is_none")]
	error: Option<String>,
}

#[derive(Debug, serde::Serialize)]
struct JsonReport<'a> {
	action: &'a str,
	target: &'a str,
	ok: bool,
	results: &'a [DeviceResult],
}

fn json_report(action: &str, target: &str, results: &[DeviceResult]) -> Result<String> {
	let report = JsonReport { action, target, ok: results.iter().all(|r| r.ok), results };
	Ok(serde_json::to_string_pretty(&report)?)
}

fn main() -> Result<()> {
	let cli = Cli::parse();
	let serials = targets(&cli)?;
	let multi = serials.len() > 1;
	let mut results = Vec::with_capacity(serials.len());
	let mut failed = 0;
	for serial in &serials {
		let dev = Adb::new(serial);
		match one(&dev, &cli.cmd) {
			Ok(detail) => {
				if !cli.json {
					println!("{}", line(serial, multi, &detail));
				}
				results.push(DeviceResult {
					serial: serial.clone(),
					ok: true,
					detail: Some(detail),
					error: None,
				});
			}
			Err(e) => {
				failed += 1;
				let error = format!("{e:#}");
				if !cli.json {
					eprintln!("{}", line(serial, multi, &error));
				}
				results.push(DeviceResult {
					serial: serial.clone(),
					ok: false,
					detail: None,
					error: Some(error),
				});
			}
		}
	}
	if cli.json {
		println!("{}", json_report(cli.cmd.name(), cli.cmd.target(), &results)?);
	}
	if failed > 0 {
		bail!("{failed} of {} device(s) failed", serials.len());
	}
	Ok(())
}
/// Devices to act on: `--all`, the `-s` list, or the single one connected.
fn targets(cli: &Cli) -> Result<Vec<String>> {
	if cli.all {
		let serials = list_serials()?;
		if serials.is_empty() {
			bail!("no adb device connected");
		}
		return Ok(serials);
	}
	if !cli.serial.is_empty() {
		return Ok(cli.serial.clone());
	}
	Ok(vec![pick_serial(None)?])
}

/// One device, one action: the detail line that reports back.
fn one(dev: &Adb, cmd: &Cmd) -> Result<String> {
	if let Cmd::ClearCache { package, global } = cmd {
		return clear_cache(dev, package.as_deref().unwrap_or_default(), *global);
	}
	let action = cmd.action();
	let arg = cmd.arg();
	if action == Action::Restart {
		// force-stop first — idempotent, a not-running app is a success.
		let stop_argv = argv(Action::Kill, arg)?;
		dev.shell_timeout(&refs(&stop_argv), SHELL_TIMEOUT).context("force-stop")?;
		// The launcher is resolved now, not hardcoded: it is whatever
		// this build declares, and it changes between versions.
		let component = resolve_launcher(dev, arg)?;
		let start_args = start_argv(&component);
		dev.shell_timeout(&refs(&start_args), SHELL_TIMEOUT).context("am start")?;
		return Ok(format!("restarted as {component}"));
	}
	let args = argv(action, arg)?;
	dev.shell_timeout(&refs(&args), SHELL_TIMEOUT)?;
	Ok(match action {
		Action::ClearData => "data cleared".into(),
		Action::ClearCache => unreachable!("handled by clear_cache"),
		Action::Kill => "stopped".into(),
		Action::Uninstall => "uninstalled".into(),
		Action::Settings => "app info opened".into(),
		Action::Open => format!("opened {arg}"),
		Action::Restart => unreachable!(),
	})
}

/// Per-app cache clear: `pm clear --cache-only` where it works, `run-as`
/// for debuggable apps when it does not. `--global` is the device-wide
/// `pm trim-caches` escape hatch.
fn clear_cache(dev: &Adb, package: &str, global: bool) -> Result<String> {
	if global {
		dev.shell_timeout(&["pm", "trim-caches", "128G"], SHELL_TIMEOUT)
			.context("pm trim-caches")?;
		return Ok("all app caches trimmed".into());
	}

	let args = argv(Action::ClearCache, package)?;
	if let Ok(out) = dev.shell_timeout(&refs(&args), SHELL_TIMEOUT) {
		if out.contains("Success") {
			return Ok("cache cleared".into());
		}
	}

	if dev.shell(&["run-as", package, "true"]).is_ok() {
		dev.shell(&["run-as", package, "rm", "-rf", "cache", "code_cache"])
			.context("run-as rm cache")?;
		return Ok("cache cleared (run-as)".into());
	}

	bail!(
                "could not clear {package}'s cache on this build — `pm clear --cache-only` \
                 failed or timed out and the app is not debuggable; use `apkctl settings {package}` \
                 and clear it by hand"
        )
}

/// `&[String]` → `&[&str]`, what the adbkit wrappers take.
fn refs(args: &[String]) -> Vec<&str> {
	args.iter().map(String::as_str).collect()
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn json_report_carries_action_target_and_per_device_results() {
		let results = vec![
			DeviceResult {
				serial: "A".into(),
				ok: true,
				detail: Some("stopped".into()),
				error: None,
			},
			DeviceResult {
				serial: "B".into(),
				ok: false,
				detail: None,
				error: Some("boom".into()),
			},
		];
		let v: serde_json::Value =
			serde_json::from_str(&json_report("kill", "com.x", &results).unwrap()).unwrap();
		assert_eq!(v["action"], "kill");
		assert_eq!(v["target"], "com.x");
		assert_eq!(v["ok"], false);
		assert_eq!(v["results"][0]["serial"], "A");
		assert_eq!(v["results"][0]["detail"], "stopped");
		assert!(v["results"][0].get("error").is_none());
		assert_eq!(v["results"][1]["error"], "boom");
		assert!(v["results"][1].get("detail").is_none());
	}

	#[test]
	fn clear_cache_global_has_a_star_target() {
		let cmd = Cmd::ClearCache { package: None, global: true };
		assert_eq!(cmd.name(), "clear-cache");
		assert_eq!(cmd.target(), "*");
	}
}
