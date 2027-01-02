// What effort each kind of builder and agent was set at, at any moment gone by, from the history of `staging`.
//
// AN AGENT is set in two files, its own of `.claude/agents/`, which Claude Code reads, and its row of `.settings/agent-models.json`. A BUILDER
// is set by the knobs whose names end in [`KNOB`], a knob's state in `.settings/switches.toml` or else its default in `.settings/knobs.json`.
// Of two settings of one kind the higher counts ([`Set::effort`]).
//
// THE TIME of a setting is that of the commit which brought it to `staging`: a tree that had not taken it by then still ran on the old one,
// and its runs at high count.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use karo_gate_core::record::repo::{cat_blobs, git};
use karo_text::settings_dir;
use karo_text::settings_file::{self, SWITCHES};
use serde_json::{Map, Value};

// The branch whose history is read.
pub(super) static BRANCH: karo_project::Kept<&str> =
    karo_project::Kept::new(|| karo_project::text("{branches.staging}"));
const AGENTS: &str = ".claude/agents/";
const ROWS: &str = ".settings/agent-models.json";
const KNOBS: &str = ".settings/knobs.json";
// How the name of a knob ends that sets an effort.
const KNOB: &str = "-effort";
// When `staging` took the one commit by which the map project's side left, d96f2db62bb (F532.T40), 2026-12-29T18:57:58Z.
// PROCESS: NONE (when a commit was made, no process decision)
pub(super) const MOVE: f64 = 1_798_570_678.0;
// A kind that is set at none: it runs at the user's own.
pub(super) const SESSION: &str = "session";
// The builder, whose own file and row say `session` always, and the one that starts on Sonnet, which has knobs of its own.
pub(super) const BUILDER: &str = "builder";
pub(super) const SONNET: &str = "builder on Sonnet";
const OF_KNOB: [(&str, &str); 3] = [
    ("builder-effort", BUILDER),
    ("sonnet-builder-effort", SONNET),
    ("test-mends-effort", SONNET),
];

// How high the effort `name` is. One that is not known, `session` among them, is under them all.
pub(super) fn rank(name: &str) -> u8 {
    match name {
        "low" => 1,
        // a trial of low and medium
        "medium" | "by-turns" => 2,
        "high" => 3,
        "xhigh" => 4,
        "max" => 5,
        _ => 0,
    }
}

// Whether the effort `name` is high or above.
pub(super) fn high(name: &str) -> bool {
    rank(name) >= 3
}

// One setting of a kind.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Said {
    // The file or knob that says it.
    pub place: String,
    pub effort: String,
    pub why: String,
}

// How a kind is set, and since when.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Set {
    pub said: Vec<Said>,
    pub since: f64,
}

impl Set {
    // The highest effort any of its settings says.
    pub fn effort(&self) -> &str {
        highest(&self.said)
    }
}

fn highest(said: &[Said]) -> &str {
    let top = said.iter().max_by_key(|s| rank(&s.effort));
    top.map_or(SESSION, |s| s.effort.as_str())
}

pub(super) type Kinds = BTreeMap<String, Set>;

// The four files as a commit left them.
#[derive(Default)]
struct Files {
    // Each agent's effort by its own file.
    agents: BTreeMap<String, String>,
    rows: Map<String, Value>,
    knobs: Map<String, Value>,
    states: Map<String, Value>,
}

// The effort that an agent's file `text` pins, by its frontmatter.
fn pinned(text: &str) -> String {
    let mut lines = text.lines().skip(1).take_while(|l| *l != "---");
    let effort = lines.find_map(|l| l.strip_prefix("effort:"));
    effort.map_or(SESSION, str::trim).to_owned()
}

fn text<'a>(row: &'a Value, key: &str) -> &'a str {
    row[key].as_str().unwrap_or_default()
}

impl Files {
    // Takes `body` as what stands at `path`, empty where the commit deleted it.
    fn take(&mut self, path: &str, body: &str) {
        let json = || serde_json::from_str(body).unwrap_or_default();
        if let Some(agent) = path.strip_prefix(AGENTS) {
            let agent = agent.trim_end_matches(".md").to_owned();
            self.agents.remove(&agent);
            if !body.is_empty() {
                self.agents.insert(agent, pinned(body));
            }
        } else if path == ROWS {
            self.rows = json();
        } else if path == KNOBS {
            self.knobs = json();
        } else {
            self.states = settings_file::entries(body).unwrap_or_default();
        }
    }

    // Every setting there is, by kind.
    fn said(&self) -> BTreeMap<String, Vec<Said>> {
        let mut out: BTreeMap<String, Vec<Said>> = BTreeMap::new();
        let mut put = |kind: &str, place: &str, effort: &str, why: &str| {
            out.entry(kind.to_owned()).or_default().push(Said {
                place: place.to_owned(),
                effort: effort.to_owned(),
                why: why.to_owned(),
            });
        };
        for (agent, effort) in self.agents.iter().filter(|(a, _)| *a != BUILDER) {
            put(agent, "its file", effort, "");
        }
        for (agent, row) in self.rows.iter().filter(|(a, _)| *a != BUILDER) {
            put(agent, "its row", text(row, "effort"), text(row, "why"));
        }
        let names = self.knobs.keys().chain(self.states.keys());
        let names: BTreeSet<&String> = names.filter(|n| n.ends_with(KNOB)).collect();
        for name in names {
            // a knob that is new here is a kind of its own, so that none is missed
            let kind = OF_KNOB.iter().find(|(knob, _)| name == knob);
            let kind = kind.map_or(name.as_str(), |(_, kind)| kind);
            let of = |all: &Map<String, Value>, key: &str| {
                let row = all.get(name)?;
                Some((text(row, key).to_owned(), text(row, "why").to_owned()))
            };
            let said = of(&self.states, "state").or_else(|| of(&self.knobs, "default"));
            let (effort, why) = said.unwrap_or_default();
            put(kind, name, &effort, &why);
        }
        out
    }
}

// A file that a commit of `staging` changed: when, its path, and its text after, empty where the commit deleted it.
struct Change {
    when: f64,
    rev: String,
    path: String,
    body: String,
}

// Each change of `paths` on `staging` until `until`, the oldest first.
fn history(common: &Path, paths: &[&str], until: f64) -> Vec<Change> {
    let words = "log --first-parent -m --reverse --no-renames --name-only";
    let mut words: Vec<&str> = words.split(' ').collect();
    words.extend(["--format=commit %H %ct", *BRANCH, "--"]);
    words.extend(paths);
    let log = git(common, &words);
    let mut changes: Vec<(f64, &str, &str)> = Vec::new();
    let (mut rev, mut when) = ("", f64::INFINITY);
    for line in log.lines().filter(|l| !l.is_empty()) {
        if let Some(commit) = line.strip_prefix("commit ") {
            let (hash, at) = commit.split_once(' ').unwrap_or_default();
            (rev, when) = (hash, at.parse().unwrap_or(f64::INFINITY));
        } else if when <= until {
            changes.push((when, rev, line));
        }
    }
    let objects: Vec<String> = changes.iter().map(|(_, r, p)| format!("{r}:{p}")).collect();
    let bodies = cat_blobs(common, &objects);
    let each = changes.into_iter().zip(bodies);
    each.map(|((when, rev, path), body)| Change {
        when,
        rev: rev.to_owned(),
        path: path.to_owned(),
        body,
    })
    .collect()
}

// The kind that the file of the standalone task `id` gave at `until`, or gave last where it has gone since; empty where there was none.
pub(super) fn task_kind(common: &Path, id: &str, until: f64) -> String {
    let at = ["open", "closed"].map(|s| format!("specs/{s}/standalone-tasks/{id}.md"));
    let kind = |c: &Change| {
        let mut lines = c.body.lines();
        let kind = lines.find_map(|l| l.strip_prefix("kind:"))?;
        Some(kind.trim().to_owned())
    };
    let changes = history(common, &[&at[0], &at[1]], until);
    changes.iter().rev().find_map(kind).unwrap_or_default()
}

// The kinds that have moved to the map project since `until`: the last that `staging` tells of an agent's file is that the move's own commit
// ([`MOVE`]) took it away. One deleted by any other commit is merely gone, and one whose file has come back is ours again.
//
// ITS WEAKNESS: it goes by the one commit known. A kind that moves later is not seen to have, until its commit is told here, so it counts
// where it stood at high and did not run: wrong to the safe side. That the map project holds the file today is not looked at, and neither
// is what else that commit took away: `fix-check` left by it too, so the list of map kinds is asked beside this.
// PROCESS: GM_ESCALATIONS_FILTERED.complaint_proved
pub(super) fn moved(common: &Path, until: f64) -> BTreeSet<String> {
    if until >= MOVE {
        return BTreeSet::new();
    }
    let mut last = BTreeMap::new();
    for change in history(common, &[AGENTS], f64::INFINITY) {
        #[expect(clippy::float_cmp, reason = "a commit's whole seconds")]
        let left = change.when == MOVE && change.body.is_empty();
        last.insert(change.path, left);
    }
    let gone = last.iter().filter(|(_, left)| **left);
    let kind = gone.filter_map(|(path, _)| path.strip_prefix(AGENTS));
    kind.map(|k| k.trim_end_matches(".md").to_owned()).collect()
}

// Every kind as `staging` had it set at `until`, in the repository whose git common directory is `common`.
//
// # Errors
// `staging` has no commit of these files by then.
pub(super) fn at(common: &Path, until: f64) -> Result<Kinds, String> {
    let files = [ROWS, KNOBS, SWITCHES];
    // the settings stood in another folder before
    let old: Vec<String> = files.iter().flat_map(|f| settings_dir::others(f)).collect();
    let mut paths = vec![AGENTS];
    paths.extend(files);
    paths.extend(old.iter().map(String::as_str));
    let changes = history(common, &paths, until);
    if changes.is_empty() {
        return Err(format!(
            "`{BRANCH}` holds no commit of the efforts by then, so what was set is unknown",
            BRANCH = *BRANCH
        ));
    }
    let (mut files, mut kinds) = (Files::default(), Kinds::new());
    for (i, change) in changes.iter().enumerate() {
        files.take(&settings_dir::named(&change.path), &change.body);
        if changes
            .get(i + 1)
            .is_some_and(|next| next.rev == change.rev)
        {
            continue;
        }
        let old = std::mem::take(&mut kinds);
        for (kind, said) in files.said() {
            let same = old.get(&kind).filter(|o| o.effort() == highest(&said));
            let since = same.map_or(change.when, |o| o.since);
            kinds.insert(kind, Set { said, since });
        }
    }
    Ok(kinds)
}
