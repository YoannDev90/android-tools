use std::collections::VecDeque;
use std::io::{BufRead, BufReader, Read};
use std::process::Stdio;
use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread;
use std::time::{Duration, Instant};

use adbkit::{check_package, pick_serial, Adb};
use rmcp::schemars::JsonSchema;
use rmcp::ErrorData as McpError;
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, JsonSchema)]
pub struct LogcatArgs {
	/// adb serial; auto-picked when exactly one device is connected.
	#[serde(default)]
	pub serial: Option<String>,

	/// Only logs from this package (resolved to its pid). Omit for all processes.
	#[serde(default)]
	pub package: Option<String>,

	/// Capture window in milliseconds. Clamped to 100..30000.
	#[serde(default)]
	pub duration_ms: Option<u64>,

	/// Keep at most this many matching lines (the most recent ones). Clamped to 1..5000.
	#[serde(default)]
	pub max_lines: Option<usize>,

	/// Minimum level: v, d, i, w, e or f.
	#[serde(default)]
	pub level: Option<String>,

	/// Keep only tags starting with one of these prefixes.
	#[serde(default)]
	pub tags: Vec<String>,

	/// Drop tags starting with one of these prefixes.
	#[serde(default)]
	pub skips: Vec<String>,

	/// Case-insensitive substring filter.
	#[serde(default)]
	pub search: Option<String>,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct LogcatOutput {
	pub serial: String,
	#[serde(skip_serializing_if = "Option::is_none")]
	pub package: Option<String>,
	#[serde(skip_serializing_if = "Option::is_none")]
	pub pid: Option<String>,
	pub duration_ms: u64,
	pub matched: usize,
	pub returned: usize,
	pub truncated: bool,
	pub lines: Vec<String>,
}

pub fn capture(args: LogcatArgs) -> Result<LogcatOutput, McpError> {
	let duration_ms = args.duration_ms.unwrap_or(2_000).clamp(100, 30_000);
	let max_lines = args.max_lines.unwrap_or(500).clamp(1, 5_000);
	let min_level = parse_level(args.level.as_deref().unwrap_or("v"))?;
	let serial = pick_serial(args.serial.as_deref()).map_err(|e| {
		McpError::internal_error(format!("adb device selection failed: {e:#}"), None)
	})?;
	let dev = Adb::new(&serial);

	let pid = match args.package.as_deref() {
		Some(pkg) => {
			check_package(pkg)
				.map_err(|e| McpError::invalid_params(format!("invalid package: {e:#}"), None))?;
			let out = dev.shell_opt(&["pidof", pkg]).unwrap_or_default();
			let pid = out.split_whitespace().next().ok_or_else(|| {
				McpError::invalid_params(format!("package {pkg} is not running"), None)
			})?;
			Some(pid.to_string())
		}
		None => None,
	};

	let mut command = dev.command();
	command.args(["logcat", "-v", "threadtime"]);
	if let Some(pid) = &pid {
		command.arg(format!("--pid={pid}"));
	}
	let mut child =
		command.stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().map_err(|e| {
			McpError::internal_error(format!("failed to run adb logcat: {e}"), None)
		})?;

	let stdout = child.stdout.take().expect("piped stdout");
	let stderr = child.stderr.take().expect("piped stderr");
	let (tx, rx) = mpsc::channel();
	let reader = thread::spawn(move || {
		for line in BufReader::new(stdout).lines() {
			if tx.send(line).is_err() {
				break;
			}
		}
	});
	let stderr_reader = thread::spawn(move || {
		let mut text = String::new();
		let _ = BufReader::new(stderr).read_to_string(&mut text);
		text
	});

	let deadline = Instant::now() + Duration::from_millis(duration_ms);
	let mut lines = VecDeque::with_capacity(max_lines);
	let mut matched = 0usize;
	let mut exited = None;
	loop {
		let now = Instant::now();
		if now >= deadline {
			break;
		}
		match rx.recv_timeout(deadline - now) {
			Ok(Ok(line)) => {
				if keep(&line, min_level, &args.tags, &args.skips, args.search.as_deref()) {
					matched += 1;
					if lines.len() == max_lines {
						lines.pop_front();
					}
					lines.push_back(line);
				}
			}
			Ok(Err(_)) | Err(RecvTimeoutError::Disconnected) => {
				exited = child.try_wait().ok().flatten();
				break;
			}
			Err(RecvTimeoutError::Timeout) => break,
		}
	}

	let _ = child.kill();
	let status = exited;
	let _ = child.wait();
	let _ = reader.join();
	let stderr = stderr_reader.join().unwrap_or_default();

	// adb writes daemon-startup warnings to stderr even on success, so only
	// treat stderr as an error when logcat itself exited non-zero.
	if matched == 0 {
		if let Some(status) = status.filter(|s| !s.success()) {
			let detail = if stderr.trim().is_empty() {
				format!("exit {}", status.code().unwrap_or(-1))
			} else {
				stderr.trim().to_string()
			};
			return Err(McpError::internal_error(format!("adb logcat failed: {detail}"), None));
		}
	}

	let lines: Vec<String> = lines.into();
	Ok(LogcatOutput {
		serial,
		package: args.package,
		pid,
		duration_ms,
		matched,
		returned: lines.len(),
		truncated: matched > lines.len(),
		lines,
	})
}

fn parse_level(level: &str) -> Result<u8, McpError> {
	match level.trim().to_ascii_lowercase().as_str() {
		"v" | "" => Ok(0),
		"d" => Ok(1),
		"i" => Ok(2),
		"w" => Ok(3),
		"e" => Ok(4),
		"f" => Ok(5),
		_ => Err(McpError::invalid_params(
			format!("level must be one of v/d/i/w/e/f, got {level:?}"),
			None,
		)),
	}
}

fn rank(level: char) -> Option<u8> {
	match level.to_ascii_uppercase() {
		'V' => Some(0),
		'D' => Some(1),
		'I' => Some(2),
		'W' => Some(3),
		'E' => Some(4),
		'F' => Some(5),
		_ => None,
	}
}

/// `MM-DD HH:MM:SS.mmm  PID  TID L TAG: message`
fn level_and_tag(line: &str) -> Option<(char, &str)> {
	let mut parts = line.split_whitespace();
	let _date = parts.next()?;
	let _time = parts.next()?;
	let _pid = parts.next()?;
	let _tid = parts.next()?;
	let level = parts.next()?.chars().next()?;
	let tag = parts.next()?.trim_end_matches(':');
	Some((level, tag))
}

fn keep(
	line: &str,
	min_level: u8,
	tags: &[String],
	skips: &[String],
	search: Option<&str>,
) -> bool {
	if let Some((level, tag)) = level_and_tag(line) {
		if rank(level).is_some_and(|r| r < min_level) {
			return false;
		}
		if !tags.is_empty() && !tags.iter().any(|prefix| tag.starts_with(prefix)) {
			return false;
		}
		if skips.iter().any(|prefix| tag.starts_with(prefix)) {
			return false;
		}
	}
	match search {
		Some(query) if !query.is_empty() => line.to_lowercase().contains(&query.to_lowercase()),
		_ => true,
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn parses_threadtime_level_and_tag() {
		assert_eq!(
			level_and_tag("12-01 18:40:01.123  1234  5678 I ActivityManager: start"),
			Some(('I', "ActivityManager"))
		);
		assert_eq!(level_and_tag("--------- beginning of main"), None);
	}

	#[test]
	fn filters_by_level_and_tag() {
		let info = "12-01 18:40:01.123  1234  5678 I ActivityManager: start";
		let error = "12-01 18:40:01.123  1234  5678 E AndroidRuntime: crash";
		assert!(!keep(info, 3, &[], &[], None));
		assert!(keep(error, 3, &[], &[], None));
		assert!(keep(error, 0, &["Android".into()], &[], None));
		assert!(!keep(error, 0, &["Activity".into()], &[], None));
		assert!(!keep(error, 0, &[], &["Android".into()], None));
		assert!(keep(error, 0, &[], &[], Some("CRASH")));
	}
}
