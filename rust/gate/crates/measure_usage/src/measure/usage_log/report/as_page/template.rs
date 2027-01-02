// THE WORDS, THE ORDER AND THE LOOK of a report stand in two templates under `.settings/`, one of the page and one of the short text, read each
// time the report is made: a change of either builds nothing. What several reports say alike stands in `report-parts.*`, from which a template imports. The program hands them plain values with names.
//
// The syntax is Jinja's, as that of the status line. A template that does not read, or fails as it is filled, gives way to the last one that
// did, kept in the lane's directory, and the command says so. `CHECK=1` of the report's command refuses it at once ([`faults`]), a misspelt name too.
// PROCESS: REPORT_TO_GM_READS_ALONE.reworded_without_build

use std::path::Path;

use minijinja::{AutoEscape, Environment, UndefinedBehavior};

use super::super::super::super::shared::iso_of;
use super::super::ttt::clock;
use crate::measure::template::value;

// How the name of a page's template ends, whose values are escaped for it.
const PAGE: &str = ".html.jinja";
// What the pages of several reports have in common, and their short texts: a template takes from it what it names.
const SHARED: [&str; 2] = ["report-parts.html.jinja", "report-parts.txt.jinja"];
pub const DIR: &str = ".settings";

fn shared(name: &str) -> &'static str {
    SHARED[usize::from(!name.ends_with(PAGE))]
}

// The template `name` of the tree `root`, and the shared parts where it takes from them.
fn read(root: &Path, name: &str) -> Result<[String; 2], String> {
    let of = |name: &str| {
        let text = std::fs::read_to_string(root.join(DIR).join(name));
        text.map_err(|e| format!("{name}: {e}"))
    };
    let text = of(name)?;
    let parts = if text.contains(shared(name)) {
        of(shared(name))?
    } else {
        String::new()
    };
    Ok([text, parts])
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

// The template `text`, the file `name`, which may take from `parts`, filled with `values`. A name that the build does not have reads as nothing, the file being newer than
// it, but not where it is `strict`.
pub fn fill(
    name: &str,
    [text, parts]: &[String; 2],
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
        if name.ends_with(PAGE) {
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
    let (text, parts) = (source(text), source(parts));
    env.add_template(shared(name), &parts).map_err(said)?;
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
    let kept = [kept.join(name), kept.join(format!("{name}.parts"))];
    let one = |texts: [String; 2]| Ok((fill(name, &texts, values, false)?, texts));
    let why = match read(root, name).and_then(one) {
        Ok((said, texts)) => {
            for (at, text) in kept.iter().zip(texts) {
                // an older one that stays kept still reads
                let _ = std::fs::create_dir_all(at.parent().unwrap_or(root))
                    .and_then(|()| std::fs::write(at, text));
            }
            return Ok((said, None));
        }
        Err(why) => why,
    };
    let [text, parts] = kept.map(|at| std::fs::read_to_string(at).ok());
    let last = text.map(|t| [t, parts.unwrap_or_default()]);
    let last = last.and_then(|texts| fill(name, &texts, values, false).ok());
    let note = format!("{DIR}/{name} does not read ({why})");
    match last {
        Some(said) => Ok((said, Some(format!("{note}: the last one that did is used")))),
        None => Err(format!("{note}, and none that did is kept")),
    }
}

// What is wrong with the templates `names` of the tree `root`, each filled with every one of `samples`.
pub fn faults(root: &Path, names: [&str; 2], samples: &[serde_json::Value]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for name in names {
        let texts = read(root, name);
        for sample in samples {
            let why = texts.clone();
            let why = why.and_then(|t| fill(name, &t, sample, true)).err();
            let why = why.map(|why| format!("{DIR}/{name}: {why}"));
            out.extend(why.filter(|w| !out.contains(w)));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    // Catches a template that is not there told without its name.
    // Asserts REPORT_TO_GM_READS_ALONE.reworded_without_build.
    #[test]
    fn a_template_that_is_not_there_is_named() {
        let why = super::read(std::path::Path::new("/no/tree"), "a.html.jinja").unwrap_err();
        assert!(why.starts_with("a.html.jinja: "), "{why}");
    }
}
