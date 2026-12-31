// The tests of a project run by the command it lists in `.settings/project/build.toml`, whatever its language, and judged by the one form
// of answer (`karo_project::answer`).
//
// - The targets that run packages' tests, `rust-changed` and `rust-test CRATE=<dir> AGAIN=<test>,<test>`, keep their names, which the lane's
//   logs know them by. `make` is told the project's command for each in [`RUN`], and the recipe starts that in place of its own.
// - `rust-changed` starts `test-changed`, or `test` where the project lists only that. The word `develop` in it becomes the commit the tests
//   are owed from (`untested.rs`). `rust-test` starts `test`, given its package, and `--again` with the names of the tests to run alone,
//   commas between them. A name that holds a comma or a space cannot be given so, and the whole package is run.
// - A project that lists no command for its tests is red: its code would go onto `develop` untested. One with no `build.toml`, or a broken
//   one, runs the recipe as it stands, whose runner refuses the code and says why.
// - A pass that does not answer for its tests, or answers with a failure, is no pass ([`judged`]).
// - A test that failed is run again at once, alone, as the Rust runner does itself (`rust/gate/crates/rustc/src/rustc/again.rs`). Where that
//   runner's lines are not in the output, it is done here and said on the same line, which `asked.rs` and `again.rs` read.
// PROCESS: RED_CHARGED_TO_ITS_CAUSE.failed_test_run_again_alone, CHECK_RUN_AT_LATEST_STAGE.untested_code_refused

use std::path::Path;

use karo_project::answer::{self, End};
use karo_project::build::Build;
use serde_json::json;

use super::{again, append_to, asked, untested};
use crate::attribute::failed;

// The variable by which `make`'s recipe is told the command to start.
pub(super) const RUN: &str = "LISTED_RUN";

const CHANGED: &str = "rust-changed";
const TEST: &str = "rust-test";

// `word`, quoted for a shell.
fn quoted(word: &str) -> String {
    format!("'{}'", word.replace('\'', "'\\''"))
}

// The shell's command that runs the tests `target` asks for as the project of `tree` lists it; none where `target` runs no package's tests,
// or the project says nothing of its build.
pub(super) fn command(tree: &Path, target: &str) -> Option<String> {
    let mut words = target.split_whitespace();
    let name = words.next()?;
    if name != CHANGED && name != TEST {
        return None;
    }
    let build = Build::at(tree).ok()?;
    let own = (name == CHANGED).then(|| build.command("test-changed"));
    let Some(listed) = own.flatten().or_else(|| build.command("test")) else {
        let why = "lane: the project lists no `test` in [commands] of .settings/project/build.toml, so nothing would test its code";
        return Some(format!("echo {}; exit 1", quoted(why)));
    };
    let given: Vec<&str> = words.collect();
    let of = |key: &str| given.iter().find_map(|w| w.strip_prefix(key));
    let develop = karo_project::text("{branches.develop}");
    let since = of(untested::FROM).unwrap_or(develop);
    // the tree's own launcher, or the running build's told the tree
    let (program, told, own) = karo_os::listed::begun(&listed);
    let told = told.map(|(name, top)| format!("{name}={}", top.display()));
    let mut run: Vec<&str> = told.iter().flat_map(|t| ["env", t]).collect();
    run.push(&program);
    run.extend(own.iter().map(|w| if *w == develop { since } else { *w }));
    if let Some(dir) = of("CRATE=") {
        run.extend(Some(build.package.given.as_str()).filter(|g| !g.is_empty()));
        run.push(dir);
    }
    if let Some(names) = of("AGAIN=") {
        run.extend(["--again", names]);
    }
    let run: Vec<String> = run.into_iter().map(quoted).collect();
    Some(run.join(" "))
}

// What the run of `target` in `tree` that ended with `exit` comes to, its output in `attempt` from the byte `before` on. `run` starts one
// more run, its output appended to the file it is given.
pub(super) fn judged(
    (tree, target): (&Path, &str),
    (attempt, before): (&Path, usize),
    exit: i32,
    run: &mut dyn FnMut(&str, &Path) -> i32,
) -> i32 {
    if command(tree, target).is_none() {
        return exit;
    }
    let said = untested::output(attempt, before);
    // a command that `develop`'s tools do not know yet is left, and the next batch tests from here (`untested.rs`)
    if exit == 0 && untested::command(&said).is_some() {
        return exit;
    }
    if exit == 0 {
        if answer::read(&said).is_some() && failed::red(&said).is_empty() {
            return exit;
        }
        let _ = append_to(attempt, &format!("lane: {target} passed without an answer that says so of its tests (`rust/guard/shared/project/src/answer.rs`), so this is no pass\n"));
        return -1;
    }
    let first = target.split_whitespace().next() == Some(CHANGED);
    if first && again::said(&said).is_empty() {
        return rerun((attempt, &said), exit, run);
    }
    exit
}

// The failed tests of the red run that `said` its output run once more, a package at a time, each run told on the reruns' line; the exit the
// run then has, 0 where every one passed. `exit` as it was where its failed tests are not all named.
fn rerun(
    (attempt, said): (&Path, &str),
    exit: i32,
    run: &mut dyn FnMut(&str, &Path) -> i32,
) -> i32 {
    let Some(all) = failed::failed(said) else {
        return exit;
    };
    let mut packages: Vec<(&str, Vec<String>)> = Vec::new();
    for f in &all {
        match packages.iter_mut().find(|(dir, _)| *dir == f.dir) {
            Some((_, names)) => names.push(f.name.clone()),
            None => packages.push((&f.dir, vec![f.name.clone()])),
        }
    }
    let load = std::fs::read_to_string("/proc/loadavg").unwrap_or_default();
    let load: Vec<&str> = load.split_whitespace().take(3).collect();
    let stem = attempt.file_stem().unwrap_or_default().to_string_lossy();
    let at = |what: &str| attempt.with_file_name(format!("{stem}-{what}.txt"));
    let first = at("first");
    let _ = std::fs::write(&first, said);
    let mut passed: Vec<(String, String)> = Vec::new();
    for (n, (dir, names)) in packages.iter().enumerate() {
        let second = at(&format!("again-{n}"));
        let _ = std::fs::write(&second, "");
        let code = run(&asked::by_name(dir, names), &second);
        let ends = answer::read(&untested::output(&second, 0)).unwrap_or_default();
        let lacked = |name: &String| {
            let mut lacks = ends.iter();
            lacks.any(|a| matches!(&a.end, End::Lacks(gone) if gone.contains(name)))
        };
        // one that the package said it does not hold ran in neither line, so it stays failed
        let held = |name: &String| {
            !lacked(name)
                && ends.iter().any(|a| match &a.end {
                    End::Passed | End::Part => code == 0,
                    End::Failed(red) => !red.contains(name),
                    _ => false,
                })
        };
        let (now, still): (Vec<String>, Vec<String>) = names.iter().cloned().partition(held);
        let row = json!({"crate": dir, "passed": now, "failed": still, "first": first.to_string_lossy(),
                         "second": second.to_string_lossy(), "load": load.join(" "), "left": []});
        let _ = append_to(attempt, &format!("{}{row}\n", again::SAID));
        passed.extend(now.into_iter().map(|t| ((*dir).to_owned(), t)));
    }
    let is = |dir: &str, name: &str| passed.iter().any(|(d, n)| d == dir && n == name);
    let _ = append_to(attempt, &answer::mended(said, &is));
    if passed.len() == all.len() {
        0
    } else {
        exit
    }
}

#[cfg(test)]
mod tests;
