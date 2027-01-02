// `make yaml-errors SINCE=<utc> [UNTIL=<utc>]`: how many of the tasks finished in a stretch have a page that GitHub shows with "Error in user
// YAML", the number of complaint #16 (S3119; the GM, 2026-12-30: "it's annoying for me to see it"). Its last line is
// `NUMBER <percent of finished tasks with the error> WORK <tasks finished>`.
//
// WHICH PAGES: no record says which pages the GM opens. The tasks finished are the nearest: ticked in the stretch, or their file moved to a closed folder. Each
// file is read as `develop` held it at UNTIL. The tasks filed in the stretch are told beside them, in no figure: new titles show there first.
//
// WHAT IS AN ERROR: a header that libyaml refuses, read by its port to Rust: GitHub's Ruby reads YAML with libyaml. Every field counts, since
// the page shows the same error for each. A page with no header, or whose header lost its id or title, counts too, so that the figure does
// not fall by taking the header away.
//
// A WITHDRAWN TASK counts like any other once its page is closed, since GitHub shows the same error on it (S3762); those marked so are told again
// beside, and so are all the closed pages there are, in no figure, since an older one may be opened too. UNKNOWN IS NEVER 0: a finished task
// with no file of its own is named, and past a tenth of them there is no `NUMBER` line and the exit is 1.
// PROCESS: GM_ESCALATIONS_FILTERED.complaint_proved

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::Path;

use karo_records::features::task_file::FENCE;
use karo_records::features::tasks::blobs;
use karo_text::py_text::{is_standalone, is_task};
use libyaml_safer::{Document, NodeData, Parser};

use super::super::super::events::{fixed, git};
use super::super::super::shared::{iso_of, ticked};
use super::busy_spend::count;
use super::rate::unlogged;
use crate::Reply;

const SPECS: &str = "specs";
const CLOSED: &str = "closed";
const WITHDRAWN: &str = "withdrawn";
const TITLE: &str = "title";
// The fields without which a header is none of a task.
const OWED: [&str; 2] = ["id", TITLE];
// What the count by field calls an error that no field has alone.
const NO_FIELD: &str = "(no field)";
// One finished task in this many may have no file before no number is given.
// PROCESS: GUESS (one in ten moves the percent by ten at most; more would be a figure of something else)
const UNKNOWN_IN: usize = 10;

// The header of the page `text`, none where it does not open with one or nothing ends it.
fn header(text: &str) -> Option<&str> {
    let first = text.split_inclusive('\n').next()?;
    if first.trim_end() != FENCE {
        return None;
    }
    let rest = &text[first.len()..];
    let mut end = 0;
    for line in rest.split_inclusive('\n') {
        if line.trim_end() == FENCE {
            return Some(&rest[..end]);
        }
        end += line.len();
    }
    None
}

// The fields of `header` with the lines of each, told by their names at a line's start, whether or not it parses.
fn fields(header: &str) -> Vec<(&str, String)> {
    let mut out: Vec<(&str, String)> = Vec::new();
    for line in header.split_inclusive('\n') {
        let name = line.split_once(':').map(|(name, _)| name);
        let opens = |n: &&str| !n.is_empty() && !n.contains(char::is_whitespace);
        if let Some(name) = name.filter(opens) {
            out.push((name, line.to_owned()));
        } else if let Some((_, lines)) = out.last_mut() {
            lines.push_str(line);
        }
    }
    out
}

// The names of `yaml`'s fields that have a value, or the parser's words on why it is none.
fn parsed(yaml: &str) -> Result<BTreeSet<String>, String> {
    let mut input = yaml.as_bytes();
    let mut parser = Parser::new();
    parser.set_input_string(&mut input);
    let doc = Document::load(&mut parser).map_err(|e| {
        let context = e.context().map(|c| format!("{c}, ")).unwrap_or_default();
        format!("{context}{}", e.problem())
    })?;
    // the document counts its nodes from 1, its root the first
    let node = |at: i32| Some(&doc.nodes.get(usize::try_from(at - 1).ok()?)?.data);
    let Some(NodeData::Mapping { pairs, .. }) = node(1) else {
        return Ok(BTreeSet::new());
    };
    let named = pairs
        .iter()
        .filter_map(|p| match (node(p.key)?, node(p.value)?) {
            (_, NodeData::Scalar { value, .. }) if value.trim().is_empty() => None,
            (NodeData::Scalar { value, .. }, _) => Some(value.clone()),
            _ => None,
        });
    Ok(named.collect())
}

// What is wrong with a page: the fields that have the error and the parser's words on the whole header.
#[derive(Debug, Clone, PartialEq)]
struct Fault {
    fields: Vec<String>,
    why: String,
}

// Why GitHub shows the page `text` with an error, or with no header of a task; none where it is well.
fn fault(text: &str) -> Option<Fault> {
    let Some(header) = header(text) else {
        return Some(Fault {
            fields: vec![NO_FIELD.to_owned()],
            why: "it has no header".to_owned(),
        });
    };
    match parsed(header) {
        Ok(held) => {
            let lost = OWED.iter().filter(|f| !held.contains(**f));
            let fields: Vec<String> = lost.map(|f| (*f).to_owned()).collect();
            (!fields.is_empty()).then(|| Fault {
                why: format!("its header has no {}", fields.join(" and no ")),
                fields,
            })
        }
        Err(why) => {
            // the parser stops at the first: each field by itself tells them all
            let alone = fields(header).into_iter();
            let bad = alone.filter(|(_, lines)| parsed(lines).is_err());
            let mut fields: Vec<String> = bad.map(|(name, _)| name.to_owned()).collect();
            if fields.is_empty() {
                fields.push(NO_FIELD.to_owned());
            }
            Some(Fault { fields, why })
        }
    }
}

// Whether a task's file stands among the finished: in the closed folder, or in that of a feature still open, which moves with it later.
fn closed(path: &str) -> bool {
    path.split('/').any(|part| part == CLOSED)
}

// Whether the page's header has a line `withdrawn`, whatever it says: it only tells the page beside, and takes it out of no figure.
fn withdrawn(text: &str) -> bool {
    header(text).is_some_and(|h| fields(h).iter().any(|(name, _)| *name == WITHDRAWN))
}

// The task a path is the file of: `S12` or `F498.T06`.
fn task_of(path: &str) -> Option<&str> {
    let id = path.rsplit('/').next()?.strip_suffix(".md")?;
    let of_feature = |(feature, task): (&str, &str)| {
        let digits = !feature.is_empty() && feature.bytes().all(|b| b.is_ascii_digit());
        digits && is_task(task) && !is_standalone(task)
    };
    let parts = id.strip_prefix('F').and_then(|r| r.split_once('.'));
    (is_standalone(id) || parts.is_some_and(of_feature)).then_some(id)
}

// Every task's file as the commit `rev` has it, by the task, its path from `specs/`; none where there is no such commit.
fn files(root: &Path, rev: &str) -> Result<BTreeMap<String, String>, String> {
    if rev.is_empty() {
        return Ok(BTreeMap::new());
    }
    let listed = git(root, &["ls-tree", "-r", "--name-only", rev, "--", "specs/"])?;
    let all = listed
        .lines()
        .filter_map(|path| path.strip_prefix("specs/"));
    // the finished file stands for a task of which a stub was put back among the open
    let (done, open): (Vec<&str>, Vec<&str>) = all.partition(|path| closed(path));
    let each = open.into_iter().chain(done);
    let each = each.filter_map(|path| Some((task_of(path)?.to_owned(), path.to_owned())));
    Ok(each.collect())
}

// The tasks of one kind, each with its fault.
#[derive(Default)]
struct Told(BTreeMap<String, Option<Fault>>);

impl Told {
    fn bad(&self) -> impl Iterator<Item = (&String, &Fault)> {
        let each = self.0.iter();
        each.filter_map(|(id, fault)| Some((id, fault.as_ref()?)))
    }

    fn percent(&self) -> String {
        fixed(
            100.0 * count(self.bad().count()) / count(self.0.len().max(1)),
            1,
        )
    }

    // Those with the error, by field, as `title 3, rule 1`, the most first; and how many have it in the title alone.
    fn by_field(&self) -> String {
        let mut by: BTreeMap<&str, usize> = BTreeMap::new();
        for field in self.bad().flat_map(|(_, f)| &f.fields) {
            *by.entry(field).or_default() += 1;
        }
        let mut by: Vec<(&str, usize)> = by.into_iter().collect();
        by.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
        let each: Vec<String> = by.iter().map(|(f, n)| format!("{f} {n}")).collect();
        let alone = self.bad().filter(|(_, f)| f.fields == [TITLE]).count();
        format!("{}; in the title alone {alone}", each.join(", "))
    }

    fn line(&self, what: &str) -> String {
        if self.0.is_empty() {
            return format!("{what}: none, so no percent\n");
        }
        let (bad, all) = (self.bad().count(), self.0.len());
        let by = if bad == 0 {
            String::new()
        } else {
            format!("; the tasks with it by field: {}", self.by_field())
        };
        let percent = self.percent();
        format!("{what}: {bad} of {all} with the error, {percent}%{by}\n")
    }
}

// What a stretch holds.
#[derive(Default)]
struct Found {
    finished: Told,
    filed: Told,
    // of those filed, the ones still open at its end
    open: Told,
    // of the finished, those marked withdrawn
    withdrawn: Told,
    // every closed page at its end, whenever it was closed
    closed: Told,
    // the finished tasks with no file
    unknown: Vec<String>,
}

// The text that git gave of the page at `path`.
// PROCESS: COVERAGE_FLOOR_FULL.own_lines_own_tests
fn given<'a>(text: Option<&'a Option<String>>, path: &str) -> Result<&'a str, String> {
    let text = text.and_then(Option::as_deref);
    text.ok_or_else(|| format!("git gave no text of {SPECS}/{path}"))
}

fn find(root: &Path, (lo, hi): (f64, f64)) -> Result<Found, String> {
    let develop = karo_project::text("{branches.develop}");
    let at = |when: f64| {
        let before = format!("--before={}", iso_of(when));
        let args = ["rev-list", "-1", "--first-parent", &before, develop, "--"];
        git(root, &args).map(|rev| rev.trim().to_owned())
    };
    let (start, end) = (at(lo)?, at(hi)?);
    if end.is_empty() {
        return Err(format!("`{develop}` has no commit before {}", iso_of(hi)));
    }
    let (before, now) = (files(root, &start)?, files(root, &end)?);
    let mut out = Found::default();
    let mut done = BTreeSet::new();
    for (_, (feature, task)) in ticked::on_develop(root, (lo, hi))? {
        let id = if is_standalone(&task) {
            task
        } else {
            let number = feature.split('-').next().unwrap_or_default();
            format!("F{number}.{task}")
        };
        if now.contains_key(&id) {
            done.insert(id);
        } else {
            out.unknown.push(id);
        }
    }
    // a tick is not read where a task was filed and closed at once: its file's folder tells it too
    let came = |(id, path): &(&String, &String)| {
        closed(path) && before.get(*id).is_none_or(|p| !closed(p))
    };
    done.extend(now.iter().filter(came).map(|(id, _)| id.clone()));
    let counts = |(id, path): &(&String, &String)| {
        closed(path) || done.contains(*id) || !before.contains_key(*id)
    };
    let read: Vec<(&String, &String)> = now.iter().filter(counts).collect();
    let paths: Vec<&String> = read.iter().map(|(_, path)| *path).collect();
    let texts = blobs(root, &end, SPECS, &paths);
    for (id, path) in read {
        let text = given(texts.get(path), path)?;
        let fault = fault(text);
        if closed(path) {
            out.closed.0.insert(id.clone(), fault.clone());
        }
        if !before.contains_key(id) {
            if !closed(path) {
                out.open.0.insert(id.clone(), fault.clone());
            }
            out.filed.0.insert(id.clone(), fault.clone());
        }
        if done.contains(id) {
            if withdrawn(text) {
                out.withdrawn.0.insert(id.clone(), fault.clone());
            }
            out.finished.0.insert(id.clone(), fault);
        }
    }
    Ok(out)
}

// The report of `found`, and why it gives no number where it gives none.
fn render(found: &Found, (lo, hi): (f64, f64)) -> (String, Option<String>) {
    let (from, to) = (iso_of(lo), iso_of(hi));
    let mut out = format!("# Finished tasks whose page shows a YAML error, {from} to {to}\n\n");
    for (id, fault) in found.finished.bad() {
        let _ = writeln!(out, "{id}: {}: {}", fault.fields.join(", "), fault.why);
    }
    out.push('\n');
    out.push_str(&found.finished.line("Finished"));
    out.push_str(&found.withdrawn.line("Of the finished, marked withdrawn"));
    out.push_str(&found.filed.line("Filed in the stretch, in no figure"));
    out.push_str(&found.open.line("Of those filed, still open at its end"));
    let every = "All closed pages at its end, older ones too, in no figure";
    out.push_str(&found.closed.line(every));
    let (known, unknown) = (found.finished.0.len(), found.unknown.len());
    let ids = found.unknown.join(", ");
    let _ = writeln!(
        out,
        "NOT KNOWN, finished with no file of its own: {unknown} {ids}"
    );
    let all = known + unknown;
    if unknown * UNKNOWN_IN > all {
        let why = format!("{unknown} of {all} finished tasks have no file, so no number is given");
        return (out, Some(why));
    }
    // its reader wants a number there: with no work it is 0, and the line of the finished says that there is no percent
    let _ = writeln!(out, "NUMBER {} WORK {known}", found.finished.percent());
    (out, None)
}

// `karo-gate measure yaml-errors [--root <tree>] --since <utc> [--until <utc>]`.
#[must_use]
pub fn cli(args: &[String], now: u64) -> Reply {
    unlogged("yaml-errors", args, now, &|root, span| {
        find(root, span).map(|found| render(&found, span))
    })
}

#[cfg(test)]
mod tests;
