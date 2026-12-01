//! `perf` — Android app performance over adb: sample live metrics or
//! benchmark cold/warm starts.

mod compare;
mod sample;
mod start;

use clap::{Parser, Subcommand};

#[derive(Parser, Debug)]
#[command(
	name = "perf",
	about = "App performance over adb — sample CPU/RAM/battery/FPS or benchmark cold/warm starts",
	version
)]
struct Cli {
	/// adb serial (auto-picked when exactly one device is connected).
	#[arg(short, long, global = true)]
	serial: Option<String>,

	#[command(subcommand)]
	cmd: Command,
}

#[derive(Subcommand, Debug)]
enum Command {
	/// Sample per-app CPU, RAM, battery drain and frame rate.
	Sample(sample::SampleArgs),
	/// Benchmark cold/warm app starts with `am start -W`.
	Start(start::StartArgs),
	/// Compare two JSON reports and fail on a regression.
	Compare(compare::CompareArgs),
}

fn main() {
	let cli = Cli::parse();
	let result = match cli.cmd {
		Command::Sample(args) => sample::run(&args, cli.serial.as_deref()).map(|()| false),
		Command::Start(args) => start::run(&args, cli.serial.as_deref()).map(|()| false),
		Command::Compare(args) => compare::run(&args),
	};
	match result {
		Ok(false) => {}
		Ok(true) => std::process::exit(1),
		Err(e) => {
			eprintln!("perf: {e:#}");
			std::process::exit(2);
		}
	}
}
