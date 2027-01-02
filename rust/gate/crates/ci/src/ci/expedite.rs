// `make expedite REASON=`: a fix of the gate itself, which would wait behind the gate it mends, sent to main past the full gate. A
// session that types `EXPEDITE_OK` by hand can forget either step around it, so the three are one command:
//
// 1. Asked before anything compiles: the reason, validation on (off, nothing waits for main, and `make develop-fix` is the way), a tree
//    with nothing uncommitted that holds the fix alone over main, as one commit ([`alone`]), and the push's conditions, every one of which must hold or be excused, one at least being excused.
// 2. The tests of the crates whose own files differ from main's. A red ends it, as does a commit made while they ran.
// 3. The full gate written down as owed (`karo_lane::owed_due::gate`), before the push, so that a command cut short leaves it said.
// 4. The push, by the same script as every push, which asks all its other checks. Where main does not hold the change after it, the
//    debt is taken back.
//
// PROCESS: EXPEDITE_BYPASSES_FULL_GATE.gate_excused

use std::path::Path;
use std::process::Command;

use karo_base::escape::enough;
use karo_lane::owed_due::gate;
use karo_lane::validation;

use super::gated::{fetch, picture, EXPEDITED};

const USAGE: &str = "make expedite REASON=\"<the fault of the gate, and why its fix cannot pass it: two words, eight characters>\"";

// What the command runs, each its exit; handed in so that a test drives it.
struct Runs<'a> {
    // The tests of the crates that changed.
    tests: &'a dyn Fn() -> i32,
    // The push, past the green gate for the reason given.
    push: &'a dyn Fn(&str) -> i32,
}

// The command `c` run to its end in `root`, its output the caller's: its exit, 1 where it has none. The caller's own make is taken off, or
// its words would be the inner make's too.
fn exit_of(c: &mut Command, root: &Path) -> i32 {
    for name in ["MAKEFLAGS", "MAKEOVERRIDES", "MFLAGS", "MAKELEVEL"] {
        c.env_remove(name);
    }
    let ran = karo_os::spawn::spawn(c.current_dir(root)).and_then(|mut child| child.wait());
    ran.ok().and_then(|s| s.code()).unwrap_or(1)
}

// NAMES MAIN: lands on main
fn tests_of(root: &Path) -> Command {
    let mut make = karo_os::kept_build::make(root);
    let own = karo_project::text("RUST_OWN=origin/{branches.main}");
    make.args(["--no-print-directory", "rust-test", own]);
    make
}

// The push excuses the two conditions on the green gate and the stamp, which says the same of it, and nothing else.
fn push_of(root: &Path, reason: &str) -> Command {
    let script = karo_os::kept_build::script(root, "scripts/sync-with-main.sh");
    let mut push = Command::new(script);
    // ESCAPE RECORDED ELSEWHERE: GATE_STAMP_OK
    push.arg("done")
        .env("EXPEDITE_OK", reason)
        .env("GATE_STAMP_OK", reason);
    push
}

// What git answers in `root`; none where it fails.
fn git(root: &Path, args: &[&str]) -> Option<String> {
    let done = karo_os::spawn::output(Command::new("git").arg("-C").arg(root).args(args)).ok()?;
    let said = String::from_utf8_lossy(&done.stdout).trim().to_owned();
    done.status.success().then_some(said)
}

// The commit that stands in `root`, nothing uncommitted beside it.
fn committed(root: &Path) -> Result<String, String> {
    match git(root, &["status", "--porcelain"]).as_deref() {
        Some("") => git(root, &["rev-parse", "HEAD"]).ok_or_else(|| "no commit here".to_owned()),
        _ => Err(
            "the tree has uncommitted changes, which no push would carry: commit them first"
                .to_owned(),
        ),
    }
}

// Whether the tree holds the fix alone over main. The push sends the whole of HEAD, so a tree built on `develop` would take to main, past the
// gate, every change there that no gate has passed.
// NAMES MAIN: lands on main
fn alone(root: &Path) -> Result<(), String> {
    let main = karo_project::text("origin/{branches.main}");
    let over = karo_project::text("origin/{branches.main}..HEAD");
    match git(root, &["rev-list", "--count", over]).as_deref() {
        Some("1") => Ok(()),
        held => Err(format!("the push sends all that HEAD holds over {main}: {} commits, where an expedite is the fix alone, as one. Bring the tree to {main}, cherry-pick the fix there as one commit, and run it again", held.unwrap_or("an unread number of"))),
    }
}

// The steps of this file's opening comment, for the clone of `common` at `now` (epoch seconds).
// NAMES MAIN: lands on main
fn steps(
    (root, common): (&Path, &Path),
    specify: Option<&str>,
    reason: &str,
    now: u64,
    runs: &Runs,
) -> Result<String, String> {
    if !enough(reason) {
        return Err(USAGE.to_owned());
    }
    if validation::off(common) {
        return Err("validation is off, so nothing waits for main: a fix of what stops promotion goes onto develop by make develop-fix".to_owned());
    }
    let commit = committed(root)?;
    fetch(root);
    alone(root)?;
    let (text, verdict) = picture(root, specify, Some(reason))?;
    if verdict != "PUSH" {
        return Err(format!(
            "{text}{verdict}: an expedite excuses the green gate alone"
        ));
    }
    if !text.contains(EXPEDITED) {
        return Err(format!(
            "{text}nothing here needs an expedite: push it the usual way"
        ));
    }
    if (runs.tests)() != 0 {
        return Err(
            "the tests of the crates that changed are red (above) - nothing pushed".to_owned(),
        );
    }
    if committed(root)? != commit {
        return Err(
            "the tree's commit moved while its tests ran - nothing pushed; run it again".to_owned(),
        );
    }
    let id = gate::owe(common, now, &commit, reason)?;
    let code = (runs.push)(reason);
    let main = karo_project::text("origin/{branches.main}");
    if git(root, &["merge-base", "--is-ancestor", &commit, main]).is_none() {
        gate::unowe(common, now, id)?;
        return Err(format!(
            "the push was refused (exit {code}, above) - nothing is on main"
        ));
    }
    Ok(format!("expedite: {commit} is on main. Owed #{id}: tell the GM, run the full make done on main and fix what it finds, then make owed-done ID={id}\n"))
}

// `karo-gate ci expedite`, its reason in `REASON`.
pub(super) fn cli(root: &Path, specify: Option<&str>) -> crate::Reply {
    let reason = std::env::var("REASON").unwrap_or_default();
    let since = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
    let runs = Runs {
        tests: &|| exit_of(&mut tests_of(root), root),
        push: &|why| exit_of(&mut push_of(root, why), root),
    };
    let common = karo_text::layout::common_dir(root).unwrap_or_default();
    let now = since.unwrap_or_default().as_secs();
    let done = steps((root, &common), specify, reason.trim(), now, &runs);
    let (stdout, stderr, code) = match done {
        Ok(said) => (said, String::new(), 0),
        Err(why) => (String::new(), format!("expedite: {why}\n"), 1),
    };
    crate::Reply {
        stdout,
        stderr,
        code,
    }
}

#[cfg(test)]
mod tests;
