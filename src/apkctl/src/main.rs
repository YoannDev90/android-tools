//! `apkctl` — the app-lifecycle actions of IntelliJ's adb-idea, as a
//! CLI that also works on every connected device at once.

mod cmds;

use std::path::PathBuf;
use std::time::{Duration, Instant};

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
	about = "App lifecycle over adb — install APKs, grant permissions, clear data/cache, restart, kill, uninstall, deep links",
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

#[derive(Debug, clap::Args)]
struct InstallOptions {
	/// Reinstall an existing package (`-r`).
	#[arg(short = 'r', long)]
	reinstall: bool,
	/// Allow a version-code downgrade; implies reinstall (`-d`).
	#[arg(short = 'd', long)]
	downgrade: bool,
	/// Grant all runtime permissions declared by the app (`-g`).
	#[arg(short = 'g', long)]
	grant_all: bool,
	/// Allow test-only APKs (`-t`).
	#[arg(short = 't', long)]
	test_only: bool,
	/// Install for a specific Android user id.
	#[arg(long, value_name = "USER_ID")]
	user: Option<u32>,
}

#[derive(Subcommand, Debug)]
enum Cmd {
	/// Install one APK from the host (`adb install`).
	Install {
		#[command(flatten)]
		options: InstallOptions,
		/// Path to the APK on this machine.
		#[arg(value_name = "APK")]
		apk: PathBuf,
	},
	/// Install a split APK set from the host (`adb install-multiple`).
	InstallMultiple {
		#[command(flatten)]
		options: InstallOptions,
		/// APK splits; at least one.
		#[arg(value_name = "APK", required = true, num_args = 1..)]
		apks: Vec<PathBuf>,
	},
	/// Grant a runtime permission (`pm grant`).
	Grant {
		package: String,
		/// Full permission name, for example `android.permission.CAMERA`.
		permission: String,
	},
	/// Revoke a runtime permission (`pm revoke`).
	Revoke {
		package: String,
		/// Full permission name, for example `android.permission.CAMERA`.
		permission: String,
	},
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
	/// Wait until Android finishes booting (`sys.boot_completed`).
	WaitBoot {
		/// Give up after this many seconds.
		#[arg(long, default_value_t = 120, value_parser = clap::value_parser!(u64).range(1..))]
		timeout: u64,
	},
}

impl Cmd {
	fn action(&self) -> Option<Action> {
		Some(match self {
			Cmd::ClearData { .. } => Action::ClearData,
			Cmd::ClearCache { .. } => Action::ClearCache,
			Cmd::Kill { .. } => Action::Kill,
			Cmd::Restart { .. } => Action::Restart,
			Cmd::Uninstall { .. } => Action::Uninstall,
			Cmd::Settings { .. } => Action::Settings,
			Cmd::Open { .. } => Action::Open,
			Cmd::Install { .. }
			| Cmd::InstallMultiple { .. }
			| Cmd::Grant { .. }
			| Cmd::Revoke { .. }
			| Cmd::WaitBoot { .. } => return None,
		})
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
			Cmd::Grant { package, .. } | Cmd::Revoke { package, .. } => package,
			Cmd::Install { apk, .. } => apk.to_str().unwrap_or_default(),
			Cmd::InstallMultiple { apks, .. } => {
				apks.first().and_then(|p| p.to_str()).unwrap_or_default()
			}
			Cmd::WaitBoot { .. } => "",
		}
	}

	fn name(&self) -> &'static str {
		match self {
			Cmd::Install { .. } => "install",
			Cmd::InstallMultiple { .. } => "install-multiple",
			Cmd::Grant { .. } => "grant",
			Cmd::Revoke { .. } => "revoke",
			Cmd::ClearData { .. } => "clear-data",
			Cmd::ClearCache { .. } => "clear-cache",
			Cmd::Kill { .. } => "kill",
			Cmd::Restart { .. } => "restart",
			Cmd::Uninstall { .. } => "uninstall",
			Cmd::Settings { .. } => "settings",
			Cmd::Open { .. } => "open",
			Cmd::WaitBoot { .. } => "wait-boot",
		}
	}

	fn target(&self) -> String {
		match self {
			Cmd::ClearCache { global: true, .. } => "*".into(),
			Cmd::Install { apk, .. } => apk.display().to_string(),
			Cmd::InstallMultiple { apks, .. } => {
				apks.iter().map(|p| p.display().to_string()).collect::<Vec<_>>().join(",")
			}
			Cmd::WaitBoot { .. } => "-".into(),
			_ => self.arg().to_string(),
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
		println!("{}", json_report(cli.cmd.name(), &cli.cmd.target(), &results)?);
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
	match cmd {
		Cmd::Install { options, apk } => {
			return install(dev, false, options, std::slice::from_ref(apk))
		}
		Cmd::InstallMultiple { options, apks } => return install(dev, true, options, apks),
		Cmd::Grant { package, permission } => {
			return change_permission(dev, "grant", package, permission)
		}
		Cmd::Revoke { package, permission } => {
			return change_permission(dev, "revoke", package, permission)
		}
		Cmd::WaitBoot { timeout } => return wait_boot(dev, Duration::from_secs(*timeout)),
		_ => {}
	}
	if let Cmd::ClearCache { package, global } = cmd {
		return clear_cache(dev, package.as_deref().unwrap_or_default(), *global);
	}
	let action = cmd.action().context("internal error: host-only command")?;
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

/// Poll the boot-complete properties. `adb wait-for-device` alone is not
/// enough: it returns as soon as adbd answers, long before the framework is
/// usable, and it can block forever when no device is attached.
fn wait_boot(dev: &Adb, timeout: Duration) -> Result<String> {
	let started = Instant::now();
	loop {
		for prop in ["sys.boot_completed", "dev.bootcomplete"] {
			if dev
				.shell_timeout(&["getprop", prop], Duration::from_secs(2))
				.is_ok_and(|value| value.trim() == "1")
			{
				return Ok(format!("boot completed after {:.1}s", started.elapsed().as_secs_f64()));
			}
		}
		if started.elapsed() >= timeout {
			bail!("device did not finish booting within {}s", timeout.as_secs());
		}
		std::thread::sleep(Duration::from_millis(500));
	}
}

/// `adb install` / `adb install-multiple` argv. Host-side paths stay as
/// separate argv entries, so spaces and shell metacharacters are safe.
fn install_args(multiple: bool, options: &InstallOptions, paths: &[PathBuf]) -> Vec<String> {
	let mut args = vec![if multiple { "install-multiple" } else { "install" }.to_string()];
	if options.reinstall || options.downgrade {
		args.push("-r".into());
	}
	if options.downgrade {
		args.push("-d".into());
	}
	if options.grant_all {
		args.push("-g".into());
	}
	if options.test_only {
		args.push("-t".into());
	}
	if let Some(user) = options.user {
		args.push("--user".into());
		args.push(user.to_string());
	}
	args.extend(paths.iter().map(|p| p.display().to_string()));
	args
}

/// Install local APKs. `adb install` can exit 0 after a failed install on
/// older platform-tools, so success is the literal `Success` line, not
/// only the exit status.
fn install(
	dev: &Adb,
	multiple: bool,
	options: &InstallOptions,
	paths: &[PathBuf],
) -> Result<String> {
	let checked: Vec<PathBuf> = paths
		.iter()
		.map(|path| {
			if !path.is_file() {
				bail!("APK not found: {}", path.display());
			}
			// Absolute paths never look like an option to `adb install`,
			// even when a relative path starts with `-`.
			path.canonicalize().with_context(|| format!("resolve {}", path.display()))
		})
		.collect::<Result<_>>()?;
	let args = install_args(multiple, options, &checked);
	let out = dev
		.command()
		.args(&args)
		.output()
		.with_context(|| format!("run adb {}", args.join(" ")))?;
	let stdout = String::from_utf8_lossy(&out.stdout);
	let stderr = String::from_utf8_lossy(&out.stderr);
	let text = format!("{stdout}{stderr}");
	if !out.status.success() || !text.lines().any(|l| l.trim() == "Success") {
		bail!("adb install failed: {}", text.trim());
	}
	Ok(if multiple { format!("installed {} APKs", paths.len()) } else { "installed".into() })
}

/// `pm grant` / `pm revoke`. Permission tokens use the same safe charset
/// as package names, so they cannot become shell syntax.
fn change_permission(dev: &Adb, verb: &str, package: &str, permission: &str) -> Result<String> {
	adbkit::check_package(package)?;
	if permission.is_empty()
		|| permission.starts_with('-')
		|| !permission.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
	{
		bail!("not a permission name: {permission:?}");
	}
	dev.shell_timeout(&["pm", verb, package, permission], SHELL_TIMEOUT)
		.with_context(|| format!("pm {verb} {permission} for {package}"))?;
	let done = if verb == "grant" { "granted" } else { "revoked" };
	Ok(format!("permission {done}: {permission}"))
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

	#[test]
	fn install_args_put_options_before_paths() {
		let options = InstallOptions {
			reinstall: true,
			downgrade: true,
			grant_all: true,
			test_only: true,
			user: Some(10),
		};
		let paths = vec![PathBuf::from("a.apk"), PathBuf::from("b with space.apk")];
		assert_eq!(
			install_args(false, &options, &paths),
			["install", "-r", "-d", "-g", "-t", "--user", "10", "a.apk", "b with space.apk"]
		);
	}

	#[test]
	fn install_multiple_stays_multiple_even_with_one_apk() {
		let options = InstallOptions {
			reinstall: false,
			downgrade: false,
			grant_all: false,
			test_only: false,
			user: None,
		};
		let paths = vec![PathBuf::from("base.apk")];
		assert_eq!(install_args(true, &options, &paths), ["install-multiple", "base.apk"]);
	}
}
