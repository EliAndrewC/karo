// WHAT A SCRIPT IS CALLED (S3222): by what it is, never by words inside its text. The GM read `reading the plan (first.py)`, 16 s, of a script of the
// builder's own that went through the transcripts and held `make plan-section` in a pattern. A script is told by its file and its own opening
// comment, which `docs/instructions/builder/common.md` asks a builder for, by the same name each time it runs; one with none is guessed at nowhere.
// PROCESS: TASK_USAGE_LOGGED.ttt_told_one_way, TASK_USAGE_LOGGED.ttt_line_clear_alone

use std::collections::HashMap;
use std::fmt::Display;
use std::path::Path;

use super::super::super::read::Call;
use super::calls::{bare, ran_first, runs, short, targets, Scripts};
use super::short::NAME;
use super::why::{at_work, cut};
use super::words::{held, is, put, said};

fn is_script(name: &str) -> bool {
    ENDS.iter().any(|e| name.ends_with(e))
}

const ENDS: [&str; 3] = [".sh", ".py", ".pl"];

// The letters of a script's own line; the page keeps the whole of one that its line has no room for.
// PROCESS: GUESS (two lines of a page: a sentence is mostly shorter)
const LONG: usize = 160;

// The first sentence of the opening comment of the script `text`.
pub fn header(text: &str) -> Option<String> {
    let of = |line: &str| {
        let line = line.trim();
        let said = line.strip_prefix('#').or(line.strip_prefix("\"\"\""))?;
        let said = said.trim_matches(['"', ' ']);
        let no = ["!", "PROCESS:", "usage"];
        if no.iter().any(|n| said.starts_with(n)) || said.contains("_OK") {
            return None;
        }
        // `S1839: the refusals by cause`
        let id = said.split_once(": ").filter(|(id, _)| !id.contains(' '));
        let said = id.map_or(said, |(_, rest)| rest);
        let said = said.split(". ").next()?.split("? ").next()?;
        // `the refusals by cause: refusals.py <since>`: how it is called says nothing of what it does
        let said = match said.rsplit_once(": ") {
            Some((does, usage)) if usage.contains('<') => does,
            _ => said,
        };
        let said = said.trim_end_matches(['.', ':']);
        let words = said.split_whitespace().count() > 2;
        words.then(|| at_work(&cut(said, LONG)))
    };
    // a comment further down is of one part of the script, and no header
    let opens = |l: &&str| l.starts_with(['#', '"']) || l.trim().is_empty();
    text.lines().take_while(opens).take(4).find_map(of)
}

// The scripts that `command` ran, by their paths: a test of ours and our tool's launcher have names of their own.
fn ran(command: &str) -> Vec<String> {
    // a command that names no script's file, as most do not, is not cut up for one (S3613)
    if !ENDS.iter().any(|e| command.contains(e)) {
        return Vec::new();
    }
    let each = runs(&bare(command)).into_iter();
    let each = each.filter(|p| !p.contains("<<") && is_script(&ran_first(p)));
    each.filter(|p| !p.contains("tests/") && !p.contains("karo-gate"))
        .collect()
}

// Each script that `call` ran, by its name, in the order they ran, one that ran twice told once; none where it ran none. A command that ran two
// says so: the time of the second is else read as the first's.
pub fn named(call: &Call, scripts: &Scripts) -> Option<String> {
    let mut names: Vec<String> = Vec::new();
    for name in ran(&call.command).iter().map(|p| ran_first(p)) {
        if !names.contains(&name) {
            names.push(name);
        }
    }
    // several share the room of one line
    let room = LONG / names.len().max(1);
    let each: Vec<_> = names.iter().map(|n| one(n, room, call, scripts)).collect();
    // no comment that is printed holds what parts them ([`one`])
    (!each.is_empty()).then(|| each.join(said("joins", "scripts")))
}

// `script`, what [`named`] says, with `other`, what else its command did.
pub fn with(script: Option<String>, other: Option<String>) -> Option<String> {
    match (script, other) {
        (Some(script), Some(other)) => Some([script, other].join(said("joins", "scripts"))),
        (script, other) => script.or(other),
    }
}

// What the script of the file `name` is called where `call` ran it, its comment in `room` letters.
fn one(name: &str, room: usize, call: &Call, scripts: &Scripts) -> String {
    let wrote = scripts.get(name);
    let kept = scripts.saved.get(name);
    let scratch = ["/tmp/", "/ext/"].iter().any(|d| call.command.contains(d));
    let name = short(name, NAME);
    let text = wrote.or(kept.map(String::as_str)).unwrap_or_default();
    let project = wrote.is_none() && kept.is_some();
    if let Some(said) = header(text) {
        let says = cut(&said.replace("; ", ", "), room);
        let with: [(&str, &dyn Display); 2] = [("name", &name), ("says", &says)];
        return if project {
            put("scripts", "project", &with)
        } else {
            put("scripts", "own", &with)
        };
    }
    let with: [(&str, &dyn Display); 1] = [("name", &name)];
    match () {
        () if project => put("scripts", "project-silent", &with),
        () if wrote.is_some() || scratch => put("scripts", "own-silent", &with),
        () => put("scripts", "silent", &with),
    }
}

// The name of the script that `row` opens with, where it stands in the words and not in brackets after them.
pub fn name_in(row: &str) -> Option<&str> {
    let keys = ["own", "project", "own-name", "project-name"];
    keys.iter().find_map(|k| held("scripts", k, "name", row))
}

// Whether `row` is one of a script.
pub fn tells(row: &str) -> bool {
    let silent = ["own-silent", "project-silent", "silent"];
    row.split(said("joins", "scripts"))
        .any(|part| name_in(part).is_some() || silent.iter().any(|k| is("scripts", k, part)))
}

// The name alone of each script that each of `calls` ran, by the call's id: the list of the turns tells it as the steps do.
pub fn names(calls: &[Call], scripts: &Scripts) -> HashMap<String, String> {
    let of = |c: &Call| {
        let own = c.description.is_empty() && targets(&c.command).is_empty();
        let said = named(c, scripts).filter(|_| own)?;
        Some((c.id.clone(), brief(&said)))
    };
    calls.iter().filter_map(of).collect()
}

// `said` as a title of several steps has room for it: a script by its name alone, the rest standing in the step's own line.
pub fn brief(title: &str) -> String {
    let one = |part: &str| {
        let own = held("scripts", "own", "name", part);
        let own = own.map(|name| put("scripts", "own-name", &[("name", &name)]));
        let project = || held("scripts", "project", "name", part);
        let project = || project().map(|name| put("scripts", "project-name", &[("name", &name)]));
        own.or_else(project).unwrap_or_else(|| part.to_owned())
    };
    let then = said("joins", "scripts");
    let each: Vec<String> = title.split(then).map(one).collect();
    each.join(then)
}

// The scripts of the project that `calls` ran and none of them wrote, each by its name, read from `root`; of several of one name, the one whose
// folder the command names.
pub fn saved(root: &Path, files: &[String], calls: &[Call]) -> HashMap<String, String> {
    let mut out = HashMap::new();
    for call in calls {
        for name in ran(&call.command).iter().map(|p| ran_first(p)) {
            let of_name = |f: &&String| f.rsplit('/').next() == Some(name.as_str());
            let all: Vec<&String> = files.iter().filter(of_name).collect();
            let named = |f: &&&String| {
                let folder = f.rsplit('/').nth(1).unwrap_or_default();
                !folder.is_empty() && call.command.contains(folder)
            };
            let one = all
                .iter()
                .find(named)
                .or(all.first().filter(|_| all.len() == 1));
            if let Some(text) = one.and_then(|f| std::fs::read_to_string(root.join(f)).ok()) {
                out.insert(name, text);
            }
        }
    }
    out
}

// `text`, a program written out in a command, without what stands in quotes: its code says what it does, and its texts do not.
pub fn code(text: &str) -> String {
    let outside: String = text
        .split("\"\"\"")
        .step_by(2)
        .collect::<Vec<_>>()
        .join("\n");
    let mut out = String::new();
    for line in outside.lines() {
        let mut quote = None;
        for c in line.chars() {
            match quote {
                Some(q) if c == q => quote = None,
                None if c == '"' || c == '\'' => quote = Some(c),
                None => out.push(c),
                Some(_) => {}
            }
        }
        out.push('\n');
    }
    out
}

#[cfg(test)]
mod tests {
    // Catches a script of the project's named with all that it says in a title of several steps.
    // Asserts TASK_USAGE_LOGGED.ttt_told_one_way.
    #[test]
    fn a_title_names_a_script_of_the_project_s_by_its_name_alone() {
        let long = super::put(
            "scripts",
            "project",
            &[("name", &"x.sh"), ("says", &"counting the lines")],
        );
        let named = super::put("scripts", "project-name", &[("name", &"x.sh")]);
        assert_eq!(super::brief(&long), named);
    }
}
