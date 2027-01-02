// `make promotion-fix MSG= [GUARD=]`: the whole of a red promotion, mended in one tree, checked there and put onto `develop` by its builder,
// with no second promotion. It is that builder's check run and its hand-in at once, and is run again after each stop.
//
// 1. The tree it is run in must be held for a red promotion's one repair (an `integrate` entry whose `why` is `promotion`).
// 2. What the tree holds uncommitted is committed as MSG, past the refusals of any hand-in (`Found::unfit`): a merge whose conflict was
//    resolved as that merge. Before that commit, a changed refusal or setting must be answered for its process decision, as at a
//    hand-in (`hand_in/process_exits.rs`). A tree with nothing uncommitted is taken as it stands.
// 3. Each of promotion's own checks is run there, all of them, so that one run names every red. A check whose code did not change
//    since it passed answers from the greens it keeps itself. A red ends the command with nothing moved.
// 4. `develop`'s tip is merged in where the tree lacks it. A conflict that no rule of the carry resolves is left in the tree for the
//    builder. Where the merge brought more than documents the checks run again, and `develop` is looked at again.
// 5. The tree, as it goes onto `develop`, is asked what a snapshot is asked before its checks (`snapshot/questions.rs`): a task id used
//    twice, a hand-in of `develop`'s reverted, a feature closed with work owed. One that stands ends the command with nothing moved.
// 6. The libraries of the tree are compiled into the shared compiler cache, as a green promotion does before its move ([`filled`]).
//    `develop` is then moved by the swap. One lost to a filing goes back to 4. The lines of a green promotion are written, under the red
//    snapshot's id with the repair named, and what follows any move is done ([`after_move`]). What they say is kept in the tree's git
//    directory from before the swap ([`MOVE`]), so a command killed after it is finished by the next run ([`cut_short`]).
//
// 7. `develop` is taken back into `staging`, the repair answered and the tree freed (`promotion_fix/staging.rs`). Run again once `develop`
//    was moved, the command does this step alone ([`landed`]).
//
// Promotion's runner is not stopped: it takes no snapshot while the repair is open.

use std::path::{Path, PathBuf};

use karo_gate_core::Reply;
use karo_gate_land_base::branches::{self, short, Swap, DEVELOP};
use karo_gate_land_base::unfinished::{git, git_dir};
use karo_gate_land_carry::keep;
use karo_gate_land_carry::take_main::{merge_as, Sides};
use karo_gate_land_filing::fast_track::documents_alone;
use karo_gate_land_hand_in::hand_in::{changed_rules_owed, Asked};
use karo_gate_task_brief::builder_done::{self, Found, Words};
use karo_lane::repair_type::{INTEGRATE, WHY_PROMOTION};
use karo_text::builder_pool;
use serde_json::{json, Value};

use crate::log;
use crate::snapshot::{
    after_move, chain, order, questions, timed, together, untested, Tier, REPORTED,
};
use crate::tier::{at, line, lines};

// The exit where `develop`'s merge stops in conflict, left in the tree.
// PROCESS: NONE
pub const CONFLICT: i32 = 3;

// How often `develop` is merged in and the swap tried, where it moves meanwhile.
// PROCESS: GUESS
const TRIES: usize = 3;

const USAGE: &str = "make promotion-fix MSG=\"<what was mended>\" [GUARD=\"<what an edit of a guard file does, and why>\"]";

// The check by whose presence promotion's tests are this tool's own, whose green fills the cache, and the target that fills it alone.
// PROCESS: NONE
const TESTS: &str = "rust-changed";
const FILL: &str = "rust-fill";

// The operations a builder's own `git revert -n`, `git cherry-pick -n` or a merge leaves in progress, by marker.
const OPS: [(&str, &str); 3] = [
    (MERGING, "merge"),
    ("REVERT_HEAD", "revert"),
    ("CHERRY_PICK_HEAD", "cherry-pick"),
];
const MERGING: &str = "MERGE_HEAD";

// The file of the tree's own git directory the commit's message is written to.
const MESSAGE: &str = "karo-promotion-fix-message";

// The file of the tree's git directory that holds the `run` line of a move under way, from before the swap until all that follows it is done.
const MOVE: &str = "karo-promotion-fix-move";

// How the subject ends of the merge the command itself makes of `develop`, which holds nothing of the builder's.
const TAKING: &str = "taken before it goes there";

// A stop: its exit and its words.
struct No(i32, String);

impl From<String> for No {
    fn from(why: String) -> Self {
        Self(1, why)
    }
}

// The repair in hand.
struct Fix<'a> {
    t: &'a Tier<'a>,
    // The tree as a hand-in finds it.
    found: Found,
    // The entry's id, and the red snapshot's.
    repair: String,
    batch: String,
    attempt: PathBuf,
}

// What a green run of the checks came to.
struct Green {
    checks: Vec<Value>,
    reported: Vec<String>,
}

// `make promotion-fix` in the tree `cwd` stands in (the file's opening comment).
#[must_use]
pub fn promotion_fix(t: &Tier, cwd: &Path, words: Words) -> Reply {
    steps(t, cwd, words).unwrap_or_else(|No(code, why)| Reply {
        stdout: String::new(),
        stderr: format!("promotion-fix: {}\n", why.trim_end()),
        code,
    })
}

fn steps(t: &Tier, cwd: &Path, words: Words) -> Result<Reply, No> {
    let fix = held(t, cwd, words)?;
    cut_short(&fix)?;
    if let Some(to) = landed(t.common, &fix.repair) {
        return Ok(staging::merged(&fix.found, fix.found.tree(), &to)?);
    }
    let began = (t.now)();
    committed(&fix.found)?;
    let tree = fix.found.tree();
    let since = untested::since(&lines(&log::read(t.common)));
    let mut green = checked(&fix, since.as_deref())?;
    for _ in 0..TRIES {
        let d = tip(tree, *DEVELOP)?;
        if brought_code(&fix, &d)? {
            green = checked(&fix, since.as_deref())?;
            continue;
        }
        let to = tip(tree, "HEAD")?;
        unheld(&fix, (&to, &d))?;
        filled(&fix, &to, &mut green);
        let minutes = (((t.now)() - began) / 6.0).round() / 10.0;
        let run = ran(&fix, &green, (&d, &to), minutes);
        let under_way = git_dir(tree)?.join(MOVE);
        at(&under_way, std::fs::write(&under_way, run.to_string()))?;
        if branches::advance(tree, *DEVELOP, &to, &d)? == Swap::Moved {
            written(&fix, &run)?;
            let mut reply = staging::merged(&fix.found, tree, &to)?;
            let moved = format!(
                "promotion-fix: develop is moved to {} (from {}), checked and moved in {minutes} min for {}\n",
                short(&to),
                short(&d),
                fix.repair
            );
            reply.stdout.insert_str(0, &moved);
            return Ok(reply);
        }
    }
    Err(No(1, format!("develop moved under each of {TRIES} tries - nothing moved, the work is committed in the tree; run it again")))
}

// Step 1: the repair the tree at `cwd` is held for.
fn held<'a>(t: &'a Tier<'a>, cwd: &Path, words: Words) -> Result<Fix<'a>, No> {
    if words.msg.trim().is_empty() {
        return Err(No(2, USAGE.to_owned()));
    }
    let top = PathBuf::from(must(cwd, &["rev-parse", "--show-toplevel"])?);
    let entries = karo_lane::lane_log::write::repairs(t.common);
    let of = |id: &String| {
        entries.iter().find(|e| {
            e["repair"] == id.as_str() && e["kind"] == INTEGRATE && e["why"] == WHY_PROMOTION
        })
    };
    let hold = builder_pool::read(t.common)
        .into_iter()
        .find(|h| h.tree == top);
    let Some((entry, hold)) = hold.and_then(|h| Some((of(h.tasks.first()?)?, h))) else {
        return Err(No(2, format!("refused - nothing done: {} is not held for the repair of a red promotion, which alone goes onto develop so; any other work is handed in by make builder-done", top.display())));
    };
    let repair = hold.tasks[0].clone();
    let args = [repair.clone(), hold.feature];
    let found = builder_done::found(&args, &top, words).map_err(no_of)?;
    let dir = t.common.join(log::DIR).join(crate::ask::ATTEMPTS);
    let attempt = dir.join(format!("promotion-fix-{repair}.log"));
    at(
        &attempt,
        std::fs::create_dir_all(&dir).and_then(|()| std::fs::write(&attempt, "")),
    )?;
    Ok(Fix {
        t,
        found,
        batch: entry["batch"].as_str().unwrap_or(&repair).to_owned(),
        repair,
        attempt,
    })
}

// The hand-in's refusal as this command's stop.
fn no_of(r: Reply) -> No {
    No(r.code, own(&r.stderr))
}

// A refusal of the hand-in's, in this command's name.
fn own(why: &str) -> String {
    let why = why.strip_prefix("builder-done: ").unwrap_or(why);
    match why.split_once("\n  make builder-done ") {
        Some((head, _)) => format!("{head}\n  {USAGE}"),
        None => why.to_owned(),
    }
}

// Where `develop` was moved for `repair`, once it was.
fn landed(common: &Path, repair: &str) -> Option<String> {
    let log = log::read(common);
    let own = lines(&log);
    let moved = own
        .iter()
        .rfind(|l| l["event"] == "moved" && l["repair"] == repair)?;
    moved["snapshot"].as_str().map(str::to_owned)
}

// git's answer in `tree`, trimmed; an exit not 0 is an error naming the call.
fn must(tree: &Path, args: &[&str]) -> Result<String, String> {
    let (code, out) = git(tree, args)?;
    if code == 0 {
        return Ok(out.trim().to_owned());
    }
    Err(format!("git {} failed: {}", args.join(" "), out.trim()))
}

fn tip(tree: &Path, name: &str) -> Result<String, String> {
    branches::tip(tree, name)?.ok_or_else(|| format!("{name} names no commit"))
}

// Step 2: what the tree holds uncommitted, committed; a refusal leaves a merge in progress standing.
fn committed(f: &Found) -> Result<(), No> {
    let tree = f.tree();
    let dir = git_dir(tree)?;
    let marker = dir.join(MERGING);
    let merging = std::fs::read(&marker).ok();
    for (_, op) in OPS.iter().filter(|(m, _)| dir.join(m).exists()) {
        must(tree, &[op, "--quit"])?;
    }
    let clean = must(tree, &["status", "--porcelain"])?.is_empty();
    let unfit = (!clean).then(|| f.unfit()).flatten();
    if let Some(kept) = &merging {
        at(&marker, std::fs::write(&marker, kept))?;
    }
    if let Some(why) = unfit {
        return Err(No(2, own(&why)));
    }
    if clean && merging.is_none() {
        return Ok(());
    }
    let tip = merging.map(|m| String::from_utf8_lossy(&m).trim().to_owned());
    unanswered(f, tip.as_deref())?;
    let message = dir.join(MESSAGE);
    at(&message, std::fs::write(&message, f.message()))?;
    must(tree, &["add", "-A"])?;
    must(tree, &["commit", "-q", "-F", &message.to_string_lossy()])?;
    Ok(())
}

// Which rule of a process decision the commit about to be made changes, asked as of any repair handed in: of the delta on HEAD alone,
// or for a merge of `tip`, what neither parent holds. A commit of an earlier run was asked then.
// PROCESS: DECISION_RECORDED_WHERE_MADE.changed_rule_in_same_hand_in
fn unanswered(f: &Found, tip: Option<&str>) -> Result<(), No> {
    let (message, kind) = (f.message(), f.kind().unwrap_or_default());
    let asked = Asked {
        tree: f.tree(),
        base: "HEAD",
        feature: f.feature(),
        tasks: f.tasks(),
        note: &f.subject,
        message: &message,
        kind: &kind,
    };
    let whys = changed_rules_owed(&asked, tip);
    if whys.is_empty() {
        return Ok(());
    }
    let why = whys
        .join("\n  ")
        .replace("make builder-done", "make promotion-fix");
    Err(No(2, format!("refused - nothing committed, the work left in {} uncommitted; answer it, then run it again:\n  {why}\n  {USAGE}", f.tree().display())))
}

// Step 3: every check of promotion's run in the tree, the quick ones first and the long ones at once.
fn checked(fix: &Fix, since: Option<&str>) -> Result<Green, No> {
    let (t, tree) = (fix.t, fix.found.tree());
    let order = order::of(t, tree, t.checks);
    let mut green = Green {
        checks: Vec::new(),
        reported: Vec::new(),
    };
    let mut red = Vec::new();
    let words = |targets: &[String]| -> Vec<String> {
        let each = targets.iter().map(|c| untested::words(c, since));
        each.collect()
    };
    let quick = words(&order.quick);
    let quick = quick.iter().map(|c| timed(t, tree, c, &fix.attempt));
    let mut came: Vec<_> = quick.collect();
    came.extend(together::run(t, tree, &words(&order.slow), &fix.attempt));
    for (target, (exit, said)) in order.quick.iter().chain(&order.slow).zip(came) {
        green.checks.push(said);
        if exit != 0 && REPORTED.contains(&target.as_str()) {
            green.reported.push(target.clone());
        } else if exit != 0 {
            red.push(format!("make {target}"));
        }
    }
    if red.is_empty() {
        return Ok(green);
    }
    Err(No(
        1,
        format!(
            "red in {} - nothing moved, the work is committed in the tree; mend it and run this again; the output: {}",
            red.join(", "),
            fix.attempt.display()
        ),
    ))
}

// Step 4: `develop`'s tip `d` in the tree, and whether taking it brought more than documents.
fn brought_code(fix: &Fix, d: &str) -> Result<bool, No> {
    let tree = fix.found.tree();
    let head = tip(tree, "HEAD")?;
    if git(tree, &["merge-base", "--is-ancestor", d, &head])?.0 == 0 {
        return Ok(false);
    }
    let subject = format!("{}: develop {} {TAKING}", fix.repair, short(d));
    let sides = Sides {
        taken: karo_project::text("{branches.develop}"),
        onto: "the mended tree",
        way_on: "",
    };
    match merge_as(tree, d, &head, &subject, sides)? {
        Ok((to, _)) => Ok(!documents_alone(tree, &head, &to)?),
        Err(stops) => {
            // the tree is back at its own commit: the same merge again, its conflict kept
            keep::merge(tree, d)?;
            Err(No(CONFLICT, format!("nothing moved: every check is green, and develop {} does not merge in clean. The conflict is left in {}: {} - resolve each by hand and `git add` it, then run this again: the checks run once more on what the merge changed", short(d), tree.display(), stops.join("; "))))
        }
    }
}

// Step 5: what a snapshot is asked, of the tree's commit `to` over `develop` `d`.
// PROCESS: DEVELOP_KEEPS_TICKED_WORK.standing_revert_holds_snapshot
fn unheld(fix: &Fix, (to, d): (&str, &str)) -> Result<(), No> {
    let tree = fix.found.tree();
    let found = questions::ask(tree, &fix.attempt, (to, d), &chain(tree, d, to))?;
    let red = found.red();
    if red.is_empty() {
        return Ok(());
    }
    Err(No(1, format!("held for {} - nothing moved, though every check is green: {} - put it right in the tree and run this again", red.join(", "), found.said().join("; "))))
}

// Step 6, before the swap: the libraries of `to` compiled into the shared cache. This tree cannot do it: it holds a task, so what it
// changed was compiled past the cache. Promotion's own tree is free for it, since no snapshot is taken while the repair is open, and a
// run there that tests nothing fills. A red, or a tree that could not be brought, holds nothing: it is said in the attempt's output and
// on the `run` line, and a builder that needs a library compiles it.
//
// ONCE for each green: a fill takes minutes, and a filing moves `develop` within about half of such spans, so that one made again for each
// swap lost to a filing could lose the next swap too, until the tries are spent. Where more than documents came, the checks ran again and the
// green is a new one, with no fill yet.
// PROCESS: RUST_BUILD_SETTINGS.unchanged_from_cache
fn filled(fix: &Fix, to: &str, green: &mut Green) {
    let t = fix.t;
    let had = green.checks.iter().any(|c| c["target"] == FILL);
    if had || !t.checks.iter().any(|c| c == TESTS) {
        return;
    }
    match (t.tree)(to) {
        Ok(tree) => green.checks.push(timed(t, &tree, FILL, &fix.attempt).1),
        Err(why) => green.checks.push(json!({"target": FILL, "not_run": why})),
    }
}

// Step 6, the `run` line of the move of `develop` from `d` to `to`, with the commit it moved from.
fn ran(fix: &Fix, green: &Green, (d, to): (&str, &str), minutes: f64) -> Value {
    json!({"id": fix.batch, "repair": fix.repair, "snapshot": to, "from": d, "code": 0, "red": [], "reported": green.reported,
           "minutes": minutes, "checks": green.checks, "attempt": fix.attempt.to_string_lossy()})
}

// `develop` moved as `run` says: a green promotion's lines, and what follows a move. An error of those steps is not met again by the next
// run, which goes on to `staging`: only a killed command leaves [`MOVE`] standing.
fn written(fix: &Fix, run: &Value) -> Result<(), String> {
    let (t, tree) = (fix.t, fix.found.tree());
    line(t.common, "run", run)?;
    let mut said = json!({});
    for key in ["id", "repair", "snapshot", "from", "minutes", "reported"] {
        said[key] = run[key].clone();
    }
    let word = |key: &str| run[key].as_str().unwrap_or_default();
    let done = after_move(t, tree, &said, (&fix.batch, word("from"), word("snapshot")));
    let under_way = git_dir(tree)?.join(MOVE);
    at(&under_way, std::fs::remove_file(&under_way))?;
    done
}

// A move of this repair's that an earlier run made and was killed before the end of: its lines, and what follows it. A [`MOVE`] whose
// commit `develop` does not hold was never made, and one of another repair is an earlier holder's.
fn cut_short(fix: &Fix) -> Result<(), String> {
    let tree = fix.found.tree();
    let Ok(text) = std::fs::read_to_string(git_dir(tree)?.join(MOVE)) else {
        return Ok(());
    };
    let run: Value = serde_json::from_str(&text).unwrap_or_default();
    let to = run["snapshot"].as_str().unwrap_or_default();
    if run["repair"] != fix.repair.as_str()
        || git(tree, &["merge-base", "--is-ancestor", to, *DEVELOP])?.0 != 0
    {
        return Ok(());
    }
    written(fix, &run)
}

pub mod staging;
#[cfg(test)]
mod tests;
