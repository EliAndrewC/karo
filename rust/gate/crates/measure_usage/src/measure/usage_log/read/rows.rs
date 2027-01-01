// WHAT IS READ OF A TRANSCRIPT'S ROW, each of its lines given by [`lines`]. Most of a row is never asked for: what the model thought, a result told
// a second time, and the text of nearly every result. It is passed over unkept (S3613, S3668); a result's text is read by [`whole`], where one is asked for.

use std::fmt;
use std::io::{BufRead as _, BufReader};
use std::path::Path;

use serde::de::{Deserializer, SeqAccess, Visitor};
use serde::Deserialize;
use serde_json::Value;

#[derive(Default, Deserialize)]
#[serde(default)]
pub struct Row {
    #[serde(rename = "type")]
    pub kind: String,
    pub timestamp: String,
    pub message: Message,
}

#[derive(Default, Deserialize)]
#[serde(default)]
pub struct Message {
    pub id: Value,
    pub model: Value,
    pub usage: Option<Usage>,
    pub content: Blocks,
}

#[derive(Default, Deserialize)]
#[serde(default)]
pub struct Usage {
    pub input_tokens: Value,
    pub cache_creation_input_tokens: Value,
    pub cache_read_input_tokens: Value,
    pub output_tokens: Value,
}

// A part of a message: a text, a call, or the result of one, its text left out.
#[derive(Default, Deserialize)]
#[serde(default)]
pub struct Block {
    #[serde(rename = "type")]
    pub kind: Value,
    pub text: Value,
    pub name: Value,
    pub id: Value,
    pub input: Value,
    pub tool_use_id: Value,
    pub is_error: Value,
}

// A message's parts; none where it is one text, as a user's own words are.
#[derive(Default)]
pub struct Blocks(pub Vec<Block>);

impl<'de> Deserialize<'de> for Blocks {
    fn deserialize<D: Deserializer<'de>>(from: D) -> Result<Self, D::Error> {
        struct Parts;
        impl<'de> Visitor<'de> for Parts {
            type Value = Blocks;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("a text or a list of parts")
            }

            fn visit_str<E>(self, _: &str) -> Result<Blocks, E> {
                Ok(Blocks::default())
            }

            fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Blocks, A::Error> {
                let mut all = Vec::new();
                while let Some(one) = seq.next_element()? {
                    all.push(one);
                }
                Ok(Blocks(all))
            }
        }
        from.deserialize_any(Parts)
    }
}

// A row whose message is read with every text it holds.
#[derive(Default, Deserialize)]
#[serde(default)]
pub struct Whole {
    #[serde(rename = "type")]
    pub kind: String,
    pub message: Content,
}

#[derive(Default, Deserialize)]
#[serde(default)]
pub struct Content {
    pub content: Value,
}

// The message of the row `line` with its texts; nothing where it does not parse.
pub fn whole(line: &[u8]) -> Value {
    let row: Whole = serde_json::from_slice(line).unwrap_or_default();
    row.message.content
}

// Shows `see` each line of the file at `path` until it answers that it has seen enough. The one buffer serves them all.
pub fn lines(path: &Path, see: &mut dyn FnMut(&[u8]) -> bool) {
    let Ok(file) = std::fs::File::open(path) else {
        return;
    };
    let (mut file, mut line) = (BufReader::new(file), Vec::new());
    while file.read_until(b'\n', &mut line).is_ok_and(|n| n > 0) && see(&line) {
        line.clear();
    }
}
