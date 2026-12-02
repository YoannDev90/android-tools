//! MCP server exposing android-tools to AI agents.
//!
//! The six tools are read-only: offline audits, read-only device snapshots,
//! and a bounded logcat capture. There is no raw `adb shell` escape hatch.

mod logcat;
mod runner;

use std::ffi::OsString;
use std::future::Future;

use rmcp::handler::server::tool::{ToolCallContext, ToolRouter};
use rmcp::handler::server::wrapper::{Json, Parameters};
use rmcp::model::{
	CallToolRequestParams, CallToolResponse, Implementation, ListToolsResult,
	PaginatedRequestParams, ServerCapabilities, ServerConfig,
};
use rmcp::schemars::JsonSchema;
use rmcp::service::{MaybeSendFuture, RequestContext, RoleServer};
use rmcp::{tool, tool_router, ErrorData as McpError, ServerHandler, ServiceExt};
use serde::Deserialize;

use runner::{Runner, ToolOutput};

struct AndroidToolsServer {
	tool_router: ToolRouter<Self>,
	runner: Runner,
}

#[derive(Debug, Deserialize, JsonSchema)]
struct ApkScanArgs {
	/// APK file to inspect.
	path: String,
	/// How many largest ZIP entries to include (default 8, 0 disables).
	#[serde(default)]
	top: Option<usize>,
}

#[derive(Debug, Deserialize, JsonSchema)]
struct ResourceScanArgs {
	/// Project or module root (default ".").
	#[serde(default)]
	path: Option<String>,
	/// Keep resources whose `kind/name` matches this regex (repeatable).
	#[serde(default)]
	keep: Vec<String>,
	/// Baseline file of accepted dead resources.
	#[serde(default)]
	baseline: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
struct ScreenDiffArgs {
	/// First image (A). Required unless `device` is true.
	#[serde(default)]
	a: Option<String>,
	/// Second image (B). Required unless `device` is true.
	#[serde(default)]
	b: Option<String>,
	/// Capture twice from the device instead of reading files.
	#[serde(default)]
	device: bool,
	/// Milliseconds between the two device captures (default 1000).
	#[serde(default)]
	delay_ms: Option<u64>,
	/// adb serial; auto-picked when exactly one device is connected.
	#[serde(default)]
	serial: Option<String>,
	/// Fail threshold: differing percentage strictly above this (default 0).
	#[serde(default)]
	threshold: Option<f64>,
	/// Compare a crop only: x1,y1,x2,y2.
	#[serde(default)]
	region: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
struct LayoutLintArgs {
	/// Saved uiautomator XML dump. Required unless `device` is true.
	#[serde(default)]
	xml: Option<String>,
	/// Dump the connected device, then lint it.
	#[serde(default)]
	device: bool,
	/// adb serial; auto-picked when exactly one device is connected.
	#[serde(default)]
	serial: Option<String>,
	/// Screen density in dpi for px→dp.
	#[serde(default)]
	density: Option<u32>,
	/// Minimum touch target in dp (default 48).
	#[serde(default)]
	min_touch: Option<u32>,
	/// Baseline file of accepted findings.
	#[serde(default)]
	baseline: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
struct DeviceStateArgs {
	/// adb serial. Omit to use the single connected device.
	#[serde(default)]
	serial: Option<String>,
	/// Snapshot every connected device.
	#[serde(default)]
	all: bool,
}

#[tool_router]
impl AndroidToolsServer {
	fn new() -> Self {
		Self { tool_router: Self::tool_router(), runner: Runner::new() }
	}

	#[cfg(test)]
	fn with_runner(runner: Runner) -> Self {
		Self { tool_router: Self::tool_router(), runner }
	}

	#[tool(
		name = "apk_scan",
		description = "Audit an APK offline: manifest, permissions, components and size. Returns the apkscan JSON report.",
		annotations(read_only_hint = true)
	)]
	fn apk_scan(
		&self,
		Parameters(args): Parameters<ApkScanArgs>,
	) -> Result<Json<ToolOutput>, McpError> {
		let mut cli = vec![OsString::from("--json")];
		if let Some(top) = args.top {
			cli.push("--top".into());
			cli.push(top.to_string().into());
		}
		cli.push("--".into());
		cli.push(args.path.into());
		self.runner.run_json("apkscan", &cli).map(Json)
	}

	#[tool(
		name = "resource_scan",
		description = "Find dead Android res/ resources in a project. Returns the resclean JSON report.",
		annotations(read_only_hint = true)
	)]
	fn resource_scan(
		&self,
		Parameters(args): Parameters<ResourceScanArgs>,
	) -> Result<Json<ToolOutput>, McpError> {
		let mut cli = vec![OsString::from("--json")];
		for keep in args.keep {
			cli.push(format!("--keep={keep}").into());
		}
		if let Some(baseline) = args.baseline {
			cli.push(format!("--baseline={baseline}").into());
		}
		cli.push("--".into());
		cli.push(args.path.unwrap_or_else(|| ".".into()).into());
		self.runner.run_json("resclean", &cli).map(Json)
	}

	#[tool(
		name = "screen_diff",
		description = "Compare two screenshots, or capture twice from a device. Returns the scenediff JSON report.",
		annotations(read_only_hint = true)
	)]
	fn screen_diff(
		&self,
		Parameters(args): Parameters<ScreenDiffArgs>,
	) -> Result<Json<ToolOutput>, McpError> {
		let mut cli = vec![OsString::from("--json")];
		let paths = if args.device {
			if args.a.is_some() || args.b.is_some() {
				return Err(McpError::invalid_params(
					"device=true captures the screen; omit a and b",
					None,
				));
			}
			cli.push("--device".into());
			if let Some(serial) = args.serial {
				cli.push(format!("--serial={serial}").into());
			}
			if let Some(delay) = args.delay_ms {
				cli.push(format!("--delay={delay}").into());
			}
			None
		} else {
			if args.serial.is_some() || args.delay_ms.is_some() {
				return Err(McpError::invalid_params(
					"serial and delay_ms only apply with device=true",
					None,
				));
			}
			let (Some(a), Some(b)) = (args.a, args.b) else {
				return Err(McpError::invalid_params(
					"pass two image paths, or set device=true",
					None,
				));
			};
			Some((a, b))
		};
		if let Some(threshold) = args.threshold {
			cli.push(format!("--threshold={threshold}").into());
		}
		if let Some(region) = args.region {
			cli.push(format!("--region={region}").into());
		}
		if let Some((a, b)) = paths {
			cli.push("--".into());
			cli.push(a.into());
			cli.push(b.into());
		}
		self.runner.run_json("scenediff", &cli).map(Json)
	}

	#[tool(
		name = "layout_lint",
		description = "Lint a saved uiautomator XML dump or the connected device. Returns the layoutlint JSON report.",
		annotations(read_only_hint = true)
	)]
	fn layout_lint(
		&self,
		Parameters(args): Parameters<LayoutLintArgs>,
	) -> Result<Json<ToolOutput>, McpError> {
		if args.xml.is_some() && args.device {
			return Err(McpError::invalid_params("pass xml or device=true, not both", None));
		}
		if args.xml.is_some() && args.serial.is_some() {
			return Err(McpError::invalid_params("serial only applies with device=true", None));
		}
		let mut cli = vec![OsString::from("--json")];
		if let Some(xml) = args.xml {
			cli.push(format!("--xml={xml}").into());
		} else if args.device {
			cli.push("--device".into());
			if let Some(serial) = args.serial {
				cli.push(format!("--serial={serial}").into());
			}
		} else {
			return Err(McpError::invalid_params("pass xml or set device=true", None));
		}
		if let Some(density) = args.density {
			cli.push(format!("--density={density}").into());
		}
		if let Some(min_touch) = args.min_touch {
			cli.push(format!("--min-touch={min_touch}").into());
		}
		if let Some(baseline) = args.baseline {
			cli.push(format!("--baseline={baseline}").into());
		}
		self.runner.run_json("layoutlint", &cli).map(Json)
	}

	#[tool(
		name = "device_state",
		description = "Read-only snapshot of connected Android device(s): build, battery, memory, storage, screen and foreground app.",
		annotations(read_only_hint = true)
	)]
	fn device_state(
		&self,
		Parameters(args): Parameters<DeviceStateArgs>,
	) -> Result<Json<ToolOutput>, McpError> {
		if args.all && args.serial.is_some() {
			return Err(McpError::invalid_params("pass serial or all=true, not both", None));
		}
		let mut cli = vec![OsString::from("--json")];
		if args.all {
			cli.push("--all".into());
		}
		if let Some(serial) = args.serial {
			cli.push(format!("--serial={serial}").into());
		}
		self.runner.run_json("devstate", &cli).map(Json)
	}

	#[tool(
		name = "logcat_capture",
		description = "Capture a bounded slice of adb logcat (threadtime), optionally filtered by package, level, tag or text. Does not clear the buffer.",
		annotations(read_only_hint = true)
	)]
	fn logcat_capture(
		&self,
		Parameters(args): Parameters<logcat::LogcatArgs>,
	) -> Result<Json<logcat::LogcatOutput>, McpError> {
		logcat::capture(args).map(Json)
	}
}

impl ServerHandler for AndroidToolsServer {
	fn get_info(&self) -> ServerConfig {
		ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
			.with_server_info(
				Implementation::new("android-tools-mcp", env!("CARGO_PKG_VERSION"))
					.with_title("android-tools MCP"),
			)
			.with_instructions(
				"Read-only Android checks for agents. Use apk_scan, resource_scan, screen_diff, \
                 layout_lint for offline files; device_state and logcat_capture need adb and a \
                 connected device. Paths are relative to the server's working directory.",
			)
	}

	fn list_tools(
		&self,
		_request: Option<PaginatedRequestParams>,
		_context: RequestContext<RoleServer>,
	) -> impl Future<Output = Result<ListToolsResult, McpError>> + MaybeSendFuture + '_ {
		std::future::ready(Ok(ListToolsResult::with_all_items(self.tool_router.list_all())))
	}

	async fn call_tool(
		&self,
		request: CallToolRequestParams,
		context: RequestContext<RoleServer>,
	) -> Result<CallToolResponse, McpError> {
		let tcc = ToolCallContext::new(self, request, context);
		self.tool_router.call(tcc).await
	}
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
	let service = AndroidToolsServer::new().serve(rmcp::transport::stdio()).await?;
	service.waiting().await?;
	Ok(())
}

#[cfg(test)]
mod tests {
	use std::fs;
	use std::io::Write;
	use std::os::unix::fs::PermissionsExt;
	use std::path::{Path, PathBuf};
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

	fn script(dir: &Path, name: &str, args_file: &Path, json: &str) {
		let path = dir.join(name);
		let body = format!(
			"#!/bin/sh\nprintf '%s\\n' \"$@\" > \"{}\"\nprintf '%s\\n' '{}'\n",
			args_file.display(),
			json
		);
		let mut file = fs::File::create(&path).unwrap();
		file.write_all(body.as_bytes()).unwrap();
		file.sync_all().unwrap();
		drop(file);
		let mut perms = fs::metadata(&path).unwrap().permissions();
		perms.set_mode(0o755);
		fs::set_permissions(&path, perms).unwrap();
		thread::sleep(Duration::from_millis(5));
	}

	fn args(path: &Path) -> Vec<String> {
		fs::read_to_string(path).unwrap().lines().map(str::to_string).collect()
	}

	#[test]
	fn apk_scan_puts_the_path_after_the_separator() {
		let dir = temp_dir("apk-scan");
		let args_file = dir.join("args");
		script(&dir, "apkscan", &args_file, r#"{"package":"com.example.app"}"#);
		let server = AndroidToolsServer::with_runner(Runner::with_bin_dir(dir.clone()));

		let out = server
			.apk_scan(Parameters(ApkScanArgs { path: "app.apk".into(), top: Some(5) }))
			.unwrap();

		assert_eq!(out.0.data["package"], "com.example.app");
		assert_eq!(args(&args_file), ["--json", "--top", "5", "--", "app.apk"]);
		fs::remove_dir_all(dir).unwrap();
	}

	#[test]
	fn screen_diff_puts_options_before_paths() {
		let dir = temp_dir("screen-diff");
		let args_file = dir.join("args");
		script(&dir, "scenediff", &args_file, r#"{"percent":100.0}"#);
		let server = AndroidToolsServer::with_runner(Runner::with_bin_dir(dir.clone()));

		let out = server
			.screen_diff(Parameters(ScreenDiffArgs {
				a: Some("a.png".into()),
				b: Some("b.png".into()),
				device: false,
				delay_ms: None,
				serial: None,
				threshold: Some(0.5),
				region: Some("0,0,10,10".into()),
			}))
			.unwrap();

		assert_eq!(out.0.data["percent"], 100.0);
		assert_eq!(
			args(&args_file),
			["--json", "--threshold=0.5", "--region=0,0,10,10", "--", "a.png", "b.png"]
		);
		fs::remove_dir_all(dir).unwrap();
	}

	#[test]
	fn screen_diff_rejects_paths_with_device() {
		let server = AndroidToolsServer::new();
		let err = server
			.screen_diff(Parameters(ScreenDiffArgs {
				a: Some("a.png".into()),
				b: Some("b.png".into()),
				device: true,
				delay_ms: None,
				serial: None,
				threshold: None,
				region: None,
			}))
			.err()
			.unwrap();
		assert!(err.message.contains("omit a and b"));
	}

	#[test]
	fn screen_diff_rejects_serial_without_device() {
		let server = AndroidToolsServer::new();
		let err = server
			.screen_diff(Parameters(ScreenDiffArgs {
				a: None,
				b: None,
				device: false,
				delay_ms: None,
				serial: Some("emulator-5554".into()),
				threshold: None,
				region: None,
			}))
			.err()
			.unwrap();
		assert!(err.message.contains("only apply with device=true"));
	}

	#[test]
	fn device_state_rejects_serial_and_all() {
		let server = AndroidToolsServer::new();
		let err = server
			.device_state(Parameters(DeviceStateArgs {
				serial: Some("emulator-5554".into()),
				all: true,
			}))
			.err()
			.unwrap();
		assert!(err.message.contains("not both"));
	}
}
