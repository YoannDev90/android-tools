//! Read `AndroidManifest.xml` and entry sizes out of an APK (a ZIP file).
//!
//! A tiny central-directory reader keeps the crate dependency-free apart from
//! flate2: no Android SDK, no `aapt`, no device.

use std::io::Read;
use std::path::Path;

use anyhow::{bail, Context, Result};
use flate2::read::DeflateDecoder;

use crate::axml::{self, Manifest};

pub struct Entry {
	pub name: String,
	pub uncompressed_size: u64,
}

pub struct Apk {
	pub manifest: Manifest,
	pub file_size: u64,
	pub entries: Vec<Entry>,
}

pub fn read_apk(path: &Path) -> Result<Apk> {
	let data = std::fs::read(path).with_context(|| format!("read {}", path.display()))?;
	let file_size = data.len() as u64;
	let (manifest_bytes, entries) = read_zip(&data)?;
	let manifest = axml::parse(&manifest_bytes).context("parse AndroidManifest.xml")?;
	Ok(Apk { manifest, file_size, entries })
}

fn read_zip(data: &[u8]) -> Result<(Vec<u8>, Vec<Entry>)> {
	let eocd = find_eocd(data).context("not a ZIP/APK file (no end-of-central-directory)")?;
	let count = u16_at(data, eocd + 10).context("ZIP entry count")? as usize;
	let central = u32_at(data, eocd + 16).context("ZIP central offset")? as usize;
	if count == 0xffff || central == 0xffff_ffff {
		bail!("ZIP64 APKs are not supported");
	}
	let mut pos = central;
	let mut manifest = None;
	let mut entries = Vec::with_capacity(count);
	for i in 0..count {
		if u32_at(data, pos) != Some(0x0201_4b50) {
			bail!("bad central directory entry {i}");
		}
		let method = u16_at(data, pos + 10).context("ZIP method")?;
		let compressed = u32_at(data, pos + 20).context("ZIP compressed size")? as usize;
		let uncompressed = u32_at(data, pos + 24).context("ZIP uncompressed size")? as u64;
		let name_len = u16_at(data, pos + 28).context("ZIP name length")? as usize;
		let extra_len = u16_at(data, pos + 30).context("ZIP extra length")? as usize;
		let comment_len = u16_at(data, pos + 32).context("ZIP comment length")? as usize;
		let local = u32_at(data, pos + 42).context("ZIP local offset")? as usize;
		let name = String::from_utf8_lossy(
			data.get(pos + 46..pos + 46 + name_len).context("ZIP entry name")?,
		)
		.into_owned();
		entries.push(Entry { name: name.clone(), uncompressed_size: uncompressed });
		if name == "AndroidManifest.xml" {
			manifest = Some(extract(data, local, method, compressed)?);
		}
		pos += 46 + name_len + extra_len + comment_len;
	}
	let manifest = manifest.context("APK has no AndroidManifest.xml")?;
	Ok((manifest, entries))
}

fn extract(data: &[u8], local: usize, method: u16, compressed: usize) -> Result<Vec<u8>> {
	if u32_at(data, local) != Some(0x0403_4b50) {
		bail!("bad local file header");
	}
	let name_len = u16_at(data, local + 26).context("local name length")? as usize;
	let extra_len = u16_at(data, local + 28).context("local extra length")? as usize;
	let start = local + 30 + name_len + extra_len;
	let raw = data.get(start..start + compressed).context("truncated ZIP entry")?;
	match method {
		0 => Ok(raw.to_vec()),
		8 => {
			let mut out = Vec::new();
			DeflateDecoder::new(raw).read_to_end(&mut out).context("inflate ZIP entry")?;
			Ok(out)
		}
		other => bail!("unsupported ZIP compression method {other}"),
	}
}

fn find_eocd(data: &[u8]) -> Option<usize> {
	let stop = data.len().saturating_sub(22 + 0xffff);
	(stop..=data.len().saturating_sub(22))
		.rev()
		.find(|&pos| data.get(pos..pos + 4) == Some(&[0x50, 0x4b, 0x05, 0x06]))
}

fn u16_at(data: &[u8], pos: usize) -> Option<u16> {
	data.get(pos..pos + 2).map(|b| u16::from_le_bytes([b[0], b[1]]))
}

fn u32_at(data: &[u8], pos: usize) -> Option<u32> {
	data.get(pos..pos + 4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
}
