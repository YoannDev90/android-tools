//! `perf compare` — regression gate over two JSON reports.
//!
//! `perf start --json` reports one `stats` object; `perf sample --json`
//! reports one `summary` row per app. Both shapes are accepted. A higher
//! `avg_fps` is an improvement; every other metric is lower-is-better.

use std::path::{Path, PathBuf};

use anyhow::{bail, Context, Result};
use clap::{Args, ValueEnum};
use serde::Serialize;
use serde_json::Value;

#[derive(Args, Debug)]
pub struct CompareArgs {
	/// Baseline report produced by `perf ... --json`.
	#[arg(value_name = "BASELINE")]
	pub baseline: PathBuf,
	/// Current report produced by `perf ... --json`.
	#[arg(value_name = "CURRENT")]
	pub current: PathBuf,
	/// Start metric to compare (`perf start` reports only).
	#[arg(long, value_enum, default_value_t = Metric::Mean)]
	pub metric: Metric,
	/// Allowed regression in percent before the gate fails.
	#[arg(long, default_value_t = 5.0)]
	pub max_regression_pct: f64,
	/// Machine-readable report on stdout.
	#[arg(long)]
	pub json: bool,
}

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum Metric {
	Min,
	Median,
	Mean,
	Max,
}

impl Metric {
	fn as_str(self) -> &'static str {
		match self {
			Metric::Min => "min",
			Metric::Median => "median",
			Metric::Mean => "mean",
			Metric::Max => "max",
		}
	}
}

#[derive(Debug, Serialize, PartialEq)]
pub struct Row {
	#[serde(skip_serializing_if = "Option::is_none")]
	pub app: Option<String>,
	pub metric: String,
	pub baseline: f64,
	pub current: f64,
	pub delta_pct: Option<f64>,
	pub regressed: bool,
}

#[derive(Debug, Serialize)]
struct Report {
	kind: &'static str,
	max_regression_pct: f64,
	regressed: bool,
	rows: Vec<Row>,
}

pub fn run(args: &CompareArgs) -> Result<bool> {
	if !args.max_regression_pct.is_finite() || args.max_regression_pct < 0.0 {
		bail!("--max-regression-pct must be zero or greater");
	}
	let baseline = read_json(&args.baseline)?;
	let current = read_json(&args.current)?;
	let report = if baseline.get("stats").is_some() && current.get("stats").is_some() {
		compare_start(&baseline, &current, args.metric, args.max_regression_pct)?
	} else if baseline.get("summary").is_some() && current.get("summary").is_some() {
		compare_samples(&baseline, &current, args.max_regression_pct)?
	} else {
		bail!("reports are neither `perf start` stats nor `perf sample` summaries");
	};

	if args.json {
		println!("{}", serde_json::to_string_pretty(&report)?);
	} else {
		print_human(&report);
	}
	Ok(report.regressed)
}

fn read_json(path: &Path) -> Result<Value> {
	let text =
		std::fs::read_to_string(path).with_context(|| format!("read report {}", path.display()))?;
	serde_json::from_str(&text).with_context(|| format!("parse report {}", path.display()))
}

fn compare_start(baseline: &Value, current: &Value, metric: Metric, limit: f64) -> Result<Report> {
	let base =
		number(baseline, &["stats", metric.as_str()])?.context("baseline has no stats value")?;
	let cur =
		number(current, &["stats", metric.as_str()])?.context("current has no stats value")?;
	let delta = delta_pct(base, cur);
	let regressed = delta.map_or(cur > base, |d| d > limit);
	let row = Row {
		app: None,
		metric: metric.as_str().to_string(),
		baseline: base,
		current: cur,
		delta_pct: delta,
		regressed,
	};
	Ok(Report { kind: "start", max_regression_pct: limit, regressed, rows: vec![row] })
}

fn compare_samples(baseline: &Value, current: &Value, limit: f64) -> Result<Report> {
	let mut rows = Vec::new();
	let base_summary = baseline["summary"].as_array().context("summary must be an array")?;
	let cur_summary = current["summary"].as_array().context("summary must be an array")?;
	for cur in cur_summary {
		let Some(app) = cur.get("app").and_then(Value::as_str) else {
			continue;
		};
		let Some(base) =
			base_summary.iter().find(|row| row.get("app").and_then(Value::as_str) == Some(app))
		else {
			continue;
		};
		for metric in ["avg_cpu_pct", "max_pss_kb", "mah_drained", "avg_fps", "jank_pct"] {
			let (Some(base_value), Some(cur_value)) =
				(base.get(metric).and_then(Value::as_f64), cur.get(metric).and_then(Value::as_f64))
			else {
				continue;
			};
			let delta = delta_pct(base_value, cur_value);
			let higher_is_better = metric == "avg_fps";
			let regressed = if higher_is_better {
				delta.map_or(cur_value < base_value, |d| d < -limit)
			} else {
				delta.map_or(cur_value > base_value, |d| d > limit)
			};
			rows.push(Row {
				app: Some(app.to_string()),
				metric: metric.to_string(),
				baseline: base_value,
				current: cur_value,
				delta_pct: delta,
				regressed,
			});
		}
	}
	if rows.is_empty() {
		bail!("no comparable sample summaries (app names must match)");
	}
	Ok(Report {
		kind: "sample",
		max_regression_pct: limit,
		regressed: rows.iter().any(|row| row.regressed),
		rows,
	})
}

fn number(value: &Value, path: &[&str]) -> Result<Option<f64>> {
	let mut cursor = value;
	for key in path {
		cursor = cursor.get(key).with_context(|| format!("missing {}", path.join(".")))?;
	}
	Ok(cursor.as_f64())
}

fn delta_pct(base: f64, current: f64) -> Option<f64> {
	(base != 0.0).then(|| (current - base) * 100.0 / base)
}

fn print_human(report: &Report) {
	for row in &report.rows {
		let delta = row.delta_pct.map(|d| format!("{d:+.1}%")).unwrap_or_else(|| "n/a".into());
		let label = row.app.as_deref().unwrap_or("start");
		let verdict = if row.regressed { "REGRESSED" } else { "ok" };
		println!(
			"{label:<32} {:<14} {:.3} -> {:.3}  {delta:>8}  {verdict}",
			row.metric, row.baseline, row.current
		);
	}
	if report.regressed {
		println!("regression over {}% threshold", report.max_regression_pct);
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	fn start(mean: f64) -> Value {
		serde_json::json!({"stats": {"n": 5, "min": 100, "median": mean, "mean": mean, "max": 200}})
	}

	fn samples(rows: Value) -> Value {
		serde_json::json!({"summary": rows})
	}

	#[test]
	fn start_regression_uses_the_selected_metric() {
		let report = compare_start(&start(1000.0), &start(1100.0), Metric::Mean, 5.0).unwrap();
		assert!(report.regressed);
		assert_eq!(report.rows[0].delta_pct, Some(10.0));
	}

	#[test]
	fn start_improvement_is_not_a_regression() {
		let report = compare_start(&start(1000.0), &start(900.0), Metric::Mean, 5.0).unwrap();
		assert!(!report.regressed);
		assert_eq!(report.rows[0].delta_pct, Some(-10.0));
	}

	#[test]
	fn sample_metrics_respect_direction() {
		let base = samples(serde_json::json!([
			{"app": "com.foo", "avg_cpu_pct": 10.0, "avg_fps": 60.0}
		]));
		let cur = samples(serde_json::json!([
			{"app": "com.foo", "avg_cpu_pct": 10.5, "avg_fps": 61.0}
		]));
		let report = compare_samples(&base, &cur, 5.0).unwrap();
		assert_eq!(report.rows.len(), 2);
		assert!(report.rows.iter().all(|r| !r.regressed));
	}

	#[test]
	fn sample_fps_drop_is_a_regression() {
		let base = samples(serde_json::json!([{"app": "com.foo", "avg_fps": 60.0}]));
		let cur = samples(serde_json::json!([{"app": "com.foo", "avg_fps": 50.0}]));
		let report = compare_samples(&base, &cur, 5.0).unwrap();
		assert!(report.regressed);
		assert!((report.rows[0].delta_pct.unwrap() + 16.666666666666668).abs() < 1e-9);
	}

	#[test]
	fn zero_baseline_has_no_percentage() {
		assert_eq!(delta_pct(0.0, 5.0), None);
		let report = compare_start(&start(0.0), &start(10.0), Metric::Mean, 5.0).unwrap();
		assert!(report.regressed);
		assert_eq!(report.rows[0].delta_pct, None);
	}
}
