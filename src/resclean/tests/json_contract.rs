use std::process::Command;

#[test]
fn json_output_matches_the_documented_shape_and_exit_code() {
	let dir = format!("{}/tests/fixtures/tiny", env!("CARGO_MANIFEST_DIR"));
	let out = Command::new(env!("CARGO_BIN_EXE_resclean"))
		.args(["--json", &dir])
		.output()
		.expect("run resclean");

	assert_eq!(out.status.code(), Some(1), "stderr: {}", String::from_utf8_lossy(&out.stderr));
	let v: serde_json::Value = serde_json::from_slice(&out.stdout).expect("JSON on stdout");
	for key in ["dead", "defined", "referenced", "total", "failed"] {
		assert!(v.get(key).is_some(), "missing {key}: {v}");
	}
	assert_eq!(v["total"], 3);
	assert_eq!(v["failed"], true);
	assert!(v["dead"]["drawable"].as_array().is_some());
}

#[test]
fn baseline_write_then_read_suppresses_known_dead_resources() {
	let dir = format!("{}/tests/fixtures/tiny", env!("CARGO_MANIFEST_DIR"));
	let path = std::env::temp_dir().join(format!("resclean-baseline-{}.txt", std::process::id()));
	let write = Command::new(env!("CARGO_BIN_EXE_resclean"))
		.args(["--write-baseline", path.to_str().unwrap(), &dir])
		.output()
		.expect("run resclean");
	assert_eq!(write.status.code(), Some(0), "stderr: {}", String::from_utf8_lossy(&write.stderr));
	let body = std::fs::read_to_string(&path).expect("baseline file");
	assert_eq!(body.lines().count(), 3, "{body}");

	let out = Command::new(env!("CARGO_BIN_EXE_resclean"))
		.args(["--json", "--baseline", path.to_str().unwrap(), &dir])
		.output()
		.expect("run resclean");
	let _ = std::fs::remove_file(&path);
	assert_eq!(out.status.code(), Some(0), "stderr: {}", String::from_utf8_lossy(&out.stderr));
	let v: serde_json::Value = serde_json::from_slice(&out.stdout).expect("JSON");
	assert_eq!(v["total"], 0);
	assert_eq!(v["baselined"], 3);
	assert_eq!(v["failed"], false);
}

#[test]
fn baseline_text_reports_no_new_dead_resources() {
	let dir = format!("{}/tests/fixtures/tiny", env!("CARGO_MANIFEST_DIR"));
	let path =
		std::env::temp_dir().join(format!("resclean-baseline-text-{}.txt", std::process::id()));
	let write = Command::new(env!("CARGO_BIN_EXE_resclean"))
		.args(["--write-baseline", path.to_str().unwrap(), &dir])
		.output()
		.expect("run resclean");
	assert_eq!(write.status.code(), Some(0));
	let out = Command::new(env!("CARGO_BIN_EXE_resclean"))
		.args(["--baseline", path.to_str().unwrap(), &dir])
		.output()
		.expect("run resclean");
	let _ = std::fs::remove_file(&path);
	assert_eq!(out.status.code(), Some(0));
	assert!(String::from_utf8_lossy(&out.stdout).contains("no new dead resources (3 baselined)"));
}
