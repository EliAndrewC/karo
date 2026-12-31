// The builders whose whole work is to mend failing tests, lint findings or untested lines, started on Sonnet by the setting [`KNOB`], ahead of a trial at the GM's word
// (S2860). There are three kinds:
//
// - A REPAIR whose red is in tests alone ([`in_tests`]): promotion's output names each failing test, no other check of it is red, everything
//   compiled, and no change it ejected touched code in a crate whose test failed. A change that did may have broken what the test holds.
// - A TASK filed to mend tests ([`mends_tests`]): one that promotion filed for a test that fails now and then, or one whose title opens on
//   the tests that fail.
// - A REPAIR whose red units are lint, lines no test reaches, or both and nothing else ([`lint_or_untested`]), a batch's fix-up among
//   them.
//
// The output cannot say for certain that no behavior broke, so the builder is told when to give such a red back ([`GIVE_BACK`],
// [`GIVE_BACK_LINT`]). Any builder before it, on either model, leaves the work on the session's model. A batch's fix-up of failing tests
// is no such work, nor is a red promotion's repair: its builder mends all that `staging` holds, and has nobody to give a red back to.
// PROCESS: CHECK_AGENT_PINS_ITS_TIER.session_tier_named
// PROCESS: CHECK_AGENT_PINS_ITS_TIER.downgrade_after_trial

use std::path::Path;

use karo_gate_lane_base::attribute::failed;
use karo_lane::lane_wake::silent::repair_of;
use karo_lane::repair_type::{Repair, FIXUP};
use karo_lane_facts::knobs::{clone_of, value};
use karo_queue::builder_queue::repairs;
use karo_records::features::task_file::TaskFile;
use serde_json::Value;

use crate::dispatch::run::restart::is;
use crate::dispatch::run::DISPATCHED;
use crate::dispatch::DISPATCH;
use crate::git::git;

// The setting's name, and its value that starts them on Sonnet.
pub const KNOB: &str = "test-mends-model";
// no setting: the value of the setting above that starts them so
const ON: &str = "sonnet";
// The setting of their effort, apart from every other Sonnet builder's, and its default: low answered as medium did on the five past reds both settled.
// PROCESS: SETTING_CHANGED_WITHOUT_TASK.set_without_a_task
pub const EFFORT_KNOB: &str = "test-mends-effort";
// no setting: the default of the setting above, which `make tiers SET=` moves
const EFFORT: &str = "low";
// What such a builder is told after its brief.
pub const GIVE_BACK: &str = "\nTHIS RED IS READ AS ONE OF TESTS: mend the test, its fixture or its list. Never make a test pass by asking less of it. Where the red shows broken behavior, so that code outside tests must change what it does, change nothing and hand nothing in: end with `STATE: stopped before building: the red shows broken behavior, not before <the time now, YYYY-MM-DDTHH:MMZ>` and what you found; a builder on the session's model takes it.\n";
// What the builder of a red of lint and untested lines is told after its brief.
pub const GIVE_BACK_LINT: &str = "\nTHIS RED IS READ AS ONE OF LINT AND UNTESTED LINES: a test asserts what the answer should be, and no finding is silenced to pass. Where a finding shows wrong behavior you cannot settle, or you cannot tell a line's right answer, hand nothing in: end with `STATE: stopped before building: <the finding or line>, not before <the time now, YYYY-MM-DDTHH:MMZ>` and what you found; a builder on the session's model takes it.\n";
// What opens the line of promotion's output that names a crate's failing tests (`SAID` in
// `rust/gate/crates/lane_tier/src/snapshot/again.rs`).
const NAMED: &str = "rust-checks: AGAIN ";

// Whether the setting starts them on Sonnet in the clone whose git common directory is `common`.
pub(super) fn on(common: &Path) -> bool {
    value(&clone_of(common), KNOB).is_ok_and(|v| v == ON)
}

// The effort such a builder is started at in the clone whose git common directory is `common`.
#[must_use]
pub fn effort(common: &Path) -> &'static str {
    super::effort_by(common, EFFORT_KNOB, EFFORT)
}

// What the builder of the open repair `id` is told, where it is one of tests alone, or of lint and untested lines alone, that no
// builder of `lines`, the lane's log, was started on; none where it starts on the session's model.
#[must_use]
pub fn repair(common: &Path, lines: &[Value], id: &str) -> Option<&'static str> {
    let sent = |l: &Value| {
        (is(l, DISPATCH) && l["repair"] == id)
            || (is(l, DISPATCHED) && l["task"].as_str().and_then(repair_of) == Some(id))
    };
    if !on(common) || lines.iter().any(sent) {
        return None;
    }
    let r = repairs::open(common)
        .into_iter()
        .find(|r| r.id == id && !r.promotion())?;
    if lint_or_untested(&r.units) {
        return Some(GIVE_BACK_LINT);
    }
    (r.kind != FIXUP && of_tests(common, &r)).then_some(GIVE_BACK)
}

// Whether the red `units` are each a crate's red lint line or a file with lines no test reaches. A crate's red `cover-run` line is a
// failed run and no untested line, and names a directory, not a file. A first-pass row, a suite or a guard message may end in either
// word and is neither.
fn lint_or_untested(units: &[String]) -> bool {
    let one = |u: &String| {
        let other = ["first-pass ", "hooks ", "guard-message ", "land-stamp"];
        let file =
            |f: &str| !f.contains(' ') && f.rsplit('/').next().is_some_and(|l| l.contains('.'));
        !other.iter().any(|o| u.starts_with(o))
            && u.rsplit_once(' ')
                .is_some_and(|(of, step)| step == "lint" || (step == "cover-run" && file(of)))
    };
    !units.is_empty() && units.iter().all(one)
}

// Whether the red of `r` is in tests alone, by its output and the files its ejected changes touched.
fn of_tests(common: &Path, r: &Repair) -> bool {
    let log = r.attempt.split_whitespace().next().unwrap_or_default();
    let Ok(said) = std::fs::read_to_string(log) else {
        return false;
    };
    let show = |c: &String| git(common, &["show", "--name-only", "--format=", c]);
    let touched: Option<Vec<String>> = r.changes.iter().map(show).collect();
    touched.is_some_and(|t| in_tests(&said, &t.join("\n")))
}

// Whether promotion's output `said` is red in named tests alone, none of a crate whose code the files `touched`, one a line, hold.
fn in_tests(said: &str, touched: &str) -> bool {
    let rows = said.lines().filter_map(|l| l.strip_prefix(NAMED));
    let failed: Vec<String> = rows
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .filter(|v| v["failed"].as_array().is_some_and(|f| !f.is_empty()))
        .filter_map(|v| v["crate"].as_str().map(str::to_owned))
        .collect();
    let named = |c: &str| failed.iter().any(|f| f == c);
    // every red its checks answer for is a named test of a crate whose tests failed twice, and no other check is red
    let tests = failed::failed(said).is_some_and(|all| all.iter().all(|f| named(&f.dir)));
    let other = !tests
        || said
            .lines()
            .any(|l| l.contains("make: *** [") && !l.contains(": rust-test]"));
    let code = |f: &str| {
        let test = ["/tests/", "tests.rs", "testkit", "fixture"];
        let within = f.rsplit_once("/src/").map(|(c, _)| c);
        within.is_some_and(named) && !test.iter().any(|t| f.contains(t))
    };
    !failed.is_empty() && !other && !touched.lines().any(code)
}

// Whether the filing of `t` says that its whole work is to mend tests: promotion's own for a test that fails now and then (its header
// `again`), or a title that opens on the tests and says that they fail.
pub(super) fn mends_tests(t: &TaskFile) -> bool {
    let title = t.words().to_lowercase();
    let mut words = title.split_whitespace().peekable();
    let count = |w: &&str| {
        ["the", "a", "one", "two", "three", "some"].contains(w) || w.parse::<u32>().is_ok()
    };
    words.next_if(count);
    words.next_if(|w| ["flow", "unit", "e2e"].contains(w));
    let tests = words.next().is_some_and(|w| w == "test" || w == "tests");
    // a test's build or its run is a tool's work
    let tool = words.next().is_some_and(|w| w == "build" || w == "run");
    let fails = words.any(|w| ["red", "fail", "fails", "failed", "failing", "flaky"].contains(&w));
    t.other("kind").is_some_and(|k| k.ends_with("/tooling"))
        && (t.other("again").is_some() || (tests && !tool && fails))
}

#[cfg(test)]
pub(in crate::dispatch) mod tests;
