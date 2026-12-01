use std::process::Command;

fn perf() -> Command {
	Command::new(env!("CARGO_BIN_EXE_perf"))
}

#[test]
fn help_lists_all_performance_workflows() {
	let out = perf().arg("--help").output().expect("run perf --help");
	assert_eq!(out.status.code(), Some(0));
	let text = String::from_utf8_lossy(&out.stdout);
	assert!(text.contains("sample"), "missing sample: {text}");
	assert!(text.contains("start"), "missing start: {text}");
	assert!(text.contains("compare"), "missing compare: {text}");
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

fn temp_json(name: &str, body: &str) -> std::path::PathBuf {
	let path =
		std::env::temp_dir().join(format!("perf-compare-{}-{name}.json", std::process::id()));
	std::fs::write(&path, body).expect("write report");
	path
}

const START_1000: &str =
	"{\"stats\":{\"n\":5,\"min\":900,\"median\":1000,\"mean\":1000,\"max\":1100}}";

#[test]
fn compare_fails_on_a_regression() {
	let base = temp_json("base", START_1000);
	let cur = temp_json(
		"cur",
		"{\"stats\":{\"n\":5,\"min\":900,\"median\":1100,\"mean\":1100,\"max\":1200}}",
	);
	let out = perf()
		.args(["compare", base.to_str().unwrap(), cur.to_str().unwrap(), "--json"])
		.output()
		.expect("run perf compare");
	let _ = std::fs::remove_file(&base);
	let _ = std::fs::remove_file(&cur);
	assert_eq!(out.status.code(), Some(1));
	let v: serde_json::Value = serde_json::from_slice(&out.stdout).expect("JSON");
	assert_eq!(v["kind"], "start");
	assert_eq!(v["regressed"], true);
	assert_eq!(v["rows"][0]["delta_pct"], 10.0);
}

#[test]
fn compare_passes_under_the_threshold() {
	let base = temp_json("base2", START_1000);
	let cur = temp_json(
		"cur2",
		"{\"stats\":{\"n\":5,\"min\":900,\"median\":1050,\"mean\":1050,\"max\":1200}}",
	);
	let out = perf()
		.args([
			"compare",
			base.to_str().unwrap(),
			cur.to_str().unwrap(),
			"--max-regression-pct",
			"10",
		])
		.output()
		.expect("run perf compare");
	let _ = std::fs::remove_file(&base);
	let _ = std::fs::remove_file(&cur);
	assert_eq!(out.status.code(), Some(0));
}

#[test]
fn compare_reports_unrecognized_reports() {
	let base = temp_json("bad1", "{\"hello\":1}");
	let cur = temp_json("bad2", "{\"hello\":2}");
	let out = perf()
		.args(["compare", base.to_str().unwrap(), cur.to_str().unwrap()])
		.output()
		.expect("run perf compare");
	let _ = std::fs::remove_file(&base);
	let _ = std::fs::remove_file(&cur);
	assert_eq!(out.status.code(), Some(2));
	assert!(String::from_utf8_lossy(&out.stderr).contains("neither"));
}
