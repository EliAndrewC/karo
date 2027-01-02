// A REPORT'S WORDS, ORDER AND LOOK AS FILES (S3355; the GM, 2026-12-31: "I want the report to be a template where if we want to tweak some wording or
// formatting ... that can just be done as a quick documentation task that doesn't require a compiler"): Jinja, as the status line's, or a list of
// words in TOML, under `.settings/` of the tree that the report is asked in. The program hands a template named plain values.
//
// A FILE THAT DOES NOT READ gives way to the last one that did, kept in the repository's common directory, and where there is none to the one built
// in, with a note that says so. With no file at all the tools' own tree has one, else the built-in one is used and nothing is said, as in a test's tree.
//
// - A line that is a `{% %}` or a comment alone prints nothing, not an empty line; the file's line numbers stay.
// - A name that the program does not hand reads as nothing, as the file may be newer than the build; [`faults`] says it of a file that is tried.
// PROCESS: REPORT_TO_GM_READS_ALONE.reworded_without_build

use std::path::{Path, PathBuf};

use minijinja::{AutoEscape, Environment, Template, UndefinedBehavior};
use serde_json::Value;

// The folder of the kept files, in the repository's common directory.
pub const KEPT: &str = "karo-report-templates";

// A file of a report: its place in a tree, and the text that stands in where no file can be used.
#[derive(Clone, Copy)]
pub struct File {
    pub at: &'static str,
    pub built_in: &'static str,
}

impl File {
    // The name of the kept copy.
    fn kept(&self, common: &Path) -> PathBuf {
        let name = self.at.trim_start_matches(".settings/").replace('/', "-");
        common.join(KEPT).join(name)
    }

    // What `reads` makes of the file, looked for in each of `trees`, and a note where another stands in for it. The built-in one always reads.
    pub fn read<T: Default>(
        &self,
        trees: &[PathBuf],
        common: &Path,
        reads: impl Fn(&str) -> Result<T, String>,
    ) -> (T, Option<String>) {
        let built_in = || reads(self.built_in).unwrap_or_default();
        let mut texts = trees
            .iter()
            .map(|t| std::fs::read_to_string(t.join(self.at)));
        let Some(text) = texts.find_map(Result::ok) else {
            return (built_in(), None);
        };
        let at = self.kept(common);
        let before = std::fs::read_to_string(&at).ok();
        match reads(&text) {
            Ok(got) => {
                if before.as_ref() != Some(&text) {
                    keep(&at, &text);
                }
                (got, None)
            }
            Err(why) => {
                let last = before.and_then(|t| reads(&t).ok());
                let stands = if last.is_some() {
                    "the last one that did is used"
                } else {
                    "the built-in one is used"
                };
                let note = format!("{} does not read ({why}): {stands}", self.at);
                (last.unwrap_or_else(built_in), Some(note))
            }
        }
    }
}

// `text` put at `at` by a rename, so that no reader meets half of it. One that cannot be kept leaves the one before.
fn keep(at: &Path, text: &str) {
    let draft = at.with_extension(std::process::id().to_string());
    let _ = std::fs::create_dir_all(at.parent().unwrap_or(at))
        .and_then(|()| std::fs::write(&draft, text))
        .and_then(|()| std::fs::rename(&draft, at));
}

// The template of the file's `text`.
fn source(text: &str) -> String {
    let mut out = String::new();
    for line in text.lines() {
        let own = line.trim_end();
        let closes = own.starts_with("{%") && own.matches("%}").count() == 1;
        let end = ["%}", "#}"].into_iter().find(|e| own.ends_with(e));
        if let Some(end) = end.filter(|e| *e == "#}" || closes) {
            // its line's end stands inside it
            out += &format!("{}\n{end}", own.trim_end_matches(end));
        } else {
            out += line;
            out.push('\n');
        }
    }
    out
}

// A value of the program's as a template reads it.
pub fn value(v: &Value) -> minijinja::Value {
    match v {
        Value::Null => minijinja::Value::from(()),
        Value::Bool(b) => (*b).into(),
        Value::Number(n) => match n.as_i64() {
            Some(n) => n.into(),
            None => n.as_f64().into(),
        },
        Value::String(s) => s.as_str().into(),
        Value::Array(all) => all.iter().map(value).collect(),
        Value::Object(all) => {
            minijinja::Value::from_pairs(all.iter().map(|(k, v)| (k.as_str(), value(v))))
        }
    }
}

fn environment() -> Environment<'static> {
    let mut env = Environment::new();
    env.set_auto_escape_callback(|_| AutoEscape::None);
    env
}

// `template` filled with the fields `data`; why not where it does not fill, or prints nothing.
fn filled(template: &Template<'_, '_>, data: &Value) -> Result<String, String> {
    let said = template.render(value(data)).map_err(|e| e.to_string())?;
    if said.trim().is_empty() {
        return Err("it prints nothing".to_owned());
    }
    Ok(said)
}

// `text`, the template `name`, filled with the fields `data`; why not where it does not read or fill, or prints nothing.
pub fn fill(name: &str, text: &str, data: &Value) -> Result<String, String> {
    let (env, source) = (environment(), source(text));
    let template = env.template_from_named_str(name, &source);
    filled(&template.map_err(|e| e.to_string())?, data)
}

// What is wrong with `text`, the template `name`: why it does not read, each name that is no field of the first of `samples`, and each error that filling
// it with one of them meets.
#[must_use]
pub fn faults(name: &str, text: &str, samples: &[Value]) -> Vec<String> {
    let (env, source) = (environment(), source(text));
    let template = match env.template_from_named_str(name, &source) {
        Ok(template) => template,
        Err(why) => return vec![why.to_string()],
    };
    let given: Vec<&str> = env.globals().map(|(n, _)| n).collect();
    let field = |n: &str| given.contains(&n) || samples.iter().any(|s| s.get(n).is_some());
    let mut out: Vec<String> = template.undeclared_variables(false).into_iter().collect();
    out.retain(|n| !field(n));
    out.sort();
    out = out.iter().map(|n| format!("no field `{n}`")).collect();
    for why in samples.iter().filter_map(|s| filled(&template, s).err()) {
        if !out.contains(&why) {
            out.push(why);
        }
    }
    out
}

// What the template `text`, named `name`, meets as it is filled with each of `samples`, where a name not there that it would print is an error too:
// a report prints nothing in its place. Of a text that does not read, nothing: [`faults`] says why.
#[must_use]
pub fn holes(name: &str, text: &str, samples: &[Value]) -> Vec<Option<String>> {
    let (mut env, source) = (environment(), source(text));
    env.set_undefined_behavior(UndefinedBehavior::SemiStrict);
    let template = env.template_from_named_str(name, &source).ok();
    let each = template
        .iter()
        .flat_map(|t| samples.iter().map(|s| filled(t, s).err()));
    each.collect()
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod kept_tests {
    use super::File;

    // Catches a kept copy that reads no more standing in for a file that does not.
    // Asserts REPORT_TO_GM_READS_ALONE.reworded_without_build.
    #[test]
    fn a_kept_copy_that_does_not_read_gives_way_to_the_built_in_one() {
        let d = karo_os::tempdir::TempDir::new("template-kept-bad");
        let file = File {
            at: ".settings/words.toml",
            built_in: "built",
        };
        let reads = |t: &str| {
            let good = t.starts_with("built");
            good.then(|| t.to_owned()).ok_or_else(|| "bad".to_owned())
        };
        std::fs::create_dir_all(d.join(".settings")).unwrap();
        std::fs::write(d.join(".settings/words.toml"), "broken").unwrap();
        std::fs::create_dir_all(d.join(super::KEPT)).unwrap();
        std::fs::write(file.kept(d.path()), "stale").unwrap();
        let (got, note) = file.read(&[d.path().to_owned()], d.path(), reads);
        assert_eq!(got, "built");
        assert!(note.unwrap().contains("the built-in one is used"));
    }
}
