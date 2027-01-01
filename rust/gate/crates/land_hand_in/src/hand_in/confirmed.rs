// A hand-in confirms that `make builder-checks` answered green for what it hands in, and tests and compiles nothing itself, since that
// would only repeat the builder's own run. Where no such green stands it is refused before anything is done, with the command that
// makes one.
//
// Each green is a line `<git tree> <crate dir> ...` that `scripts/gates/builder-green.sh` writes: the whole tree the checks read, and the
// crates they compiled and tested. Two things are asked of the tree as it stands ([`refused`]):
//
// - a green of the checks that compile nothing, of exactly this tree or of one that differs in nothing they read, as the script that
//   writes the greens says ([`stands`]): an open task's own file may have moved since, or a task been filed;
// - for each crate whose code the work changes, a green naming it over the same code. Documents (but for `.settings/`), `specs/`
//   and comments may have moved since, so a page written after the tests asks for the quick checks again and never for a build.
//
// A stop leaves the work applied on `staging`'s tip, where no green can be of the whole tree without compiling what `staging` gained. So
// a resume is asked only for the crates whose code was edited since the stop, a conflict resolved by hand among them ([`edited`]). What
// the two sides become together is promotion's to test: compiling each such meeting at the hand-in took some five minutes, and none of
// 33 was found broken. Its documents are not asked about, but for one thing that costs no run: where the tree's last check is red over exactly
// what it holds, the resume is refused with that check's output named ([`red`]).
//
// A GUARD'S SUITE has no crate to ask by. A green of the whole tree is of the suites its change owes too, each green and within its bar,
// since `make builder-checks` keeps none else; so only a resume asks for them apart: a suite owed for a file edited since the stop needs a
// green of those checks with the file as it stands ([`unsuited`], 535 T08). A repair runs no suite but the red one it mends, and is asked for none.
//
// A repair - a batch's fix-up, an integrate repair - is asked for its crates' green alone ([`repair_refused`]), which `make crate-checks`
// keeps too: what reads the whole delta its own first pass asks, or the tiers.
//
// Before either, a file of a kind the project's `build.toml` does not know is refused, and code in no package ([`unknown`]): no green could
// be of it.
//
// A tree whose base is older than the script keeps no greens, so it is asked for none: promotion tests its work whole. A project that holds
// none of the tools' scripts is asked for its greens by those of the running build ([`script`]).

use std::path::{Path, PathBuf};

use karo_gate_comments::comment_form::only::more_than;
use karo_gate_rustc_base::bearing;
use karo_gate_task_tree::builder_tree::GREENS;
use karo_os::kept_build::LAUNCHER;
use karo_paths::guard_suites;
use karo_project::build::Build;

use super::super::unfinished::{git_dir, lines};
use super::{crates_of, io, kept_work, must, Hand};

// The script that writes the greens.
const WRITER: &str = "scripts/gates/builder-green.sh";

// The paths a refusal names, the rest counted.
// PROCESS: GUESS
const SHOWN: usize = 5;

// The script that keeps what the tree's last checks answered.
const KEEPER: &str = "scripts/gates/last-run.sh";

// The word that marks a green of the crates' tests alone, `make crate-checks`'.
const TESTS: &str = "--tests";

// The word that marks a green carried over a stop: the crates were green before it, and the work met `staging` since.
const CARRIED: &str = "--carried";

// One green: the tree the checks read, whether the checks that compile nothing were among them, and the crates tested.
struct Green {
    tree: String,
    quick: bool,
    carried: bool,
    crates: Vec<String>,
}

// The script `rel` that answers for `tree`: its own, or in another project (`KARO_PROJECT_TREE`, which its Makefile exports) that of the
// kept build this program was started from. None in a tree that holds our launcher and not the script: its base is older than the script.
fn script(tree: &Path, rel: &str) -> Option<PathBuf> {
    let ours = tree.join(LAUNCHER).is_file();
    let at = if ours || karo_text::env::var("KARO_PROJECT_TREE").is_empty() {
        tree.join(rel)
    } else {
        karo_os::kept_build::script(tree, rel)
    };
    Some(at).filter(|s| s.is_file())
}

fn greens(tree: &Path) -> Result<Vec<Green>, String> {
    let text = std::fs::read_to_string(git_dir(tree)?.join(GREENS)).unwrap_or_default();
    let green = |line: &str| {
        let mut words = line.split_whitespace();
        Some(Green {
            tree: words.next()?.to_owned(),
            quick: !line.contains(TESTS),
            carried: line.contains(CARRIED),
            crates: words
                .filter(|w| !w.starts_with("--"))
                .map(|w| named(tree, w))
                .collect(),
        })
    };
    Ok(text.lines().rev().filter_map(green).collect())
}

// A package as `CRATE=` may name it, as its directory from the root: that directory, a crate from `rust/`, or the bare name one crate
// there bears, which the Rust checks resolve the same way (`rustc/src/rustc/named.rs`).
// PROCESS: CHECK_RUN_AT_LATEST_STAGE.green_confirmed_at_hand_in
fn named(tree: &Path, word: &str) -> String {
    let word = word.trim_end_matches("Cargo.toml").trim_end_matches('/');
    if word.starts_with("rust/") || tree.join(word).join("Cargo.toml").is_file() {
        return word.to_owned();
    }
    if let [only] = bearing(tree, word).as_slice() {
        only.clone()
    } else if tree.join(word).is_dir() {
        word.to_owned()
    } else {
        format!("rust/{word}")
    }
}

fn differ(tree: &Path, from: &str, to: &str) -> Result<Vec<String>, String> {
    let diff = ["diff", "--name-only", "--no-renames", from, to, "--"];
    Ok(lines(&must(tree, &diff)?))
}

// Whether `path` stands where no code does, whatever changes in it.
fn beside(path: &str) -> bool {
    path.starts_with("specs/")
        || karo_text::logs_dir::holds(path)
        || path.starts_with("docs/") && !karo_text::settings_dir::holds(path)
}

// Whether `path` is a document by its place or its kind: an edit of it, a conflict resolved there among them, asks no crate's green of a
// hand-in ([`code`]).
pub(super) fn document(path: &str) -> bool {
    beside(path) || Path::new(path).extension().is_some_and(|e| e == "md")
}

// The files of code that differ between `from` and `now`, which is what the tree holds.
fn code(tree: &Path, from: &str, now: &str) -> Result<Vec<String>, String> {
    let mut files = differ(tree, from, now)?;
    files.retain(|p| !beside(p));
    Ok(more_than(tree, from, files.iter().map(String::as_str)))
}

// The crates of the code `changed` that no green over the same code as `now` names. None in a light tree, which can test no crate: its
// hand-in has taken the change as a deletion alone (`light.rs`), and promotion tests it.
fn owed(tree: &Path, changed: &[String], now: &str, greens: &[Green]) -> Vec<String> {
    if karo_text::builder_pool::is_light(tree) {
        return Vec::new();
    }
    let mut crates = crates_of(tree, changed.iter().map(String::as_str));
    for green in greens {
        if crates.is_empty() {
            break;
        }
        // one that names none of the crates still owed settles none, whatever its tree holds
        if !green.crates.iter().any(|c| crates.contains(c)) {
            continue;
        }
        // a green of this very tree is asked nothing of git, and one whose tree git no longer holds stands for nothing
        let same =
            green.tree == now || code(tree, &green.tree, now).is_ok_and(|moved| moved.is_empty());
        if same {
            crates.retain(|c| !green.crates.contains(c));
        }
    }
    crates
}

// PROCESS: HOOK_SUITES_RUN_BY_CHANGE.long_suite_refused
// The suites that the files `changed` owe, with no green of `make builder-checks` over those files as `now` holds them.
fn unsuited(tree: &Path, changed: &[String], now: &str, greens: &[Green]) -> Vec<String> {
    let texts = guard_suites::texts(tree);
    let jobs = |files: &[String]| -> Vec<String> {
        let owed = guard_suites::owed(&texts, files).into_iter();
        owed.map(|o| o.job).collect()
    };
    let mut owed = jobs(changed);
    for green in greens.iter().filter(|g| g.quick) {
        if owed.is_empty() {
            break;
        }
        // one whose tree git no longer holds stands for nothing
        if let Ok(moved) = code(tree, &green.tree, now) {
            let moved = jobs(&moved);
            owed.retain(|job| moved.contains(job));
        }
    }
    owed
}

fn suites_untested(jobs: &[String]) -> String {
    let named: Vec<String> = jobs.iter().map(|j| format!("test-{j}.sh")).collect();
    format!("hand-in: refused - nothing done: this work's edits since the stop are to the own files of a guard's suite, and no green make builder-checks has run it as they stand: {} - run `make builder-checks` with no CRATE=, which runs it and holds it to its bar, then this again\n", shown(&named))
}

// PROCESS: CHECK_RUN_AT_LATEST_STAGE.untested_code_refused
// Why the code `changed` may not go in whatever greens stand: nothing tests a file of a kind the project does not know, or code in no package.
fn unknown(tree: &Path, changed: &[String]) -> Option<String> {
    // with no file to read, all but a document is refused whatever this says
    let build = Build::at(tree).ok();
    let tested = |p: &str| build.as_ref().is_some_and(|b| b.tests_code(tree, p));
    let why = karo_project::build::refused(tree, changed.iter().map(String::as_str), tested)?;
    Some(format!(
        "hand-in: refused - nothing done: {why}; then this again\n"
    ))
}

fn untested(crates: &[String]) -> String {
    let crates = crates.join(" ");
    format!("hand-in: refused - nothing done: no green make builder-checks stands for {crates} as this tree holds it, and a hand-in tests nothing itself (516 T01) - run `make builder-checks CRATE=\"{crates}\"` to its green, then this again\n")
}

// Whether `writer`, the script that writes `tree`'s greens, says that a green of the checks that compile nothing stands for `now`. Its word is asked, not its exit
// alone, since a script that knows no such question may exit 0.
fn stands(tree: &Path, writer: &Path, now: &str) -> bool {
    let mut script = std::process::Command::new(writer);
    karo_os::spawn::output(script.args(["stands", now]).current_dir(tree))
        .is_ok_and(|o| o.stdout == b"stands\n")
}

// [`unknown`] of what `tree` holds now, asked ahead of the hand-in (`foreseen/asks.rs`).
pub(super) fn unknown_held(tree: &Path, read: Option<&str>) -> Result<Option<String>, String> {
    if script(tree, WRITER).is_none() {
        return Ok(None);
    }
    let now = read.map_or_else(|| kept_work::snapshot(tree), |now| Ok(now.to_owned()))?;
    Ok(unknown(tree, &code(tree, "HEAD", &now)?))
}

// PROCESS: CHECK_RUN_AT_LATEST_STAGE.green_confirmed_at_hand_in
// Why the work in `tree` may not be handed in yet, every reason of it; none where a green stands for all of it. `kept` is the work's commit where this run
// made one ([`kept_work::keep`]).
pub(super) fn refused(tree: &Path, kept: Option<&str>) -> Result<Option<String>, String> {
    let Some(writer) = script(tree, WRITER) else {
        return Ok(None);
    };
    let (greens, now) = (greens(tree)?, kept_work::tree_of(tree, kept)?);
    let changed = code(tree, "HEAD", &now)?;
    let mut all = unknown(tree, &changed).unwrap_or_default();
    let crates = owed(tree, &changed, &now, &greens);
    if !crates.is_empty() {
        all += &untested(&crates);
        return Ok(Some(all));
    }
    if greens.iter().any(|g| g.quick && g.tree == now) || stands(tree, &writer, &now) {
        return Ok((!all.is_empty()).then_some(all));
    }
    let moved = greens
        .iter()
        .find(|g| g.quick)
        .and_then(|last| differ(tree, &last.tree, &now).ok());
    let since = moved.map_or_else(
        || "none stands in this tree".to_owned(),
        |moved| format!("since the last one these moved: {}", shown(&moved)),
    );
    Ok(Some(all + &format!("hand-in: refused - nothing done: no green make builder-checks stands for exactly what this tree holds ({since}), and a hand-in checks nothing itself (516 T01) - run `make builder-checks` with no CRATE=, which compiles nothing, then this again\n")))
}

// Why the repair in `tree` may not be handed in yet: the crates whose code it changes from HEAD, with no green over them as they stand. In a
// merge of `main`, only the files that are neither side's own are the repair's.
pub(super) fn repair_refused(tree: &Path, main: Option<&str>) -> Result<Option<String>, String> {
    if script(tree, WRITER).is_none() {
        return Ok(None);
    }
    let now = kept_work::snapshot(tree)?;
    let mut changed = code(tree, "HEAD", &now)?;
    if let Some(main) = main {
        let theirs = code(tree, main, &now)?;
        changed.retain(|p| theirs.contains(p));
    }
    if let Some(why) = unknown(tree, &changed) {
        return Ok(Some(why));
    }
    let crates = owed(tree, &changed, &now, &greens(tree)?);
    Ok((!crates.is_empty()).then(|| untested(&crates)))
}

fn shown(paths: &[String]) -> String {
    let first = paths.iter().take(SHOWN).cloned().collect::<Vec<_>>();
    match paths.len() - first.len() {
        0 => first.join(", "),
        more => format!("{} (+{more} more)", first.join(", ")),
    }
}

// Kept in place of the snapshot by a stop of `ONTO_STAGING=1`, which asked no green of the work: a plain hand-in that resumes it is asked
// for the whole tree's.
const BROUGHT: &str = "brought";

fn left_at(hand: &Hand) -> PathBuf {
    hand.file("left")
}

// What a stop left in the tree, kept for [`edited`]: the first since the work was applied, so an edit no green covers yet is not taken
// for the stop's own. Nothing where the stop put the work back.
pub(super) fn leave(hand: &Hand) -> Result<(), String> {
    let at = left_at(hand);
    if !hand.files.is_dir() || at.exists() {
        return Ok(());
    }
    let left = if hand.named.bring && !hand.spared {
        BROUGHT.to_owned()
    } else {
        kept_work::snapshot(&hand.tree)?
    };
    io(std::fs::write(at, left))
}

// The work applied anew: what an earlier stop left is no longer what stands.
pub(super) fn applied(hand: &Hand) {
    let _ = std::fs::remove_file(left_at(hand));
}

// PROCESS: CHECK_RUN_AT_LATEST_STAGE.green_confirmed_at_hand_in
// Why the work may not go in where the tree's last kept check ended red and nothing has moved since; none where the script cannot say.
fn red(tree: &Path) -> Option<String> {
    let mut script = std::process::Command::new("bash");
    script.arg(karo_os::kept_build::script(tree, KEEPER));
    script.args(["--last", "0"]);
    let out = karo_os::spawn::output(script.current_dir(tree)).ok()?;
    let said = String::from_utf8_lossy(&out.stdout).into_owned();
    let fields: Vec<&str> = said.trim_end().split('\t').collect();
    let [goals, exit, _, "stands", log, command] = fields[..] else {
        return None;
    };
    // `make decide` is kept there too, and its red says nothing of the work's checks
    (exit != "0" && goals.contains("-checks")).then(|| format!("hand-in: refused - nothing committed: this tree's last check, `{command}`, is red over exactly what it holds - mend what {log} names, run that check to its green, then this again\n"))
}

// Why a resume may not go on: the crates whose code was edited since the stop and the guards' suites those edits owe, with no green over them
// as they stand, or a check known to be red over what the tree holds. `kept` is as [`refused`] takes it.
pub(super) fn edited(hand: &Hand, kept: Option<&str>) -> Result<Option<String>, String> {
    let left = std::fs::read_to_string(left_at(hand)).unwrap_or_default();
    if left.is_empty() || script(&hand.tree, WRITER).is_none() {
        return Ok(None);
    }
    if left == BROUGHT {
        return refused(&hand.tree, kept);
    }
    let now = kept_work::tree_of(&hand.tree, kept)?;
    let changed = code(&hand.tree, &left, &now)?;
    if let Some(why) = unknown(&hand.tree, &changed) {
        return Ok(Some(why));
    }
    let greens = greens(&hand.tree)?;
    let crates = owed(&hand.tree, &changed, &now, &greens);
    if !crates.is_empty() {
        return Ok(Some(untested(&crates)));
    }
    let suites = unsuited(&hand.tree, &changed, &now, &greens);
    if !suites.is_empty() {
        return Ok(Some(suites_untested(&suites)));
    }
    Ok(red(&hand.tree))
}

// PROCESS: CONFLICT_ASKED_BEFORE_COMPILE.documents_told
// Whether a hand-in of what the tree holds asks no compile: it stopped here, and what was edited since is no code or is green ([`edited`]); or the
// green carried past such a stop ([`carry`]) is of the code as it stands.
pub(super) fn settled(hand: &Hand, kept: Option<&str>) -> Result<bool, String> {
    let left = std::fs::read_to_string(left_at(hand)).unwrap_or_default();
    if !left.is_empty() {
        return Ok(left != BROUGHT && edited(hand, kept)?.is_none());
    }
    let Some(last) = greens(&hand.tree)?.into_iter().find(|g| g.carried) else {
        return Ok(false);
    };
    let now = kept_work::tree_of(&hand.tree, kept)?;
    Ok(code(&hand.tree, &last.tree, &now)?.is_empty() && red(&hand.tree).is_none())
}

// The green of `crates` kept for what the tree holds now, which a stop's settled work was brought to. Its documents are not vouched for.
pub(super) fn carry(tree: &Path, crates: &[String]) -> Result<(), String> {
    let now = kept_work::snapshot(tree)?;
    let at = git_dir(tree)?.join(GREENS);
    let mut all = std::fs::read_to_string(&at).unwrap_or_default();
    all += &format!("{now} {TESTS} {CARRIED} {}\n", crates.join(" "));
    io(std::fs::write(at, all))
}

#[cfg(test)]
pub(super) mod tests;
