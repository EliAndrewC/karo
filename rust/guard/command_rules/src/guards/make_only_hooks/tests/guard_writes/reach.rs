// The writes of `guard_writes` that reach a guard file through a directory, and the text that only stores one.

use super::*;

// A repository with two make pieces, a guard's source, a folder of no guard file and one git ignores, and beside it in scratch a copy of
// each kind to put in.
pub(super) fn guarded(tag: &str) -> karo_os::tempdir::Held<PathBuf> {
    let d = world(tag);
    for rel in [
        "rust/guard/shared/a/src/lib.rs",
        "docs/a.md",
        "out/scripts/make/y.mk",
        "in/make/new.mk",
        "in/plain/a.md",
        "wt/.git/none",
        "wt/Makefile",
    ] {
        std::fs::create_dir_all(d.join(rel).parent().unwrap()).unwrap();
        std::fs::write(d.join(rel), "x").unwrap();
    }
    std::fs::write(d.join(".gitignore"), "out\nin\nwt\n").unwrap();
    let at = d.to_string_lossy().into_owned();
    for args in [
        &["init", "-q"][..],
        &["add", "Makefile", "scripts", "docs"],
        &["commit", "-qm", "one"],
    ] {
        karo_os::testkit::git::run(&at, args);
    }
    d
}

// Would catch: a guard file removed, moved, or put in place through a directory or a glob passed, as `rm -r scripts/make` was where
// `rm scripts/make/rust.mk` was refused (S2091); or a removal, a move or a copy that meets no guard file refused.
#[test]
fn a_guard_file_reached_through_a_directory_is_written() {
    // Asserts GUARD_EDIT_STATES_REASON.shell_route.
    // Asserts WHO_MAY_WRITE_WHERE.make_only.
    let d = guarded("by-dir");
    let judged = |cmd: &str| classify_at(cmd, d.to_str().unwrap());
    let wrong: Vec<_> = [
        ("rm -r scripts/make", true),
        ("sudo rm -rf scripts/", true),
        ("rm -rf script*", true),
        ("rm scripts/make/*", true),
        ("rm -r rust/guard/shared", true),
        ("mv rust/guard /tmp/x", true),
        ("mv scripts old", true),
        ("cd scripts && rm -r make", true),
        ("D=scripts/make; rm -r $D", true),
        ("for f in docs scripts; do rm -r $f; done", true),
        ("bash -c 'rm -r scripts/make'", true),
        ("rm -rf .", true),
        ("cp /tmp/rust.mk scripts/make/", true),
        ("cp /tmp/rust.mk scripts/make", true),
        ("cp -t scripts/make /tmp/rust.mk", true),
        ("mv /tmp/rust.mk scripts/make/", true),
        ("rsync /tmp/rust.mk scripts/make/", true),
        ("install -m 644 /tmp/Makefile .", true),
        ("cp $D/*.mk scripts/make/", true),
        ("cp in/make/* scripts/make/", true),
        ("cp -r in/make scripts/", true),
        ("cp -a in/make/. scripts/make", true),
        ("rsync -a in/make/ scripts/make", true),
        ("cp -r in/make new/scripts/make", true),
        ("find scripts -name '*.mk' -delete", true),
        ("find scripts -name '*.mk' | xargs rm", true),
        ("find scripts -name '*.md' -delete", false),
        ("find scripts -name '*.mk'", false),
        (
            "cd $(mktemp -d) && cp -r /x/scripts . && rm -r scripts",
            false,
        ),
        (
            "git worktree add /tmp/q && cp /tmp/x/Makefile /tmp/q/",
            true,
        ),
        ("rm -r scripts/make/", true),
        ("rm scripts/make", false),
        ("rm -rf docs", false),
        ("rm -rf out", false),
        ("rm -rf wt", false),
        ("rm -rf gone /tmp/karo-none", false),
        ("mv docs notes", false),
        ("cp -r scripts /tmp/x/", false),
        ("cp /tmp/rust.mk /tmp/q/scripts/make/", false),
        ("cp /tmp/a.md scripts/make/", false),
        ("cp in/make scripts/", false),
        ("cp -r in/plain scripts/", false),
        ("cp in/plain/* docs/", false),
        ("cp -r scripts/make/. docs", false),
        ("git rm -r scripts/make", true),
        ("git rm scripts/make/x.mk", true),
        ("git rm Makefile", true),
        ("git mv scripts old", true),
        ("git mv docs/a.md scripts/make/b.mk", true),
        ("git checkout HEAD~1 -- scripts", true),
        ("git restore -s HEAD~1 Makefile", true),
        ("git clean -fd rust", true),
        ("bash -c 'git rm -r scripts'", true),
        ("git checkout -- Makefile", false),
        ("git checkout --theirs -- Makefile", false),
        ("git restore --ours scripts", false),
        ("git checkout main", false),
        ("git rm -rn scripts", false),
        ("git clean -fd docs", false),
        ("git mv docs notes", false),
        ("git rm -r docs", false),
        ("echo rm -r scripts/make", false),
    ]
    .into_iter()
    .filter(|(cmd, held)| (judged(cmd) != "ok") != *held)
    .collect();
    assert!(wrong.is_empty(), "{wrong:#?}");
}

// Would catch: a make piece removed or put in through its directory passed by the comment, which passes no write of one by its name.
#[test]
fn the_comment_passes_no_make_piece_reached_through_its_directory() {
    // Asserts GUARD_EDIT_STATES_REASON.makefile_permit_only.
    let d = guarded("by-dir-comment");
    let note = " # GUARD_EDIT_OK: the pieces are laid out anew";
    for cmd in [
        "rm -r scripts/make",
        "cp /tmp/rust.mk scripts/make/",
        "bash -c 'rm -r scripts'",
    ] {
        let got = run(&format!("{cmd}{note}"), &d);
        assert!(
            refused(&got, "which no GUARD_EDIT_OK comment passes"),
            "{cmd}"
        );
    }
    assert!(run(&format!("rm -r rust/guard/shared{note}"), &d).is_empty());
}

// Would catch: a make piece that no command can remove, since the Edit tool cannot and no comment passes it; or a permit for one file that
// lets a git command take another.
#[test]
fn a_permit_for_each_file_passes_a_git_command_that_takes_it() {
    // Asserts GUARD_EDIT_STATES_REASON.makefile_permit_only.
    let d = guarded("by-git-permit");
    let judged = |cmd: &str| classify_at(cmd, d.to_str().unwrap());
    let grant = |rel: &str| {
        let file = d.join(rel).to_string_lossy().into_owned();
        let why = "the piece is not needed".to_owned();
        let said = crate::guards::guard_file_hooks::cli(&["grant".to_owned(), file, why]);
        assert_eq!(said.code, 0, "{}", said.stderr);
    };
    grant("scripts/make/x.mk");
    assert_eq!(judged("git rm scripts/make/x.mk"), "ok");
    assert_eq!(judged("git rm -r scripts/make"), "ok");
    assert_eq!(judged("git rm -r scripts Makefile"), "guard-write");
    assert_eq!(judged("rm -r scripts/make"), "guard-write");
    let commented = "git rm Makefile # GUARD_EDIT_OK: the file is laid out anew";
    let got = run(commented, &d);
    assert!(refused(&got, "which no GUARD_EDIT_OK comment passes"));
    grant("Makefile");
    assert!(run(commented, &d).is_empty());
}

// A program's reader joins each directory it binds with each name, so `docs/process` met `rust/guard/...`; no guard stands there.
// Asserts GUARD_EDIT_STATES_REASON.shell_route.
#[test]
fn a_trees_guard_name_set_under_a_directory_inside_it_is_no_guard_file() {
    let dir = guarded("glued");
    let w = dir.display().to_string();
    std::fs::create_dir_all(dir.join("rust/guard")).unwrap();
    std::fs::create_dir_all(dir.join("docs")).unwrap();
    let write = |at: &str| {
        classify_at(
            &format!("python3 - <<'E'\nopen('{at}','w').write('x')\nE"),
            &w,
        )
    };
    assert_eq!(write("docs/rust/guard/shared/os/src/cpu.rs"), "ok");
    assert_eq!(write("rust/guard/shared/os/src/cpu.rs"), "guard-write");
    assert_eq!(
        write(".worktrees/new/rust/guard/shared/os/src/cpu.rs"),
        "guard-write"
    );
}

// S2055's and S2438's: a text that is only stored runs nothing, though the command goes on; one that the command runs, or that the
// shell expands, is still read.
// Asserts GUARD_EDIT_STATES_REASON.shell_route.
#[test]
fn a_heredoc_that_is_only_stored_writes_no_guard_file() {
    let py = "p='scripts/make/builders.mk'\nopen(p,'w').write('x')";
    let stored = |file: &str, mark: &str, after: &str| {
        v(&format!("cat > {file} <<{mark}\n{py}\nE\n{after}"))
    };
    assert_eq!(stored("/tmp/q/mk.py", "'E'", "echo ok"), "ok");
    assert_eq!(
        stored(
            "/tmp/q/report.md",
            "'E'",
            "cp /tmp/q/report.md /tmp/q/kept.md"
        ),
        "ok"
    );
    assert_eq!(
        stored("/tmp/q/mk.py", "'E'", "python3 /tmp/q/mk.py"),
        "guard-write"
    );
    assert_eq!(stored("/tmp/q/mk.py", "E", "echo ok"), "guard-write");
    assert_eq!(stored("tools/mk.py", "'E'", "echo ok"), "guard-write");
}

// T33's: `> /tmp/s.$n` in a loop over suite names ends a scratch name in `karo-hook`.
// Asserts GUARD_EDIT_STATES_REASON.shell_route.
#[test]
fn a_scratch_name_ending_in_the_launchers_name_is_no_guard_file() {
    assert_eq!(
        v("for n in karo-hook one; do echo $n > /tmp/q/s.$n; done"),
        "ok"
    );
    assert_eq!(v("echo x > scripts/hooks/karo-hook"), "guard-write");
}

// S1981's: a command that says `worktree add` judges scratch by name alone, but a builder's own recipe is no scratch.
// Asserts GUARD_EDIT_STATES_REASON.shell_route.
#[test]
fn a_builders_own_recipe_passes_beside_a_worktree_add() {
    let cmd = "echo 'git worktree add'; sed -i s/a/b/ scripts/make/hooks-test.mk; git worktree add -q /tmp/q/t";
    assert_eq!(classify_at(cmd, "/w/.worktrees/b4"), "ok");
}

// S2091's: a heredoc spelled inside a `printf` string, storing prose under `/tmp`; the same string run by Python, stored as a
// script or printing something else is read.
// Asserts GUARD_EDIT_STATES_REASON.shell_route.
#[test]
fn a_heredoc_spelled_in_a_string_writes_no_guard_file() {
    let spelled = |file: &str, mark: &str, line: &str| {
        v(&format!(
            "printf 'cat > {file} <<{mark}\\nprose: `Path(\"Makefile\").write_text(y)`\\n{line}E\\n' | bash one.sh"
        ))
    };
    let quoted = "'\"'E'\"'";
    assert_eq!(spelled("/tmp/q/x.md", quoted, ""), "ok");
    assert_eq!(spelled("/tmp/q/x.py", quoted, ""), "guard-write");
    assert_eq!(spelled("docs/x.md", quoted, ""), "guard-write");
    assert_eq!(spelled("/tmp/q/x.md", "E", ""), "guard-write");
    assert_eq!(spelled("/tmp/q/x.md", quoted, "E\\n"), "guard-write");
    assert_eq!(spelled("/tmp/q/x.md", quoted, "\\x45\\n"), "guard-write");
}

// Would catch: the loops of a command read in every combination again, which held the guard past 240 s on one command (S2811), a loop
// in a stored data file read as the shell's, or a write through loops one inside another no longer seen.
#[test]
fn loops_side_by_side_are_read_apart_and_nested_ones_together() {
    // Asserts GUARD_EDIT_STATES_REASON.shell_route.
    let readings = |cmd: &str| crate::guards::make_only_hooks::interp::loop_expansions(cmd).len();
    let side = "for a in 1 2 3; do echo $a done; done\nfor b in 4 5; do echo ${b}; done";
    assert_eq!(readings(side), 5);
    assert_eq!(
        readings("for a in 1 2; do for b in 3 4 5; do echo $a$b; done; done"),
        11
    );
    assert_eq!(
        readings("for a in 1 2; do echo $a; for b in 3; do echo $b"),
        5
    );
    let stored = |file: &str| {
        format!("cat > /tmp/x/{file} <<'E'\nfor f in a b; do echo $f; done\nE\npython3 t.py")
    };
    assert_eq!(readings(&stored("t.rs")), 0);
    assert_eq!(readings(&stored("t.sh")), 2);
    assert_eq!(
        readings(&format!("{}\nbash -x /tmp/x/t.rs", stored("t.rs"))),
        2
    );
    assert_eq!(
        readings(&format!("{}\nsource /tmp/x/t.rs", stored("t.rs"))),
        2
    );
    for (cmd, want) in [
        // a loop done leaves its last word in its variable
        (
            "for d in docs scripts; do :; done; for f in make; do tee $d/$f/gate.mk; done",
            "guard-write",
        ),
        (
            "for d in scripts; do :; done; for d in notes; do :; done; for f in make; do tee /tmp/$d/$f/a; done",
            "ok",
        ),
        (
            "for d in scripts; do for f in make; do sed -i s/a/b/ $d/$f/gate.mk; done; done",
            "guard-write",
        ),
        (
            "for d in scripts; do echo done; for f in make; do tee $d/$f/gate.mk; done; done",
            "guard-write",
        ),
        (
            "for a in x y; do echo $a; done; for f in Makefile; do tee $f; done",
            "guard-write",
        ),
        (
            "for f in Makefile; do bash -c \"tee $f\"; done",
            "guard-write",
        ),
        (
            "for a in x y; do echo $a; done; for f in notes; do tee /tmp/$f; done",
            "ok",
        ),
    ] {
        assert_eq!(v(cmd), want, "{cmd}");
    }
}
