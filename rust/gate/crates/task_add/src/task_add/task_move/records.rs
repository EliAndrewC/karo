// The records that still bind a moved task, carried with it:
//
// - THE RULINGS AND REVIEWS: each ruling of the closing feature and each line of its `gm-review.jsonl` that names a moved task is copied
//   into the successor, a ruling where `rulings` puts it there. One that stands in a moved task's own file goes
//   with that file. A task is named bare (`T241`, read as the closing feature's), qualified
//   (`477 T241`, `477:T241`, or `477-T241` as an ask's trigger writes it) or as a plan unit's (`plan:477-lane-builder-followups#T241`).
//   The copy's bare references are qualified, and a `moved_from` names the closing feature and the old references. The old line stays as
//   history. A question to the GM is not copied: the project's one list has it (`karo_records::gm_questions`). A RULING'S FIX ROWS GO WITH IT: the `fix_of` rows of a copied ruling, which need name no moved task, are copied beside it.
//   A row still pending on a task that the closing feature has ticked is copied with the status done, or a fix already made would read as
//   open in the successor and hold its every tick.
// - THE OWED REPAIRS: each OPEN entry of the lane's `repairs.jsonl` of the closing feature that names a moved task is renamed in place.
//   Its `feature` becomes the successor; each moved task gets its new id, bare, and one left behind reads `<closing>:T<n>`; and a `moved_from` holds its old feature and tasks. An entry that is
//   answered, superseded or landed is left: renamed, it would be judged against the successor's tasks and could open again.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;

use karo_gate_reviews::reviews::closing::landing;
use karo_records::features::tasks::id_key;
use karo_records::features::{rulings, task_view};
use karo_records::gm_questions::is_question_row;
use serde_json::{json, Value};

use super::rewrite::{alone_in, bare, qualify, said, Moved};
use super::{dir_name, number};
use crate::re;
use crate::write_file;

// The two record files of a feature's directory whose lines are copied.
pub(crate) const FILES: [&str; 2] = [rulings::OLD, "gm-review.jsonl"];

// The moved tasks `text` names, each key (`T2`) to its id as written (`T02`): bare, qualified by the closing feature's number, or
// after its directory name's `#`, or in its whole id (`F477.T2`).
fn named(text: &str, closing: &str, slug: &str, moved: &Moved) -> Vec<(String, String)> {
    let qualified = re(&format!(
        r"(?:(?<!\w){0}[ :-]|(?<!\w)F{0}\.|{1}#)(T\d+[a-z]?)\b",
        fancy_regex::escape(closing),
        fancy_regex::escape(slug)
    ));
    let written = |t: &str| (id_key(t), t.to_owned());
    let lone = alone_in(text).into_iter();
    bare(text)
        .into_iter()
        .map(|(_, t)| written(t))
        .chain(lone.map(written))
        .chain(
            qualified
                .captures_iter(text)
                .map_while(Result::ok)
                .filter_map(|c| c.get(1).map(|m| written(m.as_str()))),
        )
        .filter(|(k, _)| moved.contains_key(k))
        .collect()
}

// Every string of `v` (its keys too) gathered into `out`.
fn strings<'a>(v: &'a Value, out: &mut Vec<&'a str>) {
    match v {
        Value::String(s) => out.push(s),
        Value::Array(a) => a.iter().for_each(|x| strings(x, out)),
        Value::Object(o) => o.iter().for_each(|(k, x)| {
            out.push(k);
            strings(x, out);
        }),
        _ => {}
    }
}

// `v` with the bare references of every string value qualified; its keys stay.
fn qualified(v: &Value, closing: &str, moved: &Moved) -> Value {
    match v {
        Value::String(s) => json!(qualify(s, closing, "", closing, moved)),
        Value::Array(a) => Value::Array(a.iter().map(|x| qualified(x, closing, moved)).collect()),
        Value::Object(o) => Value::Object(
            o.iter()
                .map(|(k, x)| (k.clone(), qualified(x, closing, moved)))
                .collect(),
        ),
        other => other.clone(),
    }
}

// The closing feature `d`'s rulings, but those that stand in a moved task's own file and go with it.
fn unmoved(d: &Path, moved: &Moved) -> String {
    let own: Vec<String> = task_view::of_dir(d)
        .iter()
        .filter(|f| moved.contains_key(&id_key(task_view::own_id(f))))
        .map(|f| {
            let text = std::fs::read_to_string(task_view::on_disk(d, f)).unwrap_or_default();
            rulings::in_file(&f.path, &text)
        })
        .collect();
    let all = rulings::text(d);
    let kept = all
        .lines()
        .filter(|l| !own.iter().any(|o| o.lines().any(|r| r == *l)));
    kept.flat_map(|l| [l, "\n"]).collect()
}

// The closing feature `d`'s record lines naming a moved task, copied into the successor `to`; how many copies.
pub(crate) fn copied(d: &Path, to: &Path, moved: &Moved) -> Result<usize, String> {
    let (closing, slug) = (number(d), dir_name(d));
    let mut n = 0;
    for file in FILES {
        let text = if file == rulings::OLD {
            unmoved(d, moved)
        } else {
            std::fs::read_to_string(d.join(file)).unwrap_or_default()
        };
        let mut add = String::new();
        // the fixes pending on a task ticked here: done, which the successor cannot read once this directory is gone
        let ticked = landing::ticked_by_task(d);
        // each ruling copied, with the old references it names, which its fix rows follow
        let mut rulings: BTreeMap<String, Vec<String>> = BTreeMap::new();
        // an old question row stays: the one list of the GM's questions has it, wherever its task goes
        let parsed = text
            .lines()
            .filter_map(|l| serde_json::from_str::<Value>(l).ok());
        for v in parsed {
            if !v.is_object() || is_question_row(&v) {
                continue;
            }
            let mut all = Vec::new();
            strings(&v, &mut all);
            let keys: BTreeMap<String, String> = all
                .iter()
                .flat_map(|s| named(s, &closing, &slug, moved))
                .collect();
            let mut olds: Vec<String> = keys.values().map(|t| said(&closing, t)).collect();
            let mut goes = !keys.is_empty();
            if let Some(of) = v["fix_of"].as_str().and_then(|t| rulings.get(t)) {
                goes = true;
                olds.extend(
                    of.iter()
                        .filter(|t| !olds.contains(t))
                        .cloned()
                        .collect::<Vec<_>>(),
                );
            }
            if let Some(t) = v["trigger"].as_str().filter(|_| goes) {
                rulings.insert(t.to_owned(), olds.clone());
            }
            if !goes {
                continue;
            }
            let made = v["status"] == "pending"
                && v["fix_of"]
                    .as_str()
                    .is_some_and(|t| ticked.iter().any(|d| d == t));
            let mut copy = qualified(&v, &closing, moved);
            copy["moved_from"] = json!({"feature": slug, "tasks": olds});
            if made {
                copy["status"] = json!("done");
            }
            let _ = writeln!(add, "{copy}");
            n += 1;
        }
        if add.is_empty() {
            continue;
        }
        if file == rulings::OLD {
            for line in add.lines() {
                let row = serde_json::from_str(line).unwrap_or_default();
                rulings::append(to, &row, line)?;
            }
            continue;
        }
        let mut was = std::fs::read_to_string(to.join(file)).unwrap_or_default();
        if !was.is_empty() && !was.ends_with('\n') {
            was.push('\n');
        }
        write_file(&to.join(file), format!("{was}{add}").as_bytes())?;
    }
    Ok(n)
}

// The repair entry `e` of the closing feature (number `closing`) renamed; `None` where it names no moved task. `to` is the
// successor's directory's name.
pub(crate) fn repair(e: &Value, closing: &str, moved: &Moved, to: &str) -> Option<Value> {
    let tasks: Vec<String> = e["tasks"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(str::to_owned)
        .collect();
    let of = |t: &str| -> Option<String> {
        let (k, id) = karo_text::names::own(closing, t);
        (k == closing)
            .then(|| moved.get(&id_key(id)).map(|(_, n)| n.clone()))
            .flatten()
    };
    tasks.iter().find_map(|t| of(t))?;
    let renamed: Vec<String> = tasks
        .iter()
        .map(|t| match of(t) {
            Some(n) => n,
            None if t.contains(':') => t.clone(),
            None => format!("{closing}:{t}"),
        })
        .collect();
    let mut out = e.clone();
    out["moved_from"] = json!({"feature": e["feature"], "tasks": tasks});
    out["feature"] = json!(to);
    out["tasks"] = json!(renamed);
    Some(out)
}

// The repairs' text `text` with each entry of the closing feature `slug` that is among `open` renamed by [`repair`]: the new
// text and how many it renamed.
pub(crate) fn repairs_text(
    text: &str,
    slug: &str,
    open: &[karo_queue::builder_queue::repairs::Repair],
    moved: &Moved,
    to: &Path,
) -> (String, usize) {
    let closing = slug.split('-').next().unwrap_or_default();
    let to = dir_name(to);
    let mut n = 0;
    let out = text
        .split_inclusive('\n')
        .map(|raw| {
            let v: Value = serde_json::from_str(raw).unwrap_or(Value::Null);
            let ours = v["feature"] == slug
                && v["repair"]
                    .as_str()
                    .is_some_and(|r| open.iter().any(|o| o.id == r));
            match ours.then(|| repair(&v, closing, moved, &to)).flatten() {
                Some(new) => {
                    n += 1;
                    format!("{new}\n")
                }
                None => raw.to_owned(),
            }
        })
        .collect();
    (out, n)
}
