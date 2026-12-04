//! The skill icons read out of a real install (ALOGS_ICON_DIR: a folder to write the cache to).

use alogs_reader::icons::Icons;

#[test]
#[ignore = "reads the installed game"]
fn every_aniimo_has_its_core_skill_and_ultimate() {
    let dir = std::path::PathBuf::from(std::env::var("ALOGS_ICON_DIR").unwrap());
    std::fs::create_dir_all(&dir).unwrap();
    let t = std::time::Instant::now();
    if Icons::open(&dir).is_none() {
        assert_eq!(alogs_reader::icons_extract::extract(&dir, None), Ok(true));
    }
    let icons = Icons::open(&dir).unwrap();
    let n = |k: &str| icons.skills.iter().filter(|s| s.kind == k).count();
    println!("{} Core skills, {} Ultimates in {:.0} s", n("core"), n("ultimate"), t.elapsed().as_secs_f64());
    for s in icons.skills.iter().filter(|s| ["Tromber", "Dewple", "Turbo", "Somniwing"].contains(&s.aniimo.as_str())) {
        println!("{} {} {} {} {}", s.aniimo, s.kind, s.id, s.name, s.icon);
    }
    assert!(n("core") > 60 && n("ultimate") > 60);
}

/// Every fight picture in ALOGS_HUD_PICTURES, with labels.txt: "<picture> <circle 0-3> <x> <y> <r> <what it shows> <Aniimo>",
/// what it shows being seconds, - for none or ? when nobody looked; the circle is in shares of the 16:9 window.
#[test]
#[ignore = "needs real fight pictures"]
fn real_pictures() {
    let env = |k: &str| std::path::PathBuf::from(std::env::var(k).unwrap());
    let dir = env("ALOGS_HUD_PICTURES");
    let icons = Icons::open(&env("ALOGS_ICON_DIR")).unwrap();
    let font = alogs_reader::gamefont::GameFont::open(&env("ALOGS_FONT_DIR"), alogs_reader::gamefont::FONT_NAME).unwrap();
    let digits = alogs_reader::cooldown::Digits::new(&font).unwrap();
    // every picture at the sizes people play at (their own size is listed too)
    let mut sizes = std::collections::BTreeMap::new();
    let mut bad = 0;
    for (w, h) in [(1920usize, 1080usize), (2560, 1440), (3840, 2160)] {
        let im_w = w;
        let (mut right, mut wrong, mut missed, mut none_wrong, mut numbers, mut named, mut misnamed, mut both, mut circles) = (0, 0, 0, 0, 0, 0, 0, 0, 0);
        let (mut digit_ms, mut icon_ms) = (0.0, 0.0);
        let mut last = (String::new(), None);
        for line in std::fs::read_to_string(dir.join("labels.txt")).unwrap().lines() {
            let p: Vec<&str> = line.split_whitespace().collect();
            if last.0 != p[0] {
                let im = alogs_pil::Image::open_png(&dir.join(p[0])).map(|i| i.convert(alogs_pil::Mode::Rgb));
                    if let Some(i) = &im {
                        *sizes.entry(i.size()).or_insert(0) += 1;
                    }
                    last = (p[0].to_string(), im.map(|i| if i.size() == (w, h) { i } else { i.resize(w, h, Some(alogs_pil::Filter::Bicubic)) }));
            }
            let im = last.1.as_ref().unwrap();
            let (w, h) = (im.width as f64, im.height as f64);
            let u = w.min(h * 16.0 / 9.0);
            let n = |i: usize| p[i].parse::<f64>().unwrap();
            let at = ((w - u) / 2.0 + u * n(2), h * n(3), u * n(4));
            circles += 1;
            let t = std::time::Instant::now();
            let secs = digits.seconds(im, at.0, at.1, at.2);
            digit_ms += t.elapsed().as_secs_f64() * 1000.0;
            numbers += i32::from(secs.is_some());
            if std::env::var_os("ALOGS_HUD_LIST").is_some() {
                println!("LIST {im_w} {} {} {}", p[0], p[1], secs.map_or("-".into(), |v| v.to_string()));
            }
            match (p[5].parse::<f64>().ok(), secs) {
                (Some(a), Some(b)) if (a - b).abs() < 0.01 => right += 1,
                (Some(_), Some(_)) => {
                    wrong += 1;
                    println!("WRONG {line}: read {secs:?}");
                }
                (Some(_), None) => missed += 1,
                (None, Some(_)) if p[5] == "-" => {
                    none_wrong += 1;
                    println!("NONE SHOWN {line}: read {secs:?}");
                }
                _ => {}
            }
            let t = std::time::Instant::now();
            let got = icons.skill(im, at, if p[1] == "3" { "ultimate" } else { "core" });
            icon_ms += t.elapsed().as_secs_f64() * 1000.0;
            if let Some((i, fit, lead)) = got
                && fit >= 0.65
                && lead >= 0.12
            {
                both += i32::from(secs.is_some());
                if p[6] != "?" {
                    let icon = &icons.skills[i].icon;
                    if icons.skills.iter().any(|s| s.icon == *icon && s.aniimo == p[6]) {
                        named += 1;
                    } else {
                        misnamed += 1;
                        println!("NAMED {line}: {} {} {fit:.2} {lead:.2}", icons.skills[i].aniimo, icons.skills[i].name);
                    }
                }
            }
        }
        println!("{w}x{h}: {circles} circles: {numbers} numbers read; of those checked by eye right {right}, wrong {wrong}, missed {missed}, read where none is shown {none_wrong}");
        println!("skill named by its icon: right {named}, wrong {misnamed}; a number and an icon in one circle: {both}");
        println!("{:.3} ms a number, {:.2} ms an icon", digit_ms / f64::from(circles), icon_ms / f64::from(circles));
        bad += wrong + none_wrong + misnamed;
    }
    println!("pictures by their own size, counted once a run: {sizes:?}");
    assert_eq!(bad, 0);
}
