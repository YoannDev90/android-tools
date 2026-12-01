use std::process::Command;

#[test]
fn json_output_matches_the_documented_shape_and_exit_code() {
	let xml = format!("{}/tests/fixtures/small_target.xml", env!("CARGO_MANIFEST_DIR"));
	let out = Command::new(env!("CARGO_BIN_EXE_layoutlint"))
		.args(["--xml", &xml, "--density", "440", "--json"])
		.output()
		.expect("run layoutlint");

	assert_eq!(out.status.code(), Some(1), "stderr: {}", String::from_utf8_lossy(&out.stderr));
	let v: serde_json::Value = serde_json::from_slice(&out.stdout).expect("JSON on stdout");
	for key in
		["nodes", "density", "min_touch", "findings", "errors", "warnings", "failed", "baselined"]
	{
		assert!(v.get(key).is_some(), "missing {key}: {v}");
	}
	assert_eq!(v["nodes"], 3);
	assert_eq!(v["density"], 440);
	assert_eq!(v["min_touch"], 48);
	assert_eq!(v["warnings"], 1);
	assert_eq!(v["errors"], 0);
	assert_eq!(v["failed"], true);
	assert_eq!(v["findings"][0]["rule"], "touch-size");
}

#[test]
fn baseline_write_then_read_suppresses_known_findings() {
	let xml = format!("{}/tests/fixtures/small_target.xml", env!("CARGO_MANIFEST_DIR"));
	let path = std::env::temp_dir().join(format!("layoutlint-baseline-{}.txt", std::process::id()));
	let write = Command::new(env!("CARGO_BIN_EXE_layoutlint"))
		.args(["--xml", &xml, "--density", "440", "--write-baseline", path.to_str().unwrap()])
		.output()
		.expect("run layoutlint");
	assert_eq!(write.status.code(), Some(0), "stderr: {}", String::from_utf8_lossy(&write.stderr));
	assert_eq!(std::fs::read_to_string(&path).unwrap().lines().count(), 1);

	let out = Command::new(env!("CARGO_BIN_EXE_layoutlint"))
		.args(["--xml", &xml, "--density", "440", "--json", "--baseline", path.to_str().unwrap()])
		.output()
		.expect("run layoutlint");
	let _ = std::fs::remove_file(&path);
	assert_eq!(out.status.code(), Some(0), "stderr: {}", String::from_utf8_lossy(&out.stderr));
	let v: serde_json::Value = serde_json::from_slice(&out.stdout).expect("JSON");
	assert_eq!(v["findings"].as_array().unwrap().len(), 0);
	assert_eq!(v["baselined"], 1);
	assert_eq!(v["failed"], false);
}
