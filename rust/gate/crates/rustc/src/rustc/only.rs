// A BUILDER'S FILTERED TEST RUN. `make rust-test CRATE=<dir> ONLY="<filter> ..."` is `karo-gate rust test --crate <dir> --only "<filter>
// ..."`: the words go to every test binary of the crate, after cargo's `--`, as libtest's name filters, so `land::carry` runs the tests
// whose path holds it. It lets a builder who iterates run only the tests a change reaches, in under a second where the whole crate took
// two to nine (`F451/measurements/2026-11-27/test-selection/results.md`).
//
// A FILTERED RUN IS NO CRATE'S GREEN: it keeps its own result alone, under its words (`kept/part.rs`), and writes neither the run's key
// nor the test binary's passed line. So the run after it - the correctness tier's, a `make rust-test` without `ONLY=`, a
// `test-counters` sharing the binary - still runs the whole crate and never reads "unchanged - its last green result stands" from it.
// It may READ one: where the whole crate's green stands on this code, its filtered part passed too, and nothing runs. Its `test` Phase
// line carries `"only"`, the words, so that a reader can tell a part from the crate's run. `make builder-checks` makes filtered runs
// too (`reaching.rs`); the correctness tier runs the whole crate.
//
// Only `test` takes it: `test-counters`, `cover` and the rest keep results a part would stand in for, and `test-times` times each test
// alone already. A word starting with `-` is refused, since libtest would read it as its own flag. A filter that runs no test of a
// crate is that crate's failure, so that a mistyped module is not read as a pass. So a filter has to name its crate: with no `--crate`
// every crate the filter misses would fail, and the line is refused with the command to run (`uncrated`).
//
// TESTS ASKED BY NAME. `make rust-test CRATE=<dir> AGAIN="<test>,<test>"` (`--again`) runs those tests alone, one at a time, as promotion
// runs a failed one again (`again.rs`), and none of them a second time. Promotion asks `develop` so whether it fails a batch's failed test
// too, and the batch once more where it does not (`rust/gate/crates/lane_tier/src/snapshot/asked.rs`). It reads the run's closing answer
// (`karo_project::answer`): the tests that failed and those the crate `lacks` ([`ends`]). A crate that lacks them all is no failure, and one
// whose failures cannot be read answers `broke`.

use std::path::Path;

use karo_project::answer::End;

use super::{again, alive, Ran, World};

// The command-line flag; its value is the filter words, split on white space.
pub(super) const FLAG: &str = "--only";

// The flag of a run over a fault planted on purpose, to show that a test catches it (`make rust-test PLANTED="<the fault>"`, S3568): its
// value says which, and its `test` Phase line carries it as `"planted"`, so that `make pace` holds neither its red nor its build to the task.
pub(super) const PLANTED: &str = "--planted";

// The flag of a run that asks tests by name; its value is their names, commas between.
pub(super) const NAMED: &str = "--again";

// libtest's word for a filter that is a test's whole name. No `--only` can hold it, so it marks a run that asks tests by name.
const EXACT: &str = "--exact";

// The test names of one `--again` value: none where it is empty or holds what is no name.
pub(super) fn names(value: &str) -> Option<Vec<String>> {
    let names: Vec<String> = value.split(',').map(|n| n.trim().to_owned()).collect();
    let is = |n: &String| !n.is_empty() && !n.starts_with('-') && !n.contains(char::is_whitespace);
    names.iter().all(is).then_some(names)
}

// Whether `only` asks its tests by name.
pub(super) fn by_name(only: &[String]) -> bool {
    only.iter().any(|w| w == EXACT)
}

// A run's output as the checks read it, and its per-test lines (`alive::split`). A run that asks its tests by name keeps those lines in
// its output too, since only they say which test passed ([`ends`]).
pub(super) fn read_of(only: &[String], stdout: &str) -> (String, Vec<String>) {
    let (kept, tests) = alive::split(stdout);
    if by_name(only) {
        (stdout.to_owned(), tests)
    } else {
        (kept, tests)
    }
}

// How a run by name, red where `red`, ended by its `stdout`: the tests of `only` that the crate does not hold, and how those it holds ended. One
// that did not end, or whose failures cannot be read, says nothing of them.
pub(super) fn ends(only: &[String], stdout: &str, red: bool) -> Vec<End> {
    let failed = if stdout.contains(again::NOT_OK) {
        again::listed(stdout)
    } else {
        (!red).then(Vec::new)
    };
    // a program that did not end says nothing of the tests it did not come to
    let Some(failed) = failed.filter(|_| stdout.contains("test result: ")) else {
        return vec![End::Broke];
    };
    let ran = |n: &&String| {
        let head = format!("test {n} ... ");
        failed.contains(n) || stdout.lines().any(|l| l.starts_with(&head))
    };
    let names = only.iter().filter(|w| !w.starts_with('-')).cloned();
    let (held, lacking): (Vec<String>, Vec<String>) = names.partition(|n| ran(&n));
    let mut ends = Vec::new();
    if !lacking.is_empty() {
        ends.push(End::Lacks(lacking));
    }
    if !failed.is_empty() {
        ends.push(End::Failed(failed));
    } else if !held.is_empty() {
        ends.push(End::Part);
    }
    ends
}

// The filter words of one `--only` value: none where it is empty or a word would be a libtest flag.
pub(super) fn words(value: &str) -> Option<Vec<String>> {
    let words: Vec<String> = value.split_whitespace().map(str::to_owned).collect();
    (!words.is_empty() && !words.iter().any(|w| w.starts_with('-'))).then_some(words)
}

impl World {
    // The filter words of `manifest`'s tests: its own in a `test --reaching` run (`reaching.rs`), else the run's.
    pub(super) fn only_of(&self, manifest: &Path) -> &[String] {
        self.each.get(manifest).unwrap_or(&self.only)
    }
}

// Every filter word the arguments name (`parse` has refused a malformed one).
pub(super) fn of(args: &[String]) -> Vec<String> {
    let mut asked = args.windows(2).filter(|w| w[0] == NAMED);
    if let Some(mut named) = asked.find_map(|w| names(&w[1])) {
        named.extend([EXACT, "--test-threads=1"].map(str::to_owned));
        return named;
    }
    args.windows(2)
        .filter(|w| w[0] == FLAG)
        .filter_map(|w| words(&w[1]))
        .flatten()
        .collect()
}

// The words of the run's `--planted`, empty where it names no planted fault.
pub(super) fn planted(args: &[String]) -> String {
    let mut named = args.windows(2).filter(|w| w[0] == PLANTED);
    named
        .next()
        .map_or_else(String::new, |w| w[1].trim().to_owned())
}

// Names on a run's line: the first three, and how many more.
pub(super) fn first_three(names: &[String]) -> String {
    let more = names.len().saturating_sub(3);
    let first = names.iter().take(3).cloned().collect::<Vec<_>>().join(" ");
    if more > 0 {
        format!("{first} and {more} more")
    } else {
        first
    }
}

// The tests a run's output says ran (passed, failed or ignored) and filtered out, over every binary's `test result:` line.
fn tally(stdout: &str) -> (u64, u64) {
    let (mut ran, mut out) = (0, 0);
    for line in stdout.lines().filter(|l| l.starts_with("test result:")) {
        let mut last = 0;
        for word in line.split([' ', ';', '.']).filter(|w| !w.is_empty()) {
            match word {
                "passed" | "failed" | "ignored" => ran += last,
                "filtered" => out += last,
                _ => last = word.parse().unwrap_or(0),
            }
        }
    }
    (ran, out)
}

// A crate judged after a green filtered run (its caller passes no red one): its line is said, or, where the filter ran none of its
// tests, the crate is made a failure.
pub(super) fn judge(only: &[String], shown: &str, done: &mut Ran, stdout: &mut String) {
    match summary(only, shown, &done.stdout) {
        Ok(line) => stdout.push_str(&line),
        Err(why) => (done.code, done.stderr) = (1, why + &done.stderr),
    }
}

// A green filtered run's line for a crate, or, where the filter ran none of its tests, the failure that says so.
fn summary(only: &[String], shown: &str, stdout: &str) -> Result<String, String> {
    // a run's filters can be hundreds of names, so the line shows the first three
    let filter = first_three(only);
    match tally(stdout) {
        (0, _) => Err(format!(
            "rust-checks: test ONLY \"{filter}\" ran no test of {shown} - name a module path its tests hold (e.g. land::carry), or drop ONLY= to run the whole crate\n"
        )),
        (ran, out) => Ok(format!(
            "rust-checks: test ONLY \"{filter}\" on {shown}: {ran} ran, {out} filtered out - a part, not kept as the crate's green\n"
        )),
    }
}

// The run's last line where it was filtered: that only a part of each crate ran and none is kept as its green. Nothing for a whole run.
pub(super) fn noted(world: &World) -> String {
    if world.only.is_empty() {
        return String::new();
    }
    format!(
        "rust-checks: ONLY \"{}\" ran a part of each crate's tests, NOT kept as its green - the correctness tier runs each changed crate whole\n",
        first_three(&world.only)
    )
}

// A filtered `test` line with no `--crate`: refused with the command to run, since every crate the filter misses would fail for running
// no test. `None` where a crate is named.
pub(super) fn uncrated(args: &[String]) -> Option<String> {
    let filter = of(args).join(" ");
    (args.first().map(String::as_str) == Some("test")
        && !filter.is_empty()
        && !args.iter().any(|a| a == "--crate"))
    .then(|| format!("rust-checks: test ONLY \"{filter}\" names no crate - every crate the filter misses would fail; add CRATE=<dir>, as in `make rust-test CRATE=rust/gate/crates/land ONLY=\"{filter}\"`\n"))
}
