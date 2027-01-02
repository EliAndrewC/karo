// The gate's program for the measurements, `karo-gate-measure`: the verbs of [`VERBS`], which `scripts/gates/karo-gate.sh` hands to it.
// Being a program of its own, it is built from the crates its `Cargo.toml` names and those they build on, so an edit of any other crate
// of the gate does not rebuild it. `karo-gate` answers the same verbs, through [`dispatch`].

use std::path::{Path, PathBuf};
use std::process::Command;

use karo_gate_core::Reply;
use karo_gate_measure::measure::usage_log::report::ttt::repeats;
use karo_gate_measure::measure::usage_log::report::{
    busy_spend, promotions, rate, throttle_spend, token_spend, ttt, validations,
};
use karo_gate_measure::{measure, preflight};
use karo_gate_pace::pace::{self, changed, recompiled};
use karo_gate_process_review::run;
use karo_gate_split::{count, rename};
use karo_gate_step_times::steps;
use karo_gate_tree::top;

// The program's name, its `[[bin]]`.
pub const NAME: &str = "karo-gate-measure";

// A verb's arm: the reply to the words after the verb.
pub type Arm = fn(&[String]) -> Reply;

// The verbs this program answers: `scripts/gates/karo-gate.sh`'s `measure` arm, word for word (`rust/gate/src/lib.rs`'s test holds
// the two equal).
pub const VERBS: &[&str] = &["measure", "preflight"];

// The command line `args` where its verb is this program's.
#[must_use]
pub fn dispatch(args: &[String]) -> Option<Reply> {
    let verb = args.first()?;
    arm(verb).map(|run| run(&args[1..]))
}

// The command line, as the program answers it (a test's door).
#[must_use]
pub fn cli(args: &[String]) -> Reply {
    karo_gate_program::cli(NAME, args, &dispatch)
}

// The arm of `verb`; `None` where the verb is not this program's.
#[must_use]
pub fn arm(verb: &str) -> Option<Arm> {
    Some(match verb {
        "measure" => |a| match a.split_first() {
            Some((word, rest)) if word == "pace" => paced(rest),
            Some((word, rest)) if word == "process-review" => reviewed(rest),
            // the points of the week's usage risen an hour, whose WORK reads those lines too
            Some((word, rest)) if word == "week-usage" => {
                rate::cli(rest, measure::now_secs(), &home(), &changed::changed)
            }
            // the tokens of the busiest hours beside the work done, whose lines `pace` reads
            Some((word, rest)) if word == "busy-spend" => {
                busy_spend::cli(rest, measure::now_secs(), &changed::changed)
            }
            // the tokens by the clock and by builders at work, unknown where those lines say that not all is seen
            Some((word, rest)) if word == "token-spend" => {
                token_spend::cli(rest, measure::now_secs(), &home(), &changed::changed)
            }
            Some((word, rest)) if word == "throttle-spend" => {
                throttle_spend::cli(rest, measure::now_secs(), &home(), &changed::changed)
            }
            // the report of the finished tasks' time, turns and tokens, whose sizes and needless compiles `pace` reads
            Some((word, rest)) if word == "ttt" => {
                let asked = ttt::Asked {
                    sizes: &changed::sizes,
                    again: &recompiled::recompiled,
                };
                ttt::cli(rest, measure::now_secs(), &home(), asked)
            }
            // the times formatting is told or run in a finished task, the number of a complaint
            Some((word, rest)) if word == "format-repeats" => {
                repeats::cli(rest, measure::now_secs(), &home(), &changed::rust)
            }
            // the time of each promotion and of its steps, worded by a template
            Some((word, rest)) if word == "promotion-report" => {
                promotions::cli(rest, measure::now_secs(), &home(), &recompiled::recompiled)
            }
            // the same of a validation, or of a practice run of one
            Some((word, rest)) if word == "validation-report" => {
                validations::cli(rest, measure::now_secs(), &home(), &recompiled::recompiled)
            }
            Some((word, rest)) if word == "step-times" => step_times(rest),
            Some((word, rest)) if word == "split" => count::cli(rest, &top()),
            Some((word, rest)) if word == "split-rename" => rename::cli(rest, &top()),
            _ => measure::cli(a, &top()),
        },
        "preflight" => |a| preflight::cli(a),
        _ => return None,
    })
}

fn home() -> PathBuf {
    PathBuf::from(karo_text::env::var("HOME"))
}

// `measure pace` in this tree's clone, by its settings.
fn paced(rest: &[String]) -> Reply {
    let tree = top();
    let place = pace::Place {
        common: karo_text::layout::common_git_dir(&tree),
        tree,
        make: "make".into(),
    };
    pace::cli(rest, &place)
}

// `measure step-times` in this tree's clone, by its settings.
fn step_times(rest: &[String]) -> Reply {
    stepping(top(), |place| steps::cli(rest, karo_os::iso::now(), place))
}

// `go` given where the steps of `tree` are read from, `git` asked there.
fn stepping<T>(tree: PathBuf, go: impl FnOnce(&steps::Place<'_>) -> T) -> T {
    let place = steps::Place {
        common: karo_text::layout::common_git_dir(&tree),
        hooks: karo_os::log::dir(),
        git: &|words| pace::git(&tree, words),
        tree: tree.clone(),
    };
    go(&place)
}

// `program` with `words` in `tree`, told nothing of the make this runs under: that make's flags and its settings (`KEEP=1`), which make puts in the
// environment by name too, would else reach each report's own make.
fn command(program: &str, words: &[&str], tree: &Path) -> Command {
    let mut c = Command::new(program);
    c.args(words).current_dir(tree).env("LC_ALL", "C");
    for v in ["MAKEFLAGS", "MFLAGS", "MAKEOVERRIDES", "MAKELEVEL", "KEEP"] {
        c.env_remove(v);
    }
    c
}

// What `program` with `words` printed in `tree` ([`command`]), or the last line it said in refusing.
fn asked(tree: &Path, program: &str, words: &[&str]) -> Result<String, String> {
    let mut c = command(program, words, tree);
    let out = karo_os::spawn::output(&mut c).map_err(|e| format!("{program}: {e}"))?;
    if out.status.success() {
        return Ok(String::from_utf8_lossy(&out.stdout).into_owned());
    }
    let why = String::from_utf8_lossy(&out.stderr);
    Err(last_said(&why).to_owned())
}

// The last line of `why` that says something.
fn last_said(why: &str) -> &str {
    why.lines()
        .rfind(|l| !l.trim().is_empty())
        .unwrap_or("it said nothing")
}

// `measure process-review` in this tree, `make` and `git` asked there.
fn reviewed(rest: &[String]) -> Reply {
    reviewing(top(), |place| run::cli(rest, place))
}

// `go` given the tree `tree` and how `make` and `git` are asked there.
fn reviewing<T>(tree: PathBuf, go: impl FnOnce(&run::Place<'_>) -> T) -> T {
    let make = |words: &[&str]| asked(&tree, "make", &[&["-s"], words].concat());
    let git = |words: &[&str]| asked(&tree, "git", words);
    let place = run::Place {
        common: karo_text::layout::common_git_dir(&tree),
        tree: tree.clone(),
        make: &make,
        git: &git,
    };
    go(&place)
}

// the git in memory its tests ask through `karo_git_seam` (S2363)
#[cfg(test)]
use karo_held_git as _;

#[cfg(test)]
mod tests;
