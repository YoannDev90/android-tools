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
