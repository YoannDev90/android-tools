//! `apkscan` — offline APK audit: manifest, permissions, components and size.
//!
//! No device, no Android SDK, no `aapt`: the APK is a ZIP, and its
//! `AndroidManifest.xml` is compiled AXML.

mod axml;
mod zip;

use std::collections::BTreeSet;
use std::path::PathBuf;

use anyhow::Result;
use clap::Parser;
use serde::Serialize;

use zip::Apk;

#[derive(Parser, Debug)]
#[command(
	name = "apkscan",
	about = "Static APK audit — manifest, permissions, components and size, no device needed",
	version
)]
struct Cli {
	/// APK file to inspect.
	apk: PathBuf,
	/// Machine-readable report on stdout.
	#[arg(long)]
	json: bool,
	/// How many largest entries to list (0 disables).
	#[arg(long, default_value_t = 8)]
	top: usize,
	/// Exit 1 when the manifest is debuggable.
	#[arg(long)]
	fail_on_debuggable: bool,
	/// Exit 1 when a dangerous runtime permission is requested.
	#[arg(long)]
	fail_on_dangerous: bool,
	/// Exit 1 when this permission is missing; repeatable.
	#[arg(long, value_name = "PERMISSION")]
	require_permission: Vec<String>,
}

#[derive(Serialize)]
struct EntryJson {
	name: String,
	bytes: u64,
}

#[derive(Serialize)]
struct Report {
	file: String,
	size_bytes: u64,
	#[serde(flatten)]
	manifest: axml::Manifest,
	dangerous_permissions: Vec<String>,
	entries: Vec<EntryJson>,
	failures: Vec<String>,
}

fn main() {
	if let Err(e) = run() {
		eprintln!("apkscan: {e:#}");
		std::process::exit(2);
	}
}

fn run() -> Result<()> {
	let cli = Cli::parse();
	let apk = zip::read_apk(&cli.apk)?;
	let report = build_report(&cli, &apk);
	if cli.json {
		println!("{}", serde_json::to_string_pretty(&report)?);
	} else {
		print_human(&report, cli.top);
	}
	if !report.failures.is_empty() {
		for failure in &report.failures {
			eprintln!("apkscan: {failure}");
		}
		std::process::exit(1);
	}
	Ok(())
}

fn build_report(cli: &Cli, apk: &Apk) -> Report {
	let mut permissions = BTreeSet::new();
	permissions.extend(apk.manifest.permissions.iter().cloned());
	let permissions: Vec<_> = permissions.into_iter().collect();
	let dangerous_permissions: Vec<_> =
		permissions.iter().filter(|p| is_dangerous(p)).cloned().collect();
	let mut entries: Vec<_> = apk
		.entries
		.iter()
		.map(|e| EntryJson { name: e.name.clone(), bytes: e.uncompressed_size })
		.collect();
	entries.sort_by(|a, b| b.bytes.cmp(&a.bytes).then_with(|| a.name.cmp(&b.name)));
	entries.truncate(cli.top.min(entries.len()));

	let mut failures = Vec::new();
	if cli.fail_on_debuggable && apk.manifest.debuggable {
		failures.push("manifest is debuggable".to_string());
	}
	if cli.fail_on_dangerous {
		for permission in &dangerous_permissions {
			failures.push(format!("dangerous permission requested: {permission}"));
		}
	}
	for required in &cli.require_permission {
		if !permissions.iter().any(|p| p == required) {
			failures.push(format!("required permission missing: {required}"));
		}
	}

	Report {
		file: cli.apk.display().to_string(),
		size_bytes: apk.file_size,
		manifest: axml::Manifest {
			permissions,
			components: apk.manifest.components.clone(),
			..apk.manifest.clone()
		},
		dangerous_permissions,
		entries,
		failures,
	}
}

fn print_human(report: &Report, top: usize) {
	let m = &report.manifest;
	println!("APK: {}", report.file);
	println!("Package: {}", m.package);
	println!(
		"Version: {} ({})",
		m.version_name.as_deref().unwrap_or("-"),
		m.version_code.map(|v| v.to_string()).unwrap_or_else(|| "-".into())
	);
	println!(
		"SDK: min {}, target {}",
		m.min_sdk.as_deref().unwrap_or("-"),
		m.target_sdk.as_deref().unwrap_or("-")
	);
	println!("Size: {}", bytes(report.size_bytes));
	println!("Debuggable: {}", if m.debuggable { "YES" } else { "no" });
	println!("Label: {}", m.label.as_deref().unwrap_or("-"));
	println!(
		"Permissions: {} ({} dangerous)",
		m.permissions.len(),
		report.dangerous_permissions.len()
	);
	for permission in &m.permissions {
		let marker = if is_dangerous(permission) { "  ! " } else { "    " };
		println!("{marker}{permission}");
	}
	if !m.components.is_empty() {
		println!("Components: {}", m.components.len());
		for component in &m.components {
			let exported = match component.exported {
				Some(true) => " exported",
				Some(false) => "",
				None => "",
			};
			let permission = component
				.permission
				.as_deref()
				.map(|p| format!(" permission={p}"))
				.unwrap_or_default();
			println!("  {:<8} {}{exported}{permission}", component.kind, component.name);
		}
	}
	if !m.uses_features.is_empty() {
		println!("Features: {}", m.uses_features.join(", "));
	}
	if top > 0 && !report.entries.is_empty() {
		println!("Largest entries:");
		for entry in &report.entries {
			println!("  {:>10}  {}", bytes(entry.bytes), entry.name);
		}
	}
	if !report.failures.is_empty() {
		println!("Audit: FAILED");
	} else {
		println!("Audit: ok");
	}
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

fn is_dangerous(permission: &str) -> bool {
	const DANGEROUS: &[&str] = &[
		"READ_CALENDAR",
		"WRITE_CALENDAR",
		"CAMERA",
		"READ_CONTACTS",
		"WRITE_CONTACTS",
		"GET_ACCOUNTS",
		"ACCESS_FINE_LOCATION",
		"ACCESS_COARSE_LOCATION",
		"ACCESS_BACKGROUND_LOCATION",
		"RECORD_AUDIO",
		"READ_PHONE_STATE",
		"READ_PHONE_NUMBERS",
		"CALL_PHONE",
		"ANSWER_PHONE_CALLS",
		"READ_CALL_LOG",
		"WRITE_CALL_LOG",
		"ADD_VOICEMAIL",
		"USE_SIP",
		"PROCESS_OUTGOING_CALLS",
		"BODY_SENSORS",
		"READ_BODY_SENSORS",
		"SEND_SMS",
		"RECEIVE_SMS",
		"READ_SMS",
		"RECEIVE_WAP_PUSH",
		"RECEIVE_MMS",
		"READ_EXTERNAL_STORAGE",
		"WRITE_EXTERNAL_STORAGE",
		"ACCESS_MEDIA_LOCATION",
		"READ_MEDIA_IMAGES",
		"READ_MEDIA_VIDEO",
		"READ_MEDIA_AUDIO",
		"READ_MEDIA_VISUAL_USER_SELECTED",
		"POST_NOTIFICATIONS",
		"BLUETOOTH_CONNECT",
		"BLUETOOTH_SCAN",
		"BLUETOOTH_ADVERTISE",
		"ACTIVITY_RECOGNITION",
		"NEARBY_WIFI_DEVICES",
		"UWB_RANGING",
		"SCHEDULE_EXACT_ALARM",
	];
	permission.rsplit('.').next().is_some_and(|name| DANGEROUS.contains(&name))
}

#[cfg(test)]
mod tests {
	use super::*;

	fn fixture() -> std::path::PathBuf {
		std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/minimal.apk")
	}

	#[test]
	fn parses_the_minimal_apk() {
		let apk = zip::read_apk(&fixture()).unwrap();
		let m = &apk.manifest;
		assert_eq!(m.package, "com.example.app");
		assert_eq!(m.version_name.as_deref(), Some("1.2.3"));
		assert_eq!(m.version_code, Some(42));
		assert_eq!(m.min_sdk.as_deref(), Some("24"));
		assert_eq!(m.target_sdk.as_deref(), Some("34"));
		assert!(m.debuggable);
		assert_eq!(m.permissions, ["android.permission.CAMERA", "android.permission.INTERNET"]);
		assert_eq!(m.components.len(), 2);
		assert_eq!(m.components[0].kind, "activity");
		assert_eq!(m.components[0].name, ".MainActivity");
		assert_eq!(m.components[0].exported, Some(true));
		assert_eq!(m.components[1].kind, "service");
		assert_eq!(m.components[1].exported, Some(false));
		assert!(apk.file_size > 0);
		assert!(apk.entries.iter().any(|e| e.name == "classes.dex"));
	}

	#[test]
	fn dangerous_permissions_are_matched_by_suffix() {
		assert!(is_dangerous("android.permission.CAMERA"));
		assert!(is_dangerous("com.example.CAMERA"));
		assert!(!is_dangerous("android.permission.INTERNET"));
		assert!(!is_dangerous("android.permission.CAMERA_EXTRA"));
	}

	#[test]
	fn byte_units_are_human_readable() {
		assert_eq!(bytes(512), "512 B");
		assert_eq!(bytes(2048), "2.0 KiB");
	}

	#[test]
	fn malformed_manifest_is_an_error() {
		assert!(axml::parse(b"not axml").is_err());
	}
}
