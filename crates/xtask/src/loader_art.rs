//! `cargo xtask loader-art`: builds the updating window's loader art from the app's ui/img/alogs-loader.svg
//! (crates/alogs-app; the same art as the site's). The app's security policy (tauri.conf.json csp) lets no page fetch
//! the SVG and no inline <style> or style="" apply, so the SVG's styles go to ui/alogs-loader.css (each buff's
//! style="--n:K" becomes class n-K) and its markup into ui/alogs-loader-art.js. Run after changing the SVG.
//! app/loader-art.mjs until Dec 2026; the two files are the same, byte for byte, but for the line naming what wrote
//! them.

use std::collections::BTreeSet;

use regex::Regex;

use crate::paths::Paths;
use crate::{js, Result};

const WROTE: &str = "Generated from img/alogs-loader.svg by `cargo xtask loader-art` - edit the SVG, then run it.";

/// What the two files hold.
pub struct Art {
    pub css: String,
    pub js: String,
    /// for the line the command prints: the markup's length (as JavaScript counts it) and how many buffs
    pub markup_length: usize,
    pub buffs: usize,
}

pub fn build(svg: &str) -> Result<Art> {
    let space = js::SPACE_CLASS;
    let style = Regex::new(&format!(r"(?s)<style>(.*?)</style>[{space}]*")).unwrap();
    let css = style.captures(svg).map(|found| found[1].to_string()).filter(|css| !css.is_empty())
        .ok_or("alogs-loader.svg has no <style>")?;
    let markup = style.replace(svg, "");                                             // the first one, as it's the only one
    let markup = Regex::new(&format!(r"<\?xml[^>]*>[{space}]*")).unwrap().replace(&markup, "");
    let mut buffs = BTreeSet::new();                                                  // sorted as text, as the script sorted them
    let markup = Regex::new(r#"class="([^"]*)" style="--n:([0-9]+)""#).unwrap().replace_all(&markup, |found: &regex::Captures| {
        buffs.insert(found[2].to_string());
        format!(r#"class="{} n-{}""#, &found[1], &found[2])
    });
    if markup.contains("style=\"") {
        return Err("alogs-loader.svg has a style attribute this doesn't handle".into());
    }
    let classes: Vec<String> = buffs.iter().map(|n| format!(".alogs-loader .n-{n}{{--n:{n}}}")).collect();
    Ok(Art {
        css: format!("/* {WROTE} */\n{}\n{}\n", js::trim(&css), classes.join("\n")),
        js: format!("// {WROTE}\nwindow.ALOGS_LOADER_SVG = {};\n", serde_json::to_string(js::trim(&markup)).expect("JSON")),
        markup_length: js::length(&markup),
        buffs: buffs.len(),
    })
}

pub fn run(paths: &Paths) -> Result<()> {
    let ui = paths.krate().join("ui");
    let art = build(&crate::read(&ui.join("img").join("alogs-loader.svg"))?)?;
    crate::write(&ui.join("alogs-loader.css"), &art.css)?;
    crate::write(&ui.join("alogs-loader-art.js"), &art.js)?;
    println!("loader art: {} bytes of markup, {} buffs", art.markup_length, art.buffs);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The app's loader CSS and markup are what this writes from the SVG as it is.
    #[test]
    fn the_committed_loader_art_is_the_svgs() {
        let ui = Paths::here().krate().join("ui");
        let read = |name: &str| crate::read(&ui.join(name)).unwrap().replace("\r\n", "\n");
        let art = build(&read("img/alogs-loader.svg")).unwrap();
        let stale = "isn't what img/alogs-loader.svg gives: run `cargo xtask loader-art`";
        assert!(art.css == read("alogs-loader.css"), "crates/alogs-app/ui/alogs-loader.css {stale}");
        assert!(art.js == read("alogs-loader-art.js"), "crates/alogs-app/ui/alogs-loader-art.js {stale}");
        assert!(art.buffs > 0 && art.markup_length > 1000);
    }

    #[test]
    fn styles_become_classes() {
        let svg = "<?xml version=\"1.0\"?>\n<svg>\n<style>\n .a{fill:red}\n</style>\n \
            <g class=\"buff\" style=\"--n:10\"/><g class=\"buff b\" style=\"--n:2\"/><g class=\"buff\" style=\"--n:10\"/>\n</svg>\n";
        let art = build(svg).unwrap();
        assert_eq!(art.css, format!("/* {WROTE} */\n.a{{fill:red}}\n.alogs-loader .n-10{{--n:10}}\n.alogs-loader .n-2{{--n:2}}\n"));
        assert_eq!(art.js, format!("// {WROTE}\nwindow.ALOGS_LOADER_SVG = \"<svg>\\n<g class=\\\"buff n-10\\\"/><g class=\\\"buff b n-2\\\"/><g class=\\\"buff n-10\\\"/>\\n</svg>\";\n"));
        assert_eq!((art.buffs, art.markup_length), (2, "<svg>\n<g class=\"buff n-10\"/><g class=\"buff b n-2\"/><g class=\"buff n-10\"/>\n</svg>\n".len()));
        assert!(build("<svg/>").is_err(), "no <style>");
        assert!(build("<svg><style>.a{}</style><g style=\"fill:red\"/></svg>").is_err(), "a style attribute left over");
    }
}
