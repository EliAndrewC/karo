// THE RECORD READ AT THIS TREE'S TEXTS. The verdicts stand outside git in one record every tree writes (`features::review_record`), so the
// entry under a block's heading may be another tree's, on another text. For each block and task section of this plan the reader takes,
// where the entry there is on another text, the verdict on this one: from the entries kept beside it (`earlier`).
//
// A verdict carries the digest of the text it was given on, so a match is that text's own review, whoever's tree it was asked in. Nothing
// is written here.

use std::path::Path;
use std::rc::Rc;

use karo_records::features::review_record::{path, EARLIER, KEYED, RULES, RULE_ROUNDS, SECONDS};
use serde_json::Value;

use super::super::sections::{block_digest, blocks_once, digest, sections_once};
use super::text_of;

// A record as it is read: parsed, or its text as it is where that is no JSON; None where there is none.
pub(in super::super) type Read = Option<Result<Rc<Value>, String>>;

// The words [`super::super::once::made`] holds a record's readings under.
const WRITTEN: &str = "review record as written";
const AT_TEXTS: &str = "review record";
const AS_TEXT: &str = "review text";
pub(in super::super) const RECORD_MADE: [&str; 3] = [WRITTEN, AT_TEXTS, AS_TEXT];

// The fields no reader of a record at its texts asks: what is kept beside it, the rounds before, which are on no one text, and what was ruled of
// the process rules. They are read of the record as it is written ([`written`]), and are 11 of the standalone tasks' 14 MB (S3588, S3629, S3645).
// PROCESS: CONFLICT_ASKED_BEFORE_COMPILE.hand_in_question
const AS_WRITTEN: [&str; 5] = [EARLIER, "block_reviews", RULES, RULE_ROUNDS, SECONDS];

// `dir`'s record as it is written, parsed once a held call for the readers of a task's own rows and for [`reviewed`]: `make decide`
// parsed its 13 MB four times more, 1.4 of its 7.6 billion instructions (S2789). The text itself is let go once parsed, held by no reader:
// kept with the held files it was two copies of 16 MB to the call's end (S3604).
pub(in super::super) fn written(dir: &Path) -> Rc<Read> {
    super::super::once::made(WRITTEN, dir, || {
        std::fs::read_to_string(path(dir)).ok().map(parsed)
    })
}

// `dir`'s record, its entries at the digests of its plan and its plan's archive. ONE PARSE A HELD CALL: the standalone tasks' record is 12 MB,
// and a hand-in's tick read it through five parses and wrote it out as text once, some 1.5 of its 15.9 billion instructions (S2910).
// PROCESS: PLAN_REVIEWED_BEFORE_TICK.one_record_every_tree
pub(in super::super) fn reviewed(dir: &Path) -> Rc<Read> {
    super::super::once::made(AT_TEXTS, dir, || {
        let own = written(dir).as_ref().clone();
        at_texts(own, || {
            [
                super::super::once::plan(dir),
                super::super::once::plan_done(dir),
            ]
        })
    })
}

// [`reviewed`] as text, for a reader that joins it to a review's archived parts.
pub(in super::super) fn reviewed_text(dir: &Path) -> Option<String> {
    let text = super::super::once::made(AS_TEXT, dir, || {
        let read = reviewed(dir).as_ref().clone()?;
        Some(read.map_or_else(|text| text, |record| record.to_string()))
    });
    text.as_ref().clone()
}

// The same of a record as it is written, `own`. `texts`, the plan and its archive, are asked only where an entry has another to give way to.
pub(in super::super) fn at_texts(own: Read, texts: impl FnOnce() -> [Rc<String>; 2]) -> Read {
    let mut read = own?;
    if let Ok(own) = &read {
        if let Some(kept) = own.get(EARLIER) {
            let mut record = judged_fields(own);
            for text in texts() {
                for (key, body, _) in blocks_once(&text).iter() {
                    take(&mut record, kept, KEYED[0], key, || block_digest(body));
                }
                for (task, section) in sections_once(&text).iter() {
                    take(&mut record, kept, KEYED[1], task, || {
                        digest(section.as_bytes())
                    });
                }
            }
            read = Ok(Rc::new(record));
        }
    }
    Some(read)
}

// `own` but for the fields of [`AS_WRITTEN`].
fn judged_fields(own: &Value) -> Value {
    let fields = own.as_object().into_iter().flatten();
    let but = fields.filter(|(k, _)| !AS_WRITTEN.contains(&k.as_str()));
    Value::Object(but.map(|(k, v)| (k.clone(), v.clone())).collect())
}

// A record's text parsed, or itself where it is no JSON.
pub(in super::super) fn parsed(own: String) -> Result<Rc<Value>, String> {
    #[cfg(test)]
    PARSES.with(|n| n.set(n.get() + 1));
    serde_json::from_str(&own).map(Rc::new).map_err(|_| own)
}

// How many records this thread has parsed, for the tests.
#[cfg(test)]
thread_local! {
    // PROCESS: NONE
    pub(in super::super) static PARSES: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

// The entry on the text of digest `at` as `record[map][key]`, from `kept`, where the one there is on another text or there is none. The
// digest is made only where `kept` has an earlier entry of `key` to take: of some 2,000 blocks few have one.
fn take(
    record: &mut Value,
    kept: &Value,
    (map, field): (&str, &str),
    key: &str,
    at: impl FnOnce() -> String,
) {
    let Some(before) = kept[map][key].as_array().filter(|all| !all.is_empty()) else {
        return;
    };
    let at = at();
    let on_it = |e: &&Value| text_of(e, field) == Some(at.as_str());
    let there = record.get(map).and_then(|m| m.get(key));
    if there.is_some_and(|e| on_it(&e)) {
        return;
    }
    if let Some(entry) = before.iter().find(on_it).cloned() {
        record[map][key] = entry;
    }
}

#[cfg(test)]
mod tests;
