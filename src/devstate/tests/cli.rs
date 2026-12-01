use std::process::Command;

fn devstate() -> Command {
	Command::new(env!("CARGO_BIN_EXE_devstate"))
}

#[test]
fn help_exits_zero_and_lists_json_and_all() {
	let out = devstate().arg("--help").output().expect("run devstate");
	assert_eq!(out.status.code(), Some(0));
	let text = String::from_utf8_lossy(&out.stdout);
	assert!(text.contains("--json"), "{text}");
	assert!(text.contains("--all"), "{text}");
}

#[test]
fn all_conflicts_with_explicit_serials() {
	let out = devstate().args(["--all", "-s", "fake"]).output().expect("run devstate");
	assert_eq!(out.status.code(), Some(2));
}

#[test]
fn missing_device_is_a_runtime_error() {
	let out = devstate()
		.args(["-s", "definitely-not-a-device", "--json"])
		.output()
		.expect("run devstate");
	assert_eq!(out.status.code(), Some(1));
}
