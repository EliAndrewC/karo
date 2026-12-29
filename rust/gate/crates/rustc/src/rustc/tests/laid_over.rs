// A setting's files tried on the test programs that stand in another tree (`laid_over.rs`), through the real `unshare`.

use super::changed::based;
use super::*;
use crate::rustc::laid_over::{run, STEP};
use crate::Reply;

const FILE: &str = "scripts/x.sh";

// A file of the set that the tree of the programs does not have.
const NEW: &str = "scripts/new.sh";

// The tree a set is made in: `FILE` committed as `was` and then set to `now`.
fn set(was: &str, now: &str) -> TempDir {
    let here = scratch("laid-here");
    fakes::held(&here);
    std::fs::create_dir_all(here.join("scripts")).unwrap();
    std::fs::write(here.join(FILE), was).unwrap();
    std::fs::write(here.join(NEW), "old\n").unwrap();
    fakes::commit(&here, "was");
    std::fs::write(here.join(FILE), now).unwrap();
    std::fs::write(here.join(NEW), "new\n").unwrap();
    here
}

// The tree of the programs, `b`'s tested whole: a script that reads `FILE` by the tree's own path, as a compiled one does, and fails each
// test that the file's line names after `red`. It notes each run and what it read.
fn tier(tag: &str) -> (TempDir, Held<World>) {
    let (root, world) = based(tag);
    let world = world.map(|w| World { own: None, ..w });
    let (file, note) = (root.join(FILE), world.target.join("read"));
    let text = format!("#!/bin/sh\nread x < '{}'\necho \"$x\" >> '{}'\nset -- $x\n[ \"$1\" = red ] || exit 0\nshift\nfor t; do echo \"test $t ... FAILED <1s>\"; done\nexit 101\n", file.display(), note.display());
    karo_gate_core::write_executable(&world.target.join("b-lib"), &text);
    karo_gate_core::write_executable(&world.target.join("b-it"), "#!/bin/sh\n");
    assert_eq!(answer(&world, "test", &[], false).code, 0);
    std::fs::remove_file(note).unwrap();
    (root, world)
}

fn tried(here: &Path, world: &World) -> (Reply, String, String) {
    let said = run(here, Some(world), &[FILE.to_owned(), NEW.to_owned()]);
    let read = std::fs::read_to_string(world.target.join("read")).unwrap_or_default();
    (
        said,
        read,
        std::fs::read_to_string(here.join(FILE)).unwrap(),
    )
}

// Catches a set filed though a test disagrees with it, one left written after its refusal, a test run over the other tree's own files,
// and that tree's files changed for whoever works in it.
// Asserts CHECK_AGENT_PINS_ITS_TIER.set_by_command.
#[test]
fn a_set_a_test_disagrees_with_is_refused_and_put_back_and_one_it_takes_goes_on() {
    let (root, world) = tier("laid");
    let built = calls(&world).len();
    let here = set("old\n", "red one\n");
    let (said, read, left) = tried(&here, &world);
    assert_eq!(
        (said.code, said.stdout.as_str()),
        (3, "test one ... FAILED <1s>\n")
    );
    assert!(said.stderr.contains("a test of rust/b that passes without"));
    assert_eq!((read.as_str(), left.as_str()), ("red one\nold\n", "old\n"));
    assert_eq!(std::fs::read_to_string(here.join(NEW)).unwrap(), "old\n");
    assert!(!root.join(NEW).exists());

    // a test that was red before hides no other
    let here = set("red one\n", "red one two\n");
    assert_eq!(tried(&here, &world).0.code, 3);

    let here = set("old\n", "new\n");
    let (said, read, left) = tried(&here, &world);
    assert_eq!((said.code, left.as_str()), (0, "new\n"));
    assert!(read.ends_with("red one\nnew\n"), "{read}");
    let line = "tests that read it: none disagrees, nothing compiled\n";
    assert_eq!((said.stdout.as_str(), said.stderr.as_str()), (line, ""));
    assert_eq!(std::fs::read_to_string(root.join(FILE)).unwrap(), "one\n");
    assert!(!calls(&world)[built..].iter().any(|c| c.starts_with("test")));
}

// Catches a set stopped for a red that is not its own, by a crate no program stands of, or by a clone with no such tree.
// Asserts CHECK_AGENT_PINS_ITS_TIER.set_by_command.
#[test]
fn a_red_that_was_there_before_or_no_program_to_ask_stops_no_set() {
    let (root, world) = tier("laid-by");
    let here = set("red one two\n", "red one\n");
    let (said, read, left) = tried(&here, &world);
    assert_eq!((said.code, left.as_str()), (0, "red one\n"));
    assert_eq!(read, "red one\nred one two\n");

    // a program that fails and names no test is told as not asked, never as one that agrees
    let dead = set("red\n", "red \n");
    let (said, ..) = tried(&dead, &world);
    assert_eq!(said.code, 0);
    let named = said.stdout.ends_with("stands or runs: rust/b\n");
    assert!(named, "{}", said.stdout);
    std::fs::write(world.target.join("read"), &read).unwrap();

    std::fs::remove_file(root.join(".git/rust-checks/program-b")).unwrap();
    let (said, again, left) = tried(&here, &world);
    assert_eq!((said.code, left.as_str(), again), (0, "red one\n", read));
    let named = said
        .stdout
        .ends_with("; not asked, no program of it stands or runs: rust/b\n");
    assert!(named, "{}", said.stdout);

    let words = [STEP.to_owned(), here.display().to_string(), FILE.to_owned()];
    let said = crate::rustc::cli(&words);
    assert_eq!(said.code, 0);
    assert!(said.stdout.ends_with("the correctness tier has no tree\n"));
    let trees = serde_json::json!({"trees": [{"tree": root.path(), "feature": "", "tasks": ["check"], "since": ""}]});
    std::fs::create_dir_all(here.join(".git")).unwrap();
    std::fs::write(here.join(".git/builder-pool.json"), trees.to_string()).unwrap();
    let said = crate::rustc::cli(&words);
    assert!(said
        .stdout
        .ends_with("; not asked, no program of it stands or runs: rust/b\n"));
}
