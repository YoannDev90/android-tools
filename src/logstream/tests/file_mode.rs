use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;

fn fixture(name: &str, body: &str) -> PathBuf {
	let dir = std::env::temp_dir().join(format!("logstream-file-{}-{name}", std::process::id()));
	let _ = std::fs::remove_dir_all(&dir);
	std::fs::create_dir_all(&dir).expect("create fixture dir");
	let path = dir.join("run.log");
	let mut file = std::fs::File::create(&path).expect("create fixture");
	file.write_all(body.as_bytes()).expect("write fixture");
	path
}

fn run(path: &Path, extra: &[&str]) -> std::process::Output {
	let mut cmd = Command::new(env!("CARGO_BIN_EXE_logstream"));
	cmd.args(["--file", path.to_str().expect("utf8 path"), "--plain"]);
	cmd.args(extra);
	cmd.output().expect("run logstream")
}

#[test]
fn file_mode_prints_records_and_exits_zero() {
	let path = fixture("clean", "03-10 14:22:33.456  1234  5678 I Demo: hello\n");
	let out = run(&path, &[]);

	assert_eq!(out.status.code(), Some(0), "stderr: {}", String::from_utf8_lossy(&out.stderr));
	assert!(String::from_utf8_lossy(&out.stdout).contains("hello"));
}

#[test]
fn fail_on_crash_exits_one_after_the_crash_record() {
	let path = fixture(
		"crash",
		"03-10 14:22:33.456  1234  5678 E AndroidRuntime: FATAL EXCEPTION: main\n\
         \tat com.example.Main.onCreate(Main.kt:42)\n",
	);
	let out = run(&path, &["--fail-on-crash"]);

	assert_eq!(out.status.code(), Some(1), "stderr: {}", String::from_utf8_lossy(&out.stderr));
	let stdout = String::from_utf8_lossy(&out.stdout);
	assert!(stdout.contains("FATAL EXCEPTION"), "{stdout}");
	assert!(stdout.contains("Main.kt:42"), "{stdout}");
	assert!(String::from_utf8_lossy(&out.stderr).contains("fatal crash detected"));
}

#[test]
fn file_mode_json_keeps_the_parsed_level_and_timestamp() {
	let path = fixture("json", "03-10 14:22:33.456  1234  5678 E AndroidRuntime: boom\n");
	let out = run(&path, &["--json"]);

	assert_eq!(out.status.code(), Some(0), "stderr: {}", String::from_utf8_lossy(&out.stderr));
	let stdout = String::from_utf8_lossy(&out.stdout);
	let line = stdout.lines().next().expect("one JSON line");
	let v: serde_json::Value = serde_json::from_str(line).expect("JSON line");
	for key in ["ts", "ts_ms", "time", "pid", "tid", "level", "tag", "msg"] {
		assert!(v.get(key).is_some(), "missing {key}: {stdout}");
	}
	assert_eq!(v["level"], "error");
	assert_eq!(v["tag"], "AndroidRuntime");
	assert_eq!(v["msg"], "boom");
}
