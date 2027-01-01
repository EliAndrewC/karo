// PROCESS: CHECK_AGENT_PINS_ITS_TIER.set_by_command
// A SETTING'S FILES TRIED ON THE TESTS THAT READ THEM, BEFORE THEY ARE FILED (`karo-gate rust laid-over <tree> <file> ...`, a step of
// `make agent-model`). Such a set goes onto `develop` with no promotion, so a test that disagrees with it was first red there, or in the
// next promotion: on 2026-12-29 the quiz agents' new effort held `develop` back until S2880.
//
// The programs are those that the crates' tests last passed whole on in the correctness tier's tree (`kept/program.rs`), so nothing is
// compiled. A program reads the tree it was built in, by a path compiled into it, so it is run in a mount namespace of its own where the
// files of the set are bound over that tree's: no other process sees them, a promotion at work in that tree among them.
//
// A red counts only for a test that is not red over the files as they were before the set. That tree may stand at an older or a newer
// commit than the set's, and may be moved under a run, and neither says anything of the set. Where it does count, the set's files are
// put back as `HEAD` has them (the set was refused while one held an edit) and the exit is [`RED`], the one the recipe stops on. A crate
// with no program that stands, or whose program does not run, is named and left to the promotion.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use karo_gate_core::record::repo::git_show;
use karo_gate_rustc_base::{declared_reads, under};
use karo_os::tempdir::TempDir;

use super::cover::{next, side_by_side};
use super::kept::{declared_readers, program};
use super::{
    alive, crates, leak_checked, own, run_seen, shown, side, tests_tmp, tmpfs, Kept, Ran, Reads,
    World,
};
use crate::Reply;

pub(super) const STEP: &str = "laid-over";

// The exit of a set that a test refuses; no other failure of this step stops a set.
// PROCESS: NONE - a word between this step and the recipe that runs it.
const RED: i32 = 3;

// Each file `$1` bound over `$2`, up to `--`, then the test program as the caller, its tasks bounded as
// every test run's (`tmpfs.rs`): its uid and gid come first.
const BIND: &str = r#"u=$1 g=$2; shift 2
while [ "$1" != -- ]; do mount --bind "$1" "$2" || exit 97; shift 2; done; shift
exec prlimit --nproc=TASKS unshare --map-user="$u" --map-group="$g" -U -- "$@""#;

// A file of the set: its path in a tree, its text at `HEAD` and as the set has it.
struct Moved {
    path: String,
    was: String,
    now: String,
}

// A crate whose tests read a file of the set, and a program of it that stands.
type Reading = (PathBuf, String);

// `files` of the tree `here` tried on the programs of the correctness tier's tree, whose world `tier` is.
pub(super) fn run(here: &Path, tier: Option<&World>, files: &[String]) -> Reply {
    let said = |stdout: String| Reply {
        stdout,
        stderr: String::new(),
        code: 0,
    };
    let Some(world) = tier else {
        return said("tests that read it: none run, the correctness tier has no tree\n".to_owned());
    };
    let moved: Vec<Moved> = files
        .iter()
        .filter_map(|path| {
            let was = git_show(here, "HEAD", path)?;
            let now = std::fs::read_to_string(here.join(path)).ok()?;
            let path = path.clone();
            (was != now).then_some(Moved { path, was, now })
        })
        .collect();
    let kept = Kept::read(world, "test", Reads::Tests, &[]);
    let reads = |m: &PathBuf| {
        let of = declared_reads(m);
        moved.iter().any(|f| of.iter().any(|r| under(&f.path, r)))
    };
    let (mut stand, mut none): (Vec<Reading>, Vec<String>) = (Vec::new(), Vec::new());
    for m in crates(&world.root, &[]).into_iter().filter(reads) {
        match program::standing(world, &m, &kept) {
            Some(exes) => stand.extend(exes.into_iter().map(|exe| (m.clone(), exe))),
            None => none.push(shown(world, &m)),
        }
    }
    let mut red = reds(world, &stand, &moved, |f| &f.now);
    stand.retain(|one| red.contains_key(one));
    let before = reds(world, &stand, &moved, |f| &f.was);
    red.retain(|one, ran| {
        let Some(was) = before.get(one).map(failed) else {
            return true;
        };
        let now = failed(ran);
        // red either way with no test named: the program never ran, or died, and said nothing of the set
        if now.is_empty() {
            none.push(shown(world, &one.0));
        }
        now.iter().any(|test| !was.contains(test))
    });
    if red.is_empty() {
        let left = if none.is_empty() {
            String::new()
        } else {
            format!(
                "; not asked, no program of it stands or runs: {}",
                none.join(", ")
            )
        };
        return said(format!(
            "tests that read it: none disagrees, nothing compiled{left}\n"
        ));
    }
    for f in &moved {
        let _ = std::fs::write(here.join(&f.path), &f.was);
    }
    let of: Vec<String> = red.keys().map(|(m, _)| shown(world, m)).collect();
    let told: Vec<&str> = red.values().map(|ran| ran.stdout.as_str()).collect();
    Reply {
        stdout: told.concat(),
        stderr: format!("agent-model: REFUSED - a test of {} that passes without this set fails with it (above): its files are put back, nothing is filed. Mend the test first, by a task (make task-add), then set again\n", of.join(", ")),
        code: RED,
    }
}

// The tests a run says are red.
fn failed(ran: &Ran) -> Vec<&str> {
    let lines = ran.stdout.lines();
    lines
        .filter_map(|l| Some(l.split_once(" ... FAILED")?.0))
        .collect()
}

// The runs of `reading` that are red with the text `text` gives laid over each file of `moved`, side by side.
fn reds(
    world: &World,
    reading: &[Reading],
    moved: &[Moved],
    text: impl Fn(&Moved) -> &String,
) -> BTreeMap<Reading, Ran> {
    // outside the tests' own TMPDIR, whose tmpfs would hide it
    let laid = TempDir::new("laid-over");
    let mut binds = Vec::new();
    // an agent that tree does not have yet has no place there to be laid over
    let there = moved.iter().filter(|f| world.root.join(&f.path).is_file());
    for (i, f) in there.enumerate() {
        let from = laid.path().join(i.to_string());
        let _ = std::fs::write(&from, text(f));
        binds.extend([from, world.root.join(&f.path)].map(|p| p.display().to_string()));
    }
    let queue = Mutex::new(reading.iter());
    let red = Mutex::new(BTreeMap::new());
    std::thread::scope(|s| {
        for _ in 0..side_by_side(reading.len()) {
            s.spawn(|| {
                while let Some(one) = next(&queue) {
                    let ran = tried(world, one, &binds, laid.path());
                    if ran.code != 0 {
                        let mut red = red.lock().unwrap_or_else(PoisonError::into_inner);
                        red.insert(one.clone(), ran);
                    }
                }
            });
        }
    });
    red.into_inner().unwrap_or_else(PoisonError::into_inner)
}

// The crate's tests that read the tree, all of them where it names none, run on `exe` over `binds`.
fn tried(world: &World, (manifest, exe): &Reading, binds: &[String], laid: &Path) -> Ran {
    let (u, g) = tmpfs::ids();
    let mut words = own(&[
        "-Urm",
        "sh",
        "-c",
        &BIND.replace("TASKS", tmpfs::TASKS),
        "sh",
        &u,
        &g,
    ]);
    words.extend_from_slice(binds);
    words.extend(own(&["--", exe]));
    words.extend(declared_readers(manifest));
    let bound = alive::Bound::of(world, manifest);
    leak_checked(&world.tmpfs, manifest, |tmp| {
        let mut env = side::cargo_s(world, manifest, &laid.join("git"));
        tests_tmp(&world.root, &mut env, tmp);
        run_seen(
            manifest.parent(),
            tmpfs::UNSHARE,
            &words,
            &env,
            Some(&bound),
        )
        .0
    })
}
