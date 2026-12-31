// THE WORDS, THE ORDER AND THE LOOK of the report stand in two templates under `.settings/`, one of the page and one of the short text, read each
// time the report is made: a change of either builds nothing. The program hands them plain values with names ([`super::report`]).
//
// The syntax is Jinja's, as that of the status line. A template that does not read, or fails as it is filled, gives way to the last one that
// did, kept in the lane's directory, and the command says so. `make promotion-report CHECK=1` refuses it at once ([`faults`]), a misspelt name too.
// PROCESS: REPORT_TO_GM_READS_ALONE.reworded_without_build

use std::path::Path;

use minijinja::{AutoEscape, Environment, UndefinedBehavior, Value};

use super::super::super::super::shared::iso_of;
use super::super::ttt::clock;

pub const PAGE: &str = "promotion-report.html.jinja";
pub const TEXT: &str = "promotion-report.txt.jinja";
pub const DIR: &str = ".settings";

// `v` as a template takes it.
fn value(v: &serde_json::Value) -> Value {
    use serde_json::Value as Json;
    match v {
        Json::Null => Value::from(()),
        Json::Bool(b) => Value::from(*b),
        Json::Number(n) => n
            .as_i64()
            .map_or_else(|| Value::from(n.as_f64()), Value::from),
        Json::String(s) => Value::from(s.as_str()),
        Json::Array(all) => all.iter().map(value).collect(),
        Json::Object(all) => Value::from_pairs(all.iter().map(|(k, v)| (k.as_str(), value(v)))),
    }
}

// `text` with its tags leaving no blank of their own, as Jinja's `trim_blocks` and `lstrip_blocks` have it, which this build of the library
// lacks: the indent before a line's first tag goes, and the line's end after a last one. That end is kept in a comment, so that a fault is
// told by the file's own line.
fn source(text: &str) -> String {
    let mut out = String::new();
    for line in text.lines() {
        let bare = line.trim_start();
        out.push_str(if bare.starts_with("{%") { bare } else { line });
        let tag = line.ends_with("%}") || line.ends_with("#}");
        out.push_str(if tag { "{#\n#}" } else { "\n" });
    }
    out
}

// The template `text`, the file `name`, filled with `values`. A name that the build does not have reads as nothing, the file being newer than
// it, but not where it is `strict`.
pub fn fill(
    name: &str,
    text: &str,
    values: &serde_json::Value,
    strict: bool,
) -> Result<String, String> {
    let mut env = Environment::new();
    env.set_undefined_behavior(if strict {
        UndefinedBehavior::Strict
    } else {
        UndefinedBehavior::Lenient
    });
    env.set_auto_escape_callback(|name| {
        if name == PAGE {
            AutoEscape::Html
        } else {
            AutoEscape::None
        }
    });
    env.add_filter("clock", clock);
    // the band of a time, for its color: 1 under a second, then to 10 s, a minute, 10 minutes, an hour, and more
    env.add_filter("band", |s: f64| {
        1 + [1.0, 10.0, 60.0, 600.0, 3600.0]
            .iter()
            .filter(|b| s >= **b)
            .count()
    });
    env.add_filter("utc", |at: f64| {
        iso_of(at).get(11..19).unwrap_or_default().to_owned()
    });
    env.add_filter("date", iso_of);
    let said = |e: minijinja::Error| format!("{e:#}");
    let text = source(text);
    let template = env.template_from_named_str(name, &text).map_err(said)?;
    template.render(value(values)).map_err(said)
}

// The template `name` of the tree `root` filled, and what to say where the last one that read, kept under `kept`, stands in for it.
pub fn filled(
    root: &Path,
    kept: &Path,
    name: &str,
    values: &serde_json::Value,
) -> Result<(String, Option<String>), String> {
    let kept = kept.join(name);
    let read = std::fs::read_to_string(root.join(DIR).join(name)).map_err(|e| e.to_string());
    let why = match read.and_then(|text| Ok((fill(name, &text, values, false)?, text))) {
        Ok((said, text)) => {
            // an older one that stays kept still reads
            let _ = std::fs::create_dir_all(kept.parent().unwrap_or(root))
                .and_then(|()| std::fs::write(&kept, text));
            return Ok((said, None));
        }
        Err(why) => why,
    };
    let last = std::fs::read_to_string(&kept)
        .ok()
        .and_then(|t| fill(name, &t, values, false).ok());
    let note = format!("{DIR}/{name} does not read ({why})");
    match last {
        Some(said) => Ok((said, Some(format!("{note}: the last one that did is used")))),
        None => Err(format!("{note}, and none that did is kept")),
    }
}

// What is wrong with the two templates of the tree `root`, each filled with every one of `samples`.
pub fn faults(root: &Path, samples: &[serde_json::Value]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for name in [PAGE, TEXT] {
        let read = std::fs::read_to_string(root.join(DIR).join(name)).map_err(|e| e.to_string());
        for sample in samples {
            let why = read
                .clone()
                .and_then(|text| fill(name, &text, sample, true))
                .err();
            let why = why.map(|why| format!("{DIR}/{name}: {why}"));
            out.extend(why.filter(|w| !out.contains(w)));
        }
    }
    out
}
