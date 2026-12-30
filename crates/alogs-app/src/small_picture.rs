//! A picture file (JPEG, PNG, WebP) made small: this wide at most, as a JPEG. Windows' own decoders read it, and shrink
//! it as they do, so that a big one never lies unpacked in memory.

use windows::core::Interface;
use windows::Win32::Graphics::Imaging::{
    CLSID_WICImagingFactory, GUID_WICPixelFormat24bppRGB, IWICBitmapSource, IWICImagingFactory, WICBitmapDitherTypeNone, WICBitmapInterpolationModeFant, WICBitmapPaletteTypeCustom,
    WICDecodeMetadataCacheOnDemand,
};
use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CoUninitialize, CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED};

/// Wider or higher than this is no picture of a screen.
const MOST: u32 = 16_384;

/// None: it isn't a picture.
pub fn small(bytes: &[u8], width: u32, quality: u8) -> Option<Vec<u8>> {
    let known = bytes.starts_with(b"\xff\xd8\xff") || bytes.starts_with(b"\x89PNG\r\n\x1a\n") || (bytes.len() > 16 && bytes.starts_with(b"RIFF") && &bytes[8..12] == b"WEBP");
    if !known {
        return None;
    }
    let (w, h, rgb) = unsafe {
        let mine = CoInitializeEx(None, COINIT_MULTITHREADED).is_ok();
        let read = pixels(bytes, width);
        if mine {
            CoUninitialize();
        }
        read?
    };
    let mut out = vec![];
    jpeg_encoder::Encoder::new(&mut out, quality).encode(&rgb, w as u16, h as u16, jpeg_encoder::ColorType::Rgb).ok()?;
    Some(out)
}

unsafe fn pixels(bytes: &[u8], width: u32) -> Option<(u32, u32, Vec<u8>)> {
    let factory: IWICImagingFactory = CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER).ok()?;
    let stream = factory.CreateStream().ok()?;
    stream.InitializeFromMemory(bytes).ok()?;
    let frame = factory.CreateDecoderFromStream(&stream, std::ptr::null(), WICDecodeMetadataCacheOnDemand).ok()?.GetFrame(0).ok()?;
    let (mut w, mut h) = (0u32, 0u32);
    frame.GetSize(&mut w, &mut h).ok()?;
    if w == 0 || h == 0 || w > MOST || h > MOST {
        return None;
    }
    let to = w.min(width);
    let high = ((h as f64 * to as f64 / w as f64).round() as u32).max(1);
    let scaler = factory.CreateBitmapScaler().ok()?;
    scaler.Initialize(&frame, to, high, WICBitmapInterpolationModeFant).ok()?;
    let converter = factory.CreateFormatConverter().ok()?;
    converter.Initialize(&scaler, &GUID_WICPixelFormat24bppRGB, WICBitmapDitherTypeNone, None, 0.0, WICBitmapPaletteTypeCustom).ok()?;
    let source: IWICBitmapSource = converter.cast().ok()?;
    let mut rgb = vec![0u8; to as usize * high as usize * 3];
    source.CopyPixels(std::ptr::null(), to * 3, &mut rgb).ok()?;
    Some((to, high, rgb))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Red on the left, blue on the right.
    pub fn a_picture(w: usize, h: usize) -> Vec<u8> {
        let rgb: Vec<u8> = (0..w * h).flat_map(|i| if i % w < w / 2 { [250, 10, 10] } else { [10, 10, 250] }).collect();
        let mut out = vec![];
        jpeg_encoder::Encoder::new(&mut out, 90).encode(&rgb, w as u16, h as u16, jpeg_encoder::ColorType::Rgb).unwrap();
        out
    }

    #[test]
    fn a_wide_picture_becomes_small_and_keeps_its_colours() {
        let (big, tiny) = (a_picture(3000, 1300), a_picture(300, 100));
        let s = small(&big, 960, 70).unwrap();
        assert!(s.starts_with(b"\xff\xd8\xff") && s.len() < big.len());
        let (w, h, rgb) = unsafe { let _ = CoInitializeEx(None, COINIT_MULTITHREADED); pixels(&s, 5000).unwrap() };
        assert_eq!((w, h), (960, 416));
        let at = |x: usize| { let i = (200 * 960 + x) * 3; (rgb[i], rgb[i + 2]) };
        assert!(at(100).0 > 220 && at(100).1 < 40 && at(860).0 < 40 && at(860).1 > 220, "{:?} {:?}", at(100), at(860));
        assert_eq!(unsafe { pixels(&small(&tiny, 960, 70).unwrap(), 5000).unwrap() }.0, 300, "never made bigger");
    }

    #[test]
    fn what_isnt_a_picture_is_none() {
        for bad in [&b""[..], b"<html>sign in</html>", b"\xff\xd8\xffnothing more", b"\x89PNG\r\n\x1a\n"] {
            assert!(small(bad, 960, 70).is_none());
        }
        assert!(small(&a_picture(640, 480)[..200], 960, 70).is_none());
    }
}
