use std::process::Command;

fn perf() -> Command {
	Command::new(env!("CARGO_BIN_EXE_perf"))
}

#[test]
fn help_lists_both_performance_workflows() {
	let out = perf().arg("--help").output().expect("run perf --help");
	assert_eq!(out.status.code(), Some(0));
	let text = String::from_utf8_lossy(&out.stdout);
	assert!(text.contains("sample"), "missing sample: {text}");
	assert!(text.contains("start"), "missing start: {text}");
}

#[test]
fn sample_requires_a_package() {
	let out = perf().arg("sample").output().expect("run perf sample");
	assert_eq!(out.status.code(), Some(2));
}

#[test]
fn sample_rejects_an_invalid_package_before_using_adb() {
	let out =
		perf().args(["sample", "-p", "com.example.app;id"]).output().expect("run perf sample");
	assert_eq!(out.status.code(), Some(2));
}

#[test]
fn start_rejects_an_invalid_package_before_using_adb() {
	let out = perf().args(["start", "-p", "com.example.app;id"]).output().expect("run perf start");
	assert_eq!(out.status.code(), Some(2));
}
