use std::process::Command;

fn apkctl() -> Command {
	Command::new(env!("CARGO_BIN_EXE_apkctl"))
}

#[test]
fn help_exits_zero_and_mentions_json() {
	let out = apkctl().arg("--help").output().expect("run apkctl");
	assert_eq!(out.status.code(), Some(0));
	assert!(String::from_utf8_lossy(&out.stdout).contains("--json"));
}

#[test]
fn missing_subcommand_is_a_usage_error() {
	let out = apkctl().output().expect("run apkctl");
	assert_eq!(out.status.code(), Some(2));
}

#[test]
fn all_conflicts_with_explicit_serials() {
	let out = apkctl()
		.args(["--all", "-s", "fake", "kill", "com.example.app"])
		.output()
		.expect("run apkctl");
	assert_eq!(out.status.code(), Some(2));
}

#[test]
fn json_reports_a_per_device_failure_without_a_device() {
	// `-s fake` skips auto-selection; package validation runs before adb, so
	// this exercises the JSON failure path without a connected device.
	let out =
		apkctl().args(["-s", "fake", "--json", "kill", "bad;rm"]).output().expect("run apkctl");
	assert_eq!(out.status.code(), Some(1));

	let v: serde_json::Value = serde_json::from_slice(&out.stdout).expect("JSON on stdout");
	assert_eq!(v["action"], "kill");
	assert_eq!(v["target"], "bad;rm");
	assert_eq!(v["ok"], false);
	assert_eq!(v["results"][0]["serial"], "fake");
	assert_eq!(v["results"][0]["ok"], false);
	assert!(v["results"][0]["error"].as_str().unwrap().contains("package"));
}

#[test]
fn install_rejects_a_missing_apk_before_adb() {
	let out = apkctl()
		.args(["-s", "fake", "--json", "install", "/definitely/missing.apk"])
		.output()
		.expect("run apkctl");
	assert_eq!(out.status.code(), Some(1));
	let v: serde_json::Value = serde_json::from_slice(&out.stdout).expect("JSON on stdout");
	assert_eq!(v["action"], "install");
	assert_eq!(v["target"], "/definitely/missing.apk");
	assert!(v["results"][0]["error"].as_str().unwrap().contains("APK not found"));
}

#[test]
fn install_multiple_requires_at_least_one_apk() {
	let out = apkctl().args(["install-multiple"]).output().expect("run apkctl");
	assert_eq!(out.status.code(), Some(2));
}

#[test]
fn wait_boot_times_out_on_a_missing_device() {
	let out = apkctl()
		.args(["-s", "fake", "--json", "wait-boot", "--timeout", "1"])
		.output()
		.expect("run apkctl");
	assert_eq!(out.status.code(), Some(1));
	let v: serde_json::Value = serde_json::from_slice(&out.stdout).expect("JSON on stdout");
	assert_eq!(v["action"], "wait-boot");
	assert_eq!(v["target"], "-");
	assert!(v["results"][0]["error"].as_str().unwrap().contains("did not finish booting"));
}

#[test]
fn grant_rejects_a_permission_with_shell_syntax() {
	let out = apkctl()
		.args(["-s", "fake", "--json", "grant", "com.example.app", "bad;rm"])
		.output()
		.expect("run apkctl");
	assert_eq!(out.status.code(), Some(1));
	let v: serde_json::Value = serde_json::from_slice(&out.stdout).expect("JSON on stdout");
	assert_eq!(v["action"], "grant");
	assert!(v["results"][0]["error"].as_str().unwrap().contains("permission"));
}
