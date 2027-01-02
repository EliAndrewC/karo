// THE MINUTES A TASK SPENDS COMPILING WHAT IT HAD NO NEED TO (`make needless-compile`, S2132): the number of the GM's complaint that "we're still
// spending a full minute per task on needless library recompiling" (2026-12-27), raised again on 2026-12-29 of tools built again unchanged.
//
// It is the look's own count and no second one ([`Work`]): the seconds of [`MOVED`]; those of outside libraries
// (`serde` and the like) compiled before under cargo's same hash, which [`MOVED`] leaves out; and the tool builds of a task that
// changed none of that tool's own code ([`whose`]), or that the launcher itself found so.
// The mean is over the tasks that compiled a crate or built a tool: a run of tasks of documents alone would lower it with nothing mended.
//
// TOLD APART AND IN NO NUMBER, so that none of it is dropped in silence: a task with no commit of its work, whose own crates would all read as
// needless (S1931's 6,220 s); a tool built for a reason given, or that the change needed; compiling made due by others' new texts; outside
// libraries compiled for the first time, and crates that no manifest names, as all of ours would be if they were renamed unseen; and what the pool built for no task finished in these hours.
//
// The last line is what a complaint's number is read by (the escalation guard's `complaint/number.rs`).
// PROCESS: GM_ESCALATIONS_FILTERED.complaint_proved

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;

use super::before::Before;
use super::figures::{Of, Spent, Work, COMPILED, KNOWN, MOVED, NEW_TEXT};
use super::own_tool::{whose, Whose};
use super::page::of_crate;
use super::{lines, stretch, utc, Seen};

// Outside libraries compiled again, in the list by crate.
const OUTSIDE: &str = "outside-again-s";

// Builds and their seconds.
#[derive(Default)]
struct Took(usize, f64);

impl Took {
    fn add(&mut self, secs: f64) {
        self.0 += 1;
        self.1 += secs;
    }

    fn said(&self, what: &str) -> String {
        format!("{} {what}, {:.1} min", self.0, self.1 / 60.0)
    }
}

// Crates compiled and tools built, whether or not they were needed.
#[derive(Default)]
struct Built {
    crates: Took,
    tools: Took,
}

impl Built {
    fn add(&mut self, l: &lines::Line) {
        if l.is("build") {
            l.compiled().for_each(|(_, secs)| self.crates.add(secs));
        } else if l.makes_tool() {
            self.tools.add(l.took());
        }
    }

    fn said(&self) -> String {
        let crates = self.crates.said("crates compiled");
        format!("{crates}, and {}", self.tools.said("tools built"))
    }

    fn any(&self) -> bool {
        self.crates.0 + self.tools.0 > 0
    }
}

// What one finished task compiled that it had no need to, in seconds.
struct Row {
    task: String,
    libraries: f64,
    // of those, the ones compiled before just so
    known: f64,
    // the outside libraries compiled before just so
    outside: f64,
    tools: Took,
}

impl Row {
    fn secs(&self) -> f64 {
        self.libraries + self.outside + self.tools.1
    }
}

// The count over the finished tasks.
#[derive(Default)]
struct Count {
    rows: Vec<Row>,
    spent: Spent,
    // the needless tool builds, by program and the launcher's reason
    tools: BTreeMap<(String, String), Took>,
    // the tasks that compiled a crate or built a tool
    work: usize,
    new_text: f64,
    reasoned: Took,
    due: Took,
    // over a crate that several programs are made from
    several: Took,
    // and how many of each tool and task
    unsure: BTreeMap<String, usize>,
    unnamed: BTreeMap<String, Took>,
    no_commit: Vec<String>,
    unjudged: Built,
    // what the pool built for no finished task
    others: Built,
}

impl Count {
    fn of(seen: &Seen, since: f64) -> Self {
        let before = Before::of(&seen.read, &seen.tree);
        let mut all = Self::default();
        for d in &seen.done {
            let (_, files) = d.change(&seen.commits, &seen.closings);
            let own = seen.tree.changed(&files);
            let work = Work {
                done: d,
                own: &own,
                files: &files,
                tree: &seen.tree,
                before: &before,
                size: 0,
                beside: &[],
            };
            let mine = || seen.read.iter().filter(|l| work.has(l));
            if d.worked(&seen.commits, &seen.closings) {
                all.judge(&work, &seen.read);
                continue;
            }
            let mut built = Built::default();
            mine().for_each(|l| built.add(l));
            if built.any() {
                all.no_commit.push(d.name());
                mine().for_each(|l| all.unjudged.add(l));
            }
        }
        let here = seen.read.iter().filter(|l| l.from >= since && l.in_pool());
        for l in here.filter(|l| !seen.done.iter().any(|d| d.ran(l))) {
            all.others.add(l);
        }
        all.rows.sort_by(|a, b| b.secs().total_cmp(&a.secs()));
        all
    }

    // Takes in a task whose commit says what it changed.
    fn judge(&mut self, work: &Work, read: &[lines::Line]) {
        let figures = work.figures(read, &mut self.spent);
        let of = |name: &str| figures.get(name).copied().unwrap_or_default();
        let outside = self.outside(work, read);
        let built = read.iter().filter(|l| l.makes_tool() && work.has(l));
        let mut any = of(COMPILED) > 0.0;
        let mut tools = Took::default();
        for l in built {
            any = true;
            let whose = whose(&l.name, work.files, work.tree);
            if l.given_reason() {
                self.reasoned.add(l.took());
            } else if l.unchanged() || whose == Whose::None {
                tools.add(l.took());
                let by = (l.name.clone(), l.tool_why());
                self.tools.entry(by).or_default().add(l.took());
            } else if whose == Whose::Several {
                self.several.add(l.took());
                let asked = l.make.as_deref().filter(|m| !m.is_empty());
                let by = asked.map_or(String::new(), |m| format!(" by make {m}"));
                let named = format!("{} for {}{by}", l.name, work.done.name());
                *self.unsure.entry(named).or_default() += 1;
            } else {
                self.due.add(l.took());
            }
        }
        self.new_text += of(NEW_TEXT);
        if any {
            self.work += 1;
        }
        let row = Row {
            task: work.done.name(),
            libraries: of(MOVED),
            known: of(KNOWN),
            outside,
            tools,
        };
        if row.secs() > 0.0 {
            self.rows.push(row);
        }
    }

    // The seconds of the outside libraries that the task compiled though they had been, by anyone; those never compiled before are told apart.
    fn outside(&mut self, work: &Work, read: &[lines::Line]) -> f64 {
        let mut again = 0.0;
        for l in read.iter().filter(|l| l.is("build") && work.has(l)) {
            for (u, secs) in l.compiled().filter(|(u, _)| !work.tree.ours(&u.name)) {
                if work.before.earlier(l, u).any(|e| u.same_outside(e)) {
                    again += secs;
                    self.spent.add(OUTSIDE, u, secs, &work.done.name());
                } else {
                    self.unnamed.entry(u.name.clone()).or_default().add(secs);
                }
            }
        }
        again
    }

    fn said(&self, finished: usize) -> String {
        let mut out = String::new();
        for r in &self.rows {
            let _ = writeln!(
                out,
                "{:.1} min: {}: libraries {:.1} s, {:.1} of them compiled before just so; outside libraries {:.1} s; {}",
                r.secs() / 60.0,
                r.task,
                r.libraries,
                r.known,
                r.outside,
                r.tools.said("tools built")
            );
        }
        let none = BTreeMap::new();
        for (figure, which) in [
            (MOVED, "The libraries'"),
            (OUTSIDE, "The outside libraries'"),
        ] {
            let crates = self.spent.0.get(figure).unwrap_or(&none);
            let mut crates: Vec<(&String, &Of)> = crates.iter().collect();
            crates.sort_by(|a, b| b.1.secs.total_cmp(&a.1.secs));
            let _ = writeln!(out, "\n{which} seconds, by crate ({}):", crates.len());
            for c in crates {
                let _ = writeln!(out, "{}", of_crate(c, "tasks", usize::MAX));
            }
        }
        let _ = writeln!(
            out,
            "\nThe tools built, by program and the launcher's reason:"
        );
        let mut tools: Vec<_> = self.tools.iter().collect();
        tools.sort_by(|a, b| b.1 .1.total_cmp(&a.1 .1));
        for ((name, why), took) in tools {
            let _ = writeln!(out, "- {name}: {}; {why}", took.said("builds"));
        }
        out += &self.apart();
        let all = |of: fn(&Row) -> f64| self.rows.iter().map(of).fold(0.0, |a, b| a + b) / 60.0;
        let (libraries, tools) = (all(|r| r.libraries + r.outside), all(|r| r.tools.1));
        let outside = all(|r| r.outside);
        let mean =
            |min: f64, n: usize| min / f64::from(u32::try_from(n.max(1)).unwrap_or(u32::MAX));
        let judged = finished - self.no_commit.len();
        let _ = writeln!(
            out,
            "\nA task, over all {judged} finished that could be judged: {:.2} min, libraries {:.2} and tools {:.2}\nA task, over the {} that compiled: libraries {:.2} min, {:.2} of them outside ones, tools {:.2} min\nNUMBER {:.2} WORK {}",
            mean(libraries + tools, judged),
            mean(libraries, judged),
            mean(tools, judged),
            self.work,
            mean(libraries, self.work),
            mean(outside, self.work),
            mean(tools, self.work),
            mean(libraries + tools, self.work),
            self.work
        );
        out
    }

    // What is in no number, each with its minutes.
    fn apart(&self) -> String {
        let mut out = "\nTold apart, in no number:\n".to_owned();
        let _ = writeln!(
            out,
            "- libraries due since others' work changed what they stand on: {:.1} min",
            self.new_text / 60.0
        );
        let _ = writeln!(
            out,
            "- {} for a reason given, and {} that the change needed",
            self.reasoned.said("tools built"),
            self.due.said("tools built")
        );
        let unsure: Vec<String> = self
            .unsure
            .iter()
            .map(|(b, n)| format!("{b} {n}"))
            .collect();
        let _ = writeln!(out, "- {} over a changed crate that several programs hold, which the command run may be named for: {}", self.several.said("tools built"), unsure.join(", "));
        let unnamed = self.unnamed.values();
        let unnamed = unnamed.fold(Took::default(), |a, b| Took(a.0 + b.0, a.1 + b.1));
        let _ = writeln!(
            out,
            "- {} of no manifest of ours, or outside libraries compiled for the first time: {}",
            unnamed.said("crates compiled"),
            self.most_unnamed()
        );
        let _ = writeln!(
            out,
            "- of {} finished tasks with no commit of their work: {} {}",
            self.no_commit.len(),
            self.unjudged.said(),
            self.no_commit.join(", ")
        );
        let _ = writeln!(
            out,
            "- in the pool's trees, of no task finished in these hours: {}",
            self.others.said()
        );
        out
    }

    // The crates of no manifest that took the most seconds.
    fn most_unnamed(&self) -> String {
        let mut all: Vec<_> = self.unnamed.iter().collect();
        all.sort_by(|a, b| b.1 .1.total_cmp(&a.1 .1));
        // PROCESS: NONE - how much a report prints
        let most = all.iter().take(5).map(|(name, _)| name.as_str());
        most.collect::<Vec<_>>().join(", ")
    }
}

// `make needless-compile SINCE=<since> [UNTIL=<until>]`, `now` where the second is left out or still to come.
//
// # Errors
// The two are no stretch of time, a log it counts from cannot be read, or git's own words.
pub fn cli(common: &Path, hours: (&str, &str), now: f64) -> Result<String, String> {
    let (since, until) = stretch(hours, now)?;
    // a log that is gone would read as nothing compiled
    for (log, there) in [
        (
            "karo-events/usage/usage.jsonl",
            super::finished::readable(common),
        ),
        ("karo-events/*.jsonl", lines::readable(common)),
    ] {
        if !there {
            return Err(format!("{log} cannot be read"));
        }
    }
    let seen = Seen::of(common, (since, until), true)?;
    let head = format!(
        "{} tasks finished from {} to {}; their builds are read from {} on\n\n",
        seen.done.len(),
        utc(since),
        utc(until),
        utc(since - lines::BACK_S)
    );
    Ok(head + &Count::of(&seen, since).said(seen.done.len()))
}
