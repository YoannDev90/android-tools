use std::process::Command;

fn netprof() -> Command {
	Command::new(env!("CARGO_BIN_EXE_netprof"))
}

#[test]
fn help_exits_zero() {
	let out = netprof().arg("--help").output().expect("run netprof");
	assert_eq!(out.status.code(), Some(0));
	assert!(String::from_utf8_lossy(&out.stdout).contains("interface"));
}

#[test]
fn dry_run_prints_the_read_without_a_device() {
	let out = netprof().args(["--dry-run", "--interface", "wlan0"]).output().expect("run netprof");
	assert_eq!(out.status.code(), Some(0), "stderr: {}", String::from_utf8_lossy(&out.stderr));
	let text = String::from_utf8_lossy(&out.stdout);
	assert!(text.contains("cat /proc/net/dev"), "{text}");
	assert!(text.contains("wlan0"), "{text}");
}

#[test]
fn rejects_shell_syntax_in_interface_names() {
	let out = netprof()
		.args(["--dry-run", "--interface", "wlan0; rm -rf /"])
		.output()
		.expect("run netprof");
	assert_eq!(out.status.code(), Some(2));
	assert!(String::from_utf8_lossy(&out.stderr).contains("invalid interface"));
}

#[test]
fn zero_duration_and_interval_are_rejected() {
	assert_eq!(
		netprof().args(["--dry-run", "--duration", "0"]).output().unwrap().status.code(),
		Some(2)
	);
	assert_eq!(
		netprof().args(["--dry-run", "--interval-ms", "0"]).output().unwrap().status.code(),
		Some(2)
	);
}
