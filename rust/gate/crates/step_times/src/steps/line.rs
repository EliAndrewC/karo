// ONE LINE OF AN EVENT LOG, of which only the short fields are kept: a build's line lists every crate it made and may be a megabyte long,
// and a first reading holds a million lines.

use std::collections::BTreeMap;
use std::fmt;

use serde::de::{IgnoredAny, MapAccess, SeqAccess, Visitor};
use serde::{Deserialize, Deserializer};

// A field: a list by its length and its words, up to [`WORDS`].
#[derive(Debug, Clone, PartialEq)]
pub enum Field {
    Text(String),
    Number(f64),
    List(usize, Vec<String>),
    Other,
}

// The words of a list that are kept: the crates a run was of, or the commands of a call.
// PROCESS: NONE - what a line is read for
const WORDS: usize = 8;

struct Fields;

impl<'de> Visitor<'de> for Fields {
    type Value = Field;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a value")
    }

    fn visit_str<E>(self, v: &str) -> Result<Field, E> {
        Ok(Field::Text(v.to_owned()))
    }

    fn visit_f64<E>(self, v: f64) -> Result<Field, E> {
        Ok(Field::Number(v))
    }

    #[expect(clippy::cast_precision_loss, reason = "a code, a pid or milliseconds")]
    fn visit_u64<E>(self, v: u64) -> Result<Field, E> {
        Ok(Field::Number(v as f64))
    }

    #[expect(clippy::cast_precision_loss, reason = "a code, a pid or milliseconds")]
    fn visit_i64<E>(self, v: i64) -> Result<Field, E> {
        Ok(Field::Number(v as f64))
    }

    fn visit_bool<E>(self, v: bool) -> Result<Field, E> {
        Ok(if v {
            Field::Text("true".to_owned())
        } else {
            Field::Other
        })
    }

    fn visit_unit<E>(self) -> Result<Field, E> {
        Ok(Field::Other)
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut of: A) -> Result<Field, A::Error> {
        let (mut n, mut words) = (0, Vec::new());
        while n < WORDS {
            match of.next_element::<Field>()? {
                Some(Field::Text(word)) => words.push(word),
                Some(_) => {}
                None => return Ok(Field::List(n, words)),
            }
            n += 1;
        }
        while of.next_element::<IgnoredAny>()?.is_some() {
            n += 1;
        }
        Ok(Field::List(n, words))
    }

    fn visit_map<A: MapAccess<'de>>(self, mut of: A) -> Result<Field, A::Error> {
        while of.next_entry::<IgnoredAny, IgnoredAny>()?.is_some() {}
        Ok(Field::Other)
    }
}

impl<'de> Deserialize<'de> for Field {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        d.deserialize_any(Fields)
    }
}

#[derive(Debug, Deserialize)]
pub struct Line(BTreeMap<String, Field>);

impl Line {
    #[must_use]
    pub fn text(&self, field: &str) -> &str {
        match self.0.get(field) {
            Some(Field::Text(t)) => t,
            _ => "",
        }
    }

    #[must_use]
    pub fn number(&self, field: &str) -> Option<f64> {
        match self.0.get(field) {
            Some(Field::Number(n)) => Some(*n),
            _ => None,
        }
    }

    // How many a list holds; none where the field is no list.
    #[must_use]
    pub fn length(&self, field: &str) -> Option<usize> {
        match self.0.get(field) {
            Some(Field::List(n, _)) => Some(*n),
            _ => None,
        }
    }

    // The words of a list.
    #[must_use]
    pub fn words(&self, field: &str) -> &[String] {
        match self.0.get(field) {
            Some(Field::List(_, words)) => words,
            _ => &[],
        }
    }

    #[must_use]
    pub fn has(&self, field: &str) -> bool {
        self.0.contains_key(field)
    }

    // A field in words, a number as it is written; none where it says nothing in a few words.
    #[must_use]
    pub fn said(&self, field: &str) -> Option<String> {
        match self.0.get(field)? {
            Field::Text(t) if !t.is_empty() => Some(t.chars().take(120).collect()),
            Field::Number(n) => Some(n.to_string()),
            _ => None,
        }
    }

    // A time field, in UTC seconds.
    #[must_use]
    pub fn time(&self, field: &str) -> Option<f64> {
        karo_os::iso::parse(self.text(field))
    }
}

// What stands in `head`, a line's beginning, as the text of `field`, before the line is parsed.
#[must_use]
pub fn peek<'a>(head: &'a str, field: &str) -> Option<&'a str> {
    let at = head.find(&format!("\"{field}\":\""))? + field.len() + 4;
    head[at..].split('"').next()
}
