// `make format-repeats SINCE=<utc> [UNTIL=<utc>] [MOST=1]`: how often formatting is told or done in a finished task beyond the one time at its hand-in, the
// number of complaint #15 (S3107; the GM, 2026-12-30: "instead of only 1 time when the task is handed in"). Its last line is
// `NUMBER <times a task> WORK <tasks finished that changed Rust code>`.
//
// A TASK'S TIMES are the greater of two counts. LINES: every task is told by the page's own code ([`super::told::tell`]), not the four alone
// that the page tells, and each bullet of its steps that says the page's words for formatting counts, whatever step it came from and whether or
// not a run is known. RUNS: the formatter started over its code, known by the mark `formatter` that the code which starts it leaves on the line
// written next (`karo_gate_rustc`'s `formats.rs`), whatever the step is called, or by a step that the page calls formatting: lines from before
// the mark have no other sign. A step so called with no mark is named, since it may have formatted nothing. Lines alone pass where the step is
// left out; runs alone pass while one run is drawn twice.
//
// WITH `--most` the number is the most of any one task and not the mean: the GM complained of one task, and a mean over hundreds hides it (S3759).
//
// UNKNOWN IS NEVER 0: a task with no line of its tokens, no builder or no step found is named, and past [`UNKNOWN_SHARE`] of them there is no
// `NUMBER` line and the exit is 1.
// PROCESS: GM_ESCALATIONS_FILTERED.complaint_proved

use super::steps::Step;
use super::*;

// How many tenths of the tasks that changed Rust code may be unknown before no number is given.
// PROCESS: GUESS (one badly logged task in ten moves the mean little; more would be a figure of something else)
const UNKNOWN_SHARE: usize = 1;
// How far apart two lines of one `make` may lie and still be one run of the formatter, in seconds: it goes a crate at a time.
// PROCESS: GUESS (the crates of one run began within 0.1 s of each other on 2026-12-29)
const ONE_RUN_S: f64 = 1.0;
// The step of formatting, whose word and its parts' (`format:tree`) are the page's for it.
const FORMAT: &str = "format";
// What the commit hook's own line opens with in its script, whose date says from when its runs are logged.
const HOOK_LINE: &str = "--src commit-hook";
const HOOK: &str = "scripts/git-hooks/pre-commit";
const HAND_IN: &str = "builder-done";

// Whether the commits of each task given changed Rust code, none where they are not found (`karo_gate_pace`'s `rust`).
pub type Rust<'a> =
    &'a (dyn Fn(&Path, &str, &[(String, Vec<String>)]) -> Result<Vec<Option<bool>>, String> + Sync);

// One run of the formatter: the `make` that started it, and whether it wrote, none where its line does not say.
#[derive(Debug, PartialEq)]
struct Run {
    make: String,
    wrote: Option<bool>,
}

// What the page calls formatting: the word of its step, and of each part of it that has one of its own.
fn spoken() -> BTreeSet<String> {
    let all = words::keys("steps").into_iter();
    let own = all.filter(|k| k.split(':').next() == Some(FORMAT));
    own.map(|k| said("steps", k).replace('`', "")).collect()
}

// Whether the page calls `s` formatting.
fn called_so(s: &Step, names: &BTreeSet<String>) -> bool {
    names.contains(&names::name(&s.step, &s.make).replace('`', ""))
}

// The runs of the formatter in one builder's `steps`, which are in the order they began.
fn runs(steps: &[&Step], names: &BTreeSet<String>) -> Vec<Run> {
    // each with the run of its `make` and its end
    let mut out: Vec<(Option<u64>, f64, Run)> = Vec::new();
    let formats = |s: &&&Step| !s.formatter.is_empty() || called_so(s, names);
    for s in steps.iter().filter(formats) {
        let wrote = (!s.formatter.is_empty()).then(|| s.formatter != "asked");
        let same = |r: &&mut (Option<u64>, f64, Run)| {
            s.run.is_some() && r.0 == s.run && s.span.0 <= r.1 + ONE_RUN_S
        };
        match out.iter_mut().rev().find(same) {
            Some(r) => {
                r.1 = r.1.max(s.span.1);
                r.2.wrote = r.2.wrote.max(wrote);
            }
            None => out.push((
                s.run,
                s.span.1,
                Run {
                    make: s.make.clone(),
                    wrote,
                },
            )),
        }
    }
    out.into_iter().map(|r| r.2).collect()
}

// How many of the bullets of `steps`, as the page has them, name one of `names`: as all that the bullet says, or as one of several things.
fn lines(steps: &str, names: &BTreeSet<String>) -> usize {
    let joins = [said("joins", "beside"), said("joins", "then"), ": "];
    let shown = whole::shown(steps).replace('`', "");
    let tells = |line: &&str| {
        let Some((_, text)) = line
            .trim_start()
            .strip_prefix("* ")
            .and_then(|l| l.split_once(": "))
        else {
            return false;
        };
        // a step's title stands in bold, its turns after it
        let text = text.split("** (").next().unwrap_or_default();
        let mut each = vec![text];
        for join in joins.iter().filter(|j| !j.is_empty()) {
            each = each.iter().flat_map(|t| t.split(join)).collect();
        }
        each.push(text);
        let named = |t: &&str| {
            names.iter().any(|n| {
                t.strip_prefix(n.as_str())
                    .is_some_and(|r| r.is_empty() || r.starts_with(" ("))
            })
        };
        each.iter().any(|t| named(t))
    };
    shown.lines().filter(tells).count()
}

// What is counted of one task.
#[derive(Debug, Default)]
struct Counted {
    name: String,
    // Its lines among its steps; and those in the lists of what could have gone together, which tell a step above a second time and are in
    // no figure: a task with the one run at its hand-in has one.
    told: usize,
    listed: usize,
    runs: Vec<Run>,
    // The steps that the page calls formatting and that bear no mark of a run, by the name they are logged under.
    unmarked: BTreeMap<String, usize>,
}

impl Counted {
    fn handed_in(&self) -> bool {
        self.runs.iter().any(|r| r.make == HAND_IN)
    }

    // Its times beyond the one at its hand-in, where one is logged there.
    fn times(&self) -> usize {
        let most = self.runs.len().max(self.told);
        most - usize::from(self.handed_in())
    }

    fn line(&self) -> String {
        let of = |wrote| self.runs.iter().filter(|r| r.wrote == wrote).count();
        let by = by_make(self.runs.iter());
        format!(
            "{}: {} times beyond the hand-in's; lines on the page {} (and {} in its list of what could have gone together); runs {} ({} wrote, {} only asked, {} not told which){}{}",
            self.name,
            self.times(),
            self.told,
            self.listed,
            self.runs.len(),
            of(Some(true)),
            of(Some(false)),
            of(None),
            if by.is_empty() { String::new() } else { format!(", started by {by}") },
            if self.handed_in() { "" } else { "; NONE LOGGED AT ITS HAND-IN" }
        )
    }
}

// The runs by what started them, as `builder-checks 5, format 1`.
fn by_make<'a>(runs: impl Iterator<Item = &'a Run>) -> String {
    let mut by: BTreeMap<&str, usize> = BTreeMap::new();
    for r in runs {
        *by.entry(&r.make).or_default() += 1;
    }
    let each = by.iter().map(|(make, n)| format!("{make} {n}"));
    each.collect::<Vec<_>>().join(", ")
}

// The task `w` counted; none where no builder of it or no step of theirs is logged.
fn counted(w: &Whole, steps: &Steps) -> Option<Counted> {
    let mut out = Counted {
        name: w.name.clone(),
        ..Counted::default()
    };
    let (of, mut seen) = (spoken(), 0);
    for b in &w.builders {
        let own = steps::of(steps, &b.agent);
        out.runs.extend(runs(&own, &of));
        seen += own.len();
        for s in own {
            if s.formatter.is_empty() && called_so(s, &of) {
                *out.unmarked.entry(s.step.clone()).or_default() += 1;
            }
        }
    }
    if seen == 0 {
        return None;
    }
    let told = tell(("", w), &Value::Null, &answers(w.files.iter()));
    for b in told["builders"].as_array().into_iter().flatten() {
        out.told += lines(b["steps"].as_str().unwrap_or_default(), &of);
        for list in ["alone", "waited"] {
            let each = b[list].as_array().into_iter().flatten();
            let each = each.filter_map(|s| s["step"].as_str());
            out.listed += each.filter(|s| of.contains(&s.replace('`', ""))).count();
        }
    }
    Some(out)
}

// What the finished tasks of a stretch came to.
#[derive(Default)]
struct Found {
    counted: Vec<Counted>,
    // Those that changed no Rust code, and those not known, by name.
    other: Vec<String>,
    unknown: Vec<String>,
}

fn find(
    root: &Path,
    common: &Path,
    (lo, hi): (f64, f64),
    (home, rust, now): (&Path, Rust, u64),
) -> Result<Found, String> {
    // the page's words
    Files::of(root, common);
    let done = ticked::on_develop(root, (lo, hi))?;
    let done: Vec<(String, String)> = done.into_iter().map(|(_, k)| k).collect();
    let mut out = Found::default();
    if done.is_empty() {
        return Ok(out);
    }
    let rows = log_of(common, &of_any(&done));
    let got = read(&rows, &done, lo - BACK_S, &mut |_, _| None);
    let whole = |t: &&Task| t.known == Known::Whole;
    let (known, partial): (Vec<&Task>, Vec<&Task>) = got.tasks.iter().partition(whole);
    let missing = got.missing.iter().map(|n| {
        let (feature, id) = n.split_once(' ').unwrap_or(("", n));
        (feature.to_owned(), vec![id.to_owned()])
    });
    let keys = known.iter().chain(&partial).map(|t| key(t));
    let keys: Vec<(String, Vec<String>)> = keys.chain(missing).collect();
    let mut of_rust = rust(common, &iso_of(lo - BACK_S), &keys)?;
    let named = keys.iter().zip(&of_rust).skip(known.len());
    for ((feature, ids), own) in named {
        let name = called(&format!("{feature} {}", ids.join(",")));
        let into = if *own == Some(false) {
            &mut out.other
        } else {
            &mut out.unknown
        };
        into.push(name);
    }
    of_rust.truncate(known.len());
    let mut in_rust: Vec<&Task> = Vec::new();
    for (t, own) in known.into_iter().zip(of_rust) {
        match own {
            Some(true) => in_rust.push(t),
            Some(false) => out.other.push(called(&t.name)),
            None => out.unknown.push(called(&t.name)),
        }
    }
    let projects = super::super::super::folders::projects(common, &home.join(".claude/projects"));
    let mut spans = vec![(lo - BACK_S, if hi < secs(now) { hi } else { f64::INFINITY })];
    spans.extend(later(common, &rows, &in_rust, hi));
    let index = Index::between(&projects, &spans);
    let keys: Vec<(String, Vec<String>)> = in_rust.iter().map(|t| key(t)).collect();
    let found = keys.iter().flat_map(|(f, ids)| index.of(f, ids));
    let logs = logged(common, lo - BACK_S, found.map(|(p, _)| p), &[]);
    let helps = names::helps(root);
    let all = wholes_of(
        (root, common, home),
        &rows,
        (hi, &in_rust),
        (&index, &logs, &Again::default()),
        vec![None; in_rust.len()],
        &helps,
    );
    let words = words::spoken();
    let each = each(&all, |w| {
        words::speak(words);
        counted(w, &logs.0 .0).ok_or_else(|| w.name.clone())
    });
    for one in each {
        match one {
            Ok(one) => out.counted.push(one),
            Err(name) => out.unknown.push(name),
        }
    }
    out.counted.sort_by_key(|c| std::cmp::Reverse(c.times()));
    Ok(out)
}

// The report of `found`, and why it gives no number where it gives none; `hook` since when the commit hook's runs are logged, `most` whether the
// number is the most of one task.
fn render(
    found: &Found,
    (lo, hi): (f64, f64),
    hook: Option<f64>,
    most: bool,
) -> (String, Option<String>) {
    let (n, unknown) = (found.counted.len(), found.unknown.len());
    let mut out = format!(
        "# Formatting beyond the one at the hand-in, {} to {}\n\nA task's times: its lines on the page of make ttt, each task told as the page tells one, or its runs of the formatter, whichever is more.\n\n",
        iso_of(lo), iso_of(hi)
    );
    for c in &found.counted {
        let _ = writeln!(out, "{}", c.line());
    }
    let all = || found.counted.iter().flat_map(|c| &c.runs);
    let _ = writeln!(
        out,
        "\nRuns by what started them: {} in all: {}",
        all().count(),
        by_make(all())
    );
    let top = found.counted.first();
    if let Some(top) = top {
        let _ = writeln!(out, "The most of one task: {}, {}", top.times(), top.name);
    }
    let mut unmarked: BTreeMap<&str, usize> = BTreeMap::new();
    for (step, n) in found.counted.iter().flat_map(|c| &c.unmarked) {
        *unmarked.entry(step).or_default() += n;
    }
    let each: Vec<String> = unmarked.iter().map(|(s, n)| format!("{s} {n}")).collect();
    let _ = writeln!(out, "Steps the page calls formatting that bear no mark of the formatter, counted all the same: {} {}", unmarked.values().sum::<usize>(), each.join(", "));
    for (what, names) in [
        ("Changed no Rust code, in neither figure", &found.other),
        (
            "NOT KNOWN, no builder or no step of theirs in the logs",
            &found.unknown,
        ),
    ] {
        let _ = writeln!(out, "{what}: {} {}", names.len(), names.join(", "));
    }
    if hook.is_none_or(|at| at > lo) {
        let at = hook.map_or_else(|| "now".to_owned(), iso_of);
        let _ = writeln!(out, "NOT KNOWN: runs of the commit hook before {at}, which no log holds; the count may be too low by them");
    }
    if unknown * 10 > (n + unknown) * UNKNOWN_SHARE {
        let why = format!(
            "{unknown} of {} tasks that changed Rust code are not known, so no number is given",
            n + unknown
        );
        return (out, Some(why));
    }
    let sum: usize = found.counted.iter().map(Counted::times).sum();
    let mean = whole_number(sum) / whole_number(n.max(1));
    let number = if most {
        whole_number(top.map_or(0, Counted::times))
    } else {
        mean
    };
    let _ = writeln!(out, "NUMBER {} WORK {n}", fixed(number, 2));
    (out, None)
}

// Since when the commit hook logs its runs: the first commit on `develop` whose hook does.
fn hook_since(root: &Path) -> Option<f64> {
    let develop = karo_project::text("{branches.develop}");
    let asked = format!("-S{HOOK_LINE}");
    let words = ["log", "--format=%ct", &asked, develop, "--", HOOK];
    let found = karo_gate_core::record::repo::git(root, &words);
    found.lines().last()?.trim().parse().ok()
}

// `karo-gate measure format-repeats [--root <tree>] --since <utc> [--until <utc>] [--most]`, `rust` finding whose commits changed Rust code.
#[must_use]
pub fn cli(args: &[String], now: u64, home: &Path, rust: Rust) -> Reply {
    let name = "format-repeats";
    let [since, until, root] = ["--since", "--until", "--root"].map(Spec::value);
    let specs = [since, until, root, Spec::flag("--most")];
    let p = match parse_with(args, &specs, 0) {
        Ok(p) => p,
        Err(why) => return reply(String::new(), format!("{name}: {why}\n"), 2),
    };
    let root = Path::new(p.text("--root", "."));
    let told = common_of(root).and_then(|common| {
        let span = bounds((p.text("--since", "24h"), p.text("--until", "")), now)?;
        let found = find(root, &common, span, (home, rust, now))?;
        Ok(render(&found, span, hook_since(root), p.on("--most")))
    });
    match told {
        Ok((out, None)) => reply(out, String::new(), 0),
        Ok((out, Some(why))) => reply(out, format!("{name}: {why}\n"), 1),
        Err(why) => reply(String::new(), format!("{name}: {why}\n"), 1),
    }
}

#[cfg(test)]
mod tests;
