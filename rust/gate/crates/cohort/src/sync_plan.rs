// `karo-gate sync-plan <question> [<name>=<value>]...`: what `scripts/sync-with-main.sh` decides. The script asks git and make for the
// facts, hands them here, and carries the answer out; nothing here runs git, pushes or syncs. So each choice is a function of values that
// a test calls, where before only a whole push or sync on a scratch repository reached it.
//
// The answer is one word a line on stdout, the first the choice itself, and what the caller is to be told on stderr. Exit 0 with an
// answer; 1 where the push is refused; 2 for a question or a fact not known here, which the script reads as no answer, as it does a build
// of the gate older than itself.
//
// A fact is `yes` or empty where it is a yes or a no, and the words git printed otherwise. One left out is empty.
//
// PROCESS: HOOK_SUITES_RUN_BY_CHANGE.long_suite_split

use std::collections::HashSet;
use std::fmt::Write as _;
use std::io::Read;
use std::path::Path;

use karo_records::features::{closed_by_status, holding_for, lookup};
use karo_text::layout::Layout;

use crate::Reply;

const USAGE: &str = "usage: karo-gate sync-plan hold|route|stop|in|follow|next|replaced [<name>=<value>]... - answers what a push or a sync of scripts/sync-with-main.sh is to do, and changes nothing\n";

// The answer `words`, a line each, and `told` for the caller's stderr.
fn answer(words: &[&str], told: String) -> Reply {
    Reply {
        stdout: words.iter().fold(String::new(), |all, w| all + w + "\n"),
        stderr: told,
        code: 0,
    }
}

fn refused(why: String, code: i32) -> Reply {
    Reply {
        stdout: String::new(),
        stderr: why,
        code,
    }
}

// The facts of one question, each by its name.
struct Facts<'a>(Vec<(&'a str, &'a str)>);

impl<'a> Facts<'a> {
    // The facts `args`, where each is one of `names`.
    fn read(args: &'a [String], names: &[&str]) -> Option<Self> {
        let fact = |a: &'a String| a.split_once('=').filter(|(n, _)| names.contains(n));
        args.iter().map(fact).collect::<Option<_>>().map(Self)
    }
    fn text(&self, name: &str) -> &'a str {
        let found = self.0.iter().find(|(n, _)| *n == name);
        found.map_or("", |(_, v)| v)
    }
    fn is(&self, name: &str) -> bool {
        !self.text(name).is_empty()
    }
}

// The command line. `root` is the tree it runs in, `stdin` the lines that `hold` and `replaced` read, `env` the landing's exports.
#[must_use]
pub fn cli(
    args: &[String],
    stdin: &mut dyn Read,
    root: &Path,
    env: &dyn Fn(&str) -> String,
) -> Reply {
    let usage = || refused(USAGE.to_owned(), 2);
    let Some((question, args)) = args.split_first() else {
        return usage();
    };
    let names: &[&str] = match question.as_str() {
        "hold" | "replaced" => &[],
        "route" => &["makefile", "asked", "said", "always", "gated"],
        "stop" => &[
            "root",
            "branch",
            "head",
            "tip",
            "landed",
            "tip-landed",
            "tip-behind",
        ],
        "in" => &["hook", "develop"],
        "follow" => &["stray", "at", "want", "dirty", "lock"],
        "next" => &["code", "held", "want", "now", "tip"],
        _ => return usage(),
    };
    let Some(facts) = Facts::read(args, names) else {
        return usage();
    };
    let mut lines = || {
        let mut text = Vec::new();
        let read = stdin.read_to_end(&mut text);
        read.map(|_| String::from_utf8_lossy(&text).into_owned())
            .map_err(|why| {
                refused(
                    format!("karo-gate sync-plan: cannot read stdin: {why}\n"),
                    2,
                )
            })
    };
    match question.as_str() {
        "hold" => lines().map_or_else(|no| no, |delta| hold(&asked(root, &delta, env), &delta)),
        "replaced" => lines().map_or_else(|no| no, |text| told_replaced(&text)),
        "route" => route(&facts),
        "stop" => stop(&facts),
        "in" => sync_in(&facts, coordinator(root)),
        "follow" => follow(&facts),
        _ => next(&facts),
    }
}

// A feature that a push asks after: its directory, what holds it (an error holds it too), and whether its spec's status line closes it.
struct Asked {
    dir: String,
    held: Result<Vec<String>, String>,
    closed: bool,
}

// The features a push of the changed paths `delta` asks after: each one it touches, and the one `.tooling/feature.json` names, found
// where it stands now. A task that the landing ticks holds nothing (`KARO_LAND_TICKS`, of the feature `SPECIFY_FEATURE`). An error of
// the status line is read as not closed, so the hold fails closed.
// PROCESS: LANDING_TAKES_FINISHED_WORK.active_task_holds
fn asked(root: &Path, delta: &str, env: &dyn Fn(&str) -> String) -> Vec<Asked> {
    let mut dirs: Vec<String> = delta.lines().filter_map(lookup::holder_of).collect();
    dirs.extend(pointer(root));
    dirs.sort();
    dirs.dedup();
    let (ticks, landed) = (env("KARO_LAND_TICKS"), env("SPECIFY_FEATURE"));
    dirs.into_iter()
        .map(|dir| {
            let at = root.join(&dir);
            Asked {
                held: holding_for(&at, &ticks, &landed),
                closed: closed_by_status(&at).unwrap_or(false),
                dir,
            }
        })
        .collect()
}

// The feature directory that `.tooling/feature.json` names, if it names one.
#[must_use]
pub fn pointer(root: &Path) -> Option<String> {
    let file = karo_os::tooling_home::pointer(root);
    let words = [
        file.to_string_lossy().into_owned(),
        "feature_directory".to_owned(),
    ];
    let got = karo_gate_core::logs::json_field(&words);
    let dir = got.stdout.trim();
    (!dir.is_empty() && dir != "-").then(|| lookup::pointed(root, dir))
}

// Whether a push of the changed paths `delta` lands: not while a feature it asks after has a started task, unless what it carries is that
// one feature's own directory alone, which claims its number.
// PROCESS: LANDING_TAKES_FINISHED_WORK.spec_claim_passes
fn hold(asked: &[Asked], delta: &str) -> Reply {
    let holds = |a: &&Asked| !a.closed && a.held.as_ref().map_or(true, |lines| !lines.is_empty());
    let active: Vec<&Asked> = asked.iter().filter(holds).collect();
    let names: Vec<&str> = active.iter().map(|a| a.dir.as_str()).collect();
    let names = names.join(" ");
    let inside = |path: &str| {
        let of = |a: &&Asked| {
            path.strip_prefix(&a.dir)
                .is_some_and(|r| r.starts_with('/'))
        };
        active.iter().any(of)
    };
    let outside: Vec<&str> = delta
        .lines()
        .filter(|p| !p.is_empty() && !inside(p))
        .collect();
    if active.is_empty() {
        return answer(&["free"], String::new());
    }
    if active.len() == 1 && outside.is_empty() {
        return answer(&["claim", &format!("sync-with-main: feature {names} is in progress - this push is its specs/ directory alone (the claim), allowed")], String::new());
    }
    let mut said = format!("\n\u{1b}[1mREFUSED: feature {names} has a task IN PROGRESS - its work lands with the task.\u{1b}[0m\n");
    for a in active {
        let lines = a.held.as_ref().map_or_else(
            |why| vec![why.as_str()],
            |l| l.iter().map(String::as_str).collect(),
        );
        for line in lines {
            let _ = writeln!(said, "  {} holds: {line}", a.dir);
        }
    }
    said += "Neither route lands a feature in progress, and there is no flag. The one exception is a push of\nthat feature's own specs/ directory ALONE (the spec-number claim); this delta also touches:\n";
    for path in outside {
        let _ = writeln!(said, "  {path}");
    }
    said += "Hand the task in with `make builder-done F=<n> T=<id> MSG=\"<subject>\"` (its commit carries its tick; the lane lands it: it runs what the\nlanding owes and pushes it), or move the unrelated change to another clone. The work stays here - mid-task work is sacred.\n\n";
    refused(said, 1)
}

// The push's route, and then the project's gates that it owes. With a Makefile the route is what `make ci-status` said, and a word it
// does not know refuses the push, for engine code may stand in the delta. Without one the tree is a fixture, which alone may ask for a
// route (`CI_ROUTE`); it has nothing to gate. The gates of the gated route are asked on no other.
// PROCESS: PAID_CI_RUN_CONDITIONS.route_by_delta
// PROCESS: PAID_CI_RUN_CONDITIONS.undecided_refused
// PROCESS: NO_KNOWN_REGRESSION_LANDS.cohort_required
fn route(f: &Facts) -> Reply {
    let (asked, said) = (f.text("asked"), f.text("said"));
    let route = match (f.is("makefile"), said) {
        (true, "DIRECT" | "GATED") => said,
        (true, _) => {
            let said = if said.is_empty() { "nothing" } else { said };
            return refused(format!("sync-with-main: could not decide the route ('make ci-status ROUTE=1' said '{said}') - not pushing. Run it by hand to see why.\n"), 1);
        }
        (false, _) if asked.is_empty() => "DIRECT",
        (false, _) => asked,
    };
    let of_route = if route == "GATED" {
        f.text("gated")
    } else {
        ""
    };
    let gates = f.text("always").split_whitespace();
    let words: Vec<&str> = [route]
        .into_iter()
        .chain(gates)
        .chain(of_route.split_whitespace())
        .collect();
    answer(&words, String::new())
}

// What a stop does with the tree's backup branch: `push` HEAD to it, `delete` it, or `leave` it. `landed`: main holds HEAD. `tip`: the
// branch's commit on GitHub, empty for none; `tip-landed`: main holds it; `tip-behind`: HEAD does.
// PROCESS: UNLANDED_WORK_BACKED_UP.deleted_once_on_main
// PROCESS: UNLANDED_WORK_BACKED_UP.fast_forward_only
fn stop(f: &Facts) -> Reply {
    let (root, branch) = (f.text("root"), f.text("branch"));
    let leave = |told| answer(&["leave"], told);
    if f.is("landed") {
        return match (f.is("tip"), f.is("tip-landed")) {
            (false, _) => leave(String::new()),
            (true, true) => answer(&["delete"], String::new()),
            (true, false) => leave(format!("sync-with-main: {branch} on GitHub holds commits main lacks - kept (only a branch main contains is deleted)\n")),
        };
    }
    if f.is("tip") && f.text("tip") == f.text("head") {
        return leave(String::new());
    }
    if f.is("tip") && !f.is("tip-behind") {
        return leave(format!("sync-with-main: this clone's HEAD is NOT backed up - {branch} on GitHub holds commits HEAD lacks (a clone rebuilt under this name?); nothing was forced. The command below merges that backup's commits into this clone's HEAD, so they land on main with this clone's work - it is the GM's decision, never run by a session unasked:\n  git -C {root} fetch origin refs/heads/{branch} && git -C {root} merge --no-edit FETCH_HEAD && git -C {root} push origin HEAD:refs/heads/{branch}\n"));
    }
    answer(&["push"], String::new())
}

// Whether `root` is the coordinator's tree, by the layout.
fn coordinator(root: &Path) -> bool {
    Layout::of(root).is_some_and(|l| l.coordinator() == root)
}

// What a sync-in does, a line each:
// - `fetch`: GitHub is asked `no`, `bounded` (the edit hook's run, which goes on without an answer) or `waited`;
// - `mirror`: the main checkout is the render runner's to move (`follows`), or this run's (`refreshed`), and the edit hook's from the refs
//   at hand (`local`);
// - `take`: GitHub main by a `pull`, by a `merge` of the ref at hand (a pull would ask GitHub again, with no bound), or `none`;
// - `develop`: whether the tree takes develop.
//
// `develop`: the repository has a develop, the staged tiers. There the coordinator's tree takes develop alone: GitHub main merged into it
// held an archive that staging did not, and every filing stopped on it.
// PROCESS: SYNC_IN_LOCK_BOUNDED.staged_tree_takes_develop
// PROCESS: SYNC_IN_LOCK_BOUNDED.hook_fetch_bounded
// PROCESS: SYNC_IN_LOCK_BOUNDED.checkout_follows_develop
fn sync_in(f: &Facts, coordinator: bool) -> Reply {
    let (hook, develop) = (f.is("hook"), f.is("develop"));
    let staged = develop && coordinator;
    let fetch = match (hook, staged) {
        (true, true) => "no",
        (true, false) => "bounded",
        (false, _) => "waited",
    };
    let mirror = match (develop, hook) {
        (true, _) => "follows",
        (false, true) => "local",
        (false, false) => "refreshed",
    };
    let take = match (staged, hook) {
        (true, _) => "none",
        (false, true) => "merge",
        (false, false) => "pull",
    };
    let develop = if staged { "yes" } else { "no" };
    answer(&[fetch, mirror, take, develop], String::new())
}

// What is done with a main checkout that is to follow develop: `move` it, let it `stand`, or it is `held` and why. `stray` says that it
// holds a commit of nobody's branch, `at` and `want` are its commit and develop's, `dirty` its changed tracked files, `lock` that a git
// command is at work in it.
// PROCESS: SYNC_IN_LOCK_BOUNDED.checkout_moved_clean
// PROCESS: SYNC_IN_LOCK_BOUNDED.diverged_checkout_stops
fn follow(f: &Facts) -> Reply {
    let held = |why: &str| answer(&["held", why], String::new());
    if let Some(stray) = f.text("stray").lines().next() {
        return held(stray);
    }
    if f.text("at") == f.text("want") {
        return answer(&["stand"], String::new());
    }
    if f.is("dirty") {
        return held(&format!(
            "its tracked files are changed: {}",
            f.text("dirty")
        ));
    }
    if f.is("lock") {
        return held("a git command is at work in it (index.lock)");
    }
    answer(&["move"], String::new())
}

// What the render runner does after a pass: it ends as `failed`, `held` or `ok`, or goes `again`. `code` is the render's exit, `tip` the
// commit it drew, `now` the checkout's since; `want` is develop's, empty where the repository has none.
// PROCESS: SYNC_IN_LOCK_BOUNDED.render_detached
fn next(f: &Facts) -> Reply {
    let (now, want) = (f.text("now"), f.text("want"));
    let word = if f.text("code") != "0" {
        "failed"
    } else if f.is("held") {
        "held"
    } else if (!want.is_empty() && now != want) || now != f.text("tip") {
        "again"
    } else {
        "ok"
    };
    answer(&[word], String::new())
}

// The commits among `ours`, a line each and the newest first, that main's rewrite replaced: those the rows `rows`, an old id and its new
// one, give another id. A rewrite that starts partway keeps the earlier commits, each a row of one id twice.
// PROCESS: UNRELATED_HISTORY_REFUSED.unrelated_tree_refused
#[must_use]
pub fn replaced<'a>(rows: &str, ours: &'a str) -> Vec<&'a str> {
    let old: HashSet<&str> = rows
        .lines()
        .filter_map(|l| l.trim_start().split_once(' '))
        .filter(|(old, new)| old != new)
        .map(|(old, _)| old)
        .collect();
    ours.lines().filter(|c| old.contains(c)).collect()
}

// `replaced`'s answer over the rows and the tree's commits in one text: how many, then the newest; `0` for none.
fn told_replaced(text: &str) -> Reply {
    let held = replaced(text, text);
    let count = held.len().to_string();
    let mut words = vec![count.as_str()];
    words.extend(held.first());
    answer(&words, String::new())
}

#[cfg(test)]
mod tests;
