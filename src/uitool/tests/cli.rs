use std::process::Command;

fn uitool() -> Command {
	Command::new(env!("CARGO_BIN_EXE_uitool"))
}

#[test]
fn help_exits_zero() {
	let out = uitool().arg("--help").output().expect("run uitool");
	assert_eq!(out.status.code(), Some(0));
}

#[test]
fn dump_and_find_expose_json() {
	for sub in ["dump", "find"] {
		let out = uitool().args([sub, "--help"]).output().expect("run uitool");
		assert_eq!(out.status.code(), Some(0), "{sub}");
		assert!(String::from_utf8_lossy(&out.stdout).contains("--json"), "{sub}");
	}
}

#[test]
fn missing_subcommand_is_a_usage_error() {
	let out = uitool().output().expect("run uitool");
	assert_eq!(out.status.code(), Some(2));
}

#[test]
fn find_requires_a_query() {
	let out = uitool().arg("find").output().expect("run uitool");
	assert_eq!(out.status.code(), Some(2));
}

#[test]
fn tap_without_arguments_is_a_usage_error() {
	// `-s fake` skips device auto-selection; an empty tap arg list hits the
	// usage check before any adb call.
	let out = uitool().args(["-s", "fake", "tap"]).output().expect("run uitool");
	assert_eq!(out.status.code(), Some(1));
	assert!(String::from_utf8_lossy(&out.stderr).contains("usage: uitool tap"));
}
