//! `cargo xtask exe-version`: writes this build into alogs-app.exe's file details (Properties > Details), after the
//! program is built and before the installer is made (crates/alogs-app/tauri.conf.json, beforeBundleCommand): Product
//! version "0.1.37 B14 (RC21)" for a beta, plain "0.1.37" for a release, and File version 0.1.37.21 (the last number
//! is the RC, which counts every build). The program is the workspace's target/release/alogs-app.exe.
//!
//! app/set-exe-version.mjs did this with the npm package rcedit (a C++ program) until Dec 2026. This writes the
//! same version resource itself, laid out the way rcedit lays it out, through the same Windows calls
//! (BeginUpdateResource, UpdateResource, EndUpdateResource).
//!
//! The step doesn't end until the exe is free again (wait_until_free): Tauri rewrites it straight after, and was
//! refused once when something else on the PC still had the changed file open. A second line says what the step saw.

use std::path::Path;
use std::time::{Duration, Instant};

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
        // Tauri rewrites the exe straight after this step (the bundle type): not before it is free again
        let freed = wait_until_free(&paths.exe(), FREE_LIMIT);
        match freed.line() {
            Ok(line) => println!("file details: {line}"),
            Err(line) => eprintln!("file details: {line}"),
        }
    }
    Ok(())
}

/// How long the step waits at most for the changed exe to be free again.
const FREE_LIMIT: Duration = Duration::from_secs(10);
/// Looks in a row that must find the exe free, and the pause between two looks.
const QUIET_LOOKS: u32 = 5;
const LOOK_EVERY: Duration = Duration::from_millis(20);

/// How a program's file was found after it was changed (wait_until_free).
#[derive(Debug)]
pub struct Freed {
    /// nothing else had it open at the end (false: still in use when the limit ran out)
    pub free: bool,
    pub waited: Duration,
    /// how long the first read of the changed file took: what inspects changed files on a PC does it then
    pub first_look: Duration,
    /// how many looks found it open in another program
    pub in_use: u32,
}

impl Freed {
    /// What to say about it: Ok when the next step can go on, Err when the exe never came free.
    pub fn line(&self) -> std::result::Result<String, String> {
        let (waited, first) = (self.waited.as_millis(), self.first_look.as_millis());
        if !self.free {
            return Err(format!("another program still has the exe open {waited} ms after the change (found open {} times; a virus scanner reading a changed program does this). The next step may not be able to write to it.", self.in_use));
        }
        Ok(if self.in_use == 0 {
            format!("the exe is free for the next step ({waited} ms; the first read of the changed file took {first} ms, nothing else had it open after)")
        } else {
            format!("another program had the exe open after the change ({} looks found it open; a virus scanner reading a changed program does this): free again after {waited} ms", self.in_use)
        })
    }
}

/// The file opened by this program alone: refused while any other program has it open, for reading or writing.
fn open_alone(file: &Path) -> std::io::Result<std::fs::File> {
    let mut options = std::fs::OpenOptions::new();
    options.read(true).write(true);
    #[cfg(windows)]
    std::os::windows::fs::OpenOptionsExt::share_mode(&mut options, 0);
    options.open(file)
}

/// After a program's file was changed: comes back once the next program can rewrite it, or after `limit`.
///
/// Why (7 Dec 2026, the first build with this step, 0.1.39 B11): Tauri rewrites alogs-app.exe a moment after the
/// step (it notes the bundle type in it) and was refused, "being used by another process". Not by this step: it
/// closes everything it opened, and the exe can be opened by one program alone right after (tested). But on a PC the
/// first open of a file that was just changed takes tens of milliseconds, whatever changed it: something inspects
/// changed files then (a virus scanner), and can keep the file open a little longer. So this step makes that first
/// read itself, then looks until nothing else has the file open, several looks in a row.
pub fn wait_until_free(file: &Path, limit: Duration) -> Freed {
    let started = Instant::now();
    let _ = std::fs::read(file); // all of it, as the next program reads it
    let first_look = started.elapsed();
    let (mut in_use, mut quiet) = (0, 0);
    loop {
        match open_alone(file) {
            Ok(_) => quiet += 1,
            Err(_) => (in_use, quiet) = (in_use + 1, 0),
        }
        let done = quiet >= QUIET_LOOKS;
        if done || started.elapsed() >= limit {
            return Freed { free: done, waited: started.elapsed(), first_look, in_use };
        }
        std::thread::sleep(LOOK_EVERY);
    }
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

    /// What the first real build ran into (0.1.39 B11): the next step rewrites the exe straight after this one. Five
    /// times in a row on a copy of a Windows program: file details written, the wait, then at once the file read and
    /// written back whole, as Tauri does, and opened by this program alone (nothing else has it).
    #[cfg(windows)]
    #[test]
    fn the_exe_is_free_for_writing_when_the_step_returns() {
        let system = std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into());
        let copy = std::env::temp_dir().join(format!("alogs-xtask-exe-free-{}.exe", std::process::id()));
        for round in 0..5 {
            std::fs::copy(Path::new(&system).join("System32").join("where.exe"), &copy).unwrap();
            set(&copy, &format!("0.1.39.{}", 100 + round), "0.1.39 B1 (RC100)").unwrap();
            let freed = wait_until_free(&copy, Duration::from_secs(30));
            println!("round {round}: {:?}", freed.line());
            assert!(freed.free, "round {round}: {freed:?}");
            let bytes = std::fs::read(&copy).unwrap_or_else(|e| panic!("round {round}: read straight after: {e}"));
            std::fs::write(&copy, &bytes).unwrap_or_else(|e| panic!("round {round}: written back straight after: {e}"));
            open_alone(&copy).unwrap_or_else(|e| panic!("round {round}: something else has it open: {e}"));
            assert_eq!(VersionInfo::parse(&read(&copy).unwrap()[0].1).unwrap().tables[0].strings.iter().find(|(key, _)| key == "FileVersion").unwrap().1, format!("0.1.39.{}", 100 + round));
        }
        let _ = std::fs::remove_file(&copy);
    }

    /// The wait itself, with another program standing in (a second handle that lets nobody write, as a scanner's):
    /// while it holds the file the step waits; once it lets go the step goes on; if it never does, the step says so
    /// when its limit runs out, and goes on.
    #[cfg(windows)]
    #[test]
    fn waits_while_another_program_has_the_exe_open() {
        use std::os::windows::fs::OpenOptionsExt;
        let file = std::env::temp_dir().join(format!("alogs-xtask-exe-held-{}.exe", std::process::id()));
        std::fs::write(&file, b"a made-up program").unwrap();
        let hold = |for_ms: u64| {
            let (file, (opened, is_open)) = (file.clone(), std::sync::mpsc::channel());
            let holder = std::thread::spawn(move || {
                let held = std::fs::OpenOptions::new().read(true).share_mode(1).open(&file).unwrap(); // others may read, not write
                opened.send(()).unwrap();
                std::thread::sleep(Duration::from_millis(for_ms));
                drop(held);
            });
            is_open.recv().unwrap();
            holder
        };
        // nobody of ours: free after the looks in a row (a PC's own scanner may look at the new file meanwhile)
        let free = wait_until_free(&file, Duration::from_secs(30));
        assert!(free.free && free.line().is_ok(), "{free:?}");
        let quiet = Freed { free: true, waited: Duration::from_millis(122), first_look: Duration::from_millis(37), in_use: 0 };
        assert_eq!(quiet.line().unwrap(), "the exe is free for the next step (122 ms; the first read of the changed file took 37 ms, nothing else had it open after)");
        // held for 400 ms: waited for, then free
        let holder = hold(400);
        assert!(std::fs::write(&file, b"x").is_err(), "the stand-in refuses a writer, as the build's was refused");
        let waited = wait_until_free(&file, Duration::from_secs(5));
        holder.join().unwrap();
        assert!(waited.free && waited.in_use > 0 && waited.waited >= Duration::from_millis(300), "{waited:?}");
        assert!(waited.line().unwrap().starts_with("another program had the exe open after the change ("), "{:?}", waited.line());
        std::fs::write(&file, b"written straight after").expect("free means the next program can write");
        // never let go within the limit: said, and the step goes on
        let holder = hold(1500);
        let never = wait_until_free(&file, Duration::from_millis(300));
        assert!(!never.free && never.in_use > 0 && never.waited >= Duration::from_millis(300) && never.waited < Duration::from_millis(1400), "{never:?}");
        assert!(never.line().unwrap_err().starts_with("another program still has the exe open "), "{:?}", never.line());
        holder.join().unwrap();
        let _ = std::fs::remove_file(&file);
    }

    /// By hand, to see what a PC does to a program right after its file details are written: for 3 seconds after
    /// each of 8 writes, when the copy could be opened by nobody but us ("free") and when it couldn't (the Windows
    /// error: 32 is "being used by another process"). ALOGS_EXE names the program to copy (default: where.exe).
    /// `cargo test -p xtask exe_version::tests::who_has_the_exe_afterwards -- --ignored --nocapture`
    #[cfg(windows)]
    #[test]
    #[ignore]
    fn who_has_the_exe_afterwards() {
        use std::os::windows::fs::OpenOptionsExt;
        use std::time::{Duration, Instant};
        let system = std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into());
        let source = std::env::var_os("ALOGS_EXE").map_or_else(|| Path::new(&system).join("System32").join("where.exe"), std::path::PathBuf::from);
        println!("{} ({} bytes)", source.display(), std::fs::metadata(&source).unwrap().len());
        for round in 0..8 {
            let copy = std::env::temp_dir().join(format!("alogs-xtask-exe-afterwards-{}-{round}.exe", std::process::id()));
            std::fs::copy(&source, &copy).unwrap();
            std::thread::sleep(Duration::from_millis(1500)); // whatever looks at the fresh copy is done with it
            let wrote = Instant::now();
            set(&copy, &format!("0.1.39.{}", 100 + round), "0.1.39 B1 (RC100)").unwrap();
            let (took, done) = (wrote.elapsed(), Instant::now());
            let (mut timeline, mut last) = (Vec::new(), None);
            while done.elapsed() < Duration::from_secs(3) {
                let state = match std::fs::OpenOptions::new().read(true).write(true).share_mode(0).open(&copy) {
                    Ok(_) => "free".to_string(),
                    Err(error) => format!("error {}", error.raw_os_error().unwrap_or(0)),
                };
                if last.as_ref() != Some(&state) {
                    timeline.push(format!("{} ms: {state}", done.elapsed().as_millis()));
                    last = Some(state);
                }
                std::thread::sleep(Duration::from_millis(1));
            }
            println!("write {round} took {} ms; afterwards: {}", took.as_millis(), timeline.join(", "));
            let _ = std::fs::remove_file(&copy);
        }
    }

    /// By hand, the way a real build goes: the step as a program of its own (this xtask, `exe-version`), and straight
    /// after it ends another program reads the exe and writes it back, as Tauri does to note the bundle type. 20
    /// times; says how often that write was refused. ALOGS_EXE names the program to copy (default: where.exe).
    /// `cargo test -p xtask exe_version::tests::rewritten_straight_after_like_tauri -- --ignored --nocapture`
    #[cfg(windows)]
    #[test]
    #[ignore]
    fn rewritten_straight_after_like_tauri() {
        use std::time::Instant;
        let system = std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into());
        let source = std::env::var_os("ALOGS_EXE").map_or_else(|| Path::new(&system).join("System32").join("where.exe"), std::path::PathBuf::from);
        let xtask = std::env::current_exe().unwrap().parent().unwrap().parent().unwrap().join("xtask.exe");
        assert!(xtask.is_file(), "{xtask:?}: build xtask first (cargo build -p xtask)");
        let root = std::env::temp_dir().join(format!("alogs-xtask-like-tauri-{}", std::process::id()));
        let paths = Paths::at(&root);
        std::fs::create_dir_all(paths.krate()).unwrap();
        std::fs::create_dir_all(paths.release()).unwrap();
        std::fs::write(paths.conf(), "{\"version\": \"0.1.39\"}").unwrap();
        let mut refused = Vec::new();
        for round in 0..20 {
            std::fs::copy(&source, paths.exe()).unwrap();
            std::fs::write(paths.build_json(), format!("{{\"version\":\"0.1.39\",\"rc\":{},\"beta\":1}}", 100 + round)).unwrap();
            std::thread::sleep(std::time::Duration::from_millis(800));
            let step = std::process::Command::new(&xtask).arg("--root").arg(&root).arg("exe-version").output().unwrap();
            let ended = Instant::now();
            assert!(step.status.success(), "{}", String::from_utf8_lossy(&step.stderr));
            let bytes = std::fs::read(paths.exe());
            let read_ms = ended.elapsed().as_millis();
            let written = bytes.and_then(|bytes| std::fs::write(paths.exe(), bytes));
            match written {
                Ok(()) => println!("round {round}: read after {read_ms} ms, written back after {} ms", ended.elapsed().as_millis()),
                Err(error) => {
                    println!("round {round}: read after {read_ms} ms, REFUSED after {} ms: {error}", ended.elapsed().as_millis());
                    refused.push(round);
                }
            }
        }
        println!("{} of 20 writes refused: {refused:?}", refused.len());
        let _ = std::fs::remove_dir_all(&root);
    }
}
