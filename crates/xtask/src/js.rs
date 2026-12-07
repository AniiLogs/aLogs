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
}
