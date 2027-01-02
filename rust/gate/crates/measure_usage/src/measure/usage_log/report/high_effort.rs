// `make high-effort SINCE=<utc> [UNTIL=<utc>]`: the kinds of builder and agent that stood at high effort at UNTIL, as a list of them all
// would show it to the GM, its last line `NUMBER <kinds at high> WORK <runs that began>`.
//
// A KIND COUNTS ONCE, where at UNTIL it is set at high or above ([`set`]), or where a run of it ran so ([`runs`]) that began in the stretch
// and after its last change of setting. The first alone would call good a kind whose setting says `session` and whose runs are at high; the
// second alone one that is set at high and has not run. Runs from before the change are told and do not count: that was mended.
//
// MAP AND RESEARCH KINDS ([`MAPS`]) are told apart, as the GM asked for the list on 2026-12-29: "Ignoring map and research stuff". The list
// alone sets none apart (S3780), or any kind put on it would leave the figure: its work must be shown to be the maps' ([`Row::apart`]), by
// runs in the stretch that were all for them, or by its having since moved to the map project ([`set::moved`]). A run is taken as other work
// unless its task says it was for the maps ([`for_maps`]), and one such run makes the kind count, moved or not. A kind of the list that
// neither shows counts, and is said to be doubtful. A run of any kind in the map project's own folder since the two parted is that
// project's ([`theirs`]): it is in no figure, and how many there were is said.
//
// UNKNOWN IS NEVER 0: where `staging`'s history does not tell the settings, or the stretch begins before the transcripts still kept, there
// is no `NUMBER` line and the exit is 1. A run whose lines tell no effort is counted apart.
//
// WORK THAT NO AGENT'S NAME STANDS ON (S3018), so that a check does not leave the figure by losing its name: a session that a program
// started as no agent is of a kind told by its first words ([`nameless`]), and a short read, which leaves no transcript, is of its reader's
// kind by the effort it asked for (`short_reads.rs` of `lane_facts`). Each call sets its own effort, so every run at high counts. The GM's
// own sessions, begun at a terminal, are told and do not count; one that does not say how it was started does. A read that set no effort,
// or whose line is from before it was kept, is told as such, never as "not high".

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use karo_lane_facts::short_reads::{self, Effort};

use super::super::super::events::fixed;
use super::super::super::shared::iso_of;
use super::super::folders;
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
static MAPS: karo_project::Kept<Vec<&str>> =
    karo_project::Kept::new(|| karo_project::here().list_or_own("kinds-for-maps"));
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

// Whether `run` is a session of the GM's own, begun at a terminal as no agent.
fn the_gms(run: &Run) -> bool {
    run.kind.is_none() && run.entrypoint.as_deref() == Some("cli")
}

// The kind of a session started as no agent: its first words, or else its branch, or else its folder.
// PROCESS: GM_ESCALATIONS_FILTERED.complaint_proved
fn nameless(run: &Run) -> String {
    if !run.words.is_empty() {
        format!("no agent: {}", run.words)
    } else if !matches!(run.branch.as_str(), "" | "HEAD") {
        format!("no agent, on {}", run.branch)
    } else {
        format!("no agent, in {}", run.folder)
    }
}

// A short read: when its reply came, who asked, and the effort asked for.
type Read = (f64, String, Effort);

// The reads put into `ran`, each under its reader, and the line that tells how many there were and at what effort.
fn of_reads(reads: &[Read], ran: &mut BTreeMap<String, Ran>) -> String {
    let (mut at_high, mut old) = (0, 0);
    let mut unset: BTreeMap<&str, usize> = BTreeMap::new();
    for (_, reader, effort) in reads {
        let is_high = matches!(effort, Effort::At(e) if high(e));
        at_high += usize::from(is_high);
        old += usize::from(*effort == Effort::NotKept);
        if *effort == Effort::Unset {
            *unset.entry(reader).or_default() += 1;
        }
        let one = ran.entry(format!("short read: {reader}")).or_default();
        one.by_call(is_high);
    }
    let none: Vec<String> = unset.iter().map(|(r, n)| format!("{r} {n}")).collect();
    let none = if none.is_empty() {
        "none".to_owned()
    } else {
        none.join(", ")
    };
    format!(
        "Short reads: {}, {at_high} of them asked at high. Set no effort, so at their model's own, not known here: {none}. From before the \
         effort was kept, so not known: {old}.",
        reads.len()
    )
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
    // Each call sets its effort: a short read, or a session started as no agent.
    each_call: bool,
}

impl Ran {
    // Adds a run whose own call set its effort.
    fn by_call(&mut self, at_high: bool) {
        self.each_call = true;
        self.runs += 1;
        self.high += usize::from(at_high);
        self.still += usize::from(at_high);
    }
}

// A line of a table.
struct Row<'a> {
    kind: &'a str,
    set: Option<&'a Set>,
    ran: &'a Ran,
    // Whether the kind has since moved to the map project.
    moved: bool,
}

impl Row<'_> {
    fn at_high(&self) -> bool {
        self.set.is_some_and(|s| high(s.effort())) || self.ran.still > 0
    }

    // Whether its work is shown to be the maps': it is on their list, no run of it was for other work, and it ran or has moved to them.
    // PROCESS: GM_ESCALATIONS_FILTERED.complaint_proved
    fn apart(&self) -> bool {
        MAPS.contains(&self.kind) && self.ran.other == 0 && (self.ran.runs > 0 || self.moved)
    }

    // Whether the list of map kinds alone speaks for it.
    fn doubtful(&self) -> bool {
        MAPS.contains(&self.kind) && self.ran.runs == 0 && !self.moved
    }

    // What it is set at: one word, or what each setting says where they differ.
    fn told(&self) -> String {
        if self.ran.each_call {
            return "what each call asks".to_owned();
        }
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
            row.kind.replace('|', "\\|"),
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

// What tells a map kind at high: how many their runs and the move set apart, and which are doubtful, so counted.
fn of_maps(maps: &[&Row], counted: &[&Row]) -> String {
    let by_move = maps.iter().filter(|r| r.ran.runs == 0).count();
    let doubtful = counted.iter().filter(|r| r.doubtful());
    let doubtful: Vec<&str> = doubtful.map(|r| r.kind).collect();
    let mut out = format!(
        "Kinds of the maps' list at high: {} not counted since all their runs were for the maps, {by_move} not counted since they have moved to \
         the map project, {} doubtful and counted.\n",
        maps.len() - by_move,
        doubtful.len()
    );
    for kind in doubtful {
        let _ = writeln!(
            out,
            "Doubtful, so counted: {kind} is on the list of map kinds, but it did not run and is not shown to have moved to the map project."
        );
    }
    out
}

// The report of the kinds as `kinds` sets them, those of `moved` gone to the map project since, and of the `found` runs and the short
// `reads` of the stretch, `task` giving a task's kind; its last line apart.
fn render(
    (kinds, moved): (&Kinds, &BTreeSet<String>),
    (found, reads): (&[Run], &[Read]),
    task: &dyn Fn(&str) -> String,
    (since, until): (f64, f64),
) -> (String, String) {
    let every = kinds.keys().map(|k| (k.clone(), Ran::default()));
    let mut ran: BTreeMap<String, Ran> = every.collect();
    let (mut untold, mut nobody, mut nobody_high, mut unsaid) = (0, 0, 0, 0);
    let (away, ours): (Vec<&Run>, Vec<&Run>) = found.iter().partition(|r| theirs(r));
    let (own, ours): (Vec<&Run>, Vec<&Run>) = ours.into_iter().partition(|r| the_gms(r));
    let is_high = |run: &Run| run.effort.as_deref().is_some_and(high);
    let (mut all, mut all_high) = (0, 0);
    for run in ours {
        let at_high = is_high(run);
        all += 1;
        all_high += usize::from(at_high);
        untold += usize::from(run.effort.is_none());
        let Some(kind) = &run.kind else {
            nobody += 1;
            nobody_high += usize::from(at_high);
            unsaid += usize::from(run.entrypoint.is_none());
            ran.entry(nameless(run)).or_default().by_call(at_high);
            continue;
        };
        let changed = kinds.get(kind).map_or(0.0, |s| s.since);
        let one = ran.entry(kind.clone()).or_default();
        one.runs += 1;
        one.high += usize::from(at_high);
        one.still += usize::from(at_high && run.from > changed);
        one.other += usize::from(MAPS.contains(&kind.as_str()) && !for_maps(run, task));
    }
    let of_reads = of_reads(reads, &mut ran);
    let rows = ran.iter().map(|(kind, ran)| Row {
        kind,
        set: kinds.get(kind),
        ran,
        moved: moved.contains(kind),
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
    out.push_str(&of_maps(&maps, &counted));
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
        "Runs at high: {all_high} of the {told} that tell their effort, {}%. {untold} more tell none.\nOf these {all} runs, {} are of \
         agents and builders and {nobody} are sessions that a program started as no agent, {nobody_high} of those at high and {unsaid} that \
         do not say how they were started, counted as a program's.\n{of_reads}\nLeft out: {} sessions of the GM's own, begun at a \
         terminal, {} of them at high; {} runs of the map project, in its own folder.",
        fixed(100.0 * count(all_high) / count(told.max(1)), 1),
        all - nobody,
        own.len(),
        own.iter().filter(|r| is_high(r)).count(),
        away.len()
    );
    let work = all + reads.len();
    (out, format!("NUMBER {} WORK {work}\n", counted.len()))
}

// Those of `projects` but the first, the user's own, that cannot be read.
fn unread(projects: &[PathBuf]) -> impl Iterator<Item = &PathBuf> {
    let others = projects.iter().skip(1);
    others.filter(|p| std::fs::read_dir(p).is_err())
}

// `karo-gate measure high-effort [--root <tree>] --since <utc> [--until <utc>]`, the home directory `home`.
// PROCESS: GM_ESCALATIONS_FILTERED.complaint_proved
#[must_use]
pub fn cli(args: &[String], now: u64, home: &Path) -> Reply {
    stretch("high-effort", args, now, &|at, _, (since, until)| {
        let common = at.common;
        let kinds = match set::at(common, until) {
            Ok(kinds) => kinds,
            Err(why) => return (String::new(), Some(why)),
        };
        let moved = set::moved(common, until);
        let projects = folders::projects(common, &home.join(".claude/projects"));
        let (found, kept) = runs::all(&projects, (since, until));
        let mut reads = short_reads::efforts(common);
        reads.retain(|(at, ..)| (since..until).contains(at));
        // a task's runs are many, and each look reads the history
        let known = RefCell::new(BTreeMap::<String, String>::new());
        let task = |id: &str| {
            let read = || set::task_kind(common, id, until);
            let mut known = known.borrow_mut();
            known.entry(id.to_owned()).or_insert_with(read).clone()
        };
        let (mut out, number) = render((&kinds, &moved), (&found, &reads), &task, (since, until));
        for gone in unread(&projects) {
            let _ = writeln!(
                out,
                "Not read: the transcripts under {}, a configuration folder of its own, so its runs are in no figure.",
                gone.display()
            );
        }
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
