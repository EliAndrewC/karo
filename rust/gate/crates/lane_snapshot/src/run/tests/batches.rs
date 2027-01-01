// A snapshot batch's other roads from its forming to its end, each in a world of its own on the git in memory: develop's own commits
// landed, a bisection, the ends that eject nothing, a fix-up red only in its own file, the step's forming on a main in conflict, and
// main asked of a placed red. Each `make` is answered by the files these tests write, in `lane_batch`'s `src/tests/held.rs`. That real
// git and `make` do the same for a whole batch is `e2e/placed.rs`'s to show.

use super::*;

// A staged world on the git in memory.
fn batch_world(tag: &str) -> World {
    let w = held_world(tag);
    w.staged();
    w
}

// `develop` and `staging` put back at `origin/main` as fetched.
fn level(w: &World) {
    git(&w.clone, &["fetch", "-q", "origin"]);
    for b in ["refs/heads/staging", "refs/heads/develop"] {
        git(&w.clone, &["update-ref", b, "origin/main"]);
    }
}

// A fix-up red only in its own file is dropped and the candidate formed again at the snapshot without
// it, the batch's ref deleted, so the red that asked it ejects its change and the rest lands.
#[test]
fn a_fix_up_red_only_in_its_own_file_is_dropped_and_the_candidate_formed_again() {
    let w = &batch_world("lane-batch-own-file");
    let l = &lane_of(w);
    let bad = w.on_develop("T03", "g.txt", "g\n");
    let good = w.on_develop("T04", "h.txt", "h\n");
    std::fs::write(w.common.join("own"), "").unwrap();
    assert_eq!(step(l), Ok(true));
    let name = &format!("refs/karo/batch/{}", open(w).id);
    assert_eq!(tip(w, name), good);
    let tree = w.dir.path().join("fix-own");
    let at = tree.to_string_lossy().into_owned();
    git(&w.clone, &["worktree", "add", "-q", "--detach", &at, name]);
    put(&tree, "mend.txt", "mend\n");
    git(&tree, &["add", "-A"]);
    git(&tree, &["commit", "-qm", "the fix-up"]);
    let fix = git(&tree, &["rev-parse", "HEAD"]);
    git(&w.clone, &["update-ref", name, &fix]);
    assert_eq!(step(l), Ok(true));
    let dropped = of(w, "fixed").pop().unwrap();
    assert_eq!(
        (&dropped["commit"], &dropped["own"]),
        (&json!(fix), &json!(["mend.txt cover-run"]))
    );
    assert_eq!(of(w, "eject").pop().unwrap()["change"], json!(bad));
    assert_eq!(of(w, "landed").pop().unwrap()["landed"], json!([good]));
    git(&w.clone, &["fetch", "-q", "origin"]);
    assert!(!tree_holds(w, "origin/main", "mend.txt"));
    assert!(!tree_holds(w, "origin/main", "g.txt"));
    std::fs::remove_file(w.common.join("own")).unwrap();
}

// A bisection end to end: a red no change is placed on searched by prefix. A prefix whose first pass refuses a spec row that a
// later commit of the chain fixed is brought again and gated alone, never pushed. That
// gate refused by the tree's lock, no live gate holding it, stops the runner with the batch open and nothing ejected, and its next
// start goes on. The green prefix past it is pushed at once; the bad change is ejected as a placed one is.
#[test]
fn a_prefix_refused_is_gated_alone_and_the_red_past_it_ejected() {
    let w = &batch_world("lane-batch-prefix");
    let l = &lane_of(w);
    const PART: &str = "specs/open/features/461-x/archive/refuse.md";
    let rows = "land: refused before anything ran - nothing landed, nothing ticked. Every refusal:\n  push-checks: /specs/open/features/461-x/archive/refuse.md:3: task id T01 is taken (030-T01-T01.md:3)\n";
    let four = w.on_develop("T04", "p.txt", "p\n");
    w.filing(PART, rows);
    w.removed_on_develop(PART);
    w.filing("specs/open/features/461-x/note.md", "a note\n");
    let five = w.on_develop("T05", "q.txt", "q\n");
    std::fs::write(w.common.join("bad"), "q.txt\n").unwrap();
    let refused = format!("{}\n", karo_gate_lane_batch::run::gate_lock::GATE_REFUSED);
    std::fs::write(w.common.join("busy"), refused).unwrap();
    let ejects = of(w, "eject").len();
    let stopped = step(l).unwrap_err();
    assert!(stopped.contains("gate lock at attempt"), "{stopped}");
    assert_eq!(of(w, "eject").len(), ejects);
    let b = open(w);
    resume(l, &b, &b.changes).unwrap();
    let b = log::batches(&w.lane()).pop().unwrap();
    let of =
        |event: &str| -> Vec<&Value> { b.lines.iter().filter(|x| x["event"] == event).collect() };
    let gated: Vec<(&Value, &Value)> = of("run")
        .into_iter()
        .filter(|x| x["gate"] == "done")
        .map(|x| (&x["k"], &x["code"]))
        .collect();
    // the prefix of four past the green one pushed holds a filing alone: no hand-in to land, so gated alone too
    let (two, last, refused, green) = (json!(2), json!(4), json!(2), json!(0));
    assert_eq!(gated, [(&two, &refused), (&two, &green), (&last, &green)]);
    assert_eq!(of("landed")[0]["landed"], json!([four]));
    assert_eq!(of("landed")[0]["ejected"], json!([five]));
    git(&w.clone, &["fetch", "-q", "origin"]);
    assert!(tree_holds(w, "origin/main", "p.txt"));
    assert!(!tree_holds(w, "origin/main", "q.txt"));
    std::fs::remove_file(w.common.join("bad")).unwrap();
}

// Two ends that eject nothing: a green gate whose push fails twice is one `integrate` entry, and a placed red `staging`'s tip no
// longer has is dropped by its re-check there, the step quiet after it until `develop` moves.
#[test]
fn the_batch_s_other_ends() {
    let w = &batch_world("lane-batch-ends");
    let l = &lane_of(w);
    let ejects = of(w, "eject").len();
    w.on_develop("T06", "r.txt", "r\n");
    std::fs::write(w.common.join("push-fail"), "").unwrap();
    assert_eq!(step(l), Ok(true));
    std::fs::remove_file(w.common.join("push-fail")).unwrap();
    assert_eq!(repairs::read(&w.common).last().unwrap()["why"], "push");
    level(w);
    let red = concat!(
        r#"{"ev":"Phase","src":"rust","step":"test","t0":"@T@","t1":"@T@","code":101,"clone":"@TREE@","crates":["lib/two"]}"#,
        "\n"
    );
    let seven = w.on_develop("T07", "lib/two/y.rs", "y\n");
    std::fs::write(w.common.join("phase-T07"), red).unwrap();
    let fixed = w.on_develop("T01", "lib/two/fixed.rs", "fixed\n");
    git(&w.clone, &["update-ref", "refs/heads/develop", &seven]);
    assert_eq!(step(l), Ok(true));
    let again = of(w, "recheck").pop().unwrap();
    assert_eq!(
        (&again["staging"], &again["code"]),
        (&json!(fixed), &json!(0))
    );
    assert!(
        w.owed().pop().unwrap().contains("repair dropped"),
        "{:?}",
        w.owed()
    );
    assert_eq!(of(w, "eject").len(), ejects);
    assert_eq!(step(l), Ok(false));
    std::fs::remove_file(w.common.join("phase-T07")).unwrap();
}

// The step's forming on a main `develop` does not merge clean with: while `staging` holds the taken main no batch forms; where no
// taking is made or open, one `integrate` entry names both tips and the files in conflict, and the next step waits.
#[test]
fn a_main_in_conflict_is_waited_on_or_filed_once() {
    let w = &batch_world("lane-batch-conflict");
    let l = &lane_of(w);
    let d = w.on_develop("T03", "s.txt", "s\n");
    let side = w.dir.path().join("direct");
    let at = side.to_string_lossy().into_owned();
    git(
        &w.clone,
        &["worktree", "add", "-q", "--detach", &at, "origin/main"],
    );
    put(&side, "s.txt", "main's own\n");
    git(&side, &["add", "-A"]);
    git(&side, &["commit", "-qm", "main writes s.txt too"]);
    git(&side, &["push", "-q", "origin", "HEAD:main"]);
    git(&w.clone, &["fetch", "-q", "origin"]);
    let tree = format!("{d}^{{tree}}");
    let taken = git(
        &w.clone,
        &[
            "commit-tree",
            &tree,
            "-p",
            &d,
            "-p",
            "origin/main",
            "-m",
            "take main",
        ],
    );
    git(&w.clone, &["update-ref", "refs/heads/staging", &taken]);
    let filed = repairs::read(&w.common).len();
    // both declines are read as standing for that main by the critical slot and the status line
    let main = tip(w, "origin/main");
    let stands = || {
        let lane = w.lane();
        karo_lane::lane_log::promotion::declined_for(&w.common, lane.iter().rev(), &main)
    };
    assert_eq!(step(l), Ok(false));
    assert!(stands());
    let why = w.lane().pop().unwrap()["why"].clone();
    assert!(
        why.as_str()
            .unwrap()
            .starts_with("a taking of origin/main "),
        "{why}"
    );
    assert_eq!(repairs::read(&w.common).len(), filed);
    git(&w.clone, &["update-ref", "refs/heads/staging", &d]);
    assert_eq!(step(l), Ok(true));
    let entries = repairs::read(&w.common);
    assert_eq!(entries.len(), filed + 1);
    let e = entries.last().unwrap();
    assert_eq!(
        (&e["why"], &e["units"]),
        (&json!("main"), &json!(["s.txt"]))
    );
    assert_eq!(e["main"], json!(tip(w, "origin/main")));
    assert_eq!(e["snapshot"], json!(d));
    assert_eq!(step(l), Ok(false));
    assert!(stands());
    assert_eq!(repairs::read(&w.common).len(), filed + 1);
}

// A red placed on the one change that touched its crate, a crate main holds too. With main green in it the change is ejected; while
// main alone is red in it, as where the machine is, no change is: the batch ends with main's repair, and no batch forms over that
// tip while it is open. Main then holds no spec directory of the feature, whose first work is the batch's: it is asked all the same.
#[test]
fn a_placed_red_is_asked_of_main_before_its_change_is_ejected() {
    let w = &batch_world("lane-batch-main-asked");
    let l = &lane_of(w);
    let on_main = |sha: &str| {
        let to = format!("{sha}:refs/heads/main");
        git(&w.clone, &["push", "-q", "origin", &to]);
        level(w);
    };
    let red = |task: &str, file: &str| {
        let made = [(file, "z\n"), ("specs/open/features/461-x/notes.md", "z\n")];
        let change = w.on_develop_all(task, &made);
        let phase = w.common.join(format!("phase-{task}"));
        std::fs::write(&phase, PHASE).unwrap();
        assert_eq!(step(l), Ok(true));
        std::fs::remove_file(phase).unwrap();
        let runs = of(w, "run");
        let asked = runs.iter().rfind(|x| x["gate"] == "done").unwrap();
        let probe = json!(["rust-test CRATE=lib/two KARO_RUST_FRESH=1"]);
        assert_eq!((&asked["k"], &asked["targets"]), (&json!(0), &probe));
        change
    };
    on_main(&w.filing("lib/two/held.rs", "held\n"));
    let two = red("T02", "lib/two/z.rs");
    let ejects = of(w, "eject");
    assert_eq!(ejects.last().unwrap()["change"], json!(two));
    level(w);
    let tree = w.dir.path().join("no-spec");
    let at = tree.to_string_lossy().into_owned();
    let add = ["worktree", "add", "-q", "--detach", &at, "origin/main"];
    git(&w.clone, &add);
    git(&tree, &["rm", "-rq", "specs/open/features/461-x"]);
    git(&tree, &["commit", "-qm", "no spec directory"]);
    let bare = git(&tree, &["rev-parse", "HEAD"]);
    on_main(&bare);
    std::fs::write(w.common.join("host"), "").unwrap();
    red("T03", "lib/two/w.rs");
    assert_eq!(of(w, "eject").len(), ejects.len());
    let filed = repairs::read(&w.common).pop().unwrap();
    let (why, key) = (json!("main"), json!(format!("main-{bare}")));
    assert_eq!((&filed["why"], &filed["batch"]), (&why, &key));
    assert_eq!(filed["feature"], "461-x");
    assert_eq!(filed["units"], json!(["lib/two test"]));
    assert_eq!(step(l), Ok(false));
}

// The tree the mirror stand-in last ran in.
fn mirrored_in(w: &World) -> PathBuf {
    PathBuf::from(
        std::fs::read_to_string(w.common.join("mirrored-in"))
            .unwrap()
            .trim(),
    )
}

// `develop` ahead of main with no hand-in: a filing the tier ran is fast-forwarded onto main, then engine code is gated and lands
// alone, each with the mirror refreshed from the coordinator's tree.
#[test]
fn develop_s_own_commits_reach_main() {
    let w = &batch_world("lane-batch-own-commits");
    let l = &lane_of(w);
    let at = w.common.join("mirrored-in");
    let script = format!("#!/bin/sh\npwd -P > \"{}\"\n", at.display());
    put(&w.clone, "scripts/sync-with-main.sh", &script);
    let at = w.clone.join("scripts/sync-with-main.sh");
    // written again by a child process: run as `put` wrote it, it can be "Text file busy" while another test's fork holds it open
    karo_os::testkit::write_executable(&at, &script);
    let main = tip(w, "origin/main");
    for b in ["refs/heads/staging", "refs/heads/develop"] {
        git(&w.clone, &["update-ref", b, &main]);
    }
    let filed = w.filing("specs/open/features/464-z/plan.md", "# plan\n");
    w.tier_moved(&filed, &filed, false);
    assert_eq!(step(l), Ok(true), "{:?}", w.owed());
    assert_eq!(tip(w, "origin/main"), filed);
    assert_eq!(of(w, "landed").pop().unwrap()["mirror"], true);
    assert_eq!(mirrored_in(w), w.clone.canonicalize().unwrap());
    let code = w.filing("rust/x/src/lib.rs", "pub fn x() {}\n");
    assert_eq!(step(l), Ok(true), "{:?}", w.owed());
    git(&w.clone, &["fetch", "-q", "origin"]);
    assert_eq!(tip(w, "origin/main"), code);
    let b = log::batches(&w.lane()).pop().unwrap();
    assert!(!b.open(), "{:?}", b.lines);
    assert_eq!(
        b.lines[0][karo_gate_lane_base::lines::REVIEW_ONLY],
        json!([code])
    );
    let run = b.lines.iter().find(|x| x["event"] == "run").unwrap();
    assert_eq!((&run["gate"], &run["code"]), (&json!("done"), &json!(0)));
    assert!(w.holds_main("refs/heads/staging"));
    // main holds `develop` now: nothing more to do
    assert_eq!(step(l), Ok(false));
}
