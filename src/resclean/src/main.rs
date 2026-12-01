//! CLI: point at an Android project, get its dead `res/` resources — text
//! or JSON, and an exit code CI can gate on. The analysis itself is
//! `scan`.

mod scan;

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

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

	/// Treat these known dead resources as accepted (one `kind/name` per
	/// line, blank lines and `#` comments allowed).
	#[arg(long, value_name = "FILE", conflicts_with = "write_baseline")]
	baseline: Option<PathBuf>,

	/// Write the current dead resources to FILE and exit 0.
	#[arg(long, value_name = "FILE")]
	write_baseline: Option<PathBuf>,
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

	let mut report = scan(&cli.path, &keep)?;
	if let Some(path) = &cli.write_baseline {
		write_baseline(&report, path)?;
		println!("wrote {} baseline entries to {}", report.total(), path.display());
		return Ok(0);
	}
	let baselined = match &cli.baseline {
		Some(path) => apply_baseline(&mut report, path)?,
		None => 0,
	};
	if cli.json {
		print_json(&report, cli.warn_only, baselined)?;
	} else {
		print_text(&report, baselined);
	}
	Ok(i32::from(report.total() > 0 && !cli.warn_only))
}

fn baseline_key(kind: &str, name: &str) -> String {
	format!("{kind}/{name}")
}

fn write_baseline(report: &Report, path: &Path) -> Result<()> {
	let mut lines = Vec::new();
	for (kind, names) in &report.dead {
		for name in names {
			lines.push(baseline_key(kind, name));
		}
	}
	lines.sort();
	let body = if lines.is_empty() { String::new() } else { format!("{}\n", lines.join("\n")) };
	std::fs::write(path, body).with_context(|| format!("write {}", path.display()))
}

fn apply_baseline(report: &mut Report, path: &Path) -> Result<usize> {
	let text = std::fs::read_to_string(path)
		.with_context(|| format!("read baseline {}", path.display()))?;
	let accepted: BTreeSet<&str> = text
		.lines()
		.map(str::trim)
		.filter(|line| !line.is_empty() && !line.starts_with('#'))
		.collect();
	let mut suppressed = 0;
	report.dead.retain(|kind, names| {
		let before = names.len();
		names.retain(|name| !accepted.contains(baseline_key(kind, name).as_str()));
		suppressed += before - names.len();
		!names.is_empty()
	});
	Ok(suppressed)
}

fn print_text(report: &Report, baselined: usize) {
	if report.total() == 0 {
		if baselined > 0 {
			println!(
				"clean — {} new dead resource{} ({} baselined)",
				report.defs,
				if baselined == 1 { "" } else { "s" },
				baselined
			);
		} else {
			println!("clean — {} resources defined, all referenced", report.defs);
		}
		return;
	}
	println!(
		"{} new dead resource{} ({} defined, {} referenced, {} baselined)",
		report.total(),
		if report.total() == 1 { "" } else { "s" },
		report.defs,
		report.refs,
		baselined
	);
	for (kind, names) in &report.dead {
		println!("{kind}/ ({}):", names.len());
		for name in names {
			println!("  {kind}/{name}");
		}
	}
}

fn json_report(report: &Report, warn_only: bool, baselined: usize) -> serde_json::Value {
	serde_json::json!({
		"dead": report.dead,
		"defined": report.defs,
		"referenced": report.refs,
		"total": report.total(),
		"baselined": baselined,
		"failed": report.total() > 0 && !warn_only,
	})
}

fn print_json(report: &Report, warn_only: bool, baselined: usize) -> Result<()> {
	println!("{}", serde_json::to_string_pretty(&json_report(report, warn_only, baselined))?);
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
		let v = json_report(&report(), false, 0);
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
		assert_eq!(json_report(&report(), true, 0)["failed"], false);
	}
}
