//! Per-pixel alpha overlay windows (Windows layered windows, UpdateLayeredWindow): the whole window is one
//! premultiplied RGBA bitmap, so soft shadows blend into the game; fully transparent pixels let clicks through.
//! Port of aLogs B16 `bossbar/layered.py`, with the windows themselves (Tk made them there) and their mouse events.

use alogs_pil::{Image, Mode};
use std::cell::RefCell;

/// A mouse event on one of our windows: (window, kind, screen x, screen y).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mouse {
    Down,
    Move,
    Up,
    Double,
    Right,
    /// The wheel turned away from the user (up) or towards them (down).
    WheelUp,
    WheelDown,
}

thread_local! {
    static EVENTS: RefCell<Vec<(usize, Mouse, i32, i32)>> = const { RefCell::new(Vec::new()) };
}

/// The whole notches of the wheel in one message of `delta` (120 = one notch), with what earlier messages left in
/// `rest`: a finely stepped wheel or a touchpad sends many small parts of a notch, a quick turn several in one message.
/// A turn the other way starts afresh.
pub fn wheel_notches(rest: &mut i32, delta: i32) -> i32 {
    if rest.signum() * delta.signum() < 0 {
        *rest = 0;
    }
    *rest += delta;
    let notches = *rest / 120;
    *rest -= notches * 120;
    notches
}

/// The mouse events since the last call (the overlay's thread pumps messages in `pump`).
pub fn take_events() -> Vec<(usize, Mouse, i32, i32)> {
    EVENTS.with(|e| std::mem::take(&mut *e.borrow_mut()))
}

pub struct Layered {
    pub hwnd: usize,
    /// The picture in memory that Windows draws the window from, kept from one showing to the next while the window
    /// keeps its size (`imp::Surface`).
    surface: std::sync::Mutex<Option<imp::Surface>>,
}

/// A straight RGBA picture into Windows' own order with the alpha multiplied in (BGRA), as far as either goes; what
/// is left of `bgra` is cleared.
fn straight_into(bgra: &mut [u8], rgba: &[u8]) {
    for (o, p) in bgra.chunks_exact_mut(4).zip(rgba.chunks_exact(4)) {
        let a = u32::from(p[3]);
        // ImageChops.multiply(c, a): c * a / 255 rounded down
        let m = |c: u8| ((u32::from(c) * a) / 255) as u8;
        o.copy_from_slice(&[m(p[2]), m(p[1]), m(p[0]), p[3]]);
    }
    let done = bgra.len().min(rgba.len()) / 4 * 4;
    bgra[done..].fill(0);
}

/// A premultiplied RGBA picture into Windows' own order (BGRA), as `straight_into`.
fn premultiplied_into(bgra: &mut [u8], rgba: &[u8]) {
    for (o, p) in bgra.chunks_exact_mut(4).zip(rgba.chunks_exact(4)) {
        o.copy_from_slice(&[p[2], p[1], p[0], p[3]]);
    }
    let done = bgra.len().min(rgba.len()) / 4 * 4;
    bgra[done..].fill(0);
}

impl Layered {
    /// A new top-most, tool (no taskbar) overlay window, parked off screen.
    pub fn new() -> Option<Layered> {
        imp::create().map(|hwnd| Layered { hwnd, surface: std::sync::Mutex::new(None) })
    }

    /// Show an RGBA image as the whole window at screen (x, y).
    pub fn show(&self, image: &Image, x: i32, y: i32) -> bool {
        self.show_faded(image, x, y, 255)
    }

    /// `show` with the whole window at a strength (0-255, as `set_alpha`), in one step: a window that fades as it moves
    /// would otherwise be there at full strength for a moment at every step.
    pub fn show_faded(&self, image: &Image, x: i32, y: i32, alpha: i32) -> bool {
        let rgba = image.convert(Mode::Rgba);
        self.show_with(rgba.width as i32, rgba.height as i32, x, y, alpha, |bgra| straight_into(bgra, &rgba.data))
    }

    /// Show a premultiplied RGBA picture (tiny-skia's) as the whole window at screen (x, y).
    ///
    /// The picture goes straight into the memory Windows draws the window from, in one pass. (It was copied, its
    /// colours changed over in the copy, and the copy copied into memory made anew for every showing, which Windows
    /// hands over zeroed: three passes over a picture of 3 MB for a small map at 4K, up to thirty times a second.)
    pub fn show_premultiplied(&self, rgba: &[u8], w: i32, h: i32, x: i32, y: i32) -> bool {
        self.show_with(w, h, x, y, 255, |bgra| premultiplied_into(bgra, rgba))
    }

    fn show_with(&self, w: i32, h: i32, x: i32, y: i32, alpha: i32, fill: impl FnOnce(&mut [u8])) -> bool {
        let mut surface = self.surface.lock().unwrap_or_else(|e| e.into_inner());
        imp::show(self.hwnd, &mut surface, (w, h), (x, y), alpha.clamp(0, 255) as u8, fill)
    }

    /// Fade the whole window (0-255) without sending its bitmap again.
    pub fn set_alpha(&self, alpha: i32) -> bool {
        imp::set_alpha(self.hwnd, alpha.clamp(0, 255) as u8)
    }

    /// Off screen, through Windows itself. (The picture in memory is let go: a window off screen holds none.)
    pub fn park(&self) -> bool {
        *self.surface.lock().unwrap_or_else(|e| e.into_inner()) = None;
        imp::park(self.hwnd)
    }

    /// Clicks go to whatever is under the window (on), or the window takes them (off: to drag it).
    pub fn click_through(&self, on: bool) {
        imp::click_through(self.hwnd, on);
    }

    /// Out of (or back in) screen captures; true once Windows has it so. While parked: on Windows 10 the window loses
    /// its picture by it, until the next showing.
    pub fn hide_from_capture(&self, on: bool) -> bool {
        crate::win::hide_from_capture(self.hwnd, on)
    }
}

impl Drop for Layered {
    fn drop(&mut self) {
        *self.surface.lock().unwrap_or_else(|e| e.into_inner()) = None;
        imp::destroy(self.hwnd);
    }
}

/// Handle the windows' messages for a moment (the overlay's loop calls it every look).
pub fn pump() {
    imp::pump();
}

/// The window in front now.
pub fn foreground() -> usize {
    crate::win::imp_foreground()
}

/// The game in front again (a click on the alert): restored if minimized.
pub fn bring_back(hwnd: usize) {
    imp::bring_back(hwnd);
}

#[cfg(windows)]
mod imp {
    use super::{EVENTS, Mouse};
    use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, SIZE, WPARAM};
    use windows_sys::Win32::Graphics::Gdi::*;
    use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows_sys::Win32::UI::WindowsAndMessaging::*;

    const CLASS: &str = "aLogsOverlay";

    thread_local! {
        /// The window the wheel turned over last, and the part of a notch it has turned there so far.
        static WHEEL: std::cell::RefCell<(usize, i32)> = const { std::cell::RefCell::new((0, 0)) };
    }

    unsafe extern "system" fn proc_(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
        let kind = match m {
            WM_LBUTTONDOWN => Some(Mouse::Down),
            WM_MOUSEMOVE => Some(Mouse::Move),
            WM_LBUTTONUP => Some(Mouse::Up),
            WM_LBUTTONDBLCLK => Some(Mouse::Double),
            WM_RBUTTONUP => Some(Mouse::Right),
            _ => None,
        };
        if m == WM_MOUSEWHEEL {
            let notches = WHEEL.with(|r| {
                let mut r = r.borrow_mut();
                if r.0 != h as usize {
                    *r = (h as usize, 0); // another window
                }
                super::wheel_notches(&mut r.1, i32::from((w >> 16) as u16 as i16))
            });
            let mut p = POINT { x: 0, y: 0 };
            unsafe { GetCursorPos(&mut p) };
            let k = if notches > 0 { Mouse::WheelUp } else { Mouse::WheelDown };
            EVENTS.with(|e| e.borrow_mut().extend((0..notches.abs()).map(|_| (h as usize, k, p.x, p.y))));
            return 0;
        }
        if let Some(k) = kind {
            let mut p = POINT { x: 0, y: 0 };
            unsafe { GetCursorPos(&mut p) };
            EVENTS.with(|e| e.borrow_mut().push((h as usize, k, p.x, p.y)));
            if k == Mouse::Down {
                unsafe { windows_sys::Win32::UI::Input::KeyboardAndMouse::SetCapture(h) };
            } else if k == Mouse::Up {
                unsafe { windows_sys::Win32::UI::Input::KeyboardAndMouse::ReleaseCapture() };
            }
            return 0;
        }
        if m == WM_MOUSEACTIVATE {
            return MA_NOACTIVATE as LRESULT;
        }
        unsafe { DefWindowProcW(h, m, w, l) }
    }

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain([0]).collect()
    }

    pub fn create() -> Option<usize> {
        unsafe {
            let module = GetModuleHandleW(std::ptr::null());
            let class = wide(CLASS);
            let wc = WNDCLASSW { style: CS_DBLCLKS, lpfnWndProc: Some(proc_), cbClsExtra: 0, cbWndExtra: 0, hInstance: module, hIcon: std::ptr::null_mut(),
                hCursor: LoadCursorW(std::ptr::null_mut(), IDC_ARROW), hbrBackground: std::ptr::null_mut(), lpszMenuName: std::ptr::null(), lpszClassName: class.as_ptr() };
            RegisterClassW(&wc); // (already registered: fine)
            let title = wide("aLogs");
            let h = CreateWindowExW(WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_TOPMOST | WS_EX_NOACTIVATE, class.as_ptr(), title.as_ptr(), WS_POPUP,
                -32000, -32000, 1, 1, std::ptr::null_mut(), std::ptr::null_mut(), module, std::ptr::null());
            if h.is_null() {
                return None;
            }
            ShowWindow(h, SW_SHOWNOACTIVATE);
            Some(h as usize)
        }
    }

    /// A picture in memory that Windows draws a window from (a bitmap of 32 bits a pixel, top row first, in a
    /// device context of its own): BGRA with the alpha multiplied in.
    pub struct Surface {
        dc: HDC,
        bmp: HBITMAP,
        /// What the device context held before the bitmap (put back before both are let go).
        before: HGDIOBJ,
        pub(super) bits: *mut u8,
        w: i32,
        h: i32,
    }

    // SAFETY: Windows' handles to a device context and a bitmap of this process are good on any of its threads, as
    // long as two don't use them at once; the Mutex in `Layered` sees to that.
    unsafe impl Send for Surface {}

    impl Surface {
        fn new(screen: HDC, w: i32, h: i32) -> Option<Surface> {
            unsafe {
                let dc = CreateCompatibleDC(screen);
                if dc.is_null() {
                    return None;
                }
                let mut bmi: BITMAPINFO = std::mem::zeroed();
                bmi.bmiHeader = BITMAPINFOHEADER { biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32, biWidth: w, biHeight: -h, biPlanes: 1, biBitCount: 32,
                    biCompression: 0, biSizeImage: 0, biXPelsPerMeter: 0, biYPelsPerMeter: 0, biClrUsed: 0, biClrImportant: 0 };
                let mut bits: *mut core::ffi::c_void = std::ptr::null_mut();
                let bmp = CreateDIBSection(screen, &bmi, DIB_RGB_COLORS, &mut bits, std::ptr::null_mut(), 0);
                if bmp.is_null() || bits.is_null() {
                    if !bmp.is_null() {
                        DeleteObject(bmp);
                    }
                    DeleteDC(dc);
                    return None;
                }
                let before = SelectObject(dc, bmp);
                Some(Surface { dc, bmp, before, bits: bits.cast(), w, h })
            }
        }
    }

    impl Drop for Surface {
        fn drop(&mut self) {
            unsafe {
                SelectObject(self.dc, self.before);
                DeleteObject(self.bmp);
                DeleteDC(self.dc);
            }
        }
    }

    /// Shows a picture of w x h as the whole window at screen (x, y), at strength `alpha`: `fill` writes it (BGRA, its
    /// own alpha multiplied in) into the window's picture in memory, which is kept in `surface` for the next showing of
    /// that size.
    pub fn show(hwnd: usize, surface: &mut Option<Surface>, (w, h): (i32, i32), (x, y): (i32, i32), alpha: u8, fill: impl FnOnce(&mut [u8])) -> bool {
        if w <= 0 || h <= 0 {
            return false;
        }
        unsafe {
            let screen = GetDC(std::ptr::null_mut());
            if surface.as_ref().is_none_or(|s| s.w != w || s.h != h) {
                // (the old one first: two of a see-through map at 4K are 36 MB)
                *surface = None;
                *surface = Surface::new(screen, w, h);
            }
            let mut ok = false;
            if let Some(s) = surface.as_ref() {
                // SAFETY: the bitmap's own memory, w x h pixels of four bytes, which nothing else reads or writes
                // while the surface is borrowed
                fill(std::slice::from_raw_parts_mut(s.bits, w as usize * h as usize * 4));
                let blend = BLENDFUNCTION { BlendOp: 0, BlendFlags: 0, SourceConstantAlpha: alpha, AlphaFormat: 1 };
                let pt = POINT { x, y };
                let sz = SIZE { cx: w, cy: h };
                let src = POINT { x: 0, y: 0 };
                ok = UpdateLayeredWindow(hwnd as HWND, screen, &pt, &sz, s.dc, &src, 0, &blend, ULW_ALPHA) != 0;
            }
            ReleaseDC(std::ptr::null_mut(), screen);
            ok
        }
    }

    pub fn set_alpha(hwnd: usize, a: u8) -> bool {
        let blend = BLENDFUNCTION { BlendOp: 0, BlendFlags: 0, SourceConstantAlpha: a, AlphaFormat: 1 };
        unsafe { UpdateLayeredWindow(hwnd as HWND, std::ptr::null_mut(), std::ptr::null(), std::ptr::null(), std::ptr::null_mut(), std::ptr::null(), 0, &blend, ULW_ALPHA) != 0 }
    }

    pub fn park(hwnd: usize) -> bool {
        unsafe { SetWindowPos(hwnd as HWND, std::ptr::null_mut(), -32000, -32000, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE) != 0 }
    }

    pub fn click_through(hwnd: usize, on: bool) {
        unsafe {
            let style = GetWindowLongW(hwnd as HWND, GWL_EXSTYLE) as u32;
            let style = if on { style | WS_EX_TRANSPARENT | WS_EX_NOACTIVATE } else { style & !WS_EX_TRANSPARENT };
            SetWindowLongW(hwnd as HWND, GWL_EXSTYLE, style as i32);
        }
    }

    pub fn destroy(hwnd: usize) {
        unsafe { DestroyWindow(hwnd as HWND) };
    }

    pub fn pump() {
        unsafe {
            let mut msg: MSG = std::mem::zeroed();
            while PeekMessageW(&mut msg, std::ptr::null_mut(), 0, 0, PM_REMOVE) != 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
    }

    pub fn bring_back(hwnd: usize) {
        unsafe {
            if IsIconic(hwnd as HWND) != 0 {
                ShowWindow(hwnd as HWND, SW_RESTORE);
            }
            SetForegroundWindow(hwnd as HWND);
        }
    }
}

#[cfg(not(windows))]
mod imp {
    pub struct Surface;
    pub fn create() -> Option<usize> {
        None
    }
    pub fn show(_: usize, _: &mut Option<Surface>, _: (i32, i32), _: (i32, i32), _: u8, _: impl FnOnce(&mut [u8])) -> bool {
        false
    }
    pub fn set_alpha(_: usize, _: u8) -> bool {
        false
    }
    pub fn park(_: usize) -> bool {
        false
    }
    pub fn click_through(_: usize, _: bool) {}
    pub fn destroy(_: usize) {}
    pub fn pump() {}
    pub fn bring_back(_: usize) {}
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_picture_goes_into_windows_order_and_what_is_left_is_cleared() {
        // premultiplied: red and blue change places, nothing else
        let mut bgra = [9u8; 12];
        premultiplied_into(&mut bgra, &[10, 20, 30, 40, 1, 2, 3, 4]);
        assert_eq!(bgra, [30, 20, 10, 40, 3, 2, 1, 4, 0, 0, 0, 0], "a picture shorter than the window leaves the rest clear, not what an earlier showing left");
        // straight: each colour times the alpha, rounded down
        let mut bgra = [9u8; 8];
        straight_into(&mut bgra, &[255, 128, 0, 128, 10, 20, 30, 255, 7, 7, 7, 7]);
        assert_eq!(bgra, [0, 64, 128, 128, 30, 20, 10, 255], "a picture longer than the window is cut off");
    }

    #[cfg(windows)]
    #[test]
    fn a_window_keeps_its_picture_in_memory_while_its_size_stays() {
        // (off screen: nothing shows)
        let Some(w) = Layered::new() else { return };
        let picture = |n: usize| vec![0x80u8; n * 4];
        let at = || w.surface.lock().unwrap().as_ref().map(|s| s.bits as usize);
        assert!(w.show_premultiplied(&picture(40 * 30), 40, 30, -32000, -32000));
        let first = at();
        assert!(first.is_some());
        assert!(w.show_premultiplied(&picture(40 * 30), 40, 30, -32000, -32000));
        assert_eq!(at(), first, "the same size: the same memory");
        assert!(w.show_premultiplied(&picture(64 * 48), 64, 48, -32000, -32000));
        assert!(at().is_some());
        assert!(!w.show_premultiplied(&picture(0), 0, 10, -32000, -32000), "no picture, nothing shown");
        w.park();
        assert_eq!(at(), None, "parked: the memory is let go");
        assert!(w.show_premultiplied(&picture(40 * 30), 40, 30, -32000, -32000), "and shown again after");
    }

    #[cfg(windows)]
    fn affinity(w: &Layered) -> u32 {
        let mut a = 99;
        unsafe { windows_sys::Win32::UI::WindowsAndMessaging::GetWindowDisplayAffinity(w.hwnd as _, &mut a) };
        a
    }

    #[cfg(windows)]
    #[test]
    fn a_window_is_kept_out_of_captures_and_let_back_in() {
        use windows_sys::Win32::UI::WindowsAndMessaging::{GWL_EXSTYLE, GetWindowLongW};
        // (off screen: nothing shows)
        let Some(w) = Layered::new() else { return };
        w.click_through(true);
        let style = || unsafe { GetWindowLongW(w.hwnd as _, GWL_EXSTYLE) };
        let (before, picture) = (style(), vec![0x80u8; 40 * 30 * 4]);
        assert!(w.show_premultiplied(&picture, 40, 30, -32000, -32000));
        for (out, want) in [(true, 0x11), (true, 0x11), (false, 0), (true, 0x11)] {
            assert!(w.hide_from_capture(out), "out of captures: {out}");
            assert_eq!(affinity(&w), want);
            assert_eq!(style(), before, "still see-through, on top and clicked through");
            assert!(w.show_premultiplied(&picture, 40, 30, -32000, -32000), "and it can be drawn again");
            assert!(w.set_alpha(120));
        }
    }

    /// By hand (`cargo test -p alogs-capture --lib a_hidden_window_is_in_no -- --ignored --nocapture`): a small window
    /// at the screen's top left for about two seconds, in copies of the screen with the setting on and off.
    #[cfg(windows)]
    #[test]
    #[ignore]
    fn a_hidden_window_is_in_no_picture_of_the_screen() {
        use windows_sys::Win32::Graphics::Gdi::*;
        let Some(w) = Layered::new() else { return };
        w.click_through(true);
        // how many of its 60 x 60 px are in a copy of the screen, in its own colour
        let seen = || unsafe {
            std::thread::sleep(std::time::Duration::from_millis(250));
            pump();
            let screen = GetDC(std::ptr::null_mut());
            let mem = CreateCompatibleDC(screen);
            let bmp = CreateCompatibleBitmap(screen, 60, 60);
            let old = SelectObject(mem, bmp);
            BitBlt(mem, 0, 0, 60, 60, screen, 40, 40, SRCCOPY | CAPTUREBLT);
            let n = (0..3600).filter(|i| GetPixel(mem, i % 60, i / 60) == 0x00c8_14fa).count();
            SelectObject(mem, old);
            DeleteObject(bmp);
            DeleteDC(mem);
            ReleaseDC(std::ptr::null_mut(), screen);
            n
        };
        let picture: Vec<u8> = [0xfa, 0x14, 0xc8, 0xff].repeat(3600);
        let show = || assert!(w.show_premultiplied(&picture, 60, 60, 40, 40));
        show();
        let all = seen(); // (fewer than 3600 on a screen with display scaling)
        assert!(all >= 400, "in captures as made: {all}");
        w.park();
        assert!(w.hide_from_capture(true));
        show();
        assert_eq!(seen(), 0, "kept out");
        w.park();
        show();
        w.set_alpha(200);
        show();
        assert_eq!(seen(), 0, "still, after it was off screen and faded");
        w.park();
        assert!(w.hide_from_capture(false));
        show();
        assert_eq!(seen(), all, "and back in");
    }

    /// By hand (`cargo test --release -p alogs-capture --lib what_a_showing_costs -- --ignored --nocapture`): the
    /// processor time of showing a picture as it was done (copied, changed over, copied again into memory made anew)
    /// and as it is done now, for the corner map and the see-through map of a plug-in at 4K. Off screen.
    #[cfg(windows)]
    #[test]
    #[ignore]
    fn what_a_showing_costs() {
        use windows_sys::Win32::Foundation::{HWND, POINT, SIZE};
        use windows_sys::Win32::Graphics::Gdi::*;
        use windows_sys::Win32::UI::WindowsAndMessaging::{ULW_ALPHA, UpdateLayeredWindow};
        #[link(name = "kernel32")]
        unsafe extern "system" {
            fn GetCurrentThread() -> isize;
            fn QueryThreadCycleTime(thread: isize, cycles: *mut u64) -> i32;
        }
        let cycles = || {
            let mut c = 0u64;
            unsafe { QueryThreadCycleTime(GetCurrentThread(), &mut c) };
            c
        };
        let before = |hwnd: usize, rgba: &[u8], w: i32, h: i32| unsafe {
            let mut bgra = rgba.to_vec();
            for p in bgra.chunks_exact_mut(4) {
                p.swap(0, 2);
            }
            let screen = GetDC(std::ptr::null_mut());
            let mem = CreateCompatibleDC(screen);
            let mut bmi: BITMAPINFO = std::mem::zeroed();
            bmi.bmiHeader = BITMAPINFOHEADER { biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32, biWidth: w, biHeight: -h, biPlanes: 1, biBitCount: 32,
                biCompression: 0, biSizeImage: 0, biXPelsPerMeter: 0, biYPelsPerMeter: 0, biClrUsed: 0, biClrImportant: 0 };
            let mut bits: *mut core::ffi::c_void = std::ptr::null_mut();
            let bmp = CreateDIBSection(screen, &bmi, DIB_RGB_COLORS, &mut bits, std::ptr::null_mut(), 0);
            std::ptr::copy_nonoverlapping(bgra.as_ptr(), bits as *mut u8, bgra.len());
            let old = SelectObject(mem, bmp);
            let blend = BLENDFUNCTION { BlendOp: 0, BlendFlags: 0, SourceConstantAlpha: 255, AlphaFormat: 1 };
            UpdateLayeredWindow(hwnd as HWND, screen, &POINT { x: -32000, y: -32000 }, &SIZE { cx: w, cy: h }, mem, &POINT { x: 0, y: 0 }, 0, &blend, ULW_ALPHA);
            SelectObject(mem, old);
            DeleteObject(bmp);
            DeleteDC(mem);
            ReleaseDC(std::ptr::null_mut(), screen);
        };
        let Some(win) = Layered::new() else { return };
        let (t, c) = (std::time::Instant::now(), cycles());
        while t.elapsed().as_millis() < 200 {}
        let rate = (cycles() - c) as f64 / (t.elapsed().as_secs_f64() * 1000.0);
        for (what, w, h) in [("the corner map at 4K (740 x 740)", 740, 740), ("the see-through map at 4K (2376 x 1880)", 2376, 1880)] {
            let picture: Vec<u8> = (0..w * h * 4).map(|i| (i % 251) as u8).collect();
            let time = |f: &dyn Fn()| {
                f();
                let begun = cycles();
                (0..40).for_each(|_| f());
                (cycles() - begun) as f64 / rate / 40.0
            };
            let was = time(&|| before(win.hwnd, &picture, w, h));
            let is = time(&|| {
                win.show_premultiplied(&picture, w, h, -32000, -32000);
            });
            println!("  {what}: {was:.2} ms a showing as it was, {is:.2} ms now (this thread's processor time; what Windows does with it after is the same)");
        }
    }
}
