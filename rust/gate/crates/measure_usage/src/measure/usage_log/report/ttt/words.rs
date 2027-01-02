// THE FILES THAT THE PAGE IS MADE BY (S3355), under `.settings/ttt/`: `words.toml`, what each step and each `make` command is called and the heads that
// the text form knows its place by; `report.jinja`, the report's order, headings, tables and sentences; `page.jinja`, how the page looks.
//
// The words are asked for at some forty places, each by the program's own key, so they are held once a thread and never handed on. A key that the file
// lacks has the built-in word: the build may be newer than the file.
//
// A WORD WITH FIGURES has `{n}` where the program puts one ([`put`]). Where the code asks which word a text is, it asks by the key ([`is`], [`held`]),
// so that a rewording changes no more than what is read.
// PROCESS: REPORT_TO_GM_READS_ALONE.reworded_without_build

use std::cell::Cell;
use std::fmt::{Display, Write as _};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use karo_text::settings_file::entries;
use serde_json::{json, Value};

use super::places::{Apart, Came, On, Why};
use super::whole;
use crate::measure::template::{faults, fill, holes, File};

const WORDS: File = File {
    at: ".settings/ttt/words.toml",
    built_in: include_str!("built_in/words.toml"),
};
const REPORT: File = File {
    at: ".settings/ttt/report.jinja",
    built_in: include_str!("built_in/report.jinja"),
};
const PAGE: File = File {
    at: ".settings/ttt/page.jinja",
    built_in: include_str!("built_in/page.jinja"),
};

static BUILT_IN: LazyLock<Value> = LazyLock::new(|| read(WORDS.built_in).unwrap_or_default());

thread_local! {
    static NOW: Cell<Option<&'static Value>> = const { Cell::new(None) };
}

fn read(text: &str) -> Result<Value, String> {
    entries(text).map(Value::Object)
}

// The words in force on this thread: work handed to another one puts them in force there by [`speak`].
pub fn spoken() -> Option<&'static Value> {
    NOW.get()
}

pub fn speak(words: Option<&'static Value>) {
    NOW.set(words);
}

// The word of `key` in the table `table`, and the second one beside it where it has one.
pub fn pair(table: &str, key: &str) -> Option<(&'static str, Option<&'static str>)> {
    let of = |all: &'static Value| match all.get(table)?.get(key)? {
        Value::Array(two) => Some((two.first()?.as_str()?, two.get(1).and_then(Value::as_str))),
        one => Some((one.as_str()?, None)),
    };
    NOW.get().and_then(of).or_else(|| of(&BUILT_IN))
}

// The word of a `key` that the program names itself.
pub fn said(table: &str, key: &str) -> &'static str {
    pair(table, key).map_or("", |p| p.0)
}

// The keys of the table `table`, those in force and the built-in ones.
pub fn keys(table: &str) -> Vec<&'static str> {
    let all = NOW.get().into_iter().chain([&*BUILT_IN]);
    let all = all.filter_map(|w| w.get(table)?.as_object());
    all.flat_map(|t| t.keys().map(String::as_str)).collect()
}

// The figures of the word `word`, each with what stands before it, and what stands after the last.
fn figures(word: &str) -> (Vec<(&str, &str)>, &str) {
    let (mut out, mut rest) = (Vec::new(), word);
    while let Some((before, opened)) = rest.split_once('{') {
        let Some((name, after)) = opened.split_once('}') else {
            break;
        };
        out.push((before, name));
        rest = after;
    }
    (out, rest)
}

fn filled(word: &str, with: &[(&str, &dyn Display)]) -> String {
    let (each, end) = figures(word);
    let mut out = String::new();
    for (before, name) in each {
        out += before;
        if let Some((_, value)) = with.iter().find(|w| w.0 == name) {
            let _ = write!(out, "{value}");
        }
    }
    out + end
}

// The word of `key` with the figures `with` in it.
pub fn put(table: &str, key: &str, with: &[(&str, &dyn Display)]) -> String {
    filled(said(table, key), with)
}

// `n` of the thing `key` of the counts, one or several.
pub fn several<N: PartialEq<N> + From<u8> + Display>(n: N, key: &str) -> String {
    let (one, more) = pair("counts", key).unwrap_or_default();
    let word = if n == N::from(1) {
        one
    } else {
        more.unwrap_or(one)
    };
    filled(word, &[("n", &n)])
}

// The figures of `text`, by their names, where it is the word `word`.
fn read_back<'a>(word: &'static str, text: &'a str) -> Option<Vec<(&'static str, &'a str)>> {
    let (each, end) = figures(word);
    let mut names = each.iter();
    let Some((opens, first)) = names.next() else {
        return (text == end).then(Vec::new);
    };
    let (mut name, mut rest) = (*first, text.strip_prefix(opens)?);
    let mut out = Vec::new();
    for (before, next) in names {
        let (value, after) = rest.split_once(before)?;
        out.push((name, value));
        (name, rest) = (*next, after);
    }
    out.push((name, rest.strip_suffix(end)?));
    Some(out)
}

// What stands in `text` as the figure `name`, where `text` is the word of `key`.
pub fn held<'a>(table: &str, key: &str, name: &str, text: &'a str) -> Option<&'a str> {
    let all = read_back(said(table, key), text)?;
    all.iter().find(|f| f.0 == name).map(|f| f.1)
}

// Whether `text` is the word of `key`, whatever its figures.
pub fn is(table: &str, key: &str, text: &str) -> bool {
    read_back(said(table, key), text).is_some()
}

// Whether `text` is one of the words of `table`.
pub fn any(table: &str, text: &str) -> bool {
    let own = BUILT_IN[table].as_object().into_iter().flatten();
    own.into_iter().any(|(key, _)| is(table, key, text))
}

// Whether `text` is what a `make` is asked for that only looks something up.
pub fn looks(text: &str) -> bool {
    let makes = BUILT_IN["makes"].as_object().into_iter().flatten();
    let mut each = makes.filter_map(|(key, _)| pair("makes", key));
    each.any(|(word, kind)| kind == Some("look") && word == text)
}

// How many of the thing `key` of the counts `text` says, one or several.
pub fn number<'a>(key: &str, text: &'a str) -> Option<&'a str> {
    let (one, more) = pair("counts", key)?;
    let each = [Some(one), more].into_iter().flatten();
    each.filter_map(|w| read_back(w, text))
        .flatten()
        .map(|f| f.1)
        .next()
}

// Whether the line `text`, its marks of code taken out, holds the word of `key`: by the longest piece of it that is no figure.
pub fn tells(table: &str, key: &str, text: &str) -> bool {
    let word = said(table, key).replace('`', "");
    let (each, end) = figures(&word);
    let pieces = each.iter().map(|e| e.0).chain([end]);
    let longest = pieces.max_by_key(|p| p.len()).unwrap_or_default();
    !longest.is_empty() && text.contains(longest)
}

// The files of one report, and what did not read of them.
#[derive(Debug, Default)]
pub struct Files {
    trees: Vec<PathBuf>,
    common: PathBuf,
    pub notes: Vec<String>,
}

impl Files {
    // Those of the tree `root`, else of the tools' own tree, its words taken up from here on.
    pub fn of(root: &Path, common: &Path) -> Self {
        let tools = karo_text::layout::served_checkout();
        let trees = std::iter::once(root.to_owned()).chain(tools).collect();
        let mut out = Self {
            trees,
            common: common.to_owned(),
            notes: Vec::new(),
        };
        let words = out.take(WORDS, read);
        // one a run: it stands to the program's end
        NOW.set(Some(Box::leak(Box::new(words))));
        out
    }

    fn take<T: Default>(&mut self, file: File, reads: impl Fn(&str) -> Result<T, String>) -> T {
        let (got, note) = file.read(&self.trees, &self.common, reads);
        self.notes.extend(note.filter(|n| !self.notes.contains(n)));
        got
    }

    // The part `part` of the report by its template, "" the whole, of the fields `data`.
    pub fn report(&mut self, part: &str, mut data: Value) -> String {
        data["part"] = part.into();
        data["heads"] = heads();
        let said = self.take(REPORT, |text| fill("report.jinja", text, &data));
        // an empty line means nothing, so that a template may stand on as many as it reads well on
        let mut out = String::new();
        for line in said.trim().lines().map(str::trim_end) {
            if !(line.is_empty() && out.ends_with("\n\n")) {
                out += line;
                out.push('\n');
            }
        }
        out
    }

    // The template of the page, one that fills.
    pub fn page(&mut self) -> String {
        self.take(PAGE, |text| page(text, "x").map(|_| text.to_owned()))
    }
}

fn heads() -> Value {
    let own = BUILT_IN["heads"].as_object().into_iter().flatten();
    own.map(|(k, _)| (k.clone(), Value::from(said("heads", k))))
        .collect()
}

// The page `text` around `body`; with no text the built-in one.
pub fn page(text: &str, body: &str) -> Result<String, String> {
    let text = if text.is_empty() { PAGE.built_in } else { text };
    fill("page.jinja", text, &json!({"body": body})).map(|p| p + "\n")
}

// What is wrong with the files of the tree `root`, a line each, for `make ttt CHECK=1`: nothing where it has none.
pub fn check(root: &Path) -> Vec<String> {
    let mut out = Vec::new();
    for (file, judge) in [
        (WORDS, words_faults as fn(&str) -> Vec<String>),
        (REPORT, |text| {
            let mut samples: Vec<Value> = PARTS.map(sample).to_vec();
            let bare = sample("");
            let bare = bare.as_object().into_iter().flatten();
            samples.push(bare.map(|(k, v)| (k.clone(), nothing(v))).collect());
            unsaid(text, faults("report.jinja", text, &samples))
        }),
        (PAGE, |text| {
            faults("page.jinja", text, &[json!({"body": "x"})])
        }),
    ] {
        if let Ok(text) = std::fs::read_to_string(root.join(file.at)) {
            out.extend(judge(&text).iter().map(|f| format!("{}: {f}", file.at)));
        }
    }
    out
}

// `out`, with each key of the account that the template `text` has no words for, named: a page meets most of them on some days only.
fn unsaid(text: &str, mut out: Vec<String>) -> Vec<String> {
    let causes = &["/causes/0/why", "/rows/0/why"][..];
    let keys = [
        ("the cause of an empty place", Why::KEYS, causes),
        ("what came of work,", Came::KEYS, &["/work/0/came"]),
        ("what a task waits for,", On::KEYS, &["/kept/each/0/on"]),
        ("time not counted,", Apart::KEYS, &["/told/apart/0/what"]),
    ];
    let full = sample("");
    for (what, keys, places) in keys {
        // the last is a key that no table has: what it meets is what one with no words does
        let samples = keys.iter().chain(&[""]).map(|key| {
            let mut data = full.clone();
            for place in places {
                if let Some(at) = data["account"].pointer_mut(place) {
                    *at = json!(key);
                }
            }
            data
        });
        let met = holes("report.jinja", text, &samples.collect::<Vec<_>>());
        for (key, hole) in keys.iter().zip(&met) {
            let Some(why) = hole else { continue };
            // another, or one that every key meets, is the file's own, said once: it may hide a key's behind it
            let lacks = met.last() == Some(hole) && met.iter().any(|m| m != hole);
            let said = if lacks {
                format!("{what} `{key}` has no words: {why}")
            } else {
                why.clone()
            };
            if !out.contains(&said) {
                out.push(said);
            }
        }
    }
    out
}

// The parts that `report.jinja` is asked for: the page, then what the screen has of its own.
const PARTS: [&str; 8] = [
    "", "top", "lines", "table", "task", "handover", "together", "end",
];

// What a field like `v` holds with nothing to say.
fn nothing(v: &Value) -> Value {
    match v {
        Value::Array(_) => json!([]),
        Value::Object(_) => json!({}),
        Value::String(_) => json!(""),
        Value::Number(_) => json!(0),
        _ => json!(false),
    }
}

// What is wrong with the word `given`, whose built-in one is `own`: a figure that the program does not put there, or nothing but figures, by which no
// text could be told from another.
fn word_faults(own: &Value, given: &Value) -> Vec<String> {
    let all = |v: &Value| -> Vec<String> {
        let each = v.as_array().map_or(std::slice::from_ref(v), Vec::as_slice);
        each.iter()
            .filter_map(Value::as_str)
            .map(str::to_owned)
            .collect()
    };
    let (own, given) = (all(own), all(given));
    if given.is_empty() {
        return vec!["is no word".to_owned()];
    }
    let known: Vec<&str> = own.iter().flat_map(|w| figures(w).0).map(|f| f.1).collect();
    let mut out = Vec::new();
    for word in &given {
        let (each, end) = figures(word);
        let more = each.iter().filter(|f| !known.contains(&f.1));
        out.extend(more.map(|f| format!("has no figure `{{{}}}`", f.1)));
        let bare = |t: &str| t.trim().is_empty();
        if !each.is_empty() && bare(end) && each.iter().all(|f| bare(f.0)) {
            out.push("says nothing beside its figures".to_owned());
        }
    }
    out
}

// Each word that the program asks for and `text` lacks, each that it never asks for, and each that does not fit its figures.
fn words_faults(text: &str) -> Vec<String> {
    let words = match read(text) {
        Ok(words) => words,
        Err(why) => return vec![why],
    };
    let keys = |v: &Value| -> Vec<String> {
        let tables = v.as_object().into_iter().flatten();
        let each = tables.flat_map(|(t, all)| {
            let all = all.as_object().into_iter().flatten();
            all.map(move |(k, _)| format!("[{t}] `{k}`"))
        });
        each.collect()
    };
    let (own, given) = (keys(&BUILT_IN), keys(&words));
    let lacks = own.iter().filter(|k| !given.contains(k));
    let lacks = lacks.map(|k| format!("{k} is missing"));
    // a step or a `make` may be newer than this build
    let more = given.iter().filter(|k| !own.contains(k));
    let more = more.filter(|k| !k.starts_with("[steps]") && !k.starts_with("[makes]"));
    let mut out: Vec<String> = lacks
        .chain(more.map(|k| format!("the program asks for no {k}")))
        .collect();
    let tables = BUILT_IN.as_object().into_iter().flatten();
    for (table, all) in tables {
        for (key, word) in all.as_object().into_iter().flatten() {
            let given = words.get(table).and_then(|t| t.get(key));
            let faults = given.map_or_else(Vec::new, |g| word_faults(word, g));
            out.extend(faults.iter().map(|f| format!("[{table}] `{key}` {f}")));
        }
    }
    out
}

// A report with something in each field, for a template that is tried.
pub fn sample(part: &str) -> Value {
    let machine = json!({"cores": "22", "each": [["programs", {"all": "10", "builders": ["9", "11"]}], ["memory", {"all": "unknown", "builders": []}]]});
    let totals = json!({"turns": 5, "own": 2, "others": 3, "tokens": "1.2", "points": "0.5",
        "built": {"compiles": 2, "failed": 1, "crates": 3, "unfinished": 1, "fetched": 4, "tests": 2, "tools": 2, "tools_s": "3 s", "tool_crates": 5}, "machine": machine});
    let task = json!({"rank": "the slowest", "name": whole::named("S1"), "took": "1 min 0 s", "titles": ["a title"], "measures": true, "totals": totals,
        "size": {"crates": 1, "code": 2, "tests": 3, "other": 4}, "lost": {"clocks": "2 s", "more": "1 s"},
        "builders": [{"n": 1, "took": "1 s", "after": "", "full": false, "steps": "* **1 s: x** (1 turn)\n",
            "turns": 2, "free": [{"n": 2, "what": "x"}], "bound": [{"n": 3, "what": "y", "why": "z"}],
            "alone": [{"took": "1 s", "step": "x"}], "waited": [{"took": "1 s", "step": "y", "on": "z"}]},
            {"n": 2, "took": "1 s", "after": "3 s", "full": true, "steps": "", "turns": 0, "free": [], "bound": [], "alone": [],
             "waited": [{"took": "1 s", "step": "y", "on": ""}, {"took": "1 s", "step": "y", "on": null}]}]});
    let account = json!({"whole": "9 min", "long": "3 min", "least": 1, "most": 3, "at_work": "5 min", "work": [{"took": "5 min", "came": "finished"}],
        "empty": "4 min", "causes": [{"took": "4 min", "why": "overlaps", "longest": "2 min"}], "files": [{"took": "4 min", "path": "a.md"}],
        "more_files": {"n": 2, "took": "1 min"}, "parts": "8 min", "adds": false, "past": {"took": "2 min", "repairs": "1 min"}, "light": "1 min",
        "told": {"took": "5 min", "counted": "4 min", "apart": [{"took": "1 min", "what": "before"}]}, "missing": "a",
        "kept": {"took": "2 min", "each": [{"took": "2 min", "task": "S2", "on": "after", "what": "S9"}], "more": {"n": 2, "took": "1 min"}},
        "days": true, "rows": [{"at": "a", "whole": "9 min", "work": "5 min", "empty": "4 min", "why": "overlaps"},
            {"at": "b", "whole": "0 min", "work": "0 min", "empty": "0 min", "why": null}], "unknown": "0"});
    let three = json!({"from": "a", "to": "b", "speed": "1.38 GHz", "temperature": "81 C", "cap": "25.0 W"});
    let processor = json!({"speed": "1.38 GHz", "temperature": "81 C", "cap": "25.0 W", "low_w": "20", "low": "1.0", "hours": "2.0", "each": [three, three]});
    json!({"part": part, "heads": heads(), "done": 2, "from": "a", "to": "b", "lacking": ["S3"], "account": account, "ranked": true, "found": 1, "all": 2,
        "lost": ["S1 (1 s)"], "columns": [], "cells": {"time": ["1 s", "2 s"]}, "machine": machine, "processor": processor, "told": [task], "task": task,
        "tasks": [{"name": "S1", "what": "x", "took": "1 s", "covers": 4}],
        "covers": [{"name": "S1", "runs": 4}], "owed": 3,
        "gap": {"n": 2, "after": "3s", "full": true}, "times": "2.1", "longest": {"took": "1 s", "task": "S1", "step": "x"},
        "turns": {"all": 3, "free": [{"n": 2, "what": "x"}, {"n": 1, "what": "y"}]}, "steps": {"all": 2, "free": [{"took": "1s", "step": "x"}]},
        "unnamed": {"share": "1.0", "clock": "1 s", "unknown": "0.5 s"}})
}

#[cfg(test)]
mod tests;
