use std::process::Command;

fn trace() -> Command {
	Command::new(env!("CARGO_BIN_EXE_trace"))
}

#[test]
fn help_exits_zero() {
	let out = trace().arg("--help").output().expect("run trace");
	assert_eq!(out.status.code(), Some(0));
	assert!(String::from_utf8_lossy(&out.stdout).contains("atrace"));
}

#[test]
fn list_prints_categories_without_a_device() {
	let out = trace().arg("--list").output().expect("run trace");
	assert_eq!(out.status.code(), Some(0));
	let text = String::from_utf8_lossy(&out.stdout);
	assert!(text.contains("sched"));
	assert!(text.contains("gfx"));
}

#[test]
fn dry_run_prints_commands_without_a_device() {
	let out = trace()
		.args(["--dry-run", "--duration", "3", "--category", "sched,gfx", "--out", "x.txt"])
		.output()
		.expect("run trace");
	assert_eq!(out.status.code(), Some(0), "stderr: {}", String::from_utf8_lossy(&out.stderr));
	let text = String::from_utf8_lossy(&out.stdout);
	assert!(text.contains("atrace --async_start"));
	assert!(text.contains("gfx sched"), "{text}");
	assert!(text.contains("sleep 3"));
	assert!(text.contains("exec-out cat"));
}

#[test]
fn unknown_category_is_a_usage_error() {
	let out = trace().args(["--dry-run", "--category", "nope"]).output().expect("run trace");
	assert_eq!(out.status.code(), Some(2));
}

#[test]
fn zero_duration_is_rejected() {
	let out = trace().args(["--dry-run", "--duration", "0"]).output().expect("run trace");
	assert_eq!(out.status.code(), Some(2));
}
