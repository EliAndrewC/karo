// THE RECORD READ AT THIS TREE'S TEXTS. The verdicts stand outside git in one record every tree writes (`features::review_record`), so the
// entry under a block's heading may be another tree's, on another text. For each block and task section of this plan the reader takes,
// where the entry there is on another text, the verdict on this one: from the entries kept beside it (`earlier`).
//
// A verdict carries the digest of the text it was given on, so a match is that text's own review, whoever's tree it was asked in. Nothing
// is written here.

use std::collections::BTreeMap;
use std::ops::Range;
use std::path::Path;
use std::rc::Rc;

use karo_records::features::review_record::{path, EARLIER, KEYED, RULES, RULE_ROUNDS, SECONDS};
use serde::de::{DeserializeOwned, IgnoredAny};
use serde_json::{Map, Value};

use super::super::sections::{block_digest, blocks_once, digest, sections_once};
use super::text_of;

// A record as it is read: parsed, or its text as it is where that is no JSON; None where there is none.
pub(in super::super) type Read = Option<Result<Rc<Value>, String>>;

// The words [`super::super::once::made`] holds a record's readings under: as written, at its texts, and its text cut into fields.
const WRITTEN: &str = "review record as written";
const AT_TEXTS: &str = "review record";
const CUT: &str = "review record cut";
pub(in super::super) const RECORD_MADE: [&str; 3] = [WRITTEN, AT_TEXTS, CUT];

// The fields no reader of a record at its texts asks: what is kept beside it, the rounds before, which are on no one text, and what was ruled of
// the process rules. They are read of the record as it is written ([`written`], [`written_of`]), and are 11 of the standalone tasks' 14 MB
// (S3588, S3629, S3645).
// PROCESS: CONFLICT_ASKED_BEFORE_COMPILE.hand_in_question
const AS_WRITTEN: [&str; 5] = [EARLIER, "block_reviews", RULES, RULE_ROUNDS, SECONDS];

// The maps whose own entries are found too, and how many maps deep: a reader takes one entry of them.
// PROCESS: CONFLICT_ASKED_BEFORE_COMPILE.hand_in_question
const DEEP: [(&str, usize); 3] = [(EARLIER, 2), (RULES, 1), ("tasks", 1)];

// A record's text and where each of its fields stands in it, so that a reader parses the fields it asks and no others: parsing all of the
// standalone tasks' 16 MB took 369 of an ask's 2,450 million instructions, for a few entries (S3669).
// PROCESS: CONFLICT_ASKED_BEFORE_COMPILE.hand_in_question
struct Cut {
    text: String,
    // None where the text is no JSON object: it is then read whole, as it is
    fields: Option<Fields>,
}

type Fields = Vec<(String, Place)>;

// Where a field's value stands in the text, and its own fields where it is a map of [`DEEP`].
struct Place {
    at: Range<usize>,
    within: Option<Fields>,
}

impl Cut {
    fn of(text: String) -> Self {
        let deep = |name: &str| DEEP.iter().find(|(n, _)| *n == name).map_or(0, |(_, d)| *d);
        let all = fields(&text, 0, &deep);
        let fields = all.and_then(|(all, end)| text[end..].trim().is_empty().then_some(all));
        Self { text, fields }
    }
}

// `dir`'s record cut into its fields, read once a held call; None where there is none.
fn cut_of(dir: &Path) -> Rc<Option<Cut>> {
    super::super::once::made(CUT, dir, || {
        std::fs::read_to_string(path(dir)).ok().map(Cut::of)
    })
}

// Where the value of each field of the JSON object that opens `text` from `at` stands, none of them parsed, and where the object ends; None
// where no whole object stands there. `deep` says of a field's name how many maps deep its own fields are found.
fn fields(text: &str, at: usize, deep: &dyn Fn(&str) -> usize) -> Option<(Fields, usize)> {
    let space = |at: usize| text.len() - text[at..].trim_start().len();
    let sign = |at: usize, c: char| text[space(at)..].starts_with(c).then(|| space(at) + 1);
    let mut out = Vec::new();
    let mut at = sign(at, '{')?;
    let mut end = sign(at, '}');
    while end.is_none() {
        let (key, past) = next::<String>(text, at)?;
        let from = sign(past, ':')?;
        let below = deep(&key);
        let (within, past) = if below > 0 && sign(from, '{').is_some() {
            let (all, past) = fields(text, from, &|_| below - 1)?;
            (Some(all), past)
        } else {
            (None, next::<IgnoredAny>(text, from)?.1)
        };
        let at_field = from..past;
        out.push((
            key,
            Place {
                at: at_field,
                within,
            },
        ));
        end = sign(past, '}');
        at = sign(past, ',').or(end)?;
    }
    Some((out, end?))
}

// The JSON value that stands in `text` from `at`, and where it ends.
fn next<T: DeserializeOwned>(text: &str, at: usize) -> Option<(T, usize)> {
    let mut values = serde_json::Deserializer::from_str(&text[at..]).into_iter::<T>();
    let value = values.next()?.ok()?;
    Some((value, at + values.byte_offset()))
}

// `dir`'s record as it is written, all of it, parsed once a held call for the readers of a task's own rows: `make decide` parsed its 13 MB four
// times more, 1.4 of its 7.6 billion instructions (S2789). An ask before a hand-in takes what it reads by [`written_of`].
pub(in super::super) fn written(dir: &Path) -> Rc<Read> {
    super::super::once::made(WRITTEN, dir, || {
        cut_of(dir).as_ref().as_ref().map(|cut| parsed(&cut.text))
    })
}

// Of `dir`'s record as it is written the fields `asked` alone, each whole or, where a key is named, with that key's entry and no other. All of the
// record where it is no JSON object.
// PROCESS: CONFLICT_ASKED_BEFORE_COMPILE.hand_in_question
pub(in super::super) fn written_of(dir: &Path, asked: &[(&str, Option<&str>)]) -> Read {
    let cut = cut_of(dir);
    let cut = cut.as_ref().as_ref()?;
    Some(some_of(cut, asked).map_or_else(|| parsed(&cut.text), |r| Ok(Rc::new(r))))
}

fn some_of(cut: &Cut, asked: &[(&str, Option<&str>)]) -> Option<Value> {
    let mut out = Map::new();
    let value = |at: &Range<usize>| serde_json::from_str::<Value>(&cut.text[at.clone()]).ok();
    for (field, place) in cut.fields.as_ref()? {
        let Some((_, key)) = asked.iter().find(|(f, _)| f == field) else {
            continue;
        };
        let of_key = key.and_then(|key| Some((key, place.within.as_ref()?)));
        let found = if let Some((key, all)) = of_key {
            let own = all.iter().filter(|(k, _)| k == key);
            let own = own.map(|(k, p)| Some((k.clone(), value(&p.at)?)));
            Value::Object(own.collect::<Option<_>>()?)
        } else {
            value(&place.at)?
        };
        out.insert(field.clone(), found);
    }
    Some(Value::Object(out))
}

// `dir`'s record, its entries at the digests of its plan and its plan's archive, made once a held call.
// PROCESS: PLAN_REVIEWED_BEFORE_TICK.one_record_every_tree
pub(in super::super) fn reviewed(dir: &Path) -> Rc<Read> {
    super::super::once::made(AT_TEXTS, dir, || {
        let texts = || {
            [
                super::super::once::plan(dir),
                super::super::once::plan_done(dir),
            ]
        };
        cut_of(dir).as_ref().as_ref().map(|cut| of_cut(cut, texts))
    })
}

// The same of a record's text, `own`. `texts`, the plan and its archive, are asked only where an entry has another to give way to.
pub(in super::super) fn at_texts(
    own: Option<String>,
    texts: impl FnOnce() -> [Rc<String>; 2],
) -> Read {
    Some(of_cut(&Cut::of(own?), texts))
}

fn of_cut(cut: &Cut, texts: impl FnOnce() -> [Rc<String>; 2]) -> Result<Rc<Value>, String> {
    judged(cut, texts).map_or_else(|| parsed(&cut.text), |r| Ok(Rc::new(r)))
}

// The record of `cut` but for the fields of [`AS_WRITTEN`], at `texts`. Of the entries kept beside it only those of a block or a section that
// stands on another text are parsed.
fn judged(cut: &Cut, texts: impl FnOnce() -> [Rc<String>; 2]) -> Option<Value> {
    let all = cut.fields.as_ref()?;
    let names = all.iter().map(|(name, _)| name.as_str());
    let asked: Vec<_> = names
        .filter(|name| !AS_WRITTEN.contains(name))
        .map(|name| (name, None))
        .collect();
    let mut record = some_of(cut, &asked)?;
    let Some((_, place)) = all.iter().find(|(name, _)| name == EARLIER) else {
        return Some(record);
    };
    let maps = place.within.as_deref().unwrap_or_default();
    let [blocks, sections] = [KEYED[0].0, KEYED[1].0].map(|name| {
        let own = maps.iter().filter(|(map, _)| map == name);
        let all = own.flat_map(|(_, p)| p.within.iter().flatten());
        all.map(|(key, p)| (key.as_str(), &cut.text[p.at.clone()]))
            .collect::<Entries<'_>>()
    });
    for text in texts() {
        for (key, body, _) in blocks_once(&text).iter() {
            take(&mut record, &blocks, KEYED[0], key, || block_digest(body));
        }
        for (task, section) in sections_once(&text).iter() {
            take(&mut record, &sections, KEYED[1], task, || {
                digest(section.as_bytes())
            });
        }
    }
    Some(record)
}

// The text of a map's entries, by their keys.
type Entries<'t> = BTreeMap<&'t str, &'t str>;

// A record's text parsed, or itself where it is no JSON.
pub(in super::super) fn parsed(own: &str) -> Result<Rc<Value>, String> {
    #[cfg(test)]
    PARSES.with(|n| n.set(n.get() + 1));
    serde_json::from_str(own)
        .map(Rc::new)
        .map_err(|_| own.to_owned())
}

// How many records this thread has parsed whole, for the tests.
#[cfg(test)]
thread_local! {
    // PROCESS: NONE
    pub(in super::super) static PARSES: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

// The entry on the text of digest `at` as `record[map][key]`, from `kept`, where the one there is on another text or there is none. The
// digest is made only where `kept` has earlier entries of `key`, as few of some 2,000 blocks have, and those are parsed only where one of them
// is to be taken.
fn take(
    record: &mut Value,
    kept: &Entries<'_>,
    (map, field): (&str, &str),
    key: &str,
    at: impl FnOnce() -> String,
) {
    let Some(before) = kept.get(key) else {
        return;
    };
    let at = at();
    let on_it = |e: &Value| text_of(e, field) == Some(at.as_str());
    if record.get(map).and_then(|m| m.get(key)).is_some_and(on_it) {
        return;
    }
    let before: Vec<Value> = serde_json::from_str(before).unwrap_or_default();
    if let Some(entry) = before.into_iter().find(|e| on_it(e)) {
        record[map][key] = entry;
    }
}

#[cfg(test)]
mod tests;
