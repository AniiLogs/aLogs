//! The window's contents grow and shrink with it: text, buttons and pictures, the plug-ins' own pages and the website
//! view alike, by the webviews' own zoom. Between the size it opens at and about twice that it stays at 100 %: there the
//! pages use the room for a second column first (ui/flow.js).

use std::sync::atomic::{AtomicU64, Ordering};
use tauri::{AppHandle, Emitter, Manager, Window};

/// Now, in thousandths.
static NOW: AtomicU64 = AtomicU64::new(1000);

/// How big things are in a window of this size (logical pixels).
fn of(w: f64, h: f64) -> f64 {
    let grown = (w / 1440.0).min(h / 860.0);
    let shrunk = (w / 980.0).min(h / 640.0);
    let scale = if grown > 1.0 { grown } else { shrunk.min(1.0) };
    (scale.clamp(0.8, 2.0) * 50.0).round() / 50.0     // in steps of 2 %, so dragging the edge doesn't zoom at every pixel
}

pub fn now() -> f64 {
    NOW.load(Ordering::Relaxed) as f64 / 1000.0
}

/// After the window changed size (or was made): its page's zoom, and the page told, to lay the website over it again.
pub fn fit(window: &Window) {
    let (Ok(size), Ok(dpi)) = (window.inner_size(), window.scale_factor()) else { return };
    if window.label() != "main" || size.width == 0 || size.height == 0 {
        return;     // minimized
    }
    let size = size.to_logical::<f64>(dpi);
    let scale = of(size.width, size.height);
    if NOW.swap((scale * 1000.0).round() as u64, Ordering::Relaxed) != (scale * 1000.0).round() as u64 {
        zoom(window.app_handle(), scale);
    }
    let _ = window.app_handle().emit_to("main", "scaled", scale);
}

fn zoom(app: &AppHandle, scale: f64) {
    for label in ["main", crate::site::LABEL] {
        if let Some(view) = app.get_webview(label) {
            let _ = view.set_zoom(scale);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::of;

    #[test]
    fn things_grow_with_the_window() {
        assert_eq!(of(980.0, 700.0), 1.0, "as it opens");
        assert_eq!(of(1440.0, 860.0), 1.0, "a second column first");
        assert!(of(760.0, 540.0) < 0.9, "the smallest it goes");
        assert!((1.15..1.3).contains(&of(1920.0, 1040.0)), "full screen at 1080p");
        assert_eq!(of(3840.0, 2080.0), 2.0, "full screen at 4K without Windows' scaling");
        assert_eq!(of(3000.0, 700.0), 1.0, "wide but low: nothing is pushed out of sight");
        let mut last = 0.0;
        for w in 760..3840 {
            let s = of(f64::from(w), f64::from(w) * 0.6);
            assert!(s >= last, "never smaller in a bigger window");
            last = s;
        }
    }
}
