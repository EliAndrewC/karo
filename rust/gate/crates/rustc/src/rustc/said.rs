// What a run says of its crates as each ends, and how each ended, for the answer that closes the run (`karo_project::answer`).

use std::fmt::Write as _;
use std::path::Path;

use karo_project::answer::End;

use super::kept::{self, Kept, Verdict};
use super::{across, again, alive, failed, keep_green, only, test_line, Ran, World};

// How a crate with nothing red ended: a run filtered to some of its tests is no green of it.
fn passed(world: &World, manifest: &Path) -> End {
    if world.only_of(manifest).is_empty() {
        End::Passed
    } else {
        End::Part
    }
}

// The green of a whole run of `cmd` on `manifest` that ended as `ran`, kept before the run's lines are said (`side.rs`): what `ended`
// keeps for it, and again then, so nothing is kept here that `ended` would not.
pub(super) fn early(
    world: &World,
    (cmd, manifest): (&str, &Path),
    verdict: Verdict,
    inputs: Option<&Kept>,
    ran: &Ran,
) {
    // a red is kept at once too: a run killed before its end loses no crate's
    verdict.keep_red(ran);
    // a filtered run's end is judged by its lines (`only.rs`), so its green waits for them
    if ran.code == 0 && world.only_of(manifest).is_empty() && again::passed(ran).is_none() {
        keep_green(world, cmd, manifest, verdict, inputs, false);
        across::mark(world, cmd, manifest, inputs);
    }
}

// What a run has said so far, how each crate ended, and its crates red and left to the coverage run after it.
pub(super) struct Said {
    pub(super) stdout: String,
    pub(super) stderr: String,
    pub(super) ends: Vec<(String, End)>,
    pub(super) bad: usize,
    pub(super) left: usize,
}

impl Said {
    // A crate whose kept result stands.
    pub(super) fn stood(
        &mut self,
        world: &World,
        (cmd, manifest, shown): (&str, &Path, &str),
        verdict: &Verdict,
        inputs: Option<&Kept>,
    ) {
        let line = verdict.line(world.only_of(manifest), cmd, shown);
        self.stdout.push_str(&line);
        let end = if verdict.left {
            self.left += 1;
            End::NotRun
        } else {
            across::mark(world, cmd, manifest, inputs);
            passed(world, manifest)
        };
        self.ends.push((shown.to_owned(), end));
    }

    // A crate's run ended: its lines, and its green kept or its red counted.
    pub(super) fn ended(
        &mut self,
        world: &World,
        (cmd, manifest, shown): (&str, &Path, &str),
        (verdict, mut done): (Verdict, Ran),
        (inputs, formatting_check): (Option<&Kept>, bool),
    ) {
        if cmd == super::words::run_verb() {
            self.stdout.push_str(&done.stdout);
        }
        let only = world.only_of(manifest);
        let ends = if only::by_name(only) {
            only::ends(only, &done.stdout, done.code != 0)
        } else {
            test_line(only, cmd, shown, &mut done, &mut self.stdout);
            vec![match failed::end(cmd, &done) {
                End::Passed => passed(world, manifest),
                red => red,
            }]
        };
        let ends = ends.into_iter().map(|e| (shown.to_owned(), e));
        self.ends.extend(ends);
        if done.code == 0 {
            // a run past its bound says what it stood in on a green crate too (`alive.rs`'s `SLOW`)
            self.stdout.push_str(&alive::slow_lines(&done.stderr));
            // a run that left a process holding its pipe is red, and its HELD line shown with the red output below, so a green crate has
            // none to say
            // a pass that only a rerun gave is kept as no green, so the next run that asks for the crate runs the test
            if let Some(line) = again::passed(&done) {
                let _ = writeln!(self.stdout, "{line}");
                return;
            }
            keep_green(world, cmd, manifest, verdict, inputs, formatting_check);
            across::mark(world, cmd, manifest, inputs);
            return;
        }
        verdict.keep_red(&done);
        kept::after_red(world, cmd, manifest, inputs);
        self.bad += 1;
        let _ = writeln!(
            self.stderr,
            "rust-checks: {cmd} FAILED on {shown}\n{}{}",
            done.stdout, done.stderr
        );
    }
}

// The step that the run `cmd` answers for, by the name a project lists its command under (`karo_project::build::STEPS`), or its own.
pub(super) fn step(cmd: &str) -> &str {
    match cmd {
        "check" => "compile",
        "cover" => "coverage",
        _ => cmd,
    }
}
