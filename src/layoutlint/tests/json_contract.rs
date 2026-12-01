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
	for key in ["nodes", "density", "min_touch", "findings", "errors", "warnings", "failed"] {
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
