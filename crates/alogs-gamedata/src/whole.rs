//! The game's data file read the way the file itself says: its end names the root, each object its shape, and each shape its
//! keys, their kinds and where their values stand. Nothing is searched for and nothing guessed, so a table that mixes numbered and
//! named keys comes out whole too (`PmData`, which looks for the keys, gives empty rows there).

use alogs_pyval::{Dict, Value};
use std::path::Path;

/// The file ends with six sections of three numbers each, and where the root is.
const END: usize = 76;
/// Deeper than any of the game's tables.
const DEEPEST: u32 = 24;
const MOST_KEYS: u32 = 2_000_000;

pub struct Whole {
    d: Vec<u8>,
}

/// An object's fields: key, kind, and where the value is.
type Field = (Value, u8, usize);

impl Whole {
    pub fn open(path: &Path) -> std::io::Result<Whole> {
        Ok(Whole::from_bytes(std::fs::read(path)?))
    }

    pub fn from_bytes(d: Vec<u8>) -> Whole {
        Whole { d }
    }

    fn take<const N: usize>(&self, at: usize) -> Option<[u8; N]> {
        self.d.get(at..at.checked_add(N)?)?.try_into().ok()
    }

    fn u32(&self, at: usize) -> Option<u32> {
        self.take(at).map(u32::from_le_bytes)
    }

    fn text(&self, at: usize) -> Option<String> {
        let rest = self.d.get(at..)?;
        Some(String::from_utf8_lossy(&rest[..rest.iter().position(|b| *b == 0)?]).into_owned())
    }

    /// A number as the file writes it, and how many bytes it takes.
    fn number(&self, kind: u8, at: usize) -> Option<Value> {
        Some(match kind {
            0 => Value::Float(f64::from_le_bytes(self.take(at)?)),
            1 => Value::Int(i64::from(u8::from_le_bytes(self.take(at)?))),
            2 => Value::Int(i64::from(i8::from_le_bytes(self.take(at)?))),
            3 => Value::Int(i64::from(u16::from_le_bytes(self.take(at)?))),
            4 => Value::Int(i64::from(i16::from_le_bytes(self.take(at)?))),
            5 => Value::Int(i64::from(u32::from_le_bytes(self.take(at)?))),
            6 => Value::Int(i64::from(i32::from_le_bytes(self.take(at)?))),
            _ => return None,
        })
    }

    fn size(kind: u8) -> Option<usize> {
        [8, 1, 1, 2, 2, 4, 4].get(usize::from(kind)).copied()
    }

    fn fields(&self, object: usize) -> Option<Vec<Field>> {
        let shape = self.u32(object)? as usize;
        let (keys, kinds, places) = (self.u32(shape)? as usize, self.u32(shape + 4)? as usize, self.u32(shape + 8)? as usize);
        let (all, numbered) = (self.u32(keys + 5)?, self.u32(keys + 9)?);
        if all > MOST_KEYS || numbered > all {
            return None;
        }
        let (key_kind, place_kind) = (*self.d.get(keys + 4)?, *self.d.get(places)?);
        let (key_size, place_size) = (Whole::size(key_kind)?, Whole::size(place_kind)?);
        let (first, named) = (keys + 13, all - numbered);
        let names = first + numbered as usize * key_size;
        (0..all as usize)
            .map(|i| {
                let key = match i.checked_sub(all as usize - named as usize) {
                    None => self.number(key_kind, first + i * key_size)?,
                    Some(n) => Value::Str(self.text(self.u32(names + 4 * n)? as usize)?),
                };
                let (kind, entry) = (*self.d.get(kinds + i)?, places + 1 + i * place_size);
                let place = usize::try_from(self.number(place_kind, entry)?.as_i64()?).ok()?;
                // (one value for every object of this shape stands before its entry)
                Some(if kind >= 100 { (key, kind - 100, entry.checked_sub(place)?) } else { (key, kind, object.checked_add(place)?) })
            })
            .collect()
    }

    fn value(&self, kind: u8, at: usize, deep: u32) -> Option<Value> {
        match kind {
            0..=6 => self.number(kind, at),
            7 => self.text(self.u32(at)? as usize).map(Value::Str),
            8 if deep < DEEPEST => self.object(self.u32(at)? as usize, deep + 1),
            9 => self.d.get(at).map(|b| Value::Bool(*b != 0)),
            _ => None,
        }
    }

    fn object(&self, at: usize, deep: u32) -> Option<Value> {
        let mut out = Dict::new();
        for (key, kind, at) in self.fields(at)? {
            out.insert(key, self.value(kind, at, deep)?);
        }
        Some(Value::Dict(out))
    }

    /// A table by its name, whole. None: no such table, or not a file of this kind.
    pub fn table(&self, name: &str) -> Option<Value> {
        let root = self.u32(self.d.len().checked_sub(END)? + END - 4)? as usize;
        let (_, kind, at) = self.fields(root)?.into_iter().find(|f| matches!(&f.0, Value::Str(s) if s == name))?;
        self.value(kind, at, 0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A file like the game's, made by hand: the root with one table whose row has two numbered keys and a named one, and a value
    /// that all objects of a shape share.
    fn file() -> Vec<u8> {
        let mut d: Vec<u8> = b"\0row\0name\0Fist\0".to_vec();
        let (row, name, fist) = (1u32, 5u32, 10u32);
        let put = |d: &mut Vec<u8>, b: &[u8]| {
            let at = d.len() as u32;
            d.extend_from_slice(b);
            at
        };
        let keys = |kind: u8, all: u32, numbered: u32, rest: &[u8]| [&0u32.to_le_bytes()[..], &[kind], &all.to_le_bytes(), &numbered.to_le_bytes(), rest].concat();
        // the row: 101901 -> 7 (shared), 101902 -> true, name -> "Fist"
        let k = keys(5, 3, 2, &[101_901u32.to_le_bytes(), 101_902u32.to_le_bytes(), name.to_le_bytes()].concat());
        let k = put(&mut d, &k);
        let t = put(&mut d, &[101, 9, 7]);
        put(&mut d, &[7]);
        let o = put(&mut d, &[1, 2, 4, 5]); // (kind u8; the shared 7 stands two bytes before its entry, the others behind the object's shape)
        let shape = [k.to_le_bytes(), t.to_le_bytes(), o.to_le_bytes()].concat();
        let shape = put(&mut d, &shape);
        let object = [&shape.to_le_bytes()[..], &[1], &fist.to_le_bytes()].concat();
        let object = put(&mut d, &object);
        // the root: row -> that object
        let k = put(&mut d, &keys(1, 1, 0, &row.to_le_bytes()));
        let t = put(&mut d, &[8]);
        let o = put(&mut d, &[1, 4]);
        let shape = [k.to_le_bytes(), t.to_le_bytes(), o.to_le_bytes()].concat();
        let shape = put(&mut d, &shape);
        let root = [shape.to_le_bytes(), object.to_le_bytes()].concat();
        let root = put(&mut d, &root);
        d.extend_from_slice(&[0; END - 4]);
        d.extend_from_slice(&root.to_le_bytes());
        d
    }

    #[test]
    fn numbered_and_named_keys_in_one_row() {
        let t = Whole::from_bytes(file()).table("row").unwrap();
        let d = t.as_dict().unwrap();
        assert_eq!(d.iter().count(), 3);
        assert_eq!(d.get(&Value::Int(101_901)).and_then(Value::as_i64), Some(7));
        assert!(matches!(d.get(&Value::Int(101_902)), Some(Value::Bool(true))));
        assert!(matches!(d.get_str("name"), Some(Value::Str(s)) if s == "Fist"));
    }

    #[test]
    fn what_is_cut_off_or_isnt_there_is_nothing() {
        let whole = file();
        assert!(Whole::from_bytes(whole.clone()).table("rows").is_none());
        for n in 0..whole.len() {
            let _ = Whole::from_bytes(whole[..n].to_vec()).table("row");
        }
        assert!(Whole::from_bytes(vec![]).table("row").is_none());
    }
}
