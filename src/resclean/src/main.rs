//! CLI: point at an Android project, get its dead `res/` resources — text
//! or JSON, and an exit code CI can gate on. The analysis itself is
//! `scan`.

mod scan;

use std::path::PathBuf;

use anyhow::{Context, Result};
use clap::Parser;
use regex::Regex;

use scan::{scan, Report};

#[derive(Parser, Debug)]
#[command(name = "resclean", about = "Dead res/ resource detector", version)]
struct Cli {
	/// Project (or module) root to scan.
	#[arg(default_value = ".")]
	path: PathBuf,

	/// Keep resources whose `kind/name` matches this regex (repeatable) —
	/// e.g. `--keep 'string/get'` for getIdentifier() lookups.
	#[arg(long)]
	keep: Vec<String>,

	/// Machine-readable report on stdout.
	#[arg(long)]
	json: bool,

	/// Report the dead resources but always exit 0.
	#[arg(long)]
	warn_only: bool,
}

fn main() {
	let cli = Cli::parse();
	match run(&cli) {
		// 0: nothing dead — 1: dead resources (the CI gate) — 2: error.
		Ok(code) => std::process::exit(code),
		Err(e) => {
			eprintln!("resclean: {e:#}");
			std::process::exit(2);
		}
	}
}

fn run(cli: &Cli) -> Result<i32> {
	let keep: Vec<Regex> = cli
		.keep
		.iter()
		.map(|p| Regex::new(p).with_context(|| format!("bad --keep pattern {p:?}")))
		.collect::<Result<_>>()?;

	let report = scan(&cli.path, &keep)?;
	if cli.json {
		print_json(&report, cli.warn_only)?;
	} else {
		print_text(&report);
	}
	Ok(i32::from(report.total() > 0 && !cli.warn_only))
}

fn print_text(report: &Report) {
	if report.total() == 0 {
		println!("clean — {} resources defined, all referenced", report.defs);
		return;
	}
	println!(
		"{} dead resource{} ({} defined, {} referenced)",
		report.total(),
		if report.total() == 1 { "" } else { "s" },
		report.defs,
		report.refs
	);
	for (kind, names) in &report.dead {
		println!("{kind}/ ({}):", names.len());
		for name in names {
			println!("  {kind}/{name}");
		}
	}
}

fn json_report(report: &Report, warn_only: bool) -> serde_json::Value {
	serde_json::json!({
		"dead": report.dead,
		"defined": report.defs,
		"referenced": report.refs,
		"total": report.total(),
		"failed": report.total() > 0 && !warn_only,
	})
}

fn print_json(report: &Report, warn_only: bool) -> Result<()> {
	println!("{}", serde_json::to_string_pretty(&json_report(report, warn_only))?);
	Ok(())
}

#[cfg(test)]
mod tests {
	use super::*;
	use std::collections::BTreeMap;

	fn report() -> Report {
		let mut dead = BTreeMap::new();
		dead.insert("drawable".to_string(), vec!["orphan".to_string()]);
		Report { dead, defs: 3, refs: 2 }
	}

	#[test]
	fn json_report_keeps_the_documented_shape() {
		let v = json_report(&report(), false);
		for key in ["dead", "defined", "referenced", "total", "failed"] {
			assert!(v.get(key).is_some(), "missing {key}: {v}");
		}
		assert_eq!(v["dead"]["drawable"][0], "orphan");
		assert_eq!(v["defined"], 3);
		assert_eq!(v["referenced"], 2);
		assert_eq!(v["total"], 1);
		assert_eq!(v["failed"], true);
	}

	#[test]
	fn warn_only_never_fails_the_gate() {
		assert_eq!(json_report(&report(), true)["failed"], false);
	}
}
