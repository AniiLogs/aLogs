// Controller blocking is gone (1 Dec, the owner's call: HidHide can't hide a controller from a game that already has
// it open, which is the only time aLogs wanted it; the game is told it is inactive instead, alogs-capture's
// inactive.rs). What's left is taking out the HidHide driver earlier versions installed (HidHide's signed driver,
// Nefarius, MIT: a root\HidHide device plus an upper filter on the HID, XnaComposite and XboxComposite classes), once:
//
// - at start the app looks whether that install is there and ours (never when Nefarius' own HidHide is installed: its
//   uninstaller owns the driver), and the page asks the player once, with a short explanation, before Windows' one
//   admin prompt (`alogs-app.exe --hidhide remove`, run elevated);
// - declined, General Settings keeps a button to remove it; the NSIS uninstaller still removes it too.
//
// The safety rule stays: every class filter comes off before the service goes (a filter without its service stops
// every device of that class from starting, keyboards and mice included).

use std::ffi::c_void;
use std::path::{Path, PathBuf};
use std::ptr::{null, null_mut};

use serde_json::{json, Value};
use windows_sys::Win32::Devices::DeviceAndDriverInstallation::*;
use windows_sys::Win32::Foundation::{CloseHandle, HANDLE, INVALID_HANDLE_VALUE};
use windows_sys::Win32::Storage::FileSystem::{CreateFileW, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING};
use windows_sys::Win32::System::Registry::{
    RegCloseKey, RegDeleteKeyValueW, RegGetValueW, RegOpenKeyExW, RegSetKeyValueW, HKEY, HKEY_LOCAL_MACHINE, KEY_READ, REG_MULTI_SZ,
    RRF_RT_ANY, RRF_RT_REG_DWORD, RRF_RT_REG_MULTI_SZ,
};
use windows_sys::Win32::System::Services::{CloseServiceHandle, DeleteService, OpenSCManagerW, OpenServiceW, SC_MANAGER_CONNECT};
use windows_sys::Win32::System::IO::DeviceIoControl;

const HARDWARE_ID: &str = r"root\HidHide";
// the classes HidHide filters: HID devices, and the Xbox 360 / Xbox One (XInput) controllers
const FILTER_CLASSES: [&str; 3] = [
    "{745a17a0-74d3-11d0-b6fe-00a0c90f57da}",
    "{d61ca365-5af4-4486-998b-9db4734c6ca3}",
    "{05f5cfe2-4733-4950-a6bb-07aad01a3a84}",
];
// HidHide's standalone install: when it's there, its own uninstaller owns the driver, not ours
const NEFARIUS_DIR: &str = r"C:\Program Files\Nefarius Software Solutions\HidHide";
const MARKER: &str = r"aLogs\hidhide-driver"; // under %ProgramData%: earlier versions of this app installed the driver
const SERVICE_KEY: &str = r"SYSTEM\CurrentControlSet\Services\HidHide";
// HidHide's IOCTL_SET_ACTIVE (Shared/HidHideIoctlContract.h): CTL_CODE(32769, 2053, METHOD_BUFFERED, FILE_READ_DATA)
const IOCTL_SET_ACTIVE: u32 = (32769 << 16) | (1 << 14) | (2053 << 2);

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}
fn multi_sz(items: &[String]) -> Vec<u16> {
    let mut out: Vec<u16> = items.iter().flat_map(|s| s.encode_utf16().chain(Some(0))).collect();
    out.push(0);
    if items.is_empty() {
        out.push(0);
    }
    out
}
fn split_multi_sz(buf: &[u16]) -> Vec<String> {
    buf.split(|&c| c == 0).filter(|s| !s.is_empty()).map(String::from_utf16_lossy).collect()
}

struct Handle(HANDLE);
impl Drop for Handle {
    fn drop(&mut self) {
        unsafe { CloseHandle(self.0) };
    }
}

/// Controllers shown to apps again, in case an earlier version left hiding on (it switched it on only while it waited
/// on a result screen; a crash then could leave it). Only for our own install: Nefarius' HidHide is its owner's to set.
fn show_controllers() {
    let h = unsafe {
        CreateFileW(wide(r"\\.\HidHide").as_ptr(), 0x8000_0000, FILE_SHARE_READ | FILE_SHARE_WRITE, null(), OPEN_EXISTING, 0, null_mut())
    };
    if h == INVALID_HANDLE_VALUE {
        return;
    }
    let device = Handle(h);
    let off = 0u8;
    let mut got = 0u32;
    unsafe { DeviceIoControl(device.0, IOCTL_SET_ACTIVE, &off as *const u8 as *const c_void, 1, null_mut(), 0, &mut got, null_mut()) };
}

#[derive(PartialEq)]
enum Service {
    Missing,
    Deleting, // removed, but Windows deletes it only at the next restart
    Ok,
}

/// The HidHide service's state. Its filter must never be on a class without it: Windows then can't start any device
/// of that class (Code 19), keyboards and mice included. The driver keeps running until the next restart after its
/// service is removed, so whether the driver answers can't tell.
fn service() -> Service {
    let key = wide(SERVICE_KEY);
    let mut size = 0u32;
    if unsafe { RegGetValueW(HKEY_LOCAL_MACHINE, key.as_ptr(), wide("ImagePath").as_ptr(), RRF_RT_ANY, null_mut(), null_mut(), &mut size) } != 0 {
        return Service::Missing;
    }
    let (mut flag, mut size) = (0u32, 4u32);
    let read = unsafe {
        RegGetValueW(HKEY_LOCAL_MACHINE, key.as_ptr(), wide("DeleteFlag").as_ptr(), RRF_RT_REG_DWORD, null_mut(), &mut flag as *mut u32 as *mut c_void, &mut size)
    };
    if read == 0 && flag != 0 { Service::Deleting } else { Service::Ok }
}

fn service_ok() -> bool {
    service() == Service::Ok
}

// ---------------------------------------------------------------- the one-time removal

/// What's on this PC of HidHide, as the app can read it without admin.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Found {
    /// Nefarius' own HidHide is installed (its folder in Program Files)
    pub nefarius: bool,
    /// a root\HidHide device
    pub root_device: bool,
    /// HidHide on a class's upper filters
    pub filters: bool,
    /// its service, not marked for deletion
    pub service: bool,
}

fn look() -> Found {
    Found {
        nefarius: Path::new(NEFARIUS_DIR).exists(),
        root_device: !root_devices().is_empty(),
        filters: FILTER_CLASSES.iter().any(|class| filter_on(class)),
        service: service_ok(),
    }
}

/// What the app does about it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cleanup {
    /// nothing of HidHide here (or nothing left)
    None,
    /// Nefarius' HidHide: not ours, left alone
    Theirs,
    /// ours, never asked: the page explains and asks once
    Ask,
    /// ours, and the player said not now (or it didn't finish): General Settings offers the button
    Offer,
    /// removed
    Done,
}

impl Cleanup {
    fn name(self) -> &'static str {
        match self {
            Cleanup::None => "none",
            Cleanup::Theirs => "theirs",
            Cleanup::Ask => "ask",
            Cleanup::Offer => "offer",
            Cleanup::Done => "done",
        }
    }
}

/// The decision, from what's there and what was recorded ("done" or "declined", None before any). Without Nefarius'
/// own install, any HidHide device, class filter or service on this PC is the one aLogs installed.
pub fn decide(found: Found, record: Option<&str>) -> Cleanup {
    if found.nefarius {
        return Cleanup::Theirs;
    }
    let ours = found.root_device || found.filters || found.service;
    match (ours, record) {
        (false, Some("done")) => Cleanup::Done,
        (false, _) => Cleanup::None,
        (true, None) => Cleanup::Ask,
        (true, Some(_)) => Cleanup::Offer, // declined, or done but something is still there: the button, never a new ask
    }
}

fn record_path() -> PathBuf {
    crate::data_dir().join("hidhide_removal.json")
}

fn recorded() -> Option<String> {
    let text = std::fs::read_to_string(record_path()).ok()?;
    let v: Value = serde_json::from_str(&text).ok()?;
    v["state"].as_str().map(str::to_string)
}

fn record(state: &str) {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let _ = std::fs::write(record_path(), json!({ "state": state, "at": now }).to_string());
}

/// The decision now (registry and device list reads, no admin).
pub fn cleanup() -> Cleanup {
    decide(look(), recorded().as_deref())
}

/// At start: the decision, said in app.log, and controllers shown again if our old driver still runs.
pub fn at_start() -> Cleanup {
    let found = look();
    let state = decide(found, recorded().as_deref());
    if matches!(state, Cleanup::Ask | Cleanup::Offer) {
        show_controllers();
    }
    if state != Cleanup::None {
        crate::app_log(&format!("controller driver: {} (device {}, class filters {}, service {})", state.name(), found.root_device, found.filters, found.service));
    }
    state
}

/// The page's view: {"state": "none" | "theirs" | "ask" | "offer" | "done"}.
pub fn state() -> Value {
    json!({ "state": cleanup().name() })
}

/// The player declined the removal (the page's "Not now"): never asked again; General Settings keeps the button.
pub fn decline() {
    record("declined");
    crate::app_log("controller driver: removal declined (General Settings keeps the button)");
}

/// Removes our old HidHide install: Windows' admin prompt, then `--hidhide remove` elevated. Ok with what the page says.
pub fn remove_now() -> Result<String, String> {
    if cleanup() == Cleanup::Theirs {
        return Err(alogs_i18n::t("driver.theirs"));
    }
    crate::app_log("controller driver: removing it (Windows asks for admin approval)");
    let run = run_elevated("--hidhide remove");
    match run.clone().and_then(elevated_outcome) {
        Ok(()) => {
            record("done");
            crate::app_log("controller driver: removed");
            Ok(alogs_i18n::t("driver.removed"))
        }
        Err(e) => {
            record("declined");
            // app.log in English, the page in aLogs' language
            let said = run.and_then(|r| elevated_outcome_in(r, "en")).err().unwrap_or_default();
            crate::app_log(&format!("controller driver: not removed ({said})"));
            Err(e)
        }
    }
}

// ---------------------------------------------------------------- remove (admin)

/// Run this app elevated for one admin step; Windows shows its approval prompt (elevate.rs: asked from Rust, on a
/// thread made for it, since ShellExecuteEx called from a background thread could hang without ever showing the
/// prompt; PowerShell did the asking until 7 Dec 2026). Its exit code or why it never ran (elevated_outcome).
fn run_elevated(args: &str) -> Result<Result<u32, crate::elevate::Failure>, String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    Ok(crate::elevate::run_as_admin(&exe, args))
}

/// What the page says for the elevated step's outcome: its exit code, or why it never ran (in aLogs' language).
fn elevated_outcome(run: Result<u32, crate::elevate::Failure>) -> Result<(), String> {
    elevated_outcome_in(run, alogs_i18n::language())
}

/// [`elevated_outcome`] in a language (English for app.log). The texts are system.json's driver.*; a test makes sure
/// each is there.
fn elevated_outcome_in(run: Result<u32, crate::elevate::Failure>, lang: &str) -> Result<(), String> {
    use crate::elevate::Failure;
    let say = |id: &str, code: u32| alogs_i18n::fill(&alogs_i18n::lookup(lang, id).unwrap_or_else(|| id.to_string()), &[("code", &code)]);
    match run {
        Ok(0) => Ok(()),
        Err(Failure::Declined) => Err(say("driver.failed.declined", 0)),
        Ok(code) => Err(say("driver.failed.code", code)),
        Err(Failure::NotStarted(code)) => Err(say("driver.failed.not_started", code)),
    }
}

/// `alogs-app.exe --hidhide remove`, run elevated (by the app, or the NSIS uninstaller); returns the exit code.
pub fn admin_task(args: &[String]) -> i32 {
    let result = match args.first().map(String::as_str) {
        Some("remove") => remove(),
        _ => Err(0),
    };
    match result {
        Ok(()) => 0,
        Err(code) => code.max(1) as i32,
    }
}

/// Take HidHide off every class when its service is gone or going (an interrupted removal, or another HidHide
/// uninstaller): left there, no device of those classes starts after the next restart.
fn clear_orphaned_filters() -> Result<(), u32> {
    if service_ok() {
        return Ok(());
    }
    for class in FILTER_CLASSES {
        set_class_filter(class, false)?;
    }
    Ok(())
}

fn remove() -> Result<(), u32> {
    clear_orphaned_filters()?;
    if Path::new(NEFARIUS_DIR).exists() {
        return Ok(()); // the standalone HidHide is installed: leave its driver alone
    }
    // every filter off before the service goes: a filter without its service stops the whole class from starting
    for class in FILTER_CLASSES {
        set_class_filter(class, false)?;
    }
    unsafe {
        let set = SetupDiGetClassDevsW(null(), wide("ROOT").as_ptr(), null_mut(), DIGCF_ALLCLASSES);
        for index in root_devices() {
            let mut dev: SP_DEVINFO_DATA = std::mem::zeroed();
            dev.cbSize = std::mem::size_of::<SP_DEVINFO_DATA>() as u32;
            if SetupDiEnumDeviceInfo(set, index, &mut dev) != 0 {
                DiUninstallDevice(null_mut(), set, &dev, 0, null_mut());
            }
        }
        SetupDiDestroyDeviceInfoList(set);
        // the driver package in Windows' driver store (oemNN.inf)
        if let Ok(entries) = std::fs::read_dir(r"C:\Windows\INF") {
            for entry in entries.flatten() {
                let name = entry.file_name().to_string_lossy().to_string();
                if !(name.to_ascii_lowercase().starts_with("oem") && name.to_ascii_lowercase().ends_with(".inf")) {
                    continue;
                }
                let text: String = std::fs::read(entry.path()).unwrap_or_default().iter().filter(|&&b| b != 0).map(|&b| b as char).collect();
                if text.to_ascii_lowercase().contains("hidhide.sys") {
                    SetupUninstallOEMInfW(wide(&name).as_ptr(), SUOI_FORCEDELETE, null());
                }
            }
        }
        let scm = OpenSCManagerW(null(), null(), SC_MANAGER_CONNECT);
        if !scm.is_null() {
            let service = OpenServiceW(scm, wide("HidHide").as_ptr(), 0x0001_0000); // DELETE
            if !service.is_null() {
                DeleteService(service);
                CloseServiceHandle(service);
            }
            CloseServiceHandle(scm);
        }
    }
    if let Some(marker) = marker() {
        let _ = std::fs::remove_file(marker);
    }
    Ok(())
}

fn marker() -> Option<std::path::PathBuf> {
    std::env::var_os("ProgramData").map(|d| Path::new(&d).join(MARKER))
}

/// Indexes (in the ROOT device list) of root\HidHide devices.
fn root_devices() -> Vec<u32> {
    let mut found = Vec::new();
    unsafe {
        let set = SetupDiGetClassDevsW(null(), wide("ROOT").as_ptr(), null_mut(), DIGCF_ALLCLASSES);
        if set == INVALID_HANDLE_VALUE as isize {
            return found;
        }
        let mut index = 0;
        loop {
            let mut dev: SP_DEVINFO_DATA = std::mem::zeroed();
            dev.cbSize = std::mem::size_of::<SP_DEVINFO_DATA>() as u32;
            if SetupDiEnumDeviceInfo(set, index, &mut dev) == 0 {
                break;
            }
            let mut buf = vec![0u16; 512];
            if SetupDiGetDeviceRegistryPropertyW(set, &dev, SPDRP_HARDWAREID, null_mut(), buf.as_mut_ptr() as *mut u8, (buf.len() * 2) as u32, null_mut()) != 0
                && split_multi_sz(&buf).iter().any(|id| id.eq_ignore_ascii_case(HARDWARE_ID))
            {
                found.push(index);
            }
            index += 1;
        }
        SetupDiDestroyDeviceInfoList(set);
    }
    found
}

fn filter_on(class: &str) -> bool {
    let key = wide(&format!(r"SYSTEM\CurrentControlSet\Control\Class\{class}"));
    let mut buf = vec![0u16; 4096];
    let mut size = (buf.len() * 2) as u32;
    let read = unsafe {
        RegGetValueW(HKEY_LOCAL_MACHINE, key.as_ptr(), wide("UpperFilters").as_ptr(), RRF_RT_REG_MULTI_SZ, null_mut(), buf.as_mut_ptr() as *mut c_void, &mut size)
    };
    read == 0 && split_multi_sz(&buf[..(size as usize / 2)]).iter().any(|f| f.eq_ignore_ascii_case("HidHide"))
}

/// Take HidHide off a device class's upper filters (or, as earlier versions did, add it), keeping the class's other
/// filters. A class that isn't on this PC yet is skipped.
fn set_class_filter(class: &str, on: bool) -> Result<(), u32> {
    let key = wide(&format!(r"SYSTEM\CurrentControlSet\Control\Class\{class}"));
    let value = wide("UpperFilters");
    let mut opened: HKEY = null_mut();
    if unsafe { RegOpenKeyExW(HKEY_LOCAL_MACHINE, key.as_ptr(), 0, KEY_READ, &mut opened) } != 0 {
        return Ok(());
    }
    unsafe { RegCloseKey(opened) };
    let mut buf = vec![0u16; 4096];
    let mut size = (buf.len() * 2) as u32;
    let read = unsafe {
        RegGetValueW(HKEY_LOCAL_MACHINE, key.as_ptr(), value.as_ptr(), RRF_RT_REG_MULTI_SZ, null_mut(), buf.as_mut_ptr() as *mut c_void, &mut size)
    };
    let mut filters = if read == 0 { split_multi_sz(&buf[..(size as usize / 2)]) } else { Vec::new() };
    let has = filters.iter().any(|f| f.eq_ignore_ascii_case("HidHide"));
    if on == has {
        return Ok(());
    }
    if on {
        filters.push("HidHide".into());
    } else {
        filters.retain(|f| !f.eq_ignore_ascii_case("HidHide"));
    }
    let written = if filters.is_empty() {
        unsafe { RegDeleteKeyValueW(HKEY_LOCAL_MACHINE, key.as_ptr(), value.as_ptr()) }
    } else {
        let data = multi_sz(&filters);
        unsafe { RegSetKeyValueW(HKEY_LOCAL_MACHINE, key.as_ptr(), value.as_ptr(), REG_MULTI_SZ, data.as_ptr() as *const c_void, (data.len() * 2) as u32) }
    };
    if written != 0 { Err(written) } else { Ok(()) }
}

#[cfg(test)]
mod tests {
    use super::{decide, Cleanup, Found};

    const NONE: Found = Found { nefarius: false, root_device: false, filters: false, service: false };
    const OURS: Found = Found { nefarius: false, root_device: true, filters: true, service: true };

    /// Ours, Nefarius', none, already done, declined: asked once, never for Nefarius' own install.
    #[test]
    fn who_owns_it_and_what_was_said() {
        assert_eq!(decide(NONE, None), Cleanup::None);
        assert_eq!(decide(NONE, Some("declined")), Cleanup::None, "nothing left: nothing to offer");
        assert_eq!(decide(OURS, None), Cleanup::Ask, "ours, never asked: asked once");
        assert_eq!(decide(OURS, Some("declined")), Cleanup::Offer, "declined: the button, not a new ask");
        assert_eq!(decide(NONE, Some("done")), Cleanup::Done);
        assert_eq!(decide(OURS, Some("done")), Cleanup::Offer, "done but still there (a failed step): the button");
        let theirs = Found { nefarius: true, ..OURS };
        for record in [None, Some("declined"), Some("done")] {
            assert_eq!(decide(theirs, record), Cleanup::Theirs, "{record:?}");
        }
        assert_eq!(decide(Found { nefarius: true, ..NONE }, None), Cleanup::Theirs);
    }

    /// Any part of our install left counts: a half install, or a class filter left without its service (which would
    /// stop every device of that class at the next restart) most of all.
    #[test]
    fn any_part_left_is_ours_to_remove() {
        assert_eq!(decide(Found { root_device: true, ..NONE }, None), Cleanup::Ask);
        assert_eq!(decide(Found { filters: true, ..NONE }, None), Cleanup::Ask);
        assert_eq!(decide(Found { service: true, ..NONE }, None), Cleanup::Ask);
    }

    /// The elevated step's outcome, as the page says it: only the prompt's own No is "declined"; a failure to start
    /// (which the PowerShell version also called declined) says its error, and a failed removal its exit code.
    #[test]
    fn elevated_step_outcomes() {
        use crate::elevate::Failure;
        let elevated_outcome = |run| super::elevated_outcome_in(run, "en");
        assert_eq!(elevated_outcome(Ok(0)), Ok(()));
        let declined = elevated_outcome(Err(Failure::Declined)).unwrap_err();
        assert!(declined.contains("declined") && declined.contains("General Settings"), "{declined}");
        let failed = elevated_outcome(Ok(5)).unwrap_err();
        assert!(failed.contains("failed (code 5)") && !failed.contains("declined"), "{failed}");
        let not_started = elevated_outcome(Err(Failure::NotStarted(2))).unwrap_err();
        assert!(not_started.contains("couldn't start it: error 2") && !not_started.contains("declined"), "{not_started}");
        // every language has a text for each (never the id)
        for (lang, _) in alogs_i18n::LANGUAGES {
            for run in [Err(Failure::Declined), Ok(5), Err(Failure::NotStarted(2))] {
                let said = super::elevated_outcome_in(run, lang).unwrap_err();
                assert!(!said.starts_with("driver."), "{lang}: {said}");
            }
        }
    }

    /// Read-only: what this PC has.
    #[test]
    fn look_here() {
        let found = super::look();
        println!("{found:?} -> {:?} (never asked)", decide(found, None));
    }
}
