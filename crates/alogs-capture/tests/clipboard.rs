//! The clipboard, in a window station that isn't the screen's: never the clipboard of whoever runs the tests.
#![cfg(windows)]

use windows_sys::Win32::Foundation::GENERIC_ALL;
use windows_sys::Win32::System::DataExchange::{CloseClipboard, GetClipboardData, OpenClipboard};
use windows_sys::Win32::System::Memory::{GlobalLock, GlobalUnlock};
use windows_sys::Win32::System::StationsAndDesktops::{CreateDesktopW, CreateWindowStationW, SetProcessWindowStation, SetThreadDesktop, GetProcessWindowStation, GetThreadDesktop, GetUserObjectInformationW, UOI_NAME};
use windows_sys::Win32::System::Threading::GetCurrentThreadId;
use windows_sys::Win32::UI::WindowsAndMessaging::{CreateWindowExW, HWND_MESSAGE};

/// A window to hold the clipboard with.
fn window() -> windows_sys::Win32::Foundation::HWND {
    let class: Vec<u16> = "STATIC\0".encode_utf16().collect();
    unsafe { CreateWindowExW(0, class.as_ptr(), std::ptr::null(), 0, 0, 0, 0, 0, HWND_MESSAGE, std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null()) }
}

fn own_clipboard() {
    let name: Vec<u16> = "alogs-clipboard-test\0".encode_utf16().collect();
    unsafe {
        let station = CreateWindowStationW(std::ptr::null(), 0, GENERIC_ALL, std::ptr::null());
        assert!(!station.is_null(), "{}", std::io::Error::last_os_error());
        assert_ne!(SetProcessWindowStation(station), 0, "{}", std::io::Error::last_os_error());
        // (unnamed: Windows gives the logon session's own hidden one, kept between runs; never the screen's WinSta0)
        let (mut name_of, mut n) = ([0u16; 64], 0);
        assert_ne!(GetUserObjectInformationW(GetProcessWindowStation().cast(), UOI_NAME, name_of.as_mut_ptr().cast(), 128, &mut n), 0);
        assert!(!String::from_utf16_lossy(&name_of).starts_with("WinSta0"), "this is the clipboard of whoever runs the tests");
        let desktop = CreateDesktopW(name.as_ptr(), std::ptr::null(), std::ptr::null(), 0, GENERIC_ALL, std::ptr::null());
        assert!(!desktop.is_null(), "{}", std::io::Error::last_os_error());
        assert_ne!(SetThreadDesktop(desktop), 0, "{}", std::io::Error::last_os_error());
    }
}

fn text() -> Option<String> {
    unsafe {
        assert_ne!(OpenClipboard(std::ptr::null_mut()), 0);
        let h = GetClipboardData(13);
        let out = (!h.is_null()).then(|| {
            let at = GlobalLock(h).cast::<u16>();
            let n = (0..).take_while(|i| *at.add(*i) != 0).count();
            let s = String::from_utf16_lossy(std::slice::from_raw_parts(at, n));
            GlobalUnlock(h);
            s
        });
        CloseClipboard();
        out
    }
}

#[test]
fn text_goes_on_the_clipboard_and_a_busy_one_is_given_up() {
    std::thread::spawn(|| {
        own_clipboard();
        alogs_capture::clipboard::set_text("https://aniilogs.app/lb/abcde").unwrap();
        assert_eq!(text().as_deref(), Some("https://aniilogs.app/lb/abcde"), "it stays once its window is gone");
        alogs_capture::clipboard::set_text("ランク → Д").unwrap();
        assert_eq!(text().as_deref(), Some("ランク → Д"));
        // held open by another window: given up after half a second, what was there stays
        let (held, go) = (std::sync::mpsc::channel(), std::sync::mpsc::channel());
        let desktop = unsafe { GetThreadDesktop(GetCurrentThreadId()) } as usize;
        let other = std::thread::spawn(move || unsafe {
            assert_ne!(SetThreadDesktop(desktop as _), 0);
            assert_ne!(OpenClipboard(window()), 0);
            held.0.send(()).unwrap();
            go.1.recv().unwrap();
            CloseClipboard();
        });
        held.1.recv().unwrap();
        let began = std::time::Instant::now();
        let e = alogs_capture::clipboard::set_text("not this").unwrap_err();
        assert!(e.contains("busy") && began.elapsed().as_secs_f64() < 2.0, "{e}");
        go.0.send(()).unwrap();
        other.join().unwrap();
        assert_eq!(text().as_deref(), Some("ランク → Д"));
    })
    .join()
    .unwrap();
}
