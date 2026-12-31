// `make high-effort SINCE=<utc> [UNTIL=<utc>]`: the kinds of builder and agent that stood at high effort at UNTIL, as a list of them all
// would show it to the GM, its last line `NUMBER <kinds at high> WORK <runs of agents and builders that began>`.
//
// A KIND COUNTS ONCE, where at UNTIL it is set at high or above ([`set`]), or where a run of it ran so ([`runs`]) that began in the stretch
// and after its last change of setting. The first alone would call good a kind whose setting says `session` and whose runs are at high; the
// second alone one that is set at high and has not run. Runs from before the change are told and do not count: that was mended.
//
// MAP AND RESEARCH KINDS ([`MAPS`]) are told apart, as the GM asked for the list on 2026-12-29: "Ignoring map and research stuff". Only
// while none of their runs in the stretch was for other work: a run is taken as other work unless its task says it was for the maps
// ([`for_maps`]), so to put a kind on the list does not better the figure while it runs here. A run of any kind in the map project's own
// folder since the two parted is that project's ([`theirs`]): it is in no figure, and how many there were is said.
//
// UNKNOWN IS NEVER 0: where `staging`'s history does not tell the settings, or the stretch begins before the transcripts still kept, there
// is no `NUMBER` line and the exit is 1. A run whose lines tell no effort is counted apart.
//
// IN NO TRANSCRIPT, so in no figure here: the short questions a hook or a report puts to `claude -p`.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;

use super::super::super::events::fixed;
use super::super::super::shared::iso_of;
use super::busy_spend::count;
use super::rate::stretch;
use super::{head, line};
use crate::Reply;

mod runs;
mod set;

use runs::Run;
use set::{high, Kinds, Set, BRANCH, SESSION};

// The kinds that serve the maps and their research alone, which the session left out of the list it showed the GM on 2026-12-29T16:15:02Z.
// Each has gone to the map project since (F532.T40). `fix-check` went with them and is not here: it stood in that list.
const MAPS: [&str; 21] = [
    "building-review",
    "claims-triage",
    "glyph-check",
    "impl-drift",
    "intro-check",
    "modal-depiction",
    "modal-form",
    "modal-research",
    "modal-triage",
    "quote-check",
    "record-format",
    "record-style",
    "research-pass",
    "settlement-review",
    "size-audit",
    "size-exception",
    "source-applicability",
    "source-filter",
    "source-reader",
    "translation-check",
    "work-budget",
];
// The map project's folder, whose name was this project's until it moved out at 2026-12-29T18:58:11Z (F532.T40).
// PROCESS: NONE (when a folder changed hands, no process decision)
const MAPS_AT: (&str, f64) = ("-diagram", 1_798_570_691.0);

// Whether `run` is the map project's own, whatever its kind: no setting here moves it, and the GM asked for "just for our karo project stuff".
fn theirs(run: &Run) -> bool {
    let (folder, since) = MAPS_AT;
    run.folder.starts_with(folder) && run.from >= since
}

// Whether `run` was for the maps: on the branch of a standalone task whose kind says so, `kind` giving the kind of a task by its id.
fn for_maps(run: &Run, kind: &dyn Fn(&str) -> String) -> bool {
    let task = run
        .branch
        .strip_prefix(karo_project::text("{branches.task}/standalone-"));
    task.is_some_and(|t| kind(t).ends_with("/map"))
}

// What a kind's runs in the stretch tell.
#[derive(Default)]
struct Ran {
    runs: usize,
    high: usize,
    // Those at high that began after the kind's last change of setting.
    still: usize,
    // Those for other work than the maps'.
    other: usize,
}

// A line of a table.
struct Row<'a> {
    kind: &'a str,
    set: Option<&'a Set>,
    ran: &'a Ran,
}

impl Row<'_> {
    fn at_high(&self) -> bool {
        self.set.is_some_and(|s| high(s.effort())) || self.ran.still > 0
    }

    fn apart(&self) -> bool {
        MAPS.contains(&self.kind) && self.ran.other == 0
    }

    // What it is set at: one word, or what each setting says where they differ.
    fn told(&self) -> String {
        let Some(set) = self.set else {
            return format!("nothing, so {SESSION}");
        };
        if set.said.iter().all(|s| s.effort == set.effort()) {
            return set.effort().to_owned();
        }
        let each = set.said.iter();
        let each = each.map(|s| format!("{} ({})", s.effort, s.place));
        each.collect::<Vec<_>>().join(", ")
    }

    // The reason its settings give, that of the highest first.
    fn why(&self) -> &str {
        let top = self.set.map_or(SESSION, Set::effort);
        let said = self.set.into_iter().flat_map(|s| &s.said);
        let given = said.filter(|s| !s.why.is_empty());
        let best = given.max_by_key(|s| s.effort == top);
        best.map_or("-", |s| s.why.as_str())
    }
}

fn table(out: &mut String, title: &str, rows: &[&Row]) {
    let _ = writeln!(out, "## {title}: {}\n", rows.len());
    if rows.is_empty() {
        return;
    }
    let columns = [
        "kind",
        "set at",
        "since",
        "runs at high since then",
        "runs at high",
        "runs",
        "why",
    ];
    head(out, &columns);
    for row in rows {
        let cells = [
            row.kind.to_owned(),
            row.told(),
            row.set.map_or("-".to_owned(), |s| iso_of(s.since)),
            row.ran.still.to_string(),
            row.ran.high.to_string(),
            row.ran.runs.to_string(),
            row.why().replace('|', "\\|"),
        ];
        line(out, &cells);
    }
    out.push('\n');
}

// The report of the kinds as `kinds` sets them and of the `found` runs of the stretch, `task` giving a task's kind; its last line apart.
fn render(
    kinds: &Kinds,
    found: &[Run],
    task: &dyn Fn(&str) -> String,
    (since, until): (f64, f64),
) -> (String, String) {
    let every = kinds.keys().map(|k| (k.as_str(), Ran::default()));
    let mut ran: BTreeMap<&str, Ran> = every.collect();
    let (mut untold, mut nobody, mut nobody_high) = (0, 0, 0);
    let (away, ours): (Vec<&Run>, Vec<&Run>) = found.iter().partition(|r| theirs(r));
    let (mut all, mut all_high) = (0, 0);
    for run in ours {
        let at_high = run.effort.as_deref().is_some_and(high);
        let Some(kind) = &run.kind else {
            nobody += 1;
            nobody_high += usize::from(at_high);
            continue;
        };
        all += 1;
        all_high += usize::from(at_high);
        untold += usize::from(run.effort.is_none());
        let changed = kinds.get(kind).map_or(0.0, |s| s.since);
        let one = ran.entry(kind).or_default();
        one.runs += 1;
        one.high += usize::from(at_high);
        one.still += usize::from(at_high && run.from > changed);
        one.other += usize::from(MAPS.contains(&kind.as_str()) && !for_maps(run, task));
    }
    let rows = ran.iter().map(|(kind, ran)| Row {
        kind,
        set: kinds.get(*kind),
        ran,
    });
    let rows: Vec<Row> = rows.collect();
    let (at_high, mended): (Vec<&Row>, Vec<&Row>) = rows.iter().partition(|r| r.at_high());
    let (maps, counted): (Vec<&Row>, Vec<&Row>) = at_high.into_iter().partition(|r| r.apart());

    let mut out = format!(
        "# The kinds of builder and agent at high effort, {} to {}\n\nSet as `{BRANCH}` had it at the end; run as the transcripts of the \
         runs that began in between tell it.\n\n",
        iso_of(since),
        iso_of(until), BRANCH = *BRANCH
    );
    table(
        &mut out,
        "Set at high or above, or still running so",
        &counted,
    );
    table(
        &mut out,
        "Of the maps and their research, not counted",
        &maps,
    );
    for r in mended.iter().filter(|r| r.ran.high > 0) {
        let _ = writeln!(
            out,
            "Not counted: {}, {} runs at high, all before its setting was changed to {} at {}.",
            r.kind,
            r.ran.high,
            r.told(),
            iso_of(r.set.map_or(0.0, |s| s.since))
        );
    }
    let told = all - untold;
    let _ = writeln!(
        out,
        "Runs at high: {all_high} of the {told} that tell their effort, {}%. {untold} more tell none.\nLeft out: {nobody} sessions \
         started as no agent, {nobody_high} of them at high; {} runs of the map project, in its own folder.",
        fixed(100.0 * count(all_high) / count(told.max(1)), 1),
        away.len()
    );
    (out, format!("NUMBER {} WORK {all}\n", counted.len()))
}

// `karo-gate measure high-effort [--root <tree>] --since <utc> [--until <utc>]`, the home directory `home`.
// PROCESS: GM_ESCALATIONS_FILTERED.complaint_proved
#[must_use]
pub fn cli(args: &[String], now: u64, home: &Path) -> Reply {
    stretch("high-effort", args, now, &|common, _, (since, until)| {
        let kinds = match set::at(common, until) {
            Ok(kinds) => kinds,
            Err(why) => return (String::new(), Some(why)),
        };
        let (found, kept) = runs::all(&home.join(".claude/projects"), (since, until));
        // a task's runs are many, and each look reads the history
        let known = RefCell::new(BTreeMap::<String, String>::new());
        let task = |id: &str| {
            let read = || set::task_kind(common, id, until);
            let mut known = known.borrow_mut();
            known.entry(id.to_owned()).or_insert_with(read).clone()
        };
        let (out, number) = render(&kinds, &found, &task, (since, until));
        if since >= kept {
            return (out + &number, None);
        }
        let back = if kept.is_finite() {
            format!("the transcripts still kept reach back to {}", iso_of(kept))
        } else {
            "no transcript is kept".to_owned()
        };
        (
            out,
            Some(format!(
                "{back}, so runs are missing: ask for a later SINCE"
            )),
        )
    })
}

#[cfg(test)]
mod tests;
