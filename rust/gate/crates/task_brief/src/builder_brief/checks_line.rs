// The brief's first-tier CHECKS line: the line every kind that changes source runs - the crates, a lint repair's `BUILDER_LINT=1`,
// a red suite's repair its run, a fix's coverage-repair note - and the waits for a long run or a plan review, of which a fix-up's own CHECKS line takes one for a
// long run.

use std::path::Path;

use karo_project::build::{Build, FILE};
use karo_queue::builder_queue::repairs::Repair;

// The wait for a check `scripts/gates/last-run.sh` keeps, in a brief with no plan review.
pub(super) const CHECK_WAIT: &str =
    " Long runs: repeat `timeout 170 make ...` till done, no turn end.";

// The first tier's CHECKS line for a block of `kind` over `crates` in a tree that is `light` or not, the repair it mends `fixing`; and the wait for a run the last-run stand-in does not keep, which a lint-only fix-up's CHECKS line ends with.
pub(super) fn first_tier(
    (kind, light): (&str, bool),
    fixing: Option<&Repair>,
    crates: &str,
) -> (String, &'static str) {
    // PROCESS: COVERAGE_FLOOR_FULL.landing_tier_only
    // TWO TIERS (docs/process/process-decisions.md, "Two tiers of checking"): every kind that changes source, the closing half too,
    // runs the first tier and no coverage, which is the landing tier's alone. The one builder that runs coverage is the one whose
    // job is the repair of a batch gate red on it. In this line that exception is named for a fix alone, since such a repair is
    // briefed as a fix (a fix-up has a CHECKS line of its own, `repair_lines::fixup_checks`), and in a repair's own brief only
    // where a red it names is coverage: both keep the block under its 2,000-character cap. A light tree's line leaves it out:
    // `make crate-checks` compiles, so it is refused there.
    let covers = fixing.is_none_or(|r| r.units.iter().any(|u| u.contains("cover")));
    let repair = if kind == "fix" && covers && !light {
        " (a batch gate's coverage repair: `make crate-checks`)"
    } else {
        ""
    };
    // `common.md` says whole what the landing tier runs, so a repair's block, near its cap, leaves it out but beside that exception
    let landing = if covers {
        "; closing-checks, static, hooks-test, coverage: the landing tier's"
    } else {
        ""
    };
    // Lint is NOT the builder's, since time spent on lint errors in the builders slows every task: BUILDER_LINT=1 is named only on
    // a lint-repair brief, whose REPAIR line names a lint red. The correctness tier reports a lint red without ejecting it (lane's
    // snapshot::REPORTED) and the develop-to-main batch's one fix-up mends it (docs/process/audits/check-tier-checks.md). The
    // reason stands here and not in the line because the block sits at its cap.
    let lint = if fixing.is_some_and(|r| r.units.iter().any(|u| u.ends_with(" lint"))) {
        "BUILDER_LINT=1 "
    } else {
        ""
    };
    // The wait for a run the last-run stand-in does not keep: a subagent's foreground Bash call is moved to the background at 180 s
    // whatever its timeout, so such a run is waited on in 170 s blocks repeated, as builder_stop_hooks's background rule tells a
    // held builder. A check the stand-in keeps is waited on by itself, `timeout 170 make ...` again: never moved, so never cut.
    let wait =
        " Long runs: repeat `timeout 170 tail --pid=<pid> -f /dev/null`, not ending your turn.";
    // PROCESS: `NO_POLLING.review_waited_by_reply`
    // Where a plan review stands (a fix or closing half), its reply is waited on by `make wait-reply
    // FORM=plan-review`, which ends as the reply lands, where a fixed sleep often outlasts it by a minute or more. It is waited on
    // once, with nothing left but the hand-in: the work goes on beside the review till then. The line is
    // short for the block's cap; common.md says it whole.
    let reviewed = matches!(kind, "fix" | "closing-half");
    let first_wait = if reviewed {
        " Long runs, repeat till done: `timeout 170 make ...`; review: `make wait-reply FORM=plan-review` once, last; no sleep, no turn end."
    } else {
        CHECK_WAIT
    };
    // PROCESS: GUARD_MESSAGE_TERSE.review_owed
    // A changed guard's suite is promotion's (`make hooks-changed`), so only the repair of a red suite names its run: its builder has that
    // red to see gone. In a light tree the suite runs on develop's kept guard (tests/hooks/guard-shim.sh), so nothing compiles for it.
    let suite = if fixing.is_some_and(|r| r.units.iter().any(|u| u.starts_with("hooks "))) {
        " and `make guard-messages SUITE=<the red suite>`"
    } else {
        ""
    };
    let first_tier = format!("CHECKS, first tier only: `{lint}make builder-checks CRATE=\"{crates}\"`{suite}{landing}{repair}.{first_wait}");
    (first_tier, wait)
}

// The line that names the checks of a project in another language than the tools', in the tree `tree`: what the make commands above run there.
// Empty in one whose tests are the tools' own runner's, or that has no such file that can be read. Its words are few, for the block's cap: that
// a step left out is not run, and which rules are Rust's alone, `common.md` and the commands say.
// PROCESS: BUILDER_BRIEF_FROM_TOOLING.block_short
pub(super) fn listed(tree: &Path) -> String {
    let Some(build) = Build::found(tree).ok().flatten() else {
        return String::new();
    };
    if build.ours("test") {
        return String::new();
    }
    let steps = ["test", "lint", "coverage"].into_iter();
    let named = steps.filter_map(|s| Some(format!("{s} `{}`", build.command(s)?.command)));
    let named: Vec<String> = named.collect();
    let marker = &build.package.marker;
    format!(
        "What they run here ({FILE}; `CRATE`: a folder with a {marker}): {}.\n",
        named.join(", ")
    )
}

#[cfg(test)]
mod tests {
    use karo_os::tempdir::TempDir;
    use karo_project::{build::FILE, testkit::BUILD};

    use super::listed;

    // Catches a builder of another language's project not told what its checks run, and a line in karo's own briefs, which have no room for it.
    // Asserts BUILDER_BRIEF_FROM_TOOLING.block_short.
    #[test]
    fn a_project_in_another_language_has_its_checks_named_in_few_words() {
        let dir = TempDir::new("checks-line");
        assert_eq!(listed(dir.path()), "");
        let file = dir.path().join(FILE);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(&file, BUILD).unwrap();
        assert_eq!(listed(dir.path()), "");
        let snakes = "[package]\nmarker = \"pyproject.toml\"\n[kinds]\ncode = [\".py\"]\n[commands]\ntest = \"tools/test -q\"\nlint = \"tools/lint\"\n";
        std::fs::write(&file, snakes).unwrap();
        let said = listed(dir.path());
        assert!(said.ends_with(
            "a folder with a pyproject.toml): test `tools/test -q`, lint `tools/lint`.\n"
        ));
        assert!(said.len() < 160, "{said}");
    }
}
