//! Shared `adb` helpers for the android-tools workspace.
//!
//! Generic plumbing (device picking, shell/exec-out wrappers with timeouts)
//! plus what several tools need verbatim: the uiautomator hierarchy model
//! ([`hierarchy`]). Tool-specific behaviour (logcat streaming, the
//! tap-target policy, screenshots) stays in the tools that own it.

pub mod hierarchy;

use std::io::Read;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use anyhow::{bail, Context, Result};

/// Pick a serial: explicit flag, or the single connected device.
pub fn pick_serial(explicit: Option<&str>) -> Result<String> {
	if let Some(s) = explicit {
		return Ok(s.to_string());
	}
	let mut devices = list_serials()?;
	match devices.len() {
		0 => bail!("no adb device connected (or unauthorized)"),
		1 => Ok(devices.remove(0)),
		_ => bail!("multiple devices connected — pass --serial (found: {})", devices.join(", ")),
	}
}

/// Serials of every connected device in state `device` (`adb devices`)
/// — for the tools that act on all of them at once (`apkctl --all`).
pub fn list_serials() -> Result<Vec<String>> {
	let out = Command::new("adb")
		.arg("devices")
		.output()
		.context("adb not found in PATH — install platform-tools")?;
	Ok(parse_devices(&String::from_utf8_lossy(&out.stdout)))
}

/// Device ids in state `device` from `adb devices` stdout.
pub fn parse_devices(stdout: &str) -> Vec<String> {
	let mut devices = Vec::new();
	for line in stdout.lines().skip(1) {
		let mut it = line.split_whitespace();
		if let (Some(id), Some(state)) = (it.next(), it.next()) {
			if state == "device" {
				devices.push(id.to_string());
			}
		}
	}
	devices
}

/// Package names `pm`/`am` can carry: the Android package charset, and
/// nothing a shell would read as syntax — no leading `-` either, so the
/// name can never look like a flag to `pm`.
pub fn check_package(pkg: &str) -> Result<()> {
	let ok = !pkg.is_empty()
		&& !pkg.starts_with('-')
		&& pkg.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'));
	if !ok {
		bail!("not a package name: {pkg:?}");
	}
	Ok(())
}

/// A `pkg/activity` component `am start -n` can carry safely.
pub fn check_component(component: &str) -> Result<()> {
	let Some((pkg, activity)) = component.split_once('/') else {
		bail!("not a component: {component:?}");
	};
	check_package(pkg)?;
	let ok = !activity.is_empty()
		&& !activity.starts_with('-')
		&& activity.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '$'));
	if !ok {
		bail!("not an activity in component: {component:?}");
	}
	Ok(())
}

/// A handle on one device: every command goes through `-s <serial>`.
pub struct Adb {
	serial: String,
	/// Which binary to run: `adb` in production, a canned script in
	/// `tests/fake_adb.rs`.
	program: String,
}

impl Adb {
	pub fn new(serial: impl Into<String>) -> Self {
		Self { serial: serial.into(), program: "adb".into() }
	}

	/// Same handle, but running `program` instead of `adb`.
	///
	/// For a platform-tools build that is not in PATH, and for tests —
	/// `tests/fake_adb.rs` drives the real plumbing against a shell script.
	pub fn with_program(serial: impl Into<String>, program: impl Into<String>) -> Self {
		Self { serial: serial.into(), program: program.into() }
	}

	pub fn serial(&self) -> &str {
		&self.serial
	}

	pub fn command(&self) -> Command {
		let mut c = Command::new(&self.program);
		c.args(["-s", &self.serial]);
		c
	}

	/// `adb shell <args>`, stdout as String. Fails on non-zero exit.
	pub fn shell(&self, args: &[&str]) -> Result<String> {
		let out = self
			.command()
			.arg("shell")
			.args(args)
			.output()
			.with_context(|| format!("adb shell {}", args.join(" ")))?;
		if !out.status.success() {
			bail!(
				"adb shell {} failed: {}",
				args.join(" "),
				String::from_utf8_lossy(&out.stderr).trim()
			);
		}
		Ok(String::from_utf8_lossy(&out.stdout).into_owned())
	}

	/// `adb shell` with a hard timeout (uiautomator dump likes to hang).
	pub fn shell_timeout(&self, args: &[&str], timeout: Duration) -> Result<String> {
		let mut cmd = self.command();
		cmd.arg("shell").args(args);
		run_with_timeout(cmd, &format!("adb shell {}", args.join(" ")), timeout)
	}

	/// `adb shell` ignoring failures.
	pub fn shell_quiet(&self, args: &[&str]) {
		let _ = self.shell(args);
	}

	/// `adb shell <args>` ignoring non-zero exit (`(adb shell ... || true)`).
	/// For commands whose failure is a normal outcome (`pm path`, `pidof`).
	pub fn shell_opt(&self, args: &[&str]) -> Option<String> {
		self.command()
			.arg("shell")
			.args(args)
			.output()
			.ok()
			.map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
	}

	/// `adb exec-out <args>`, raw stdout bytes (screencap, cat).
	pub fn exec_out(&self, args: &[&str]) -> Result<Vec<u8>> {
		let out = self
			.command()
			.arg("exec-out")
			.args(args)
			.output()
			.with_context(|| format!("adb exec-out {}", args.join(" ")))?;
		if !out.status.success() {
			bail!(
				"adb exec-out {} failed: {}",
				args.join(" "),
				String::from_utf8_lossy(&out.stderr).trim()
			);
		}
		Ok(out.stdout)
	}
}

/// Launcher activity of a package (`cmd package resolve-activity --brief`).
pub fn resolve_launcher(dev: &Adb, package: &str) -> Result<String> {
	let out = dev
		.shell(&["cmd", "package", "resolve-activity", "--brief", package])
		.with_context(|| format!("resolve-activity {package}"))?;
	parse_component(&out).map(str::to_string).with_context(|| {
		format!("no launcher activity for {package:?} — pass the full component (pkg/.Activity)")
	})
}

/// Last `package/class` line of a `resolve-activity --brief` dump.
pub fn parse_component(out: &str) -> Option<&str> {
	out.lines().map(str::trim).rfind(|l| l.contains('/'))
}

/// Density the running UI is drawn at, in dpi (`wm density`).
pub fn device_density(dev: &Adb) -> Result<u32> {
	let out = dev.shell(&["wm", "density"])?;
	parse_wm_density(&out).with_context(|| format!("unrecognized `wm density` output: {out:?}"))
}

/// dpi from `wm density`: the override when there is one — that is the
/// density apps actually draw at — else the physical density.
pub fn parse_wm_density(out: &str) -> Option<u32> {
	let mut physical = None;
	let mut over = None;
	for line in out.lines() {
		if let Some(v) = line.strip_prefix("Physical density:") {
			physical = v.trim().parse().ok();
		} else if let Some(v) = line.strip_prefix("Override density:") {
			over = v.trim().parse().ok();
		}
	}
	over.or(physical)
}

/// Dump the current UI hierarchy through a file on `/sdcard` — the route
/// that works everywhere; `uiautomator dump` to stdout truncates on some
/// devices.
pub fn dump_hierarchy(dev: &Adb, remote: &str) -> Result<String> {
	dev.shell_timeout(&["uiautomator", "dump", remote], Duration::from_secs(8))
		.context("uiautomator dump")?;
	let xml = dev.exec_out(&["cat", remote])?;
	let xml = String::from_utf8_lossy(&xml).into_owned();
	if !xml.contains("<hierarchy") {
		let preview: String = xml.chars().take(200).collect();
		bail!("dump is not a hierarchy (screen off or locked?): {preview}");
	}
	Ok(xml)
}

/// Spawn `cmd`, kill it after `timeout`, return its stdout.
///
/// The pipes are drained on threads: a child that writes more than the pipe
/// buffer (~64 KiB) would block on write, never exit, and the try_wait loop
/// below would spin until the timeout killed it.
///
/// `label` is what appears in error messages (`adb shell …`).
fn run_with_timeout(mut cmd: Command, label: &str, timeout: Duration) -> Result<String> {
	let mut child = cmd
		.stdin(Stdio::null())
		.stdout(Stdio::piped())
		.stderr(Stdio::piped())
		.spawn()
		.with_context(|| label.to_string())?;
	let stdout = read_pipe(child.stdout.take());
	let stderr = read_pipe(child.stderr.take());
	let start = Instant::now();
	let status = loop {
		if let Some(status) = child.try_wait()? {
			break status;
		}
		if start.elapsed() > timeout {
			let _ = child.kill();
			let _ = child.wait();
			bail!("{label} timed out after {timeout:?}");
		}
		std::thread::sleep(Duration::from_millis(50));
	};
	// The child exited (or was killed): the pipes are closed and the
	// reader threads have (or soon will) hit EOF — joining makes the
	// captured output complete.
	let out = stdout.join().unwrap_or_default();
	if !status.success() {
		let err = stderr.join().unwrap_or_default();
		bail!("{label} failed: {}", err.trim());
	}
	Ok(out)
}

/// Read a piped stream to EOF on its own thread (see [`run_with_timeout`]).
fn read_pipe<T: Read + Send + 'static>(pipe: Option<T>) -> std::thread::JoinHandle<String> {
	std::thread::spawn(move || {
		let mut buf = Vec::new();
		if let Some(mut p) = pipe {
			let _ = p.read_to_end(&mut buf);
		}
		String::from_utf8_lossy(&buf).into_owned()
	})
}

/// Shared handle on a spawned child so the main thread can kill it.
pub struct ChildHandle {
	child: std::sync::Mutex<Child>,
}

impl ChildHandle {
	pub fn new(child: Child) -> Self {
		Self { child: std::sync::Mutex::new(child) }
	}

	pub fn kill(&self) {
		if let Ok(mut c) = self.child.lock() {
			let _ = c.kill();
			let _ = c.wait();
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn parse_devices_keeps_only_ready() {
		let out = "List of devices attached\n\
		           emulator-5554\tdevice\n\
		           192.168.1.4:5555\tdevice\n\
		           0a1b2c3d\tunauthorized\n\
		           \n";
		assert_eq!(
			parse_devices(out),
			vec!["emulator-5554".to_string(), "192.168.1.4:5555".to_string()]
		);
	}

	#[test]
	fn parse_devices_empty() {
		assert!(parse_devices("List of devices attached\n").is_empty());
	}

	#[test]
	fn pick_serial_fails_gracefully_without_adb() {
		// Can't assert success (depends on env); just ensure it doesn't panic on parse.
		if Command::new("adb").arg("--version").output().is_err() {
			assert!(pick_serial(None).is_err());
		}
	}

	#[test]
	fn parse_component_takes_last_slash_line() {
		let out = "priority=0 preferredOrder=0 match=0x108000 specificIndex=-1 isDefault=true\ncom.foo/.MainActivity\n";
		assert_eq!(parse_component(out), Some("com.foo/.MainActivity"));
	}

	#[test]
	fn parse_component_skips_lines_without_component() {
		let out = "No activity found\ncom.foo/com.foo.Other\n";
		assert_eq!(parse_component(out), Some("com.foo/com.foo.Other"));
	}

	#[test]
	fn parse_component_none_without_activity() {
		assert_eq!(parse_component("No activity found\n"), None);
		assert_eq!(parse_component(""), None);
	}

	#[test]
	fn wm_density_prefers_the_override() {
		// The override is what the UI draws at — an app sizing against the
		// physical number would be wrong on any device with display scaling.
		let out = "Physical density: 440\nOverride density: 335\n";
		assert_eq!(parse_wm_density(out), Some(335));
	}

	#[test]
	fn wm_density_falls_back_to_physical() {
		assert_eq!(parse_wm_density("Physical density: 440"), Some(440));
	}

	#[test]
	fn wm_density_unrecognized_is_none() {
		assert_eq!(parse_wm_density("no device"), None);
		assert_eq!(parse_wm_density(""), None);
	}

	#[test]
	fn check_package_accepts_android_names_and_rejects_shell_syntax() {
		for ok in ["com.foo", "com.foo.debug", "a_b-c.d"] {
			assert!(check_package(ok).is_ok(), "{ok}");
		}
		for bad in ["", "-n", "com.foo;reboot", "com.foo bar", "com/foo", "com.foo$(id)"] {
			assert!(check_package(bad).is_err(), "{bad}");
		}
	}

	#[test]
	fn check_component_validates_both_halves() {
		assert!(check_component("com.foo/.Main").is_ok());
		assert!(check_component("com.foo/com.foo.Main$Inner").is_ok());
		for bad in ["com.foo", "com.foo/", "/.Main", "com.foo/-bad", "com.foo/bad;rm"] {
			assert!(check_component(bad).is_err(), "{bad}");
		}
	}

	// `sh`-driven tests of the timeout core: they exercise the exact code path
	// `adb shell` uses, without needing a device (or adb) installed.
	#[cfg(unix)]
	mod timeout {
		use super::*;

		fn sh(script: &str) -> Command {
			let mut c = Command::new("sh");
			c.arg("-c").arg(script);
			c
		}

		#[test]
		fn large_output_does_not_deadlock() {
			// >64 KiB (the pipe buffer): without thread draining, this child
			// blocks on write, never exits, and hits the timeout instead.
			let out = run_with_timeout(sh("seq 1 20000"), "seq", Duration::from_secs(10))
				.expect("must complete, not time out");
			assert!(out.len() > 64 * 1024, "only {} bytes", out.len());
			assert!(out.starts_with("1\n"), "{}", &out[..20.min(out.len())]);
			assert!(out.trim_end().ends_with("20000"));
		}

		#[test]
		fn slow_child_is_killed_at_timeout() {
			let start = Instant::now();
			let err = run_with_timeout(sh("sleep 30"), "sleep", Duration::from_millis(300))
				.expect_err("sleep must be killed");
			assert!(err.to_string().contains("timed out"), "{err}");
			// The kill is prompt: well under the child's own 30s.
			assert!(start.elapsed() < Duration::from_secs(5), "{:?}", start.elapsed());
		}

		#[test]
		fn failure_surfaces_stderr_and_exit_status() {
			let err = run_with_timeout(sh("echo boom >&2; exit 3"), "boom", Duration::from_secs(5))
				.expect_err("non-zero exit must fail");
			let msg = err.to_string();
			assert!(msg.contains("failed"), "{msg}");
			assert!(msg.contains("boom"), "{msg}");
		}

		#[test]
		fn missing_program_reports_spawn_error() {
			let mut c = Command::new("/definitely/not/here");
			c.arg("x");
			let err = run_with_timeout(c, "spawn", Duration::from_secs(5)).expect_err("spawn");
			// Not found at spawn time: the context label, not the exit path.
			assert!(err.to_string().contains("spawn"), "{err}");
		}
	}
}
