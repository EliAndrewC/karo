// ONE LINE OF AN EVENT LOG, read by serde_json's own ready-made reader: a first reading holds a million lines, and a reader of our own is compiled unoptimized
// in a builder's program, where it took five times as long (S3564). A build's line lists every crate it made and may be a megabyte long, so lines
// are let go as soon as they are told.

use serde_json::{Map, Value};

pub type Item = Map<String, Value>;

// The words of a list that are kept: the crates a run was of, or the commands of a call.
// PROCESS: NONE - what a line is read for
const WORDS: usize = 8;

#[derive(Debug)]
pub struct Line(Item);

impl Line {
    // None where the line is no whole object.
    #[must_use]
    pub fn read(line: &[u8]) -> Option<Self> {
        // `from_slice` would be compiled here, unoptimized; this stands compiled in the library
        match std::str::from_utf8(line).ok()?.parse() {
            Ok(Value::Object(fields)) => Some(Self(fields)),
            _ => None,
        }
    }

    #[must_use]
    pub fn text(&self, field: &str) -> &str {
        match self.0.get(field) {
            Some(Value::String(t)) => t,
            Some(Value::Bool(true)) => "true",
            _ => "",
        }
    }

    #[must_use]
    pub fn number(&self, field: &str) -> Option<f64> {
        self.0.get(field)?.as_f64()
    }

    // How many a list holds; none where the field is no list.
    #[must_use]
    pub fn length(&self, field: &str) -> Option<usize> {
        self.0.get(field)?.as_array().map(Vec::len)
    }

    fn list(&self, field: &str) -> &[Value] {
        let list = self.0.get(field).and_then(Value::as_array);
        list.map_or(&[], Vec::as_slice)
    }

    // The first words of a list.
    #[must_use]
    pub fn words(&self, field: &str) -> Vec<&str> {
        let words = self.list(field).iter().filter_map(Value::as_str);
        words.take(WORDS).collect()
    }

    // The objects of a list.
    pub fn items(&self, field: &str) -> impl Iterator<Item = &Item> {
        self.list(field).iter().filter_map(Value::as_object)
    }

    #[must_use]
    pub fn has(&self, field: &str) -> bool {
        self.0.contains_key(field)
    }

    // A field in words, a number as it is written; none where it says nothing in a few words.
    #[must_use]
    pub fn said(&self, field: &str) -> Option<String> {
        if let Some(n) = self.number(field) {
            return Some(n.to_string());
        }
        let text = self.text(field);
        (!text.is_empty()).then(|| text.chars().take(120).collect())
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
