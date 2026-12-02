use std::path::PathBuf;
use std::process::Command;

fn uitest() -> Command {
	Command::new(env!("CARGO_BIN_EXE_uitest"))
}

fn temp_flow(name: &str, body: &str) -> PathBuf {
	let path = std::env::temp_dir().join(format!("uitest-{}-{name}.json", std::process::id()));
	std::fs::write(&path, body).expect("write flow");
	path
}

#[test]
fn help_exits_zero_and_lists_both_commands() {
	let out = uitest().arg("--help").output().expect("run uitest");
	assert_eq!(out.status.code(), Some(0));
	let text = String::from_utf8_lossy(&out.stdout);
	assert!(text.contains("record"), "{text}");
	assert!(text.contains("replay"), "{text}");
}

#[test]
fn record_requires_an_output_file() {
	let out = uitest().args(["record"]).output().expect("run uitest");
	assert_eq!(out.status.code(), Some(2));
}

#[test]
fn replay_reports_a_missing_file() {
	let out =
		uitest().args(["replay", "/definitely/missing-flow.json"]).output().expect("run uitest");
	assert_eq!(out.status.code(), Some(1));
}

#[test]
fn dry_run_validates_without_a_device() {
	let path = temp_flow(
		"valid",
		r#"{"version":1,"serial":"SER","device":"/dev/input/event3","duration_ms":500,"events":[{"at_ms":0,"type":3,"code":57,"value":1}]}"#,
	);
	let out = uitest().args(["replay", path.to_str().unwrap(), "--dry-run"]).output().expect("run");
	let _ = std::fs::remove_file(&path);
	assert_eq!(out.status.code(), Some(0));
	let text = String::from_utf8_lossy(&out.stdout);
	assert!(text.contains("1 events"), "{text}");
	assert!(text.contains("/dev/input/event3"), "{text}");
}

#[test]
fn dry_run_rejects_an_unsupported_version() {
	let path = temp_flow(
		"version",
		r#"{"version":9,"serial":"SER","device":"/dev/input/event3","duration_ms":0,"events":[]}"#,
	);
	let out = uitest().args(["replay", path.to_str().unwrap(), "--dry-run"]).output().expect("run");
	let _ = std::fs::remove_file(&path);
	assert_eq!(out.status.code(), Some(1));
	assert!(String::from_utf8_lossy(&out.stderr).contains("unsupported flow version"));
}

#[test]
fn dry_run_rejects_malformed_json() {
	let path = temp_flow("bad", "{not json");
	let out = uitest().args(["replay", path.to_str().unwrap(), "--dry-run"]).output().expect("run");
	let _ = std::fs::remove_file(&path);
	assert_eq!(out.status.code(), Some(1));
}
