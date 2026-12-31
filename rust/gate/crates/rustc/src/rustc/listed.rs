// THE CHECKS OF A PROJECT IN ANOTHER LANGUAGE. Every make command that checks code (`builder-checks`, `rust-test`, `crate-checks`, `lint-fix`,
// `format`) and the hand-in's format start `karo-gate rust <step>`. Where the `[commands]` of the project's `build.toml` name another program
// for the step than this one, that program is run here in its place, given the packages the run names; so the commands a builder types,
// and all that briefs and refusals say of them, hold in any project.
//
// The program answers in the one form of `karo_project::answer`, and what it printed is shown whole. A run is green only where it ended with 0
// and every package named passed: one with no answer, or with one that leaves a package out, is red, since nothing says that it was tested.
// A step the project lists no command for is said as not run, but for `test`, which is refused.
//
// Left to the Rust runner's own path: the tests of what changed (`--own`), which are promotion's (F532.T55), and a tree with no such file. A
// lint of what changed, validation's, is the project's lint over all of its packages: the Rust runner would find no crate and pass.
// PROCESS: CHECK_RUN_AT_LATEST_STAGE.green_confirmed_at_hand_in, CHECK_RUN_AT_LATEST_STAGE.untested_code_refused

use std::path::Path;

use karo_os::kept_build::LAUNCHER;
use karo_project::answer::{self, Answer, End};
use karo_project::build::{Build, FILE};
use karo_project::listed::Listed;

use super::{changed, only, reaching};
use crate::Reply;

// What a run asks for: the step by its name in `[commands]`, and the packages or files it is given.
#[derive(Debug, PartialEq, Eq)]
struct Asked {
    step: &'static str,
    given: Vec<String>,
}

// The format that writes. It is given files or folders and owes no answer: it judges nothing.
const WRITES: &str = "format-files";

fn refused(code: i32, why: &str) -> Reply {
    Reply {
        stdout: String::new(),
        stderr: format!("rust-checks: refused - {why}\n"),
        code,
    }
}

// What `args` ask for; none for a step that no project lists, or the tests of what changed.
fn asked(args: &[String]) -> Option<Asked> {
    let has = |flag: &str| args.iter().any(|a| a == flag);
    let step = match args.first()?.as_str() {
        step if has(changed::FLAG) && step != "lint" => return None,
        "format" if has("--check") => "format",
        "format" => WRITES,
        "test" => "test",
        "lint" if has("--fix") => "lint-fix",
        "lint" => "lint",
        "check" => "compile",
        "cover" => "coverage",
        _ => return None,
    };
    let named = args.windows(2).filter_map(|w| match w[0].as_str() {
        "--crate" => Some(w[1].split_whitespace().collect()),
        "--file" => Some(vec![w[1].as_str()]),
        _ => None,
    });
    let mut given: Vec<String> = Vec::new();
    for word in named.flatten() {
        let word = word.trim_end_matches('/').to_owned();
        if !given.contains(&word) {
            given.push(word);
        }
    }
    Some(Asked { step, given })
}

// Why `said`, the answer of a run of `step` that ended with 0, is no green of `packages`; none where it is.
fn unproven(step: &str, packages: &[String], said: Option<&[Answer]>) -> Option<String> {
    let Some(said) = said else {
        return Some(format!(
            "it gave no whole answer (`answer: {step} ...`, the form of rust/guard/shared/project/src/answer.rs)"
        ));
    };
    let of = |a: &&Answer| a.step == step;
    if let Some(bad) = said.iter().filter(of).find(|a| a.end != End::Passed) {
        return Some(format!("it answers that {} did not pass", bad.package));
    }
    let answered = |p: &&String| said.iter().filter(of).any(|a| a.package == **p);
    let silent = packages.iter().find(|p| !answered(p))?;
    Some(format!("its answer says nothing of {silent}"))
}

// `listed` run over the tree at `root`, given `asked`'s packages.
fn ran(root: &Path, build: &Build, listed: &Listed, asked: &Asked) -> Reply {
    let (program, words) = listed.program();
    let mut run = karo_os::tool::command(&program);
    run.args(words).current_dir(root);
    for one in &asked.given {
        if asked.step != WRITES && !build.package.given.is_empty() {
            run.arg(&build.package.given);
        }
        run.arg(one);
    }
    let failed = |why: &str| format!("rust-checks: {}\n", listed.failed(why));
    let out = match karo_os::spawn::output(&mut run) {
        Ok(out) => out,
        Err(why) => return refused(1, &listed.failed(&why.to_string())),
    };
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    let mut stderr = String::from_utf8_lossy(&out.stderr).into_owned();
    let why = if !out.status.success() {
        Some(out.status.to_string())
    } else if asked.step == WRITES {
        None
    } else {
        unproven(asked.step, &asked.given, answer::read(&stdout).as_deref())
    };
    if let Some(why) = &why {
        stderr.push_str(&failed(why));
    }
    Reply {
        stdout,
        stderr,
        code: i32::from(why.is_some()),
    }
}

// The run `args` ask for in the tree at `root`, by the program its project lists; none where this runner does it.
pub(super) fn run(root: &Path, args: &[String]) -> Option<Reply> {
    let asked = asked(args)?;
    let build = match Build::found(root) {
        Ok(build) => build?,
        // karo's own tree is Rust whatever its file says, and the hand-in refuses one that cannot be read
        Err(_) if root.join(LAUNCHER).is_file() => return None,
        Err(why) => return Some(refused(1, &why)),
    };
    // each step goes by its own line; one left out is Rust's runner's where that runs the project's tests
    let listed = build.command(asked.step);
    if build.by_runner(asked.step) {
        return None;
    }
    if args.iter().any(|a| a == only::FLAG || a == only::NAMED) {
        return Some(refused(2, "ONLY= and AGAIN= pick tests of Rust's alone, and this project's `test` command takes whole packages: run it with CRATE= and no other word"));
    }
    if asked.step != WRITES {
        let loose = asked.given.iter().find(|p| !build.package.is(root, p));
        if let Some(loose) = loose {
            let marker = &build.package.marker;
            return Some(refused(2, &format!("{loose} is no package of this project, which [package] of {FILE} knows by its {marker}: name the folder that holds one, `.` for the top")));
        }
    }
    let Some(listed) = listed else {
        let step = asked.step;
        if step == "test" {
            return Some(refused(1, &format!("[commands] of {FILE} lists no `test`, so nothing would test this code: list one")));
        }
        let ends: Vec<(String, End)> = asked.given.into_iter().map(|p| (p, End::NotRun)).collect();
        return Some(Reply {
            stdout: format!(
                "rust-checks: {step} not run - [commands] of {FILE} lists none\n{}",
                answer::told(step, &ends)
            ),
            stderr: String::new(),
            code: 0,
        });
    };
    // the checks that compile nothing run beside a builder's tests, and their red ends the run before it begins
    if !reaching::leave(args) {
        return Some(Reply {
            stdout: String::new(),
            stderr: String::new(),
            code: 1,
        });
    }
    Some(ran(root, &build, listed, &asked))
}

#[cfg(test)]
mod tests;
