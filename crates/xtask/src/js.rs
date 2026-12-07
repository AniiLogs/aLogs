//! The few places where the commands must write exactly what the Node scripts they replace wrote: JavaScript's idea
//! of white space (its `\s` and `trim()`), and `JSON.stringify(value, null, 1)`.

use serde::Serialize;

/// JavaScript's white space: what `\s` matches and `trim()` removes (ECMAScript's WhiteSpace and LineTerminator).
/// Not Rust's `char::is_whitespace`, which leaves out U+FEFF and takes U+0085.
pub fn is_space(c: char) -> bool {
    matches!(c, '\t' | '\n' | '\u{b}' | '\u{c}' | '\r' | ' ' | '\u{a0}' | '\u{1680}' | '\u{2000}'..='\u{200a}'
        | '\u{2028}' | '\u{2029}' | '\u{202f}' | '\u{205f}' | '\u{3000}' | '\u{feff}')
}

/// The same set inside a regex character class (`[...]`), for `\s`.
pub const SPACE_CLASS: &str = r"\t\n\x0B\x0C\r \x{a0}\x{1680}\x{2000}-\x{200a}\x{2028}\x{2029}\x{202f}\x{205f}\x{3000}\x{feff}";

/// `s.trim()`.
pub fn trim(s: &str) -> &str {
    s.trim_matches(is_space)
}

/// `JSON.stringify(value, null, 1)`: one space of indent a level.
pub fn stringify_indent_1<T: Serialize>(value: &T) -> String {
    let mut out = Vec::new();
    let mut ser = serde_json::Serializer::with_formatter(&mut out, serde_json::ser::PrettyFormatter::with_indent(b" "));
    value.serialize(&mut ser).expect("JSON");
    String::from_utf8(out).expect("JSON is UTF-8")
}

/// `text.length`: UTF-16 code units, the count JavaScript prints.
pub fn length(text: &str) -> usize {
    text.encode_utf16().count()
}

/// The calendar date (year, month, day, UTC) of a day counted from 1970-01-01 (Howard Hinnant's civil_from_days).
pub fn date(days: i64) -> (i64, i64, i64) {
    let z = days + 719_468;
    let (era, doe) = (z.div_euclid(146_097), z.rem_euclid(146_097));
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let (day, month) = (doy - (153 * mp + 2) / 5 + 1, if mp < 10 { mp + 3 } else { mp - 9 });
    (yoe + era * 400 + i64::from(month <= 2), month, day)
}

/// `new Date(ms).toISOString()`: "2026-12-07T05:50:31.123Z" for milliseconds since 1970.
pub fn iso(ms: u64) -> String {
    let (seconds, millis) = ((ms / 1000) as i64, ms % 1000);
    let (year, month, day) = date(seconds.div_euclid(86_400));
    let of_day = seconds.rem_euclid(86_400);
    format!("{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}.{millis:03}Z", of_day / 3600, of_day / 60 % 60, of_day % 60)
}

/// Now, in milliseconds since 1970 (`Date.now()`).
pub fn now_ms() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn space_is_javascripts() {
        for c in ['\t', '\n', '\r', ' ', '\u{a0}', '\u{feff}', '\u{2028}', '\u{3000}'] {
            assert!(is_space(c), "{c:?}");
        }
        assert!(!is_space('\u{85}'), "NEL is white space to Rust, not to JavaScript");
        assert_eq!(trim("\u{feff} \t a b \r\n"), "a b");
        let class = regex::Regex::new(&format!("^[{SPACE_CLASS}]+$")).unwrap();
        assert!(class.is_match("\t\n\u{b}\u{c}\r \u{a0}\u{1680}\u{2003}\u{2028}\u{2029}\u{202f}\u{205f}\u{3000}\u{feff}"));
        assert!(!class.is_match("\u{85}"));
    }

    /// The layout JSON.stringify(v, null, 1) gives: a space a level, `[]` and `{}` for empty ones, control characters
    /// as lower-case \u00xx, letters like é as they are (Node 24 gives this layout for these values; the proof on real
    /// data was patch-notes.js itself, written the same by both).
    #[test]
    fn stringify_is_json_stringify_with_one_space() {
        let v = json!([{ "a": "x \"y\" \\ \n\t\u{1f} é", "b": [], "c": {}, "d": [1, 2.5, true, null] }]);
        assert_eq!(stringify_indent_1(&v), "[\n {\n  \"a\": \"x \\\"y\\\" \\\\ \\n\\t\\u001f é\",\n  \"b\": [],\n  \"c\": {},\n  \"d\": [\n   1,\n   2.5,\n   true,\n   null\n  ]\n }\n]");
        assert_eq!(stringify_indent_1(&json!([])), "[]");
        assert_eq!(length("a\u{1f600}"), 3);
    }

    #[test]
    fn dates_as_to_iso_string() {
        assert_eq!(iso(0), "1970-01-01T00:00:00.000Z");
        assert_eq!(iso(1_796_622_631_123), "2026-12-07T05:50:31.123Z");
        assert_eq!(iso(1_709_251_199_999), "2024-02-29T23:59:59.999Z");
        assert_eq!(iso(4_102_444_800_000), "2100-01-01T00:00:00.000Z");
        assert_eq!(date(20_794), (2026, 12, 7));
    }
}
