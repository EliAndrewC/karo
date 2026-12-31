// The programs that a project of another language lists under `[by-hand]` of its `build.toml`: its test runner, say, which a make command
// runs as `[commands]` has it. One typed by hand gives no answer that the checks keep. `cargo` and `rustfmt` have rules of their own, which know
// their questions, and are refused in any project.
// PROCESS: EVERYTHING_RUNS_THROUGH_MAKE.run_by_target

use std::path::Path;

use karo_base::make::{DIRS, POS};
use karo_project::build::{Build, FILE};

use super::{hit, re};

// The rule's name, as the refusal and its escape give it.
pub(super) const RULE: &str = "by-hand";

pub(super) const INSTEAD: &str = "make builder-checks CRATE=\"<package>\" (its tests and the quick checks) | make rust-test CRATE=<package> (its tests alone) | make lint-fix CRATE=<package> | make format CRATE=<package>";

const OWN_RULES: [&str; 2] = ["cargo", "rustfmt"];

// The listed program that `cmd`, its quotes and comments taken out, runs in the tree that holds `here`: by its name or path, or as a
// module of Python's. None where the project lists none, or has no such file that can be read.
pub(super) fn run(cmd: &str, here: &str) -> Option<String> {
    let top = Path::new(here)
        .ancestors()
        .find(|d| d.join(".git").exists())?;
    let listed = Build::found(top).ok()??.by_hand;
    listed.into_iter().find(|program| {
        let name = fancy_regex::escape(program);
        let module = r"(?:python[\d.]*[ \t]+(?:-\S+[ \t]+)*-m[ \t]+)?";
        !OWN_RULES.contains(&program.as_str())
            && cmd.contains(program.as_str())
            && hit(
                &re(&format!(r"{POS}\\?{DIRS}{module}{name}(?:[\s;&|()<>]|$)")),
                cmd,
            )
    })
}

pub(super) fn reason(program: &str) -> String {
    format!("{program} run outside make, which `[by-hand]` of {FILE} refuses: a make command runs it as the project lists it, and keeps its answer for the hand-in.")
}

#[cfg(test)]
mod tests;
