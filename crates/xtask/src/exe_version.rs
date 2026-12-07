//! `cargo xtask exe-version`: writes this build into alogs-app.exe's file details (Properties > Details), after the
//! program is built and before the installer is made (crates/alogs-app/tauri.conf.json, beforeBundleCommand): Product
//! version "0.1.37 B14 (RC21)" for a beta, plain "0.1.37" for a release, and File version 0.1.37.21 (the last number
//! is the RC, which counts every build). The program is the workspace's target/release/alogs-app.exe.
//!
//! app/set-exe-version.mjs did this with the npm package rcedit (a C++ program) until Dec 2026. This writes the
//! same version resource itself, laid out the way rcedit lays it out, through the same Windows calls
//! (BeginUpdateResource, UpdateResource, EndUpdateResource).

use std::path::Path;

use serde_json::Value;

use crate::paths::Paths;
use crate::Result;

/// A program's version resource (VS_VERSIONINFO), as far as the file details go.
#[derive(Debug, Clone, PartialEq)]
pub struct VersionInfo {
    /// VS_FIXEDFILEINFO, 52 bytes: the numbers (file version at 8..16, product version at 16..24)
    pub fixed: Vec<u8>,
    /// the texts, a table a language
    pub tables: Vec<Table>,
    /// the languages the resource says it has: (language, code page)
    pub translations: Vec<(u16, u16)>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Table {
    pub language: u16,
    pub code_page: u16,
    /// name and text, in the file's order ("ProductVersion", "0.1.37")
    pub strings: Vec<(String, String)>,
}

/// Up to the next 4-byte boundary (the resource's parts each start on one).
fn round(at: usize) -> usize {
    (at + 3) & !3
}

/// One part of the resource: its header, its name, and where its value and its end are.
struct Part<'a> {
    bytes: &'a [u8],
    end: usize,
    value_length: usize,
    key: String,
    /// where the value starts (after the name, on a 4-byte boundary)
    value: usize,
}

fn word(bytes: &[u8], at: usize) -> Result<usize> {
    bytes.get(at..at + 2).map(|b| usize::from(u16::from_le_bytes([b[0], b[1]]))).ok_or_else(|| "the version resource ends in the middle of a part".to_string())
}

/// Text up to its 0, from `at`, no further than `end`; the text and where its 0 ends.
fn text(bytes: &[u8], at: usize, end: usize) -> (String, usize) {
    let units: Vec<u16> = bytes[at.min(end)..end].chunks_exact(2).map(|b| u16::from_le_bytes([b[0], b[1]])).take_while(|&unit| unit != 0).collect();
    (String::from_utf16_lossy(&units), at + 2 * units.len() + 2)
}

impl<'a> Part<'a> {
    fn at(bytes: &'a [u8], start: usize) -> Result<Part<'a>> {
        let (length, value_length) = (word(bytes, start)?, word(bytes, start + 2)?);
        let end = start + length;
        if length < 6 || end > bytes.len() {
            return Err("the version resource has a part that doesn't fit in it".into());
        }
        let (key, after) = text(bytes, start + 6, end);
        Ok(Part { bytes, end, value_length, key, value: round(after) })
    }
    /// The parts inside this one, from `from`.
    fn children(&self, from: usize) -> Result<Vec<Part<'a>>> {
        let (mut at, mut parts) = (round(from), Vec::new());
        while at + 6 <= self.end {
            let part = Part::at(self.bytes, at)?;
            at = round(part.end);
            parts.push(part);
        }
        Ok(parts)
    }
}

impl VersionInfo {
    /// Reads a version resource's bytes.
    pub fn parse(bytes: &[u8]) -> Result<VersionInfo> {
        let root = Part::at(bytes, 0)?;
        if root.key != "VS_VERSION_INFO" || root.value_length < 52 || root.value + root.value_length > root.end {
            return Err("not a version resource (no VS_VERSION_INFO with its numbers)".into());
        }
        let mut info = VersionInfo { fixed: bytes[root.value..root.value + 52].to_vec(), tables: Vec::new(), translations: Vec::new() };
        for part in root.children(root.value + root.value_length)? {
            match part.key.as_str() {
                "StringFileInfo" => {
                    for table in part.children(part.value)? {
                        // the table's name is its language and code page, eight hex digits ("040904b0")
                        let id = u32::from_str_radix(&table.key, 16).map_err(|_| format!("the version resource's text table is named {:?}, not a language", table.key))?;
                        let strings = table.children(table.value)?.into_iter().map(|s| (s.key.clone(), text(bytes, s.value, s.end).0)).collect();
                        info.tables.push(Table { language: (id >> 16) as u16, code_page: id as u16, strings });
                    }
                }
                "VarFileInfo" => {
                    for var in part.children(part.value)?.into_iter().filter(|var| var.key == "Translation") {
                        let values = &bytes[var.value.min(var.end)..(var.value + var.value_length).min(var.end)];
                        info.translations.extend(values.chunks_exact(4).map(|b| (u16::from_le_bytes([b[0], b[1]]), u16::from_le_bytes([b[2], b[3]]))));
                    }
                }
                _ => {}
            }
        }
        Ok(info)
    }

    /// The resource's bytes, laid out as rcedit lays them out: every part on a 4-byte boundary, a text's length
    /// counted in characters with its 0, the tables named in lower-case hex.
    pub fn serialize(&self) -> Vec<u8> {
        fn part(out: &mut Vec<u8>, key: &str, kind: u16, value_length: usize, value: &[u8], children: impl FnOnce(&mut Vec<u8>)) {
            out.resize(round(out.len()), 0);
            let start = out.len();
            out.extend([0, 0]);
            out.extend((value_length as u16).to_le_bytes());
            out.extend(kind.to_le_bytes());
            out.extend(key.encode_utf16().chain(Some(0)).flat_map(u16::to_le_bytes));
            if !value.is_empty() {
                out.resize(round(out.len()), 0);
                out.extend(value);
            }
            children(out);
            let length = (out.len() - start) as u16;
            out[start..start + 2].copy_from_slice(&length.to_le_bytes());
        }
        let mut out = Vec::new();
        part(&mut out, "VS_VERSION_INFO", 0, self.fixed.len(), &self.fixed, |out| {
            part(out, "StringFileInfo", 1, 0, &[], |out| {
                for table in &self.tables {
                    let name = format!("{:08x}", u32::from(table.language) << 16 | u32::from(table.code_page));
                    part(out, &name, 1, 0, &[], |out| {
                        for (key, value) in &table.strings {
                            let units: Vec<u8> = value.encode_utf16().chain(Some(0)).flat_map(u16::to_le_bytes).collect();
                            part(out, key, 1, units.len() / 2, &units, |_| {});
                        }
                    });
                }
            });
            part(out, "VarFileInfo", 1, 0, &[], |out| {
                let values: Vec<u8> = self.translations.iter().flat_map(|&(language, code_page)| (u32::from(code_page) << 16 | u32::from(language)).to_le_bytes()).collect();
                part(out, "Translation", 0, values.len(), &values, |_| {});
            });
        });
        out
    }

    /// The four numbers a version text starts with ("0.1.37.21", "0.1.37 B14 (RC21)" -> 0.1.37.0), each 0-65535,
    /// as rcedit read them.
    fn numbers(version: &str) -> Result<[u16; 4]> {
        let mut numbers = [0u16; 4];
        let mut rest = version.trim_start();
        for (k, slot) in numbers.iter_mut().enumerate() {
            let digits = rest.len() - rest.trim_start_matches(|c: char| c.is_ascii_digit()).len();
            if digits == 0 {
                if k == 0 { return Err(format!("{version:?} doesn't start with a version number")) }
                break;
            }
            *slot = rest[..digits].parse::<u64>().map_or(u16::MAX, |n| n as u16);
            rest = &rest[digits..];
            match rest.strip_prefix('.') {
                Some(after) => rest = after,
                None => break,
            }
        }
        Ok(numbers)
    }

    /// A text of every table set, or added to it.
    fn set_string(&mut self, name: &str, value: &str) {
        for table in &mut self.tables {
            match table.strings.iter_mut().find(|(key, _)| key == name) {
                Some(found) => found.1 = value.to_string(),
                None => table.strings.push((name.to_string(), value.to_string())),
            }
        }
    }

    /// File version: the numbers (bytes 8..16) and the text.
    pub fn set_file_version(&mut self, version: &str) -> Result<()> {
        let [a, b, c, d] = Self::numbers(version)?;
        self.fixed[8..12].copy_from_slice(&(u32::from(a) << 16 | u32::from(b)).to_le_bytes());
        self.fixed[12..16].copy_from_slice(&(u32::from(c) << 16 | u32::from(d)).to_le_bytes());
        self.set_string("FileVersion", version);
        Ok(())
    }

    /// Product version: the numbers (bytes 16..24) and the text.
    pub fn set_product_version(&mut self, version: &str) -> Result<()> {
        let [a, b, c, d] = Self::numbers(version)?;
        self.fixed[16..20].copy_from_slice(&(u32::from(a) << 16 | u32::from(b)).to_le_bytes());
        self.fixed[20..24].copy_from_slice(&(u32::from(c) << 16 | u32::from(d)).to_le_bytes());
        self.set_string("ProductVersion", version);
        Ok(())
    }
}

/// The version resources in a program, each with its language.
#[cfg(windows)]
pub fn read(exe: &Path) -> Result<Vec<(u16, Vec<u8>)>> {
    use windows_sys::Win32::Foundation::{FreeLibrary, HMODULE};
    use windows_sys::Win32::System::LibraryLoader::{
        EnumResourceLanguagesW, FindResourceExW, LoadLibraryExW, LoadResource, LockResource, SizeofResource, LOAD_LIBRARY_AS_DATAFILE, LOAD_LIBRARY_AS_IMAGE_RESOURCE,
    };
    unsafe extern "system" fn language(_: HMODULE, _: *const u16, _: *const u16, language: u16, found: isize) -> i32 {
        unsafe { (*(found as *mut Vec<u16>)).push(language) };
        1
    }
    let path: Vec<u16> = exe.to_string_lossy().encode_utf16().chain(Some(0)).collect();
    unsafe {
        let module = LoadLibraryExW(path.as_ptr(), std::ptr::null_mut(), LOAD_LIBRARY_AS_DATAFILE | LOAD_LIBRARY_AS_IMAGE_RESOURCE);
        if module.is_null() {
            return Err(format!("{}: can't be opened as a program ({})", exe.display(), std::io::Error::last_os_error()));
        }
        let mut languages: Vec<u16> = Vec::new();
        EnumResourceLanguagesW(module, RT_VERSION, VERSION_ID, Some(language), &mut languages as *mut Vec<u16> as isize);
        let mut resources = Vec::new();
        for language in languages {
            let found = FindResourceExW(module, RT_VERSION, VERSION_ID, language);
            let (data, size) = if found.is_null() { (std::ptr::null_mut(), 0) } else { (LoadResource(module, found), SizeofResource(module, found)) };
            let bytes = if data.is_null() { std::ptr::null() } else { LockResource(data) as *const u8 };
            if !bytes.is_null() {
                resources.push((language, std::slice::from_raw_parts(bytes, size as usize).to_vec()));
            }
        }
        FreeLibrary(module); // before the file is written: it can't be while it is open here
        Ok(resources)
    }
}

/// RT_VERSION and the version resource's own id (1), as resource names.
#[cfg(windows)]
const RT_VERSION: *const u16 = 16 as *const u16;
#[cfg(windows)]
const VERSION_ID: *const u16 = 1 as *const u16;

/// Sets a program's file and product version, in every language its version resource has.
#[cfg(windows)]
pub fn set(exe: &Path, file_version: &str, product_version: &str) -> Result<()> {
    use windows_sys::Win32::System::LibraryLoader::{BeginUpdateResourceW, EndUpdateResourceW, UpdateResourceW};
    let resources = read(exe)?;
    if resources.is_empty() {
        return Err(format!("{}: it has no version resource to write the build into", exe.display()));
    }
    let mut new = Vec::new();
    for (language, bytes) in resources {
        let mut info = VersionInfo::parse(&bytes).map_err(|e| format!("{}: {e}", exe.display()))?;
        info.set_file_version(file_version)?;
        info.set_product_version(product_version)?;
        new.push((language, info.serialize()));
    }
    let failed = |step: &str| format!("{}: {step} failed ({})", exe.display(), std::io::Error::last_os_error());
    let path: Vec<u16> = exe.to_string_lossy().encode_utf16().chain(Some(0)).collect();
    unsafe {
        let update = BeginUpdateResourceW(path.as_ptr(), 0);
        if update.is_null() {
            return Err(failed("opening it for its file details"));
        }
        for (language, bytes) in &new {
            if UpdateResourceW(update, RT_VERSION, VERSION_ID, *language, bytes.as_ptr().cast(), bytes.len() as u32) == 0 {
                let error = failed("writing its file details");
                EndUpdateResourceW(update, 1); // discard
                return Err(error);
            }
        }
        if EndUpdateResourceW(update, 0) == 0 {
            return Err(failed("saving its file details"));
        }
    }
    Ok(())
}

#[cfg(not(windows))]
pub fn set(exe: &Path, _: &str, _: &str) -> Result<()> {
    Err(format!("{}: a Windows program's file details can only be written on Windows", exe.display()))
}

/// What this build's file details say: (File version, Product version), or None for a build made without an RC
/// number (left as Tauri wrote it).
pub fn details(version: &str, build: &Value) -> Option<(String, String)> {
    let rc = build["rc"].as_u64().filter(|&rc| rc > 0)?;
    let beta = build["beta"].as_u64().unwrap_or(0);
    let product = if build["release"].as_bool().unwrap_or(false) || beta == 0 { version.to_string() } else { format!("{version} B{beta} (RC{rc})") };
    Some((format!("{version}.{rc}"), product))
}

/// `cargo xtask exe-version <program>`: a program's file details as they are stored, printed. Changes nothing.
#[cfg(windows)]
pub fn show(exe: &Path) -> Result<()> {
    for (language, bytes) in read(exe)? {
        let info = VersionInfo::parse(&bytes)?;
        let number = |at: usize| u16::from_le_bytes([info.fixed[at], info.fixed[at + 1]]);
        println!("language {language:04x}: {} bytes ({} as this would write them)", bytes.len(), info.serialize().len());
        println!("  File version {}.{}.{}.{}, Product version {}.{}.{}.{}", number(10), number(8), number(14), number(12), number(18), number(16), number(22), number(20));
        for table in &info.tables {
            for (name, value) in &table.strings {
                println!("  {:04x}{:04x} {name}: {value}", table.language, table.code_page);
            }
        }
        println!("  translations: {:04x?}", info.translations);
    }
    Ok(())
}

#[cfg(not(windows))]
pub fn show(exe: &Path) -> Result<()> {
    Err(format!("{}: a Windows program's file details can only be read on Windows", exe.display()))
}

pub fn run(paths: &Paths, args: &[String]) -> Result<()> {
    if let Some(program) = args.first() {
        return show(Path::new(program));
    }
    let build: Value = if paths.build_json().exists() { crate::read_json(&paths.build_json())? } else { Value::Null };
    let version = paths.version()?;
    if let Some((file, product)) = details(&version, &build).filter(|_| paths.exe().exists()) {
        set(&paths.exe(), &file, &product)?;
        println!("file details: Product version \"{product}\", File version {file}");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn sample() -> VersionInfo {
        let mut fixed = vec![0u8; 52];
        fixed[..4].copy_from_slice(&0xFEEF_04BDu32.to_le_bytes()); // VS_FIXEDFILEINFO's signature
        VersionInfo {
            fixed,
            tables: vec![Table { language: 0x0409, code_page: 0x04B0, strings: vec![
                ("ProductName".into(), "aLogs".into()), ("FileDescription".into(), "aLogs".into()),
                ("ProductVersion".into(), "0.1.39".into()), ("FileVersion".into(), "0.1.39".into()),
            ] }],
            translations: vec![(0x0409, 0x04B0)],
        }
    }

    #[test]
    fn what_the_file_details_say() {
        assert_eq!(details("0.1.37", &json!({ "version": "0.1.37", "rc": 21, "beta": 14 })), Some(("0.1.37.21".into(), "0.1.37 B14 (RC21)".into())));
        assert_eq!(details("0.1.37", &json!({ "version": "0.1.37", "rc": 59, "beta": 0, "release": true })), Some(("0.1.37.59".into(), "0.1.37".into())));
        assert_eq!(details("0.1.37", &json!({ "version": "0.1.37", "rc": 9000, "beta": 0 })), Some(("0.1.37.9000".into(), "0.1.37".into())), "a preview build");
        assert_eq!(details("0.1.37", &json!({ "version": "0.0.0", "rc": 0 })), None, "a plain cargo build: left as Tauri wrote it");
        assert_eq!(details("0.1.37", &Value::Null), None);
    }

    #[test]
    fn version_numbers_as_rcedit_read_them() {
        assert_eq!(VersionInfo::numbers("0.1.37.21").unwrap(), [0, 1, 37, 21]);
        assert_eq!(VersionInfo::numbers("0.1.37 B14 (RC21)").unwrap(), [0, 1, 37, 0]);
        assert_eq!(VersionInfo::numbers("0.1.37").unwrap(), [0, 1, 37, 0]);
        assert_eq!(VersionInfo::numbers("2").unwrap(), [2, 0, 0, 0]);
        assert_eq!(VersionInfo::numbers("1.2.3.4.5").unwrap(), [1, 2, 3, 4]);
        assert!(VersionInfo::numbers("beta").is_err());
    }

    /// The layout, byte by byte, for a small resource: lengths, 4-byte boundaries, and reading it back.
    #[test]
    fn the_resource_is_laid_out_and_read_back() {
        let mut info = sample();
        info.set_file_version("0.1.39.11").unwrap();
        info.set_product_version("0.1.39 B10 (RC11)").unwrap();
        assert_eq!(info.fixed[8..24], [1, 0, 0, 0, 11, 0, 39, 0, 1, 0, 0, 0, 0, 0, 39, 0], "0.1 / 39.11, then 0.1 / 39.0");
        assert_eq!(info.tables[0].strings[2], ("ProductVersion".into(), "0.1.39 B10 (RC11)".into()));
        assert_eq!(info.tables[0].strings[3], ("FileVersion".into(), "0.1.39.11".into()));
        let bytes = info.serialize();
        assert_eq!(usize::from(u16::from_le_bytes([bytes[0], bytes[1]])), bytes.len(), "the whole resource's length comes first");
        assert_eq!(bytes[2..6], [52, 0, 0, 0], "52 bytes of numbers, not text");
        let name: Vec<u8> = "VS_VERSION_INFO".encode_utf16().chain(Some(0)).flat_map(u16::to_le_bytes).collect();
        assert_eq!(bytes[6..38], name[..]);
        assert_eq!(bytes[38..40], [0, 0], "padding to a 4-byte boundary");
        assert_eq!(bytes[40..44], 0xFEEF_04BDu32.to_le_bytes());
        // the table is named in lower-case hex, and a text's length counts its characters and its 0
        let find = |text: &str| { let units: Vec<u8> = text.encode_utf16().flat_map(u16::to_le_bytes).collect(); bytes.windows(units.len()).position(|w| w == units).unwrap_or_else(|| panic!("{text}")) };
        assert_eq!(find("StringFileInfo") % 4, 2, "a part starts on a 4-byte boundary, its name 6 bytes in");
        assert!(find("040904b0") % 4 == 2 && find("VarFileInfo") % 4 == 2 && find("Translation") % 4 == 2);
        let product = find("ProductVersion") - 6;
        assert_eq!(bytes[product + 2..product + 6], [18, 0, 1, 0], "\"0.1.39 B10 (RC11)\" is 17 characters and a 0, as text");
        assert_eq!(VersionInfo::parse(&bytes).unwrap(), info);
        // a text that isn't there yet is added
        let mut bare = VersionInfo { tables: vec![Table { language: 0x0409, code_page: 0x04B0, strings: vec![] }], ..sample() };
        bare.set_product_version("1.2.3").unwrap();
        assert_eq!(VersionInfo::parse(&bare.serialize()).unwrap().tables[0].strings, [("ProductVersion".to_string(), "1.2.3".to_string())]);
        assert!(VersionInfo::parse(&bytes[..40]).is_err() && VersionInfo::parse(b"MZ not a resource").is_err());
    }

    /// The real thing on a copy of a Windows program (its own where.exe): the file details are written and read back
    /// the way Explorer reads them (GetFileVersionInfo), and everything else in the details stays.
    #[cfg(windows)]
    #[test]
    fn writes_a_real_programs_file_details() {
        use windows_sys::Win32::Storage::FileSystem::{GetFileVersionInfoSizeW, GetFileVersionInfoW, VerQueryValueW, VS_FIXEDFILEINFO};
        let system = std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into());
        let copy = std::env::temp_dir().join(format!("alogs-xtask-exe-version-{}.exe", std::process::id()));
        std::fs::copy(Path::new(&system).join("System32").join("where.exe"), &copy).unwrap();
        let before = read(&copy).unwrap();
        assert_eq!(before.len(), 1, "one version resource");
        let was = VersionInfo::parse(&before[0].1).unwrap();
        assert!(!was.tables.is_empty() && was.tables[0].strings.iter().any(|(key, _)| key == "ProductName"));

        set(&copy, "0.1.39.11", "0.1.39 B10 (RC11)").unwrap();

        let wide = |s: &str| -> Vec<u16> { s.encode_utf16().chain(Some(0)).collect() };
        let path = wide(&copy.to_string_lossy());
        let (fixed, texts) = unsafe {
            let size = GetFileVersionInfoSizeW(path.as_ptr(), std::ptr::null_mut());
            assert!(size > 0, "Windows finds no file details in it");
            let mut data = vec![0u8; size as usize];
            assert!(GetFileVersionInfoW(path.as_ptr(), 0, size, data.as_mut_ptr().cast()) != 0);
            let (mut at, mut length) = (std::ptr::null_mut::<core::ffi::c_void>(), 0u32);
            assert!(VerQueryValueW(data.as_ptr().cast(), wide("\\").as_ptr(), &mut at, &mut length) != 0);
            let fixed = *(at as *const VS_FIXEDFILEINFO);
            let table = format!("{:04x}{:04x}", was.tables[0].language, was.tables[0].code_page);
            let texts: Vec<String> = ["FileVersion", "ProductVersion", "ProductName"].iter().map(|name| {
                assert!(VerQueryValueW(data.as_ptr().cast(), wide(&format!("\\StringFileInfo\\{table}\\{name}")).as_ptr(), &mut at, &mut length) != 0, "{name}");
                String::from_utf16_lossy(std::slice::from_raw_parts(at as *const u16, length as usize)).trim_end_matches('\0').to_string()
            }).collect();
            (fixed, texts)
        };
        assert_eq!((fixed.dwFileVersionMS, fixed.dwFileVersionLS), (1, 39 << 16 | 11), "File version 0.1.39.11");
        assert_eq!((fixed.dwProductVersionMS, fixed.dwProductVersionLS), (1, 39 << 16), "Product version 0.1.39.0");
        let product_name = was.tables[0].strings.iter().find(|(key, _)| key == "ProductName").unwrap().1.clone();
        assert_eq!(texts, ["0.1.39.11".to_string(), "0.1.39 B10 (RC11)".to_string(), product_name]);
        // and as this reads it: only the two versions changed
        let now = VersionInfo::parse(&read(&copy).unwrap()[0].1).unwrap();
        let mut want = was.clone();
        want.set_file_version("0.1.39.11").unwrap();
        want.set_product_version("0.1.39 B10 (RC11)").unwrap();
        assert_eq!(now, want);
        let _ = std::fs::remove_file(&copy);
    }
}
