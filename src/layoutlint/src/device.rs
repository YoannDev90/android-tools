//! Device access: the shared dump and density helpers.

use anyhow::Result;

use adbkit::Adb;

/// Dump the current UI via /sdcard — the route that works everywhere;
/// `uiautomator dump` to stdout truncates on some devices.
pub fn dump(dev: &Adb) -> Result<String> {
	adbkit::dump_hierarchy(dev, "/sdcard/layoutlint.xml")
}

/// Density the running UI is drawn at, in dpi.
pub fn device_density(dev: &Adb) -> Result<u32> {
	adbkit::device_density(dev)
}
