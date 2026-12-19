//! Text onto the Windows clipboard ("Copy the link to my run"). Nothing here takes the focus or shows a window, and a
//! clipboard another program holds open is tried again for a moment, then left alone.

/// How often, and how long apart, a busy clipboard is tried: half a second in all.
const TRIES: u32 = 10;
const APART_MS: u64 = 50;

#[cfg(windows)]
pub fn set_text(text: &str) -> Result<(), String> {
    use windows_sys::Win32::Foundation::GlobalFree;
    use windows_sys::Win32::System::DataExchange::{CloseClipboard, EmptyClipboard, OpenClipboard, SetClipboardData};
    use windows_sys::Win32::System::Memory::{GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalUnlock};
    use windows_sys::Win32::UI::WindowsAndMessaging::{CreateWindowExW, DestroyWindow, HWND_MESSAGE};
    const CF_UNICODETEXT: u32 = 13;

    let error = |what: &str| format!("{what}: {}", std::io::Error::last_os_error());
    let wide: Vec<u16> = text.encode_utf16().chain([0]).collect();
    let class: Vec<u16> = "STATIC\0".encode_utf16().collect();
    // SAFETY: plain Win32 calls; every handle made here is released below, and the memory is Windows' once
    // SetClipboardData has taken it.
    unsafe {
        // The clipboard needs an owner window to be emptied and filled: a message-only one, never shown, gone again
        // right after (the text stays).
        let owner = CreateWindowExW(0, class.as_ptr(), std::ptr::null(), 0, 0, 0, 0, 0, HWND_MESSAGE, std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null());
        if owner.is_null() {
            return Err(error("no window for the clipboard"));
        }
        let mut open = false;
        for i in 0..TRIES {
            if i > 0 {
                std::thread::sleep(std::time::Duration::from_millis(APART_MS));
            }
            open = OpenClipboard(owner) != 0;
            if open {
                break;
            }
        }
        let done = if !open {
            Err(error("the clipboard is busy"))
        } else {
            let done = (|| {
                let memory = GlobalAlloc(GMEM_MOVEABLE, wide.len() * 2);
                if memory.is_null() {
                    return Err(error("no memory"));
                }
                let at = GlobalLock(memory).cast::<u16>();
                if at.is_null() {
                    let e = error("no memory");
                    GlobalFree(memory);
                    return Err(e);
                }
                std::ptr::copy_nonoverlapping(wide.as_ptr(), at, wide.len());
                GlobalUnlock(memory);
                if EmptyClipboard() == 0 || SetClipboardData(CF_UNICODETEXT, memory).is_null() {
                    let e = error("the clipboard took nothing");
                    GlobalFree(memory);
                    return Err(e);
                }
                Ok(())
            })();
            CloseClipboard();
            done
        };
        DestroyWindow(owner);
        done
    }
}

#[cfg(not(windows))]
pub fn set_text(_text: &str) -> Result<(), String> {
    Err("no clipboard here".into())
}
