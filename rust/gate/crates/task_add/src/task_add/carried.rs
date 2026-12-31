// A FINDING IS CARRIED ONCE. A finding of a batch's review can be filed from two sides, by the fix-up check's carry and by a builder
// of a repair, and neither sees the other's box while it stands uncommitted in another tree. So both ask [`line`] for the task that
// carries it already: the findings log's `deferred` line, which every tree of the clone shares, else a task that is not
// withdrawn, in the tree or on `staging`, whose title - its own file's, or its line's - names both the batch and the finding. The carry then names that task in place of filing,
// and `make task-add` refuses ([`refusal`]), the escape `DUPLICATE_OK="<reason>"`.
//
// Both words are asked and not the finding's id alone, because an id is `f<n>` and a title may say `f64` of a float. The batch's
// `lane-<n>` beside it, and the log holding that finding of that batch, keep such a word out.
//
// Nor is any task filed twice under one title ([`twice`]).

use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::Regex;
use karo_base::escape::enough;
use karo_gate_reviews::reviews::tier_review;
use karo_records::features::lookup;
use karo_text::names::STANDALONE;
use karo_text::py_text::is_standalone;

use crate::re;
use crate::tick::Env;
use crate::{reply, Reply};

// The standalone tasks' files, open or closed.
const STANDALONE_FILES: &str = ":(glob)specs/*/standalone-tasks/*.md";
// Every open task's file is under here.
const OPEN: &str = "specs/open";

static BATCH: LazyLock<Regex> = LazyLock::new(|| re(r"\blane-[0-9]+\b"));
static FINDING: LazyLock<Regex> = LazyLock::new(|| re(r"\bf[0-9]+\b"));
static TASK: LazyLock<Regex> = LazyLock::new(|| re(r"^\s*- \[[xX]\] ([ST][0-9]+[a-z]?)\b"));

// Whether `text` holds `word` bounded by no letter, digit or underscore on either side.
fn has_word(text: &str, word: &str) -> bool {
    let bounded = |c: Option<char>| !c.is_some_and(|c| c.is_alphanumeric() || c == '_');
    text.match_indices(word).any(|(at, _)| {
        bounded(text[..at].chars().next_back()) && bounded(text[at + word.len()..].chars().next())
    })
}

// The task that carries `batch`'s finding `finding`, as `<feature> T<n>`; `common` is the git common directory, which holds the log.
#[must_use]
pub fn line(common: Option<&Path>, root: &Path, batch: &str, finding: &str) -> Option<String> {
    let log = common.map(tier_review::read).unwrap_or_default();
    let deferred = log
        .iter()
        .rev()
        .find(|l| l["event"] == "deferred" && l["batch"] == batch && l["id"] == finding);
    if let Some(task) = deferred.and_then(|l| l["task"].as_str()) {
        return Some(task.to_owned());
    }
    let grep = ["grep", "-n", "-w", "-F", "-e", finding];
    // the tasks ticked as lines, and the tasks' files, open or closed
    let mut specs = [
        lookup::pathspecs("tasks.md"),
        lookup::pathspecs("tasks/*.md"),
        lookup::pathspecs("tasks/closed/*.md"),
    ]
    .concat();
    specs.push(STANDALONE_FILES.to_owned());
    let mut spec = vec!["--"];
    spec.extend(specs.iter().map(String::as_str));
    let here = crate::git(root, &[&grep[..], &["--untracked"], &spec[..]].concat()).1;
    let staged = crate::git(root, &[&grep[..], &["staging"], &spec[..]].concat()).1;
    let out = format!(
        "{}{}",
        String::from_utf8_lossy(&here),
        String::from_utf8_lossy(&staged)
    );
    out.lines().find_map(|l| {
        let (staged, l) = l.strip_prefix("staging:").map_or((false, l), |l| (true, l));
        let mut parts = l.splitn(3, ':');
        let (path, _, text) = (parts.next()?, parts.next()?, parts.next()?);
        if says(text) {
            let whole = || header(root, staged, path, batch).any(|l| has_word(&l, batch));
            let task = task_of_file(path).filter(|_| has_word(text, batch) || whole())?;
            return (!withdrawn(root, staged, path)).then_some(task);
        }
        let id = TASK
            .captures(text)
            .ok()
            .flatten()?
            .get(1)?
            .as_str()
            .to_owned();
        let built = has_word(text, batch) && !text.contains("Withdrawn");
        let dir = lookup::read(path)?.unit.name();
        let number = dir.split('-').next()?;
        built.then(|| format!("{number} {id}"))
    })
}

// Is `line` one of the two of a task's header that say what it is, its title or its description?
fn says(line: &str) -> bool {
    line.starts_with("title: ") || line.starts_with("description: ")
}

// Those of the two that hold `word` in the task's file `path`, on `staging` or in the tree: the title may name the batch, and the description the
// finding.
fn header(root: &Path, staged: bool, path: &str, word: &str) -> impl Iterator<Item = String> {
    let found = crate::git(root, &[&grep(word)[..], on(staged), &["--", path]].concat()).1;
    let found = String::from_utf8_lossy(&found).into_owned();
    let lines: Vec<String> = found
        .lines()
        .filter(|l| says(l))
        .map(str::to_owned)
        .collect();
    lines.into_iter()
}

// A search for the lines that hold `word`, each without its file's name, and where [`header`] and [`withdrawn`] make it.
fn grep(word: &str) -> [&str; 5] {
    ["grep", "-h", "-F", "-e", word]
}

fn on(staged: bool) -> &'static [&'static str] {
    if staged {
        &["staging"]
    } else {
        &["--untracked"]
    }
}

// The task whose own file is `path`, as `<feature> T<n>` or `standalone S<n>`; none for any other file.
fn task_of_file(path: &str) -> Option<String> {
    let file = path.rsplit('/').next()?.strip_suffix(".md")?;
    lookup::task_file(file)
        .map(|(feature, id)| format!("{feature} {id}"))
        .or_else(|| is_standalone(file).then(|| format!("{STANDALONE} {file}")))
}

// Whether the header of the task's file `path`, on `staging` or in the tree, says it was withdrawn.
fn withdrawn(root: &Path, staged: bool, path: &str) -> bool {
    let grep = grep("withdrawn: ");
    let held = crate::git(root, &[&grep[..], on(staged), &["--", path]].concat()).1;
    String::from_utf8_lossy(&held)
        .lines()
        .any(|l| l.starts_with("withdrawn: "))
}

// The batch and the finding a title names, its first word of each form, where the findings log holds that finding of that batch.
fn named(common: &Path, title: &str) -> Option<(String, String)> {
    let first = |r: &Regex| Some(r.find(title).ok().flatten()?.as_str().to_owned());
    let (batch, finding) = (first(&BATCH)?, first(&FINDING)?);
    let known = tier_review::read(common).iter().any(|l| {
        l["event"] == "finding" && l["batch"] == batch.as_str() && l["id"] == finding.as_str()
    });
    known.then_some((batch, finding))
}

// The open task that bears `title` already, by its file's path in the tree `root` or on `staging`.
fn titled(root: &Path, title: &str) -> Option<String> {
    let whole = format!("title: {title}");
    let ask = |staged: bool| {
        let words = ["grep", "-n", "-F", "-e", &whole];
        let said = crate::git(root, &[&words[..], on(staged), &["--", OPEN]].concat()).1;
        String::from_utf8_lossy(&said).lines().find_map(|l| {
            let mut parts = l.strip_prefix("staging:").unwrap_or(l).splitn(3, ':');
            let (path, _, text) = (parts.next()?, parts.next()?, parts.next()?);
            (text == whole).then(|| path.to_owned())
        })
    };
    ask(false).or_else(|| ask(true))
}

// `make task-add`'s refusal, nothing written, of a `title` that an open task bears word for word: the same command run again by a filer
// who did not see the first one end, as S2604 was filed beside S2602 (S2973). Asked under the filing's lock, so that two at once are seen.
// PROCESS: BUILDER_REPORT_FIXED_FORMAT.unbuilt_named
pub(super) fn twice(root: &Path, title: &str, env: Env) -> Option<Reply> {
    let path = titled(root, title)?;
    let task = task_of_file(&path)?;
    if escaped(env) {
        return None;
    }
    super::record("blocked", title, "same-title");
    Some(reply(
        String::new(),
        format!(
            "task-add: refused, nothing written - open {task} bears this very title ({path}): it is filed, so name that id in your report; what it lacks goes under it (FOLD_INTO=); another task under one title: DUPLICATE_OK=\"<reason>\"\n"
        ),
        2,
    ))
}

// Whether `DUPLICATE_OK` gives a reason, recorded where it does.
fn escaped(env: Env) -> bool {
    let escape = env("DUPLICATE_OK")
        .map(|w| w.trim().to_owned())
        .unwrap_or_default();
    let given = enough(&escape);
    if given {
        // ESCAPE RECORDED HERE: DUPLICATE_OK
        super::record("escaped", &escape, "DUPLICATE_OK");
    }
    given
}

// `make task-add`'s refusal, nothing written, of a `title` naming a finding that a task already carries.
pub(super) fn refusal(root: &Path, title: &str, env: Env) -> Option<Reply> {
    let common = karo_text::layout::common_dir(root)?;
    let (batch, finding) = named(&common, title)?;
    let task = line(Some(&common), root, &batch, &finding)?;
    if escaped(env) {
        return None;
    }
    super::record("blocked", title, "carried-finding");
    Some(reply(
        String::new(),
        format!(
            "task-add: refused, nothing written - {batch}'s finding {finding} is already carried as {task} (468 T117): name that line where you would name yours (`{finding}: carried as {task}` in your Decisions list or report) rather than filing a second; a follow-up it does not cover: DUPLICATE_OK=\"<reason>\"\n"
        ),
        2,
    ))
}

#[cfg(test)]
mod tests;
