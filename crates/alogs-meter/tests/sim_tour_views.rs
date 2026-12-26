//! The Gizmo tour's reading of real Gizmo screens, on this PC only: the views a tour kept (the meter's
//! `logs\screens\sim_gizmo_<time>_NN_allNN.jpg`) read by the real OCR helper with the icon cache's gizmo names, as
//! `sim_tour_names` reads them, and All's count read from the first view as the tour reads it. Players' pictures are
//! never in the repo, so this skips unless it is given them:
//! - ALOGS_SIM_GIZMO_VIEWS: the views' folder and file name start (e.g. `...\logs\screens\sim_gizmo_20261211_2235`);
//! - ALOGS_SIM_GIZMO_ICONS: the icon cache's icons.json, or an empty folder to extract a new cache there from the game;
//! - ALOGS_SIM_GIZMO_WANT (optional): the picks the run had, which both the rows read and All's count must come to;
//! - ALOGS_SIM_GIZMO_TEXT (optional): print each view's OCR text too;
//! - the OCR helper: app/ocr-helper/target/release/ocr-helper.exe, or ALOGS_OCR_HELPER.

use alogs_meter::edges::Edge;
use alogs_meter::sim_tour::{GIZMO_ALL_COUNT, GIZMO_ALL_SIZES, GIZMO_LIST, prep_gizmo_list, prep_gizmo_text, sim_count, sim_stitch, sim_view_names};
use alogs_pil::{Image, Mode};
use alogs_reader::ocr::{Ocr, Reader};
use indexmap::IndexMap;
use std::path::PathBuf;

fn helper() -> Option<PathBuf> {
    let p = std::env::var_os("ALOGS_OCR_HELPER")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../app/ocr-helper/target/release/ocr-helper.exe"));
    p.exists().then_some(p)
}

fn jpg(p: &std::path::Path) -> Image {
    let mut d = jpeg_decoder::Decoder::new(std::io::Cursor::new(std::fs::read(p).unwrap()));
    let px = d.decode().unwrap();
    let info = d.info().unwrap();
    Image::from_raw(Mode::Rgb, info.width as usize, info.height as usize, px)
}

fn read(ocr: &Ocr, im: Image) -> String {
    let mut c = IndexMap::new();
    c.insert("t".to_string(), im);
    ocr.read(&c, &IndexMap::new(), &IndexMap::new()).get("t").cloned().unwrap_or_default()
}

#[test]
fn saved_gizmo_views_read_whole() {
    let (Some(views), Some(icons), Some(exe)) = (std::env::var_os("ALOGS_SIM_GIZMO_VIEWS"), std::env::var_os("ALOGS_SIM_GIZMO_ICONS"), helper()) else {
        eprintln!("skipped: set ALOGS_SIM_GIZMO_VIEWS and ALOGS_SIM_GIZMO_ICONS, and build app/ocr-helper");
        return;
    };
    let mut icons = PathBuf::from(icons);
    if icons.is_dir() {
        assert!(alogs_reader::icons_extract::extract(&icons, None).unwrap(), "no game found");
        icons = icons.join("icons.json");
    }
    let views = PathBuf::from(views);
    let (dir, start) = (views.parent().unwrap().to_path_buf(), views.file_name().unwrap().to_string_lossy().into_owned());
    let mut files: Vec<PathBuf> = std::fs::read_dir(&dir)
        .unwrap()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.file_name().is_some_and(|n| n.to_string_lossy().starts_with(&start) && n.to_string_lossy().ends_with(".jpg")))
        .collect();
    files.sort();
    assert!(!files.is_empty(), "no views at {}", views.display());
    let meta: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(icons).unwrap()).unwrap();
    let names: Vec<(String, String)> = meta["sim_gizmos"].as_object().unwrap().iter().map(|(n, v)| (n.clone(), v[0].as_str().unwrap_or("").to_string())).collect();
    let layers: Vec<(String, String, i64)> = meta["sim_gizmo_layers"]
        .as_object()
        .map(|o| o.iter().map(|(n, v)| (n.clone(), v[0].as_str().unwrap_or("").to_string(), v[1].as_i64().unwrap_or(0))).collect())
        .unwrap_or_default();
    let ocr = Ocr::new(&exe).unwrap();
    let (mut rows, mut all): (Vec<String>, Option<i64>) = (vec![], None);
    for (i, f) in files.iter().enumerate() {
        let im = jpg(f);
        let (w, h) = (im.width as f64, im.height as f64);
        let u = w.min(h * 16.0 / 9.0);
        let (left, ux) = (Edge::Left.x(w, u), Edge::Middle.x(w, u));
        let k = u / 2000.0;
        if i == 0 {
            // as the tour does: a size a look, until two looks agree
            let c = GIZMO_ALL_COUNT;
            let crop = im.crop_i((left + u * c.0) as i64, (h * c.1) as i64, (left + u * c.2) as i64, (h * c.3) as i64);
            let mut reads: Vec<i64> = vec![];
            for look in 0..6 {
                let t = read(&ocr, prep_gizmo_text(&crop, k, GIZMO_ALL_SIZES[look % GIZMO_ALL_SIZES.len()]));
                if t.to_lowercase().contains("all")
                    && let Some(m) = regex::Regex::new(r"(\d{1,3})").unwrap().captures(&t)
                {
                    reads.push(m[1].parse().unwrap_or(0));
                }
                all = reads.iter().copied().find(|n| reads.iter().filter(|x| *x == n).count() >= 2);
                if all.is_some() {
                    break;
                }
            }
            eprintln!("All: {all:?} (reads {reads:?})");
        }
        let (x0, y0, x1, y1) = GIZMO_LIST;
        let view = im.crop_i((ux + u * x0) as i64, (h * y0) as i64, (ux + u * x1) as i64, (h * y1) as i64);
        if std::env::var_os("ALOGS_SIM_GIZMO_TEXT").is_some() {
            eprintln!("  text: {:?}", read(&ocr, prep_gizmo_list(&view, k)));
        }
        let got = sim_view_names(&view, k, &names, &layers, &ocr);
        eprintln!("{}: {got:?}", f.file_name().unwrap().to_string_lossy());
        rows = sim_stitch(&rows, &got);
    }
    eprintln!("{} picks: {rows:?}", sim_count(&rows));
    if let Some(want) = std::env::var("ALOGS_SIM_GIZMO_WANT").ok().and_then(|w| w.parse::<i64>().ok()) {
        assert_eq!(sim_count(&rows), want, "{rows:?}");
        assert_eq!(all, Some(want), "All's count");
    }
}
