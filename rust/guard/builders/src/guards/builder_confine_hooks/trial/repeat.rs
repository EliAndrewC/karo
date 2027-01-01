// A PROOF BY REPETITION: one check run many times, for a fault that only now and then shows. F536.T01's builder ran `make rust-test` 20 to 26
// times over in each of five stretches, 138 minutes, its script giving the test file new text before each run, so that each compiled anew.
//
// ONE THAT RUNS A SLOW CHECK EVERY TIME ([`compiles`]) is refused before it starts: the test program, built once, is repeated in its place
// by `make under-load`, which takes no call without a count and a bound in minutes. The check itself repeated, as where the check is what was
// changed, passes by [`super::TOKEN`] with its count and minutes as the reason.
//
// ONE OF A BUILT PROGRAM ([`counted`]) adds to the minutes that `trial.rs` holds a task to, whatever the task's type but a measurement.
//
// A LOOP COUNTS BY ITS HEADER, [`LOOP`]: over `seq`, numbers or `((`. One over crates or names runs each once, and a `while` mostly waits.
// Nor does one that follows one check to its end: `for i in 1 2 3; do timeout 170 make builder-checks > l; grep -q 'goes on' l || break; done`,
// 20 of the 42 loops of four days, each of which asked for the words the check prints while it runs, [`ON`]. A loop that breaks off at the
// first red asks for none, and is a repeat.
//
// THE BOUND GIVEN IS COUNTED BEFORE IT IS WAITED ([`bound`]): a `make under-load` whose `MAX_MINUTES` would take the task past its 10 is
// refused, not the call after it. The escape of either refusal states its figures ([`figured`]).
// NOT SEEN: a loop inside a Python or Perl script, a script outside the task's scratch and the measurements' folders, one command sent again
// call by call.

use std::collections::BTreeSet;
use std::path::Path;

use karo_base::make::invoked_for_real;
use karo_text::regex::{build, Lazy};
use karo_text::shape::{strip_heredocs, strip_quotes};

use super::{runs, scratch, CD, SCRIPT, WROTE};

// The checks that start the tools, and mostly a compile, at each run.
const CHECKS: [&str; 4] = [
    "rust-test",
    "rust-recheck",
    "crate-checks",
    "builder-checks",
];

// What a check prints while it runs on without its call, and a loop that follows it asks for.
const ON: &str = "goes on";

// PROCESS: COMPILER_RUNS_SUPERVISED.load_bounded
// The most `make under-load` takes (`under_load.rs`), and so what a bound that cannot be read, a variable, may be.
const CAP_MIN: f64 = 60.0;

static LOOP: Lazy = Lazy::new(
    |t| t.contains("for"),
    || {
        build(r"\bfor[ \t]+\w+[ \t]+in[ \t]+(?:\$\([ \t]*seq\b|`[ \t]*seq\b|\{\d+\.\.|\d+(?:[ \t]+\d+)+[ \t]*[;\n])|\bfor[ \t]*\(\(")
            .expect("the counted loop's pattern")
    },
);
static EDGE: Lazy = Lazy::new(
    |t| t.contains("do"),
    || build(r"\b(?:do|done)\b").expect("the loop's edges"),
);
static BOUND: Lazy = Lazy::new(
    |t| t.contains("MAX_MINUTES="),
    || build(r#"\bMAX_MINUTES=["']?([^\s"';]+)"#).expect("the bound's pattern"),
);
static FIGURE: Lazy = Lazy::new(
    |_| true,
    || build(r"\d+(?:\.\d+)?").expect("the figure's pattern"),
);

// `text` without its comments, whose apostrophes would pass for quotes and hide what follows.
fn uncommented(text: &str) -> String {
    let (mut out, mut quote, mut before) = (String::new(), None, '\n');
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        let opens = before.is_whitespace() || ";&|(".contains(before);
        if c == '#' && quote.is_none() && opens {
            before = '\n';
            if chars.any(|c| c == '\n') {
                out.push('\n');
            }
            continue;
        }
        out.push(c);
        if c == '\\' && quote != Some('\'') {
            out.extend(chars.next());
        } else if quote == Some(c) {
            quote = None;
        } else if quote.is_none() && (c == '\'' || c == '"') {
            quote = Some(c);
        }
        before = c;
    }
    out
}

fn checks(text: &str) -> bool {
    invoked_for_real(text)
        .iter()
        .any(|t| CHECKS.contains(&t.as_str()))
}

// Whether `text` runs `make under-load`.
fn loaded(text: &str) -> bool {
    invoked_for_real(text).iter().any(|t| t == "under-load")
}

// What stands from the first `do` of `rest` to its own `done`.
fn body(rest: &str) -> &str {
    let (mut depth, mut from) = (0_usize, 0);
    for edge in EDGE.find_iter(rest).map_while(Result::ok) {
        if edge.as_str() == "do" {
            from = if depth == 0 { edge.start() } else { from };
            depth += 1;
        } else if depth <= 1 {
            return &rest[from..edge.start()];
        } else {
            depth -= 1;
        }
    }
    &rest[from..]
}

// Whether a counted loop of the shell text `text` runs a slow check at each turn and does not follow one.
fn loops(text: &str) -> bool {
    let text = uncommented(&strip_heredocs(text));
    let follows = text.contains(ON);
    let text = strip_quotes(&text);
    let mut heads = LOOP.find_iter(&text).map_while(Result::ok);
    heads.any(|l| {
        let body = body(&text[l.end()..]);
        let mut words = body.split(|c: char| !c.is_alphanumeric());
        checks(body) && !(follows && words.any(|w| w == "break"))
    })
}

// Whether `cmd` may be either, asked before any file is read.
pub(super) fn may(cmd: &str) -> bool {
    cmd.contains("under-load")
        || LOOP.is_match(cmd) && (cmd.contains("/deps/") || CHECKS.iter().any(|c| cmd.contains(c)))
}

// Whether the shell text `text` repeats a check or a built test program.
pub(super) fn counted(text: &str) -> bool {
    loops(text)
        || loaded(text)
        || (text.contains("/deps/")
            && LOOP.is_match(&strip_quotes(&uncommented(&strip_heredocs(text)))))
}

// PROCESS: TIME_THE_GOAL_COUNT_THE_GATE.trial_not_waited_out
// Whether `cmd` repeats a slow check, each run of it starting the tools anew: in a loop of its own, by `make under-load`, or by a script it
// writes and runs or that stands in the task's scratch or a measurement's folder. The script is read as it stands now, so one mended since passes.
pub(crate) fn compiles(cmd: &str) -> bool {
    // what `make under-load` is given to run, without its opening quote
    let given = cmd.split_once("CMD=").map_or("", |(_, g)| g);
    let given = given.trim_start_matches(['"', '\'']);
    if loops(cmd) || (loaded(cmd) && checks(given)) {
        return true;
    }
    scripts(cmd).iter().any(|t| loops(t))
}

// The text of each shell script that `cmd` runs, as it stands now: one `cmd` writes, or one in the task's scratch or a measurement's folder.
fn scripts(cmd: &str) -> Vec<String> {
    let text = strip_heredocs(cmd);
    let wrote: Vec<_> = WROTE.captures_iter(cmd).map_while(Result::ok).collect();
    let dir = CD
        .captures(&text)
        .map_or(String::new(), |c| c[1].to_owned());
    let read = |path: &str| {
        if let Some(w) = wrote.iter().rfind(|w| &w[1] == path) {
            return Some(w[3].to_owned());
        }
        let file = Path::new(&dir).join(path);
        let ours = scratch(&file) || file.iter().any(|d| d == "measurements");
        ours.then(|| std::fs::read_to_string(file).ok()).flatten()
    };
    let named = SCRIPT.find_iter(&text).map_while(Result::ok);
    let run = named
        .map(|m| m.as_str())
        .filter(|p| p.ends_with(".sh") && runs(&text, p));
    // once each: a command that writes a script and runs it names it twice
    let run: BTreeSet<&str> = run.collect();
    run.into_iter().filter_map(read).collect()
}

// The minutes that `cmd` may yet take by the bounds it and the scripts it runs give `make under-load`; none where no such thing runs.
pub(crate) fn bound(cmd: &str) -> f64 {
    let mut texts = scripts(cmd);
    texts.push(cmd.to_owned());
    let given = |t: &String| BOUND.captures(t).and_then(|g| g[1].parse().ok());
    let loads = texts.iter().filter(|t| loaded(t));
    loads.map(|t| given(t).unwrap_or(CAP_MIN)).sum()
}

// Whether an escape's reason states a count and its minutes, two figures at the least.
pub(crate) fn figured(why: &str) -> bool {
    FIGURE.find_iter(why).map_while(Result::ok).take(2).count() == 2
}

// The refusal of a `make under-load` of `who` whose bound, `ahead` minutes, would pass what is left after `spent`.
pub(crate) fn over(who: &str, spent: f64, ahead: f64) -> String {
    let most = super::MOST_MIN;
    format!(
        "BLOCKED (builder-confine): {who} has waited {spent:.0} minutes on trials and repeats, and MAX_MINUTES={ahead:.0} more would pass the {most:.0} that all of a task's together may take.\n\nGive a MAX_MINUTES of at most {:.0}, with fewer LOOPS or more COPIES. Needs longer? Hand in, the report saying `not yet read under load`, and file the reading with its count and minutes (`make task-add`).\n\nThe change cannot be decided without it: {}=\"<runs> x <minutes each> = <minutes>: <why>\" in the command, its figures with it.",
        (most - spent).floor().max(0.0),
        super::TOKEN
    )
}

// The refusal of such a call of `who`.
pub(crate) fn refusal(who: &str) -> String {
    format!(
        "BLOCKED (builder-confine): {who} repeats a whole check in a loop, and each run starts the tools and may compile anew.\n\nBuild once (`make rust-test CRATE=<dir> ONLY=\"<test>\"`), time one run of the built program, and repeat that: `make under-load CMD=\"<program> --exact <test>\" COPIES=<n> LOOPS=<n> MAX_MINUTES=<LOOPS x one run's minutes, doubled for the load>`; the program: `ls -t ~/.cache/l7r-cargo-target/<tree>/debug/deps/<crate>-* | grep -v '[.]d$' | head -1`. Over {:.0} minutes for all of the task's together? Hand in, the report saying `not yet read under load`, and file the reading with its count and minutes (`make task-add`).\n\nFollowing one check to its end? Have the loop ask for its words: `grep -q 'goes on' <log> || break`. Only the whole check will show it: {}=\"<runs> x <minutes each> = <minutes>: <why>\" in the command, its figures with it.",
        super::MOST_MIN,
        super::TOKEN
    )
}
