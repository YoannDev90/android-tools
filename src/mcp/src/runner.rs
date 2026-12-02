use std::ffi::OsString;
use std::path::PathBuf;
use std::process::Command;

use rmcp::schemars::JsonSchema;
use rmcp::ErrorData as McpError;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// One CLI invocation, with the tool's JSON report in `data`.
#[derive(Debug, Serialize, Deserialize, JsonSchema)]
pub struct ToolOutput {
	pub tool: String,
	pub exit_code: i32,
	pub data: Value,
	#[serde(skip_serializing_if = "String::is_empty")]
	pub stderr: String,
}

/// Finds and runs the sibling android-tools binaries.
#[derive(Clone)]
pub struct Runner {
	bin_dir: Option<PathBuf>,
}

impl Runner {
	pub fn new() -> Self {
		Self { bin_dir: std::env::var_os("ANDROID_TOOLS_BIN_DIR").map(PathBuf::from) }
	}

	#[cfg(test)]
	pub(crate) fn with_bin_dir(bin_dir: PathBuf) -> Self {
		Self { bin_dir: Some(bin_dir) }
	}

	/// `ANDROID_TOOLS_BIN_DIR` wins, then the directory of this executable
	/// (cargo install puts every workspace binary there), then `PATH`.
	fn command(&self, tool: &str) -> Command {
		let name = if cfg!(windows) { format!("{tool}.exe") } else { tool.to_string() };
		if let Some(dir) = &self.bin_dir {
			return Command::new(dir.join(name));
		}
		if let Ok(exe) = std::env::current_exe() {
			if let Some(parent) = exe.parent() {
				let sibling = parent.join(&name);
				if sibling.exists() {
					return Command::new(sibling);
				}
			}
		}
		Command::new(name)
	}

	/// Run `tool` with `--json`. Exit 1 is a finding, not a failure: the
	/// tools use it for CI gates and still print a complete report.
	pub fn run_json(&self, tool: &str, args: &[OsString]) -> Result<ToolOutput, McpError> {
		let output =
			self.command(tool).args(args).output().map_err(|e| {
				McpError::internal_error(format!("failed to run {tool}: {e}"), None)
			})?;
		let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
		let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
		let exit_code = output.status.code().unwrap_or(-1);

		if !output.status.success() && (exit_code != 1 || stdout.is_empty()) {
			let detail = if stderr.is_empty() { preview(&stdout) } else { stderr };
			return Err(McpError::internal_error(
				format!("{tool} failed (exit {exit_code}): {detail}"),
				None,
			));
		}

		let data = serde_json::from_str(&stdout).map_err(|e| {
			McpError::internal_error(
				format!("{tool} returned invalid JSON: {e}; stdout: {}", preview(&stdout)),
				None,
			)
		})?;
		Ok(ToolOutput { tool: tool.to_string(), exit_code, data, stderr })
	}
}

fn preview(text: &str) -> String {
	let mut out: String = text.chars().take(500).collect();
	if text.chars().count() > 500 {
		out.push('…');
	}
	out
}

#[cfg(test)]
mod tests {
	use std::fs;
	use std::io::Write;
	use std::os::unix::fs::PermissionsExt;
	use std::path::Path;
	use std::sync::atomic::{AtomicU64, Ordering};
	use std::thread;
	use std::time::{Duration, SystemTime, UNIX_EPOCH};

	use super::*;

	static NEXT: AtomicU64 = AtomicU64::new(0);

	fn temp_dir(name: &str) -> PathBuf {
		let nanos = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
		let id = NEXT.fetch_add(1, Ordering::Relaxed);
		let dir = std::env::temp_dir().join(format!("android-tools-mcp-{name}-{id}-{nanos}"));
		fs::create_dir_all(&dir).unwrap();
		dir
	}

	fn script(dir: &Path, name: &str, body: &str) {
		let path = dir.join(name);
		let mut file = fs::File::create(&path).unwrap();
		file.write_all(body.as_bytes()).unwrap();
		file.sync_all().unwrap();
		drop(file);
		let mut perms = fs::metadata(&path).unwrap().permissions();
		perms.set_mode(0o755);
		fs::set_permissions(&path, perms).unwrap();
		thread::sleep(Duration::from_millis(5));
	}

	#[test]
	fn accepts_exit_one_with_json_report() {
		let dir = temp_dir("exit-one");
		script(&dir, "fake", "#!/bin/sh\necho '{\"ok\":true}'\nexit 1\n");
		let runner = Runner::with_bin_dir(dir.clone());
		let out = runner.run_json("fake", &[]).unwrap();
		assert_eq!(out.exit_code, 1);
		assert_eq!(out.data["ok"], true);
		fs::remove_dir_all(dir).unwrap();
	}

	#[test]
	fn reports_exit_two_as_an_error() {
		let dir = temp_dir("exit-two");
		script(&dir, "fake", "#!/bin/sh\necho 'bad input' >&2\nexit 2\n");
		let runner = Runner::with_bin_dir(dir.clone());
		let err = runner.run_json("fake", &[]).unwrap_err();
		assert!(err.message.contains("bad input"), "unexpected: {err:?}");
		fs::remove_dir_all(dir).unwrap();
	}
}
