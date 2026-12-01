//! Minimal Android binary XML reader for `AndroidManifest.xml`.
//!
//! The manifest inside an APK is compiled AXML: a string pool followed by
//! typed element/attribute chunks. Only the pieces an audit needs are kept.

use anyhow::{bail, Context, Result};
use serde::Serialize;

const RES_STRING_POOL: u16 = 0x0001;
const RES_XML_START_ELEMENT: u16 = 0x0102;
const RES_XML_END_ELEMENT: u16 = 0x0103;
const TYPE_STRING: u8 = 0x03;
const TYPE_INT_DEC: u8 = 0x10;
const TYPE_INT_HEX: u8 = 0x11;
const TYPE_INT_BOOLEAN: u8 = 0x12;
const TYPE_REFERENCE: u8 = 0x01;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Component {
	pub kind: String,
	pub name: String,
	pub exported: Option<bool>,
	pub permission: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Manifest {
	pub package: String,
	pub version_code: Option<u64>,
	pub version_name: Option<String>,
	pub min_sdk: Option<String>,
	pub target_sdk: Option<String>,
	pub label: Option<String>,
	pub debuggable: bool,
	pub permissions: Vec<String>,
	pub components: Vec<Component>,
	pub uses_features: Vec<String>,
}

struct Pool {
	strings: Vec<String>,
}

impl Pool {
	fn get(&self, index: u32) -> Option<&str> {
		if index == u32::MAX {
			return None;
		}
		self.strings.get(index as usize).map(String::as_str)
	}
}

#[derive(Debug, Clone)]
struct Attr {
	name: String,
	value: String,
}

/// Parse a compiled `AndroidManifest.xml` document.
pub fn parse(data: &[u8]) -> Result<Manifest> {
	if data.len() < 8 || u16_at(data, 0) != Some(0x0003) {
		bail!("not an Android binary XML document");
	}
	let mut pool = None;
	let mut manifest = Manifest {
		package: String::new(),
		version_code: None,
		version_name: None,
		min_sdk: None,
		target_sdk: None,
		label: None,
		debuggable: false,
		permissions: Vec::new(),
		components: Vec::new(),
		uses_features: Vec::new(),
	};
	let mut off = 8usize;
	while off + 8 <= data.len() {
		let kind = u16_at(data, off).context("truncated chunk header")?;
		let header = u16_at(data, off + 2).context("truncated chunk")? as usize;
		let size = u32_at(data, off + 4).context("truncated chunk")? as usize;
		if size < 8 || off + size > data.len() || header < 8 || header > size {
			bail!("invalid AXML chunk at offset {off}");
		}
		match kind {
			RES_STRING_POOL => pool = Some(parse_pool(data, off)?),
			RES_XML_START_ELEMENT => {
				let pool = pool.as_ref().context("element before string pool")?;
				apply_element(pool, data, off, header, &mut manifest)?;
			}
			RES_XML_END_ELEMENT => {}
			_ => {}
		}
		off += size;
	}
	if manifest.package.is_empty() {
		bail!("manifest has no package attribute");
	}
	Ok(manifest)
}

fn parse_pool(data: &[u8], base: usize) -> Result<Pool> {
	let header = u16_at(data, base + 2).context("string pool header")? as usize;
	let count = u32_at(data, base + 8).context("string pool count")? as usize;
	let flags = u32_at(data, base + 16).context("string pool flags")?;
	let strings_start = u32_at(data, base + 20).context("string pool start")? as usize;
	let mut strings = Vec::with_capacity(count);
	for i in 0..count {
		let offset = u32_at(data, base + header + i * 4)
			.with_context(|| format!("string offset {i}"))? as usize;
		let mut pos = base
			.checked_add(strings_start)
			.and_then(|start| start.checked_add(offset))
			.context("string offset overflow")?;
		strings.push(if flags & 0x100 != 0 {
			read_utf8(data, &mut pos)?
		} else {
			read_utf16(data, &mut pos)?
		});
	}
	Ok(Pool { strings })
}

fn read_utf8(data: &[u8], pos: &mut usize) -> Result<String> {
	let first = *data.get(*pos).context("truncated UTF-8 string length")?;
	*pos += 1;
	let len = if first & 0x80 != 0 {
		let second = *data.get(*pos).context("truncated UTF-8 string length")?;
		*pos += 1;
		(((first & 0x7f) as usize) << 8) | second as usize
	} else {
		first as usize
	};
	let end = pos.checked_add(len).context("UTF-8 string length overflow")?;
	let text = std::str::from_utf8(data.get(*pos..end).context("truncated UTF-8 string")?)
		.context("invalid UTF-8 string")?;
	*pos = end + 1; // NUL
	Ok(text.to_string())
}

fn read_utf16(data: &[u8], pos: &mut usize) -> Result<String> {
	let first = u16_at(data, *pos).context("truncated UTF-16 string length")?;
	*pos += 2;
	let len = if first & 0x8000 != 0 {
		let second = u16_at(data, *pos).context("truncated UTF-16 string length")?;
		*pos += 2;
		(((first & 0x7fff) as usize) << 16) | second as usize
	} else {
		first as usize
	};
	let mut units = Vec::with_capacity(len);
	for _ in 0..len {
		units.push(u16_at(data, *pos).context("truncated UTF-16 string")?);
		*pos += 2;
	}
	*pos += 2; // NUL
	String::from_utf16(&units).context("invalid UTF-16 string")
}

fn apply_element(
	pool: &Pool,
	data: &[u8],
	base: usize,
	header: usize,
	manifest: &mut Manifest,
) -> Result<()> {
	let ext = base + header;
	let name = pool.get(u32_at(data, ext + 4).context("element name")?).unwrap_or_default();
	let attr_start = u16_at(data, ext + 8).context("attribute start")? as usize;
	let attr_size = u16_at(data, ext + 10).context("attribute size")? as usize;
	let attr_count = u16_at(data, ext + 12).context("attribute count")? as usize;
	if attr_size < 20 {
		bail!("unsupported attribute size {attr_size}");
	}
	let mut attrs = Vec::with_capacity(attr_count);
	let first = ext + attr_start;
	for i in 0..attr_count {
		let pos = first + i * attr_size;
		let name = pool.get(u32_at(data, pos + 4).context("attribute name")?).unwrap_or_default();
		let raw = u32_at(data, pos + 8).context("attribute raw value")?;
		let value = if raw != u32::MAX {
			pool.get(raw).unwrap_or_default().to_string()
		} else {
			typed_value(pool, data, pos)?
		};
		attrs.push(Attr { name: name.to_string(), value });
	}
	let value = |name: &str| attrs.iter().find(|a| a.name == name).map(|a| a.value.clone());
	match name {
		"manifest" => {
			manifest.package = value("package").unwrap_or_default();
			manifest.version_code = value("versionCode").and_then(|v| v.parse().ok());
			manifest.version_name = value("versionName");
		}
		"uses-sdk" => {
			manifest.min_sdk = value("minSdkVersion");
			manifest.target_sdk = value("targetSdkVersion");
		}
		"uses-permission" | "uses-permission-sdk-23" => {
			if let Some(permission) = value("name") {
				manifest.permissions.push(permission);
			}
		}
		"uses-feature" => {
			if let Some(feature) = value("name") {
				manifest.uses_features.push(feature);
			}
		}
		"application" => {
			manifest.label = value("label");
			manifest.debuggable = value("debuggable").is_some_and(|v| v == "true");
		}
		kind @ ("activity" | "activity-alias" | "service" | "receiver" | "provider") => {
			let Some(name) = value("name") else {
				return Ok(());
			};
			manifest.components.push(Component {
				kind: kind.to_string(),
				name,
				exported: value("exported").map(|v| v == "true"),
				permission: value("permission"),
			});
		}
		_ => {}
	}
	Ok(())
}

fn typed_value(pool: &Pool, data: &[u8], pos: usize) -> Result<String> {
	let kind = *data.get(pos + 15).context("typed value type")?;
	let raw = u32_at(data, pos + 16).context("typed value data")?;
	Ok(match kind {
		TYPE_STRING => pool.get(raw).unwrap_or_default().to_string(),
		TYPE_INT_DEC | TYPE_INT_HEX => (raw as i32).to_string(),
		TYPE_INT_BOOLEAN => (raw != 0).to_string(),
		TYPE_REFERENCE => format!("@0x{raw:08x}"),
		_ => format!("0x{raw:08x}"),
	})
}

fn u16_at(data: &[u8], pos: usize) -> Option<u16> {
	data.get(pos..pos + 2).map(|b| u16::from_le_bytes([b[0], b[1]]))
}

fn u32_at(data: &[u8], pos: usize) -> Option<u32> {
	data.get(pos..pos + 4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
}
