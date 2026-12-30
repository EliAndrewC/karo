// The push's judgment of the features, and the close check it reads.

use super::*;

// Asserts FEATURE_FILED_WITH_GM_APPROVAL.landed_open.
// Asserts FEATURE_FILED_WITH_GM_APPROVAL.hidden_task.
#[test]
fn a_feature_landed_open_or_with_a_hidden_task_is_refused_at_a_push() {
    let (_dir, at, tr) = based("push", &[CLOSED, OPEN]);
    assert!(run_push(&at, &tr).is_empty());
    spec(
        &at,
        "300-closed",
        "# 300\n\n**Status**: Filed - more work\n",
    );
    spec(&at, "301-open", "# 301\n\n**Status**: Filed - edited\n");
    commit(&at, "reopen");
    let got = run_push(&at, &tr);
    assert!(
        refused(&got, "open/features/300-closed/spec.md: closed before")
            && refused(&got, "Reopening a feature")
            && !refused(&got, "301-open")
    );
}

// The approval of a reopening: words the GM never wrote are refused, his own pass. It is apart from
// `a_feature_landed_open_or_with_a_hidden_task_is_refused_at_a_push` so that each test stays under the tenth of a second a unit
// test may take.
// Asserts FEATURE_FILED_WITH_GM_APPROVAL.landed_open.
#[test]
fn a_reopened_feature_needs_the_gm_s_own_words_at_a_push() {
    let (_dir, at, tr) = based("push-words", &[CLOSED, OPEN]);
    spec(
        &at,
        "300-closed",
        &format!("**Status**: Filed\n{}", line("words he never wrote")),
    );
    commit(&at, "foreign");
    assert!(refused(&run_push(&at, &tr), "reopened and left open"));
    spec(
        &at,
        "300-closed",
        &format!("**Status**: Filed\n{}", line(QUOTE)),
    );
    commit(&at, "approved");
    assert!(run_push(&at, &tr).is_empty());
}

const SUPERSEDED: (&str, &str) = ("300-closed", "**Status:** Superseded by 400\n");

// Asserts FEATURE_FILED_WITH_GM_APPROVAL.hidden_task.
#[test]
fn a_task_hidden_under_a_closed_status_and_the_gm_review_box() {
    let (_dir, at, tr) = based("hidden", &[SUPERSEDED]);
    karo_os::testkit::tasks::put(
        std::path::Path::new(&format!("{at}/specs/open/features/300-closed")),
        "- [ ] T05 hidden\n",
    );
    commit(&at, "hide");
    let got = run_push(&at, &tr);
    assert!(
        refused(&got, "an unticked task added")
            && refused(&got, "If you will do the task now, do it, tick it")
    );
    spec(
        &at,
        "300-closed",
        &format!("**Status**: Withdrawn\n{}", line("words he never wrote")),
    );
    commit(&at, "foreign");
    assert!(refused(
        &run_push(&at, &tr),
        "a task added under a closed status"
    ));
}

// The one unticked box that a closed feature may carry is its review by the GM. It is apart from
// `a_task_hidden_under_a_closed_status_and_the_gm_review_box` so that each test stays under the tenth of a second a unit test may
// take.
// Asserts FEATURE_FILED_WITH_GM_APPROVAL.hidden_task.
#[test]
fn the_gm_review_box_under_a_closed_status_passes_a_push() {
    let (_dir, at, tr) = based("box", &[SUPERSEDED]);
    std::fs::write(
        format!("{at}/specs/open/features/300-closed/tasks.md"),
        "- [ ] GM review (make gm-reviewed F=300)\n",
    )
    .unwrap();
    spec(&at, "300-closed", "**Status**: Done\n");
    commit(&at, "box");
    assert!(run_push(&at, &tr).is_empty());
}

// Catches the GM's box, given to a feature that has no task yet, read as its finished work: the first task filed after it would be refused
// as a feature reopened.
// Asserts FEATURE_FILED_WITH_GM_APPROVAL.landed_open.
#[test]
fn a_first_task_beside_the_gms_box_reopens_nothing() {
    let (_dir, at, tr) = based("alone", &[]);
    spec(&at, "308-new", "**Status**: Filed\n");
    let feature = Path::new(&at).join("specs/open/features/308-new");
    let file = |name: &str, text: &str| std::fs::write(feature.join(name), text).unwrap();
    for (mark, row) in [(" ", "{\"row\": 1}\n"), ("x", "{\"reviewed\": 1}\n")] {
        let boxed = format!("- [{mark}] GM review (make gm-reviewed F=308)\n");
        karo_os::testkit::tasks::put(&feature, &boxed);
        file("gm-review.jsonl", row);
        git(&at, &["add", "."]);
        git(&at, &["commit", "-q", "-m", "a row"]);
        git(&at, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
        assert_eq!(
            super::super::at_rev(&at, "HEAD", "308-new").unwrap().state,
            "open"
        );
        karo_os::testkit::tasks::put(&feature, format!("- [ ] T01 a\n{boxed}"));
        commit(&at, "a task");
        assert!(run_push(&at, &tr).is_empty());
    }
}

// A push is read wherever the command runs the script, and a mention of it runs nothing.
// Asserts FEATURE_FILED_WITH_GM_APPROVAL.landed_open.
#[test]
fn every_run_of_the_push_script_is_read_and_no_mention_of_it() {
    let (_dir, at, _) = based("runs", &[]);
    let read = |cmd: &str| super::super::push_repos(cmd, &at).len();
    for run in [
        "timeout 600 scripts/sync-with-main.sh push",
        "timeout -k 5 600 bash -x ./scripts/sync-with-main.sh done",
        "if true; then\n    scripts/sync-with-main.sh push 2>&1 | tee log\nfi",
        "A=1 nohup \"$PWD/scripts/sync-with-main.sh\" push &",
        "(cd specs && ../scripts/sync-with-main.sh push)",
        "bash -c 'scripts/sync-with-main.sh push'",
        "D=specs; cd $D; ../scripts/sync-with-main.sh done",
    ] {
        assert_eq!(read(run), 1, "{run}");
    }
    for mention in [
        "echo scripts/sync-with-main.sh push",
        "grep -n 'x; scripts/sync-with-main.sh push' notes",
        "# scripts/sync-with-main.sh push",
        "cat > notes <<'EOF'\nscripts/sync-with-main.sh push\nEOF",
        "scripts/sync-with-main.sh sync-in",
        "scripts/sync-with-main.sh",
        "make done",
        "cd /no/such && scripts/sync-with-main.sh push",
    ] {
        assert_eq!(read(mention), 0, "{mention}");
    }
}

// A run behind a wrapper is judged as a plain one is.
// Asserts FEATURE_FILED_WITH_GM_APPROVAL.landed_open.
#[test]
fn a_push_behind_a_wrapper_is_refused_as_a_plain_one_is() {
    let (_dir, at, tr) = based("wrapped", &[CLOSED]);
    spec(&at, "300-closed", "**Status**: Filed - more work\n");
    commit(&at, "reopen");
    let push = "set -e\n  timeout 600 scripts/sync-with-main.sh push";
    assert!(refused(
        &run(push, &at, &tr),
        "open/features/300-closed/spec.md: closed before"
    ));
}

// A work task added to a feature closed by its ticks reopens it, though a row waits for the GM's review.
// Asserts FEATURE_FILED_WITH_GM_APPROVAL.landed_open.
#[test]
fn a_task_added_beside_an_unreviewed_row_lands_the_feature_open() {
    let (_dir, at, tr) = repo("row-waits");
    spec(&at, "307-tasks", "**Status**: In progress\n");
    let feature = Path::new(&at).join("specs/open/features/307-tasks");
    let file = |name: &str, text: &str| std::fs::write(feature.join(name), text).unwrap();
    karo_os::testkit::tasks::put(&feature, "- [x] T01 a\n");
    file("gm-review.jsonl", "{\"row\": 1}\n");
    commit(&at, "base");
    git(&at, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    karo_os::testkit::tasks::put(&feature, "- [x] T01 a\n- [ ] T02 new\n");
    commit(&at, "a task");
    assert_eq!(
        super::super::at_rev(&at, "HEAD", "307-tasks")
            .unwrap()
            .state,
        "open"
    );
    assert!(refused(
        &run_push(&at, &tr),
        "open/features/307-tasks/spec.md: closed before"
    ));
}

// Asserts FEATURE_FILED_WITH_GM_APPROVAL.landed_open.
#[test]
fn a_feature_one_gm_box_from_done_stays_settled() {
    let (_dir, at, tr) = repo("pending");
    spec(&at, "305-pending", "**Status**: Filed\n");
    karo_os::testkit::tasks::put(
        std::path::Path::new(&format!("{at}/specs/open/features/305-pending")),
        "- [x] T01 a\n- [ ] GM review (make gm-reviewed F=305)\n",
    );
    std::fs::write(
        format!("{at}/specs/open/features/305-pending/gm-review.jsonl"),
        "{\"row\": 1}\n{\"reviewed\": 1}\n\n",
    )
    .unwrap();
    git(&at, &["add", "."]);
    git(&at, &["commit", "-q", "-m", "base"]);
    git(&at, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    karo_os::testkit::tasks::put(
        std::path::Path::new(&format!("{at}/specs/open/features/305-pending")),
        "- [x] T01 a\n- [ ] T02 b\n- [ ] GM review (make gm-reviewed F=305)\n",
    );
    commit(&at, "a task");
    // its one open box was the GM's, so the refusal says to take the task out again
    let got = run_push(&at, &tr);
    assert!(refused(&got, "the GM's to tick") && !refused(&got, "finish the work and close"));
    assert!(refused(
        &got,
        "open/features/305-pending/spec.md: closed before"
    ));
    assert_eq!(
        run(
            &format!("cd {at} && scripts/sync-with-main.sh push"),
            "/",
            &tr
        )
        .len(),
        1
    );
    git(&at, &["update-ref", "-d", "refs/remotes/origin/main"]);
    assert!(run_push(&at, &tr).is_empty());
    assert!(run("scripts/sync-with-main.sh done", "/no/such", &tr).is_empty());
    assert!(run("echo sync-with-main.sh", &at, &tr).is_empty());
}

// With the GM's box alone open, a feature reads pending while a row waits for him and closed once none does (none filed, or every
// row reviewed), so that his reviewing the last row reopens nothing.
// Asserts FEATURE_FILED_WITH_GM_APPROVAL.landed_open.
#[test]
fn a_feature_whose_one_open_box_is_the_gm_review_closes_as_its_rows_are_reviewed() {
    let (_dir, at, tr) = repo("gm-box");
    launcher(&at); // its close check passes
    spec(&at, "305-pending", "**Status**: Filed\n");
    karo_os::testkit::tasks::put(
        std::path::Path::new(&format!("{at}/specs/open/features/305-pending")),
        "- [x] T01 a\n- [ ] GM review (make gm-reviewed F=305) [lands-open]\n",
    );
    std::fs::write(
        format!("{at}/specs/open/features/305-pending/gm-review.jsonl"),
        "{\"row\": 1}\n",
    )
    .unwrap();
    git(&at, &["add", "."]);
    git(&at, &["commit", "-q", "-m", "base"]);
    git(&at, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    std::fs::write(
        format!("{at}/specs/open/features/305-pending/gm-review.jsonl"),
        "{\"row\": 1, \"reviewed\": 1}\n",
    )
    .unwrap();
    commit(&at, "reviewed");
    let state = |rev: &str| super::super::at_rev(&at, rev, "305-pending").unwrap().state;
    assert_eq!(
        (state("origin/main"), state("HEAD")),
        ("done - GM review pending", "closed")
    );
    assert!(run_push(&at, &tr).is_empty());
    // no gm-review.jsonl at all
    std::fs::remove_file(format!(
        "{at}/specs/open/features/305-pending/gm-review.jsonl"
    ))
    .unwrap();
    commit(&at, "no rows");
    assert_eq!(state("HEAD"), "closed");
    assert!(run_push(&at, &tr).is_empty());
}

// Asserts FEATURE_FILED_WITH_GM_APPROVAL.landed_open.
#[test]
fn a_feature_closed_by_every_task_and_one_removed() {
    let (_dir, at, tr) = repo("gone");
    spec(&at, "306-gone", "**Status**: Done\n");
    spec(&at, "307-tasks", "**Status**: In progress\n");
    karo_os::testkit::tasks::put(
        std::path::Path::new(&format!("{at}/specs/open/features/307-tasks")),
        "- [x] T01 a\n",
    );
    git(&at, &["add", "."]);
    git(&at, &["commit", "-q", "-m", "base"]);
    git(&at, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    std::fs::remove_dir_all(format!("{at}/specs/open/features/306-gone")).unwrap();
    karo_os::testkit::tasks::put(
        std::path::Path::new(&format!("{at}/specs/open/features/307-tasks")),
        "- [x] T01 a\n- [ ] T02 new\n",
    );
    commit(&at, "gone");
    assert!(refused(
        &run_push(&at, &tr),
        "open/features/307-tasks/spec.md: closed before"
    ));
}

// Asserts FEATURE_FILED_WITH_GM_APPROVAL.form_at_push.
#[test]
fn the_push_reads_the_form_of_the_approval_line() {
    assert_eq!(super::super::form_problem("no line here"), "no-line");
    assert_eq!(
        super::super::form_problem("**Approved**: the GM, 2026-10-10, \"Yes\"\n"),
        "short"
    );
    assert_eq!(
        super::super::form_problem("**Approved**: the GM, 2026-10-10, \"please file it then\"\n"),
        ""
    );
}

// Asserts FEATURE_FILED_WITH_GM_APPROVAL.landed_open.
#[test]
fn a_feature_whose_ticked_tasks_were_archived_reads_as_it_did() {
    // tasks-done.md is read beside tasks.md at the revision, so archiving closes nothing and reopens nothing
    let (_dir, at, _tr) = repo("archived");
    let d = format!("{at}/specs/open/features/376-older");
    karo_os::testkit::tasks::put(std::path::Path::new(&d), "- [x] T1 a\n- [ ] T2 b\n");
    commit(&at, "two tasks");
    let before = super::super::at_rev(&at, "HEAD", "376-older").unwrap();
    karo_os::testkit::tasks::put(std::path::Path::new(&d), "- [ ] T2 b\n");
    std::fs::write(format!("{d}/tasks-done.md"), "# h\n\n- [x] T1 a\n").unwrap();
    commit(&at, "archived");
    let after = super::super::at_rev(&at, "HEAD", "376-older").unwrap();
    assert_eq!((before.state, before.open), (after.state, after.open));
    karo_os::testkit::tasks::put(std::path::Path::new(&d), "# t\n");
    std::fs::write(format!("{d}/tasks-done.md"), "- [x] T1 a\n- [x] T2 b\n").unwrap();
    commit(&at, "all archived");
    assert_eq!(
        super::super::at_rev(&at, "HEAD", "376-older")
            .unwrap()
            .state,
        "closed"
    );
    // split into parts at the revision, it reads closed as it did in one file
    karo_records::features::archive::fold(std::path::Path::new(&d), true).unwrap();
    assert!(!std::path::Path::new(&format!("{d}/tasks-done.md")).exists());
    commit(&at, "split");
    assert_eq!(
        super::super::at_rev(&at, "HEAD", "376-older")
            .unwrap()
            .state,
        "closed"
    );
}

// A stand-in for the tree's gate launcher: its `close-check --reasons-json specs/open/features/<dir> specs` owes one entry where the feature's
// `close-owed` file is there, and nothing where it is not. The tests of `features` hand the state rule the same fixture as the
// gate's close check, so a feature reads alike whichever of the two this process asks.
fn launcher(at: &str) {
    let d = format!("{at}/scripts/gates");
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(
        format!("{d}/karo-gate.sh"),
        "[ \"$1 $2 $4\" = 'close-check --reasons-json specs' ] || exit 2\n\
         if [ -s \"$3/close-owed\" ]; then echo '[\"owed\"]'; else echo '[]'; fi\n",
    )
    .unwrap();
}

// A feature whose only open box is the GM review reads closed only when its close check passes, as `make open-features` reads it.
// One that owes the check reads open, so a task added to it reopens nothing, while one whose check passes is refused as reopened.
// Asserts FEATURE_FILED_WITH_GM_APPROVAL.landed_open.
#[test]
fn a_gm_box_feature_owing_its_close_check_reads_open_so_a_task_added_reopens_nothing() {
    let (_dir, at, tr) = repo("gm-owes");
    launcher(&at);
    for f in ["385-owes", "386-passes", "387-pending"] {
        spec(&at, f, "**Status**: In progress\n");
        karo_os::testkit::tasks::put(
            std::path::Path::new(&format!("{at}/specs/open/features/{f}")),
            "- [x] T01 a\n- [ ] GM review (make gm-reviewed F=385)\n",
        );
    }
    std::fs::write(
        format!("{at}/specs/open/features/385-owes/close-owed"),
        "385 owes one\n",
    )
    .unwrap();
    // a row waits for the GM, so 387 reads pending at the base
    std::fs::write(
        format!("{at}/specs/open/features/387-pending/gm-review.jsonl"),
        "{\"row\": 1}\n",
    )
    .unwrap();
    git(&at, &["add", "."]);
    git(&at, &["commit", "-q", "-m", "base"]);
    git(&at, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    let state = |dir: &str| super::super::at_rev(&at, "HEAD", dir).unwrap().state;
    assert_eq!((state("385-owes"), state("386-passes")), ("open", "closed"));
    for f in ["385-owes", "386-passes", "387-pending"] {
        karo_os::testkit::tasks::put(
            std::path::Path::new(&format!("{at}/specs/open/features/{f}")),
            "- [x] T01 a\n- [ ] T02 new\n- [ ] GM review (make gm-reviewed F=385)\n",
        );
    }
    commit(&at, "a task added to each");
    let got = run_push(&at, &tr);
    assert!(refused(
        &got,
        "open/features/386-passes/spec.md: closed before"
    ));
    // closed by a passing check over the GM's one box: the refusal says that the box is the GM's, and no check went unasked
    assert!(refused(
        &got,
        "open/features/386-passes/spec.md: closed before only because its one open box"
    ));
    assert!(refused(
        &got,
        "open/features/387-pending/spec.md: closed before only because its one open box"
    ));
    assert!(matches!(&got[..], [Answer::Refuse(t)] if !t.contains("385-owes")));
}

// The close check is asked by the check the process was handed, else by the tree's launcher. An empty list passes, a list with
// entries or the check's own error owes, and a launcher that fails, answers no list or outlasts its limit leaves it unasked.
// Asserts FEATURE_FILED_WITH_GM_APPROVAL.landed_open.
#[test]
fn the_close_check_is_the_handed_one_else_the_launchers_and_only_nothing_owed_passes() {
    use super::super::Close::{Owes, Passes, Unasked};
    let (_dir, at, _tr) = repo("close-ask");
    let limit = std::time::Duration::from_secs(20);
    let ask = |dir: &str, handed| super::super::owes_close(&at, dir, handed, limit);
    assert_eq!(ask("376-older", None), Unasked);
    launcher(&at);
    std::fs::write(
        format!("{at}/specs/open/features/376-older/close-owed"),
        "owed\n",
    )
    .unwrap();
    assert_eq!(ask("376-older", None), Owes);
    assert_eq!(ask("377-new", None), Passes);
    let passes: karo_records::features::CloseOwed = |_| Ok(Vec::new());
    let owes: karo_records::features::CloseOwed = |_| Ok(vec!["owed".to_owned()]);
    let raises: karo_records::features::CloseOwed = |_| Err("raised".to_owned());
    assert_eq!(ask("376-older", Some(passes)), Passes);
    assert_eq!(ask("377-new", Some(owes)), Owes);
    assert_eq!(ask("377-new", Some(raises)), Owes);
    // kept for the process: the launcher's answer for the tree and directory is asked once
    assert_eq!(super::super::close_owed(&at, "376-older"), Owes);
    std::fs::remove_file(format!("{at}/specs/open/features/376-older/close-owed")).unwrap();
    assert_eq!(super::super::close_owed(&at, "376-older"), Owes);
    // each answer the launcher can give, asked of the same feature; the launcher is a stand-in, and `tool`'s own tests hold its
    // time limit
    let script = std::path::PathBuf::from(format!("{at}/scripts/gates/karo-gate.sh"));
    let says = |code: i32, out: &'static str, err: &'static str| {
        launcher_says(&script, move |_| karo_os::tool::Said {
            code,
            out: out.to_owned(),
            err: err.to_owned(),
        });
    };
    // the check's own error, as `close-check` reports one, owes
    let raise = "Traceback (most recent call last):\n  karo-gate close-check\nboom";
    says(1, "", raise);
    assert_eq!(ask("377-new", None), Owes);
    // a launcher that fails, answers what is no list, or is stopped at its limit (-1), as one rebuilding a stale gate can be,
    // leaves the check unasked
    for (code, out, err) in [
        (101, "", "building"),
        (0, "not json", ""),
        (1, "", ""),
        (-1, "", ""),
    ] {
        says(code, out, err);
        assert_eq!(ask("377-new", None), Unasked, "{code} {out}");
    }
}

// A launcher that never answers leaves the close check unasked, and the feature reads closed: a task added to it is refused as
// reopened, the refusal saying that its one open box was the GM's. An error that the close check itself reports still owes.
// Asserts FEATURE_FILED_WITH_GM_APPROVAL.landed_open.
#[test]
fn a_close_check_the_launcher_never_answers_reads_the_feature_closed() {
    let (_dir, at, tr) = repo("close-unasked");
    let d = format!("{at}/scripts/gates");
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(format!("{d}/karo-gate.sh"), "exit 0\n").unwrap();
    spec(&at, "431-quiet", "**Status**: In progress\n");
    let feature = Path::new(&at).join("specs/open/features/431-quiet");
    karo_os::testkit::tasks::put(
        &feature,
        "- [x] T01 a\n- [ ] GM review (make gm-reviewed F=431)\n",
    );
    git(&at, &["add", "."]);
    git(&at, &["commit", "-q", "-m", "base"]);
    git(&at, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    assert_eq!(
        super::super::at_rev(&at, "HEAD", "431-quiet")
            .unwrap()
            .state,
        "closed"
    );
    karo_os::testkit::tasks::put(
        &feature,
        "- [x] T01 a\n- [ ] T02 new\n- [ ] GM review (make gm-reviewed F=431)\n",
    );
    commit(&at, "a task added");
    let got = run_push(&at, &tr);
    assert!(refused(
        &got,
        "open/features/431-quiet/spec.md: closed before"
    ));
    assert!(refused(
        &got,
        "open/features/431-quiet/spec.md: closed before only because its one open box"
    ));
    // its one open box is the GM's, so the advice is to tick or remove the task added, never to close it
    assert!(
        refused(&got, "tick or remove the task it adds")
            && !refused(&got, "finish the work and close")
    );
    assert!(!refused(&got, "Reopening a feature"));
}

// A feature moved to the other folder is no new one, is read there at a revision that holds it so, and is named where it stands
// when the push reopens it. A new feature filed there still owes its approval.
// Asserts FEATURE_FILED_WITH_GM_APPROVAL.new_features_only.
// Asserts FEATURE_FILED_WITH_GM_APPROVAL.landed_open.
#[test]
fn a_feature_that_changed_folder_is_read_where_it_stands() {
    let closed = "# 308\n\n**Status**: Done 2026-12-01\n";
    let (_dir, at, tr) = based("new-layout", &[("308-done", closed)]);
    for f in ["308-done", "377-held"] {
        moved(
            &at,
            &format!("specs/open/features/{f}"),
            &format!("specs/closed/features/{f}"),
        );
    }
    assert!(run("git commit -m x", &at, &tr).is_empty());
    commit(&at, "moved");
    let state = |rev: &str| super::super::at_rev(&at, rev, "308-done").unwrap().state;
    assert_eq!((state("origin/main"), state("HEAD")), ("closed", "closed"));
    assert!(super::super::at_rev(&at, "HEAD", "308").is_none());
    assert!(run_push(&at, &tr).is_empty());
    let new = "specs/open/features/391-held/spec.md";
    assert!(is_new(&at, new, "held"));
    let open = "# 308\n\n**Status**: Open\n";
    std::fs::write(format!("{at}/specs/closed/features/308-done/spec.md"), open).unwrap();
    commit(&at, "reopened");
    let named = "specs/closed/features/308-done/spec.md: closed before";
    assert!(refused(&run_push(&at, &tr), named));
    spec(&at, "391-held", "# no line\n");
    git(&at, &["add", "."]);
    assert!(refused(&run("git commit -m x", &at, &tr), new));
}

// An overflow line's predecessor is read where it stands, its **Successors** line there.
// Asserts FEATURE_FILED_WITH_GM_APPROVAL.overflow_line.
#[test]
fn a_moved_predecessor_names_its_successor() {
    let (_dir, at, tr) = overflowed("moved-477", 99, "# 477\n\n**Successors**: 492\n");
    git(&at, &["add", "."]);
    moved(
        &at,
        "specs/open/features/477-long",
        "specs/closed/features/477-long",
    );
    commit(&at, "moved");
    spec(&at, "492-long-3", OVERFLOW);
    git(&at, &["add", "."]);
    let got = run("git commit -m x", &at, &tr);
    assert!(got.is_empty(), "{got:?}");
}
