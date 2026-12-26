//! The title a player wears on their Profile, from the line the game shows back to its ids in `show_title_data`.
//!
//! A title is one whole text (type 3), a first half (1), a second half (2) or both halves joined; six languages show
//! the second half first (`SHOW_TITLES_REVERT_LANGUAGES`). A friend's name can stand in the first half's place
//! ("Mira's Windspeaker"): of such a line only the second half's id is given, the name goes nowhere. The type 4 titles
//! are backgrounds and show no text.
//!
//! Only a sure id counts: a line two titles share, or one that could be another title, gives nothing.

use crate::gamewords::{GameText, fold_str, plain};
use std::collections::BTreeMap;

const PREFIX: i64 = 1;
const SUFFIX: i64 = 2;
const WHOLE: i64 = 3;
/// How the game joins a friend's name ({1}) and the second half ({0}).
const FRIEND_FORMAT: u32 = 1_147_745_725;
const REVERSED: [&str; 6] = ["es_ES", "fr_FR", "id_ID", "pt_PT", "th_TH", "vi_VN"];

/// One row of show_title_data: (id, titleType, titleText).
pub type Row = (i64, i64, u32);

pub struct Titles {
    pub language: String,
    /// The halves and wholes as shown, (id, text), and how a friend's name is joined.
    first: Vec<(i64, String)>,
    second: Vec<(i64, String)>,
    whole: Vec<(i64, String)>,
    format: String,
    /// The text as folded for matching -> the ids that show it (None: more than one title does).
    known: BTreeMap<Vec<char>, Option<Vec<i64>>>,
    /// Around a friend's name: what stands before and after it, for each second half.
    friend: Vec<(i64, Vec<char>, Vec<char>)>,
}

/// Both wordings of a text that goes by the player's gender: `{playerGender, select, female{A} other{B}}`.
fn wordings(s: &str) -> Vec<String> {
    let Some(at) = s.find("{playerGender") else { return vec![plain(s)] };
    let (mut depth, mut end) = (0, s.len());
    for (i, c) in s[at..].char_indices() {
        match c {
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    end = at + i + 1;
                    break;
                }
            }
            _ => {}
        }
    }
    let block = &s[at..end];
    let mut out: Vec<String> = Vec::new();
    for key in ["female{", "other{", " male{"] {
        let Some(k) = block.find(key) else { continue };
        let Some(v) = block[k + key.len()..].split('}').next() else { continue };
        for rest in wordings(&s[end..]) {
            let t = plain(&format!("{}{v}{rest}", &s[..at]));
            if !out.contains(&t) {
                out.push(t);
            }
        }
    }
    out
}

/// A text's letters for matching: folded, and letters OCR takes for one another made one (0, 6 and o; 1, i and l; the
/// Cyrillic letters that look like Latin ones; Thai without its small marks). Titles alike after that count as shared.
fn letters(s: &str) -> Vec<char> {
    fold_str(s)
        .into_iter()
        .filter(|c| !matches!(c, '\u{0e31}' | '\u{0e34}'..='\u{0e3a}' | '\u{0e47}'..='\u{0e4e}'))
        .map(|c| match c {
            '0' | '6' | 'о' => 'o',
            '1' | 'i' => 'l',
            '5' => 's',
            'œ' => 'æ',
            'а' => 'a',
            'в' => 'b',
            'е' => 'e',
            'к' => 'k',
            'м' => 'm',
            'н' => 'h',
            'р' => 'p',
            'с' => 'c',
            'т' => 't',
            'у' => 'y',
            'х' => 'x',
            '\u{0e33}' => '\u{0e32}',
            _ => c,
        })
        .collect()
}

/// About how wide a text is in the game's lettering, in heights of its size: to see whether a line was read whole.
pub fn width(s: &str) -> f64 {
    s.chars()
        .map(|c| match c {
            '\u{0e31}' | '\u{0e34}'..='\u{0e3a}' | '\u{0e47}'..='\u{0e4e}' | '\u{0300}'..='\u{036f}' => 0.0,
            '\u{1100}'..='\u{11ff}' | '\u{2e80}'..='\u{9fff}' | '\u{ac00}'..='\u{d7a3}' | '\u{f900}'..='\u{faff}' | '\u{ff01}'..='\u{ff60}' => 1.0,
            'i' | 'l' | 'j' | 't' | 'f' | 'r' | 'I' | '1' | '|' | ' ' | '.' | ',' | ':' | '\'' | '’' | '-' | '(' | ')' => 0.32,
            'm' | 'w' | 'M' | 'W' | 'ш' | 'щ' | 'ж' | 'ю' | 'Ш' | 'Щ' | 'Ж' | 'Ю' => 0.86,
            c if c.is_uppercase() => 0.68,
            _ => 0.56,
        })
        .sum()
}

/// Edits between two texts, given up above `most`.
fn distance(a: &[char], b: &[char], most: usize) -> usize {
    if a.len().abs_diff(b.len()) > most {
        return most + 1;
    }
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, x) in a.iter().enumerate() {
        let mut corner = row[0];
        row[0] = i + 1;
        for (j, y) in b.iter().enumerate() {
            let v = (corner + usize::from(x != y)).min(row[j] + 1).min(row[j + 1] + 1);
            corner = std::mem::replace(&mut row[j + 1], v);
        }
        if row.iter().all(|&v| v > most) {
            return most + 1;
        }
    }
    row[b.len()]
}

impl Titles {
    /// Every title the game can show in `language` (its code), from its table's rows and its text.
    pub fn new(rows: &[Row], text: &GameText, language: &str) -> Titles {
        let of = |kind: i64| -> Vec<(i64, String)> {
            rows.iter().filter(|r| r.1 == kind).flat_map(|r| text.get(r.2).map(wordings).unwrap_or_default().into_iter().map(|t| (r.0, t))).filter(|t| !t.1.is_empty()).collect()
        };
        let (first, second, whole) = (of(PREFIX), of(SUFFIX), of(WHOLE));
        let mut known: BTreeMap<Vec<char>, Option<Vec<i64>>> = BTreeMap::new();
        let mut add = |t: &str, ids: Vec<i64>| {
            let f = letters(t);
            if !f.is_empty() {
                known.entry(f).and_modify(|k| if k.as_ref() != Some(&ids) { *k = None }).or_insert(Some(ids));
            }
        };
        for (id, t) in first.iter().chain(&second).chain(&whole) {
            add(t, vec![*id]);
        }
        let reversed = REVERSED.contains(&language);
        for (a, p) in &first {
            for (b, s) in &second {
                add(&if reversed { format!("{s} {p}") } else { format!("{p} {s}") }, vec![*a, *b]);
            }
        }
        let mut friend = Vec::new();
        let format = text.get(FRIEND_FORMAT).map(plain).unwrap_or_default();
        if let Some((before, after)) = format.split_once("{1}") {
            for (id, s) in &second {
                friend.push((*id, letters(&before.replace("{0}", s)), letters(&after.replace("{0}", s))));
            }
        }
        Titles { language: language.to_string(), first, second, whole, format, known, friend }
    }

    /// Every title as the game shows it, with its ids (for tests: also those two titles share).
    pub fn shown(&self) -> Vec<(String, Vec<i64>)> {
        let mut out: Vec<(String, Vec<i64>)> = self.first.iter().chain(&self.second).chain(&self.whole).map(|(id, t)| (t.clone(), vec![*id])).collect();
        let reversed = REVERSED.contains(&self.language.as_str());
        for (a, p) in &self.first {
            for (b, s) in &self.second {
                out.push((if reversed { format!("{s} {p}") } else { format!("{p} {s}") }, vec![*a, *b]));
            }
        }
        out
    }

    /// The titles with a friend's name in them, as the game shows them.
    pub fn friends(&self, name: &str) -> Vec<(String, Vec<i64>)> {
        self.second.iter().map(|(id, s)| (self.format.replace("{0}", s).replace("{1}", name), vec![*id])).collect()
    }

    pub fn len(&self) -> usize {
        self.known.len()
    }
    pub fn is_empty(&self) -> bool {
        self.known.is_empty()
    }

    /// The ids of the title a line shows, when it is surely that one.
    pub fn read(&self, line: &str) -> Option<Vec<i64>> {
        let got = letters(line);
        if let Some(ids) = self.known.get(&got) {
            return ids.clone();
        }
        // one letter in ten may be misread, and then every other title has to be two more away
        let most = got.len() / 10;
        let mut near: Vec<(usize, &Option<Vec<i64>>)> = self.known.iter().map(|(t, ids)| (distance(&got, t, most + 2), ids)).filter(|d| d.0 <= most + 2).collect();
        near.sort_by_key(|d| d.0);
        let Some(&(d, ids)) = near.first() else { return self.friends_title(&got) };
        // (a friend named almost like a first half reads like that title)
        if d > 0 && self.friend.iter().any(|(_, a, b)| got.len() > a.len() + b.len() && got.starts_with(a) && got.ends_with(b)) {
            return self.friends_title(&got);
        }
        if d > most || near.iter().any(|n| n.0 < d + 2 && n.1 != ids) {
            return None;
        }
        ids.clone()
    }

    /// The second half's id of a line that begins (or ends) with a friend's name. What stands in the name's place must
    /// look like no first half, or it could be one misread, and the whole line like no other title.
    fn friends_title(&self, got: &[char]) -> Option<Vec<i64>> {
        let fits = |f: &&(i64, Vec<char>, Vec<char>)| got.len() > f.1.len() + f.2.len() && got.starts_with(&f.1) && got.ends_with(&f.2);
        let longest = self.friend.iter().filter(fits).map(|f| f.1.len() + f.2.len()).max()?;
        let mut of: Vec<&(i64, Vec<char>, Vec<char>)> = self.friend.iter().filter(fits).filter(|f| f.1.len() + f.2.len() == longest).collect();
        of.dedup_by_key(|f| f.0);
        let [(id, before, after)] = of[..] else { return None };
        let name = &got[before.len()..got.len() - after.len()];
        let half = self.second.iter().filter(|s| s.0 == *id).map(|s| letters(&s.1)).find(|s| before.starts_with(s) || after.ends_with(s))?;
        // (the name with the letters that join it: a first half may end in the same ones)
        let joined = if after.ends_with(&half) { &got[..got.len() - half.len()] } else { &got[half.len()..] };
        let like = |a: &[char], b: &[char]| {
            let most = a.len().max(b.len()) / 2;
            distance(a, b, most) <= most
        };
        let known = |t: &Vec<char>| like(name, t) || like(joined, t);
        if self.first.iter().any(|(_, t)| known(&letters(t))) {
            return None;
        }
        let most = (got.len() / 4).max(2);
        (!self.known.keys().any(|t| distance(got, t, most) <= most)).then(|| vec![*id])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn game(texts: &[(u32, &str)]) -> GameText {
        let p = std::env::temp_dir().join(format!("alogs-titles-{}-{}.json", std::process::id(), texts.len()));
        let j: serde_json::Map<String, serde_json::Value> = texts.iter().map(|(k, v)| (k.to_string(), serde_json::Value::from(*v))).collect();
        std::fs::write(&p, serde_json::Value::Object(j).to_string()).unwrap();
        let t = GameText::from_dump(&p).unwrap();
        let _ = std::fs::remove_file(&p);
        t
    }

    const ROWS: [Row; 8] = [(1, 0, 9), (1001, 1, 10), (1002, 2, 11), (1003, 2, 12), (1004, 2, 13), (2002, 3, 14), (2050, 4, 15), (1005, 1, 16)];

    #[test]
    fn halves_wholes_and_what_stays_unsaid() {
        let t = game(&[
            (9, "None"), (10, "Gale-\u{200b}Chasing"), (11, "Windspeaker"), (12, "{playerGender, select, female{Heroine} other{Hero}}"), (13, "Windspeaker"),
            (14, "Moon Farmer"), (15, "Picture"), (16, "Unwavering"), (FRIEND_FORMAT, "{1}\u{2019}s {0}"),
        ]);
        let en = Titles::new(&ROWS, &t, "en");
        assert_eq!(en.read("Moon Farmer"), Some(vec![2002]));
        assert_eq!(en.read("gale chasing"), Some(vec![1001]), "a first half alone");
        assert_eq!(en.read("Gale-Chasing Heroine"), Some(vec![1001, 1003]), "both halves, either gender");
        assert_eq!(en.read("Unwavering Hero"), Some(vec![1005, 1003]));
        assert_eq!(en.read("Unwavehng Heroine"), None, "two letters off is too many for a line this short, and no friend");
        assert_eq!(en.read("Gale-Chasihg Heroine"), Some(vec![1001, 1003]), "one letter misread");
        assert_eq!(en.read("Windspeaker"), None, "two titles show it");
        assert_eq!(en.read("Mira\u{2019}s Hero"), Some(vec![1003]), "a friend's name: the second half alone");
        assert_eq!(en.read("Mira\u{2019}s Windspeaker"), None, "a friend's name, and two titles show the rest");
        assert_eq!(en.read("Unwavering\u{2019}s Hero"), None, "a friend named like a first half");
        assert_eq!(en.read("Picture"), None, "shown as a picture, never as text");
        assert_eq!(en.read(""), None);
        let fr = Titles::new(&ROWS, &t, "fr_FR");
        assert_eq!(fr.read("Hero Unwavering"), Some(vec![1005, 1003]), "the second half first, the ids in the table's order");
        assert_eq!(fr.read("Unwavering Hero"), None);
    }
}
