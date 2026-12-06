//! A short silent clip of the game, as an MP4: the app's shared picture read by a reader of its own (its own slot, so
//! the meter's looks don't wait for it), at the screen's own size (a 4K screen's averaged down to 1920 on the graphics
//! card), FPS pictures a second, encoded by Windows itself (Media Foundation's H.264, on the graphics card's own encoder
//! where there is one) as it goes. Nothing is held in memory but the picture being encoded.

use crate::shared::SharedCapture;
use alogs_pil::Image;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

/// Pictures a second: 20, so a hit's numbers show in more than a picture or two (the owner, 5 Dec: 960x540 at 10 a
/// second, 1.5 Mbit/s, was too blurred to see what goes on).
pub const FPS: u32 = 20;
/// Bits a second for a clip of `w` x `h`: about 0.15 bits a pixel, 6.2 Mbit/s at 1080p (10 s about 7.7 MB), at most
/// 8 Mbit/s (10 MB, the site's limit), at least 3.
pub fn bitrate(w: usize, h: usize) -> u32 {
    ((w * h) as f64 * f64::from(FPS) * 0.15).clamp(3_000_000.0, 8_000_000.0) as u32
}
/// The shared capture's reader tag of the clips (0 the meter, 2 its hit watch, 3 its overlay).
const TAG: u32 = 4;

/// A finished clip.
#[derive(Clone, Debug, PartialEq)]
pub struct Clip {
    pub frames: u32,
    /// From its first picture to its last.
    pub seconds: f64,
}

/// A clip being recorded: `stop` ends it early (what there is by then is kept), `done` gives its result once.
pub struct Recording {
    stop: Arc<AtomicBool>,
    thread: Option<std::thread::JoinHandle<Result<Clip, String>>>,
}

impl Recording {
    /// Starts recording the game window `hwnd` to `path`, for `seconds`.
    pub fn start(hwnd: usize, path: PathBuf, seconds: f64) -> Recording {
        let stop = Arc::new(AtomicBool::new(false));
        let s = stop.clone();
        let (l, t, r, b) = crate::win::client_rect(hwnd);
        let shrink = shrink_for((r - l).max(0) as usize, (b - t).max(0) as usize);
        let mut cap = SharedCapture::new(TAG);
        let thread = std::thread::spawn(move || record(&path, seconds, &s, || cap.read_area(hwnd, (0.0, 0.0, 1.0, 1.0), shrink).map(|im| (cap.picture_time, im))));
        Recording { stop, thread: Some(thread) }
    }

    pub fn stop(&self) {
        self.stop.store(true, Ordering::Relaxed);
    }

    /// Is it written (or failed)?
    pub fn finished(&self) -> bool {
        self.thread.as_ref().is_none_or(|t| t.is_finished())
    }

    /// The result, waiting for it.
    pub fn take(&mut self) -> Result<Clip, String> {
        self.thread.take().map_or(Err("already taken".into()), |t| t.join().unwrap_or(Err("the recorder stopped".into())))
    }
}

impl Drop for Recording {
    fn drop(&mut self) {
        self.stop();
    }
}

/// How much the card averages the picture down (1 or 2): the screen's own size up to 2560 wide (1080p 1920x1080,
/// 1440p 2560x1440), halved above (4K 1920x1080, 3440x1440 1720x720).
pub fn shrink_for(w: usize, _h: usize) -> u8 {
    if w >= 2800 { 2 } else { 1 }
}

/// Records pictures (`look`: the picture's time and the picture, None when there is none yet) for `seconds`, or until
/// `stop`. Written beside `path` first: a reader never sees half a clip.
pub fn record(path: &Path, seconds: f64, stop: &AtomicBool, mut look: impl FnMut() -> Option<(f64, Image)>) -> Result<Clip, String> {
    let step = Duration::from_secs(1) / FPS;
    // (the time starts over once the encoder is ready: getting it can take a second on a slow PC)
    let mut begun = Instant::now();
    let part = path.with_extension("part.mp4");
    if let Some(d) = path.parent() {
        std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
    }
    let mut out: Option<enc::Writer> = None;
    let (mut first, mut last, mut frames) = (0.0, f64::NEG_INFINITY, 0u32);
    let mut next = begun;
    while !stop.load(Ordering::Relaxed) && begun.elapsed().as_secs_f64() < seconds {
        if let Some((t, im)) = look()
            && t > last
        {
            if out.is_none() {
                out = Some(enc::Writer::new(&part, im.width & !1, im.height & !1)?);
                begun = Instant::now();
                next = begun;
                first = t;
            }
            // (a picture of another size, the window resized: left out)
            if out.as_mut().unwrap().write(&im, t - first)? {
                last = t;
                frames += 1;
            }
        }
        next += step;
        let now = Instant::now();
        if next > now {
            std::thread::sleep(next - now);
        } else {
            next = now;
        }
    }
    let Some(out) = out else { return Err("no picture of the game came".into()) };
    if let Err(e) = out.finish() {
        let _ = std::fs::remove_file(&part);
        return Err(e);
    }
    std::fs::rename(&part, path).map_err(|e| e.to_string())?;
    Ok(Clip { frames, seconds: last - first })
}

/// An RGB image's `w` x `h` (both even) as NV12 (BT.601, limited range).
pub fn nv12(im: &Image, w: usize, h: usize) -> Vec<u8> {
    let mut out = vec![0u8; w * h * 3 / 2];
    let (ys, uvs) = out.split_at_mut(w * h);
    let stride = im.width * 3;
    for y in 0..h {
        let row = &im.data[y * stride..y * stride + w * 3];
        for (p, o) in row.chunks_exact(3).zip(&mut ys[y * w..(y + 1) * w]) {
            let (r, g, b) = (i32::from(p[0]), i32::from(p[1]), i32::from(p[2]));
            *o = (((66 * r + 129 * g + 25 * b + 128) >> 8) + 16) as u8;
        }
    }
    for y in 0..h / 2 {
        let (a, b) = (&im.data[2 * y * stride..], &im.data[(2 * y + 1) * stride..]);
        for x in 0..w / 2 {
            let c = |k: usize| (i32::from(a[6 * x + k]) + i32::from(a[6 * x + 3 + k]) + i32::from(b[6 * x + k]) + i32::from(b[6 * x + 3 + k]) + 2) >> 2;
            let (r, g, bl) = (c(0), c(1), c(2));
            uvs[y * w + 2 * x] = (((-38 * r - 74 * g + 112 * bl + 128) >> 8) + 128) as u8;
            uvs[y * w + 2 * x + 1] = (((112 * r - 94 * g - 18 * bl + 128) >> 8) + 128) as u8;
        }
    }
    out
}

#[cfg(windows)]
mod enc {
    use super::{FPS, bitrate, nv12};
    use alogs_pil::Image;
    use std::path::Path;
    use windows::Win32::Media::MediaFoundation::*;
    use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx, CoUninitialize};
    use windows::core::HSTRING;

    /// The MP4 being written, on the thread that made it.
    pub struct Writer {
        sink: Option<IMFSinkWriter>,
        stream: u32,
        w: usize,
        h: usize,
    }

    fn says(what: &'static str) -> impl Fn(windows::core::Error) -> String {
        move |e| format!("{what}: {e}")
    }

    fn pair(a: u32, b: u32) -> u64 {
        u64::from(a) << 32 | u64::from(b)
    }

    impl Writer {
        pub fn new(path: &Path, w: usize, h: usize) -> Result<Writer, String> {
            unsafe {
                let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
                if let Err(e) = MFStartup(MF_VERSION, MFSTARTUP_NOSOCKET) {
                    CoUninitialize();
                    return Err(format!("Windows' media parts are missing: {e}"));
                }
            }
            // (dropped from here on, it shuts Media Foundation down again)
            let mut me = Writer { sink: None, stream: 0, w, h };
            unsafe {
                // the graphics card's encoder where Windows has one (no CPU, and better at the same size), else Windows' own
                let mut attrs: Option<IMFAttributes> = None;
                MFCreateAttributes(&mut attrs, 1).map_err(says("the clip's settings"))?;
                let attrs = attrs.ok_or("the clip's settings")?;
                attrs.SetUINT32(&MF_READWRITE_ENABLE_HARDWARE_TRANSFORMS, 1).map_err(says("the clip's settings"))?;
                let sink = MFCreateSinkWriterFromURL(&HSTRING::from(path.as_os_str()), None, &attrs).map_err(says("the clip's file"))?;
                let kind = |sub: &windows::core::GUID| -> windows::core::Result<IMFMediaType> {
                    let t = MFCreateMediaType()?;
                    t.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video)?;
                    t.SetGUID(&MF_MT_SUBTYPE, sub)?;
                    t.SetUINT32(&MF_MT_INTERLACE_MODE, MFVideoInterlace_Progressive.0 as u32)?;
                    t.SetUINT64(&MF_MT_FRAME_SIZE, pair(w as u32, h as u32))?;
                    t.SetUINT64(&MF_MT_FRAME_RATE, pair(FPS, 1))?;
                    t.SetUINT64(&MF_MT_PIXEL_ASPECT_RATIO, pair(1, 1))?;
                    Ok(t)
                };
                let out = kind(&MFVideoFormat_H264).map_err(says("the clip's format"))?;
                out.SetUINT32(&MF_MT_AVG_BITRATE, bitrate(w, h)).map_err(says("the clip's format"))?;
                // High profile: the same bits give a sharper picture than the default (Baseline)
                out.SetUINT32(&MF_MT_MPEG2_PROFILE, eAVEncH264VProfile_High.0 as u32).map_err(says("the clip's format"))?;
                me.stream = sink.AddStream(&out).map_err(says("the H.264 encoder"))?;
                let input = kind(&MFVideoFormat_NV12).map_err(says("the clip's format"))?;
                sink.SetInputMediaType(me.stream, &input, None).map_err(says("the H.264 encoder"))?;
                sink.BeginWriting().map_err(says("the H.264 encoder"))?;
                me.sink = Some(sink);
            }
            Ok(me)
        }

        /// One picture, `t` seconds into the clip; false when it isn't the clip's size.
        pub fn write(&mut self, im: &Image, t: f64) -> Result<bool, String> {
            if im.width & !1 != self.w || im.height & !1 != self.h {
                return Ok(false);
            }
            let data = nv12(im, self.w, self.h);
            unsafe {
                let go = || -> windows::core::Result<()> {
                    let buffer = MFCreateMemoryBuffer(data.len() as u32)?;
                    let mut at = std::ptr::null_mut();
                    buffer.Lock(&mut at, None, None)?;
                    std::ptr::copy_nonoverlapping(data.as_ptr(), at, data.len());
                    buffer.Unlock()?;
                    buffer.SetCurrentLength(data.len() as u32)?;
                    let sample = MFCreateSample()?;
                    sample.AddBuffer(&buffer)?;
                    sample.SetSampleTime((t * 1e7) as i64)?;
                    sample.SetSampleDuration(10_000_000 / i64::from(FPS))?;
                    self.sink.as_ref().unwrap().WriteSample(self.stream, &sample)
                };
                go().map_err(says("a picture of the clip"))?;
            }
            Ok(true)
        }

        pub fn finish(mut self) -> Result<(), String> {
            unsafe { self.sink.take().unwrap().Finalize().map_err(says("the clip's end")) }
        }
    }

    impl Drop for Writer {
        fn drop(&mut self) {
            self.sink = None;
            unsafe {
                let _ = MFShutdown();
                CoUninitialize();
            }
        }
    }
}

#[cfg(not(windows))]
mod enc {
    use alogs_pil::Image;
    pub struct Writer;
    impl Writer {
        pub fn new(_: &std::path::Path, _: usize, _: usize) -> Result<Writer, String> {
            Err("only on Windows".into())
        }
        pub fn write(&mut self, _: &Image, _: f64) -> Result<bool, String> {
            Ok(false)
        }
        pub fn finish(self) -> Result<(), String> {
            Ok(())
        }
    }
}
