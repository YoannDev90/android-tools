//! Device-side actions built on `adbkit`'s generic plumbing.
//!
//! `adbkit` owns serial picking, shell/exec-out wrappers and launcher
//! resolution; the functions here are the uitool-specific verbs
//! (wake, press, screencap).

use anyhow::Result;

use adbkit::Adb;

/// Press at (x, y): quick `input tap` when `duration` is 0, hold `duration` ms
/// otherwise (`input swipe` with identical endpoints is the canonical hold).
pub fn press(dev: &Adb, x: i32, y: i32, duration: u64) -> Result<()> {
	if duration == 0 {
		dev.shell(&["input", "tap", &x.to_string(), &y.to_string()])?;
	} else {
		dev.shell(&[
			"input",
			"swipe",
			&x.to_string(),
			&y.to_string(),
			&x.to_string(),
			&y.to_string(),
			&duration.to_string(),
		])?;
	}
	Ok(())
}

/// Argument for `adb shell input text`: whitespace becomes `%s` (the Input
/// command's spelling for a space) and the whole string is single-quoted, so
/// `;`, `$()` and backticks stay literal text on the device shell.
pub fn input_text_arg(text: &str) -> String {
	let mut out = String::with_capacity(text.len() + 2);
	out.push('\'');
	for c in text.chars() {
		match c {
			'\'' => out.push_str("'\\''"),
			c if c.is_whitespace() => out.push_str("%s"),
			c => out.push(c),
		}
	}
	out.push('\'');
	out
}

/// Wake screen, dismiss keyguard, collapse status bar / notifications.
pub fn wake(dev: &Adb) -> Result<()> {
	dev.shell_quiet(&["input", "keyevent", "KEYCODE_WAKEUP"]);
	dev.shell_quiet(&["wm", "dismiss-keyguard"]);
	dev.shell_quiet(&["cmd", "statusbar", "collapse"]);
	Ok(())
}

pub fn screencap(dev: &Adb) -> Result<Vec<u8>> {
	dev.exec_out(&["screencap", "-p"])
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn input_text_is_quoted_and_spaces_become_percent_s() {
		assert_eq!(input_text_arg("hello world"), "'hello%sworld'");
		assert_eq!(input_text_arg("it's; reboot"), "'it'\\''s;%sreboot'");
	}
}
