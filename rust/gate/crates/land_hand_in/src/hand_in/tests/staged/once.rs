// What a redo does not do again: the formatting of files this run has formatted, and the ledger's rows.

use std::rc::Rc;

use super::super::stepping;
use super::{clear, git, handed, has, landed, moved, put, two, Cell, Seam, STAGING};

// A lost swap's carry does over only what `staging`'s move made new. Git runs the formatting hook at each `git commit` that is not told
// `--no-verify`, so those are counted: one at the one commit that stays, none at the scratch commit, and none again over files the run has
// formatted, but another where the move changed the work's own file. The ledger's rows are written once.
#[test]
fn a_carry_formats_and_writes_rows_for_nothing_already_done() {
    // Asserts RUST_FORMATTED_ON_COMMIT.staged_formatted.
    for (path, hooks) in [("rust/other.rs", 1), ("rust/a.rs", 2)] {
        let (_dir, root, t01, _t02) = two("staged-once");
        let base = "fn a() {}\n\n\n\n\n\n\n\nfn z() {}\n";
        super::super::commit(&root, "a file", &[("rust/a.rs", base)]);
        git(&root, &["update-ref", STAGING, "HEAD"]);
        git(&t01, &["checkout", "-q", "--detach", STAGING]);
        put(&t01, "rust/a.rs", &base.replace("fn a() {}", "fn b() {}"));
        // the commits of the hand-in's own tree, with the hook and without
        let ran = Rc::new([Cell::new(0), Cell::new(0)]);
        let (own, counted) = (Rc::clone(&ran), Rc::new(Cell::new(true)));
        let asked = Rc::clone(&counted);
        stepping(move |words| {
            if asked.get() && words.iter().any(|w| w == "commit") {
                let bare = words.iter().any(|w| w == "--no-verify");
                let of = &own[usize::from(bare)];
                of.set(of.get() + 1);
            }
            None
        });
        let once = Cell::new(false);
        let (root_, path_) = (root.clone(), path.to_owned());
        let log = root.join(".git/check-passes.jsonl");
        let _seam = Seam::set(move || {
            if !once.replace(true) {
                counted.set(false);
                moved(&root_, &path_);
                counted.set(true);
                let pass = serde_json::json!({"date": "2026-12-24", "check": "spec-fidelity", "agent": "t01", "segment": 0,
                    "subject": "MODE 4: PLAN REVIEW of one task's section - feature 9001-x, task T01 (one)",
                    "wall": "5 s", "tokens": "1k in (0k cached) / 0.5k out"});
                std::fs::write(&log, format!("{pass}\n")).unwrap();
            }
        });
        let said = handed(&t01, &clear);
        landed(&said);
        has(&said.stdout, "1 time(s) after a lost swap");
        let count = [ran[0].get(), ran[1].get()];
        assert_eq!(count, [hooks, 2 - hooks], "{path}");
        let names = git(&root, &["show", "--name-only", "--format=", STAGING]);
        assert!(!names.contains("review-ledger"), "{names}");
        let text = git(&root, &["show", &format!("{STAGING}:rust/a.rs")]);
        assert!(text.starts_with("fn b() {}\n"), "{text}");
    }
}
