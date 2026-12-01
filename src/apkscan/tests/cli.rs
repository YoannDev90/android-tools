use std::path::PathBuf;
use std::process::Command;

fn apkscan() -> Command {
	Command::new(env!("CARGO_BIN_EXE_apkscan"))
}

fn fixture() -> PathBuf {
	PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/minimal.apk")
}

#[test]
fn help_exits_zero() {
	let out = apkscan().arg("--help").output().expect("run apkscan");
	assert_eq!(out.status.code(), Some(0));
	let text = String::from_utf8_lossy(&out.stdout);
	assert!(text.contains("APK file"), "{text}");
}

#[test]
fn missing_apk_is_a_runtime_error() {
	let out = apkscan().arg("/definitely/missing.apk").output().expect("run apkscan");
	assert_eq!(out.status.code(), Some(2));
}

#[test]
fn json_report_carries_the_manifest_audit() {
	let out =
		apkscan().args([fixture().to_str().unwrap(), "--json"]).output().expect("run apkscan");
	assert_eq!(out.status.code(), Some(0));
	let v: serde_json::Value = serde_json::from_slice(&out.stdout).expect("JSON");
	assert_eq!(v["package"], "com.example.app");
	assert_eq!(v["version_code"], 42);
	assert_eq!(v["min_sdk"], "24");
	assert_eq!(v["target_sdk"], "34");
	assert_eq!(v["debuggable"], true);
	assert_eq!(v["permissions"].as_array().unwrap().len(), 2);
	assert_eq!(v["dangerous_permissions"][0], "android.permission.CAMERA");
	assert_eq!(v["components"][0]["kind"], "activity");
	assert!(v["entries"][0]["name"].is_string());
	assert_eq!(v["failures"].as_array().unwrap().len(), 0);
}

#[test]
fn debuggable_gate_exits_one() {
	let out = apkscan()
		.args([fixture().to_str().unwrap(), "--fail-on-debuggable"])
		.output()
		.expect("run apkscan");
	assert_eq!(out.status.code(), Some(1));
	assert!(String::from_utf8_lossy(&out.stderr).contains("debuggable"));
}

#[test]
fn dangerous_permission_gate_exits_one() {
	let out = apkscan()
		.args([fixture().to_str().unwrap(), "--fail-on-dangerous"])
		.output()
		.expect("run apkscan");
	assert_eq!(out.status.code(), Some(1));
	assert!(String::from_utf8_lossy(&out.stderr).contains("CAMERA"));
}

#[test]
fn required_permission_gate_checks_membership() {
	let out = apkscan()
		.args([fixture().to_str().unwrap(), "--require-permission", "android.permission.INTERNET"])
		.output()
		.expect("run apkscan");
	assert_eq!(out.status.code(), Some(0));
	let out = apkscan()
		.args([fixture().to_str().unwrap(), "--require-permission", "android.permission.SMS"])
		.output()
		.expect("run apkscan");
	assert_eq!(out.status.code(), Some(1));
}
