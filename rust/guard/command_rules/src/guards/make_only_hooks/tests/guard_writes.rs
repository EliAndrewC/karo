// Which shell writes are writes of a guard file: a script file's, one in scratch, one quoted in a program, and what is left alone.

use super::super::{hit, names_guard, GUARD_FILE, GUARD_NAMES, SOURCE_NAMES};
use super::*;

mod programs;
mod reach;

#[test]
fn text_being_stored_names_a_guard_without_writing_one() {
    assert_eq!(
        v("cat >> /tmp/p.py <<'EOF'\n(root / 'scripts' / 'x-hooks.sh').write_text('y')\nEOF"),
        "ok"
    );
    assert_eq!(v("tee /tmp/p.py <<'EOF'\nopen('Makefile', 'w')\nEOF"), "ok");
    assert_eq!(
        v("cat > /tmp/p <<\"EOF\"\nopen('Makefile', 'w')\nEOF"),
        "ok"
    );
    assert_eq!(v("cat > /tmp/p <<\\EOF\nopen('Makefile', 'w')\nEOF"), "ok");
    assert_eq!(
        v("cat > /tmp/p <<EOF\nopen('Makefile', 'w')\nEOF"),
        "guard-write"
    );
    assert_eq!(
        v("python3 - <<'EOF'\n(root / 'x-hooks.sh').write_text('y')\nEOF"),
        "guard-write"
    );
    assert_eq!(v("cat >> Makefile <<'EOF'\nx\nEOF"), "guard-write");
    assert_eq!(
        v("cat <<'EOF' | python3\nopen('Makefile', 'w')\nEOF"),
        "guard-write"
    );
    assert_eq!(
        v("cat > /tmp/x.py <<'EOF'\nopen('Makefile', 'w')\nEOF\npython3 /tmp/x.py"),
        "guard-write"
    );
    assert_eq!(v("cat <<'EOF'\nopen('Makefile', 'w')\nEOF"), "ok");
    assert_eq!(
        v("S=/tmp/a; cat >> $S/p.py <<'EOF'\n('x-hooks.sh').write_text('y')\nEOF"),
        "ok"
    );
    assert_eq!(
        v("cat > /tmp/x.py <<'EOF' && python3 /tmp/x.py\nopen('Makefile', 'w')\nEOF"),
        "guard-write"
    );
    assert_eq!(
        v("cat > /tmp/g_1.py <<'EOF'\nopen('Makefile', 'w')\nEOF\npython3 /tmp/g_*.py"),
        "guard-write"
    );
}

#[test]
fn the_storing_target_is_a_plain_word_and_the_terminator_is_as_bash_reads_it() {
    let body = "open('Makefile', 'w')";
    assert_eq!(
        v(&format!("cat > >(bash) <<'EOF'\n{body}\nEOF")),
        "guard-write"
    );
    assert_eq!(
        v(&format!("tee >(bash) >/dev/null <<'EOF'\n{body}\nEOF")),
        "guard-write"
    );
    assert_eq!(
        v(&format!("cat > $(mktemp) <<'EOF'\n{body}\nEOF")),
        "guard-write"
    );
    assert_eq!(
        v(&format!("S=$(pwn); cat > $S/x <<'EOF'\n{body}\nEOF")),
        "guard-write"
    );
    assert_eq!(v(&format!("tee -a /tmp/a $S/b <<'EOF'\n{body}\nEOF")), "ok");
    for (opener, end) in [
        ("'END-MSG'", "END-MSG"),
        ("\"END MSG\"", "END MSG"),
        ("\\EOF.1", "EOF.1"),
    ] {
        let stored = format!("cat > /tmp/x <<{opener}\n{body}\n{end}");
        assert_eq!(v(&stored), "ok", "{stored}");
        let run_on = format!("cat > /tmp/x <<{opener}\na\n{end}\n{body}\n{end}");
        assert_eq!(v(&run_on), "guard-write", "{run_on}");
    }
    // bash takes a backslash out of this delimiter, so the text may end sooner than its spelling says
    assert_eq!(
        v(&format!("cat > /tmp/x <<\"E\\\\F\"\n{body}\nE\\\\F")),
        "guard-write"
    );
    assert_eq!(
        v(&format!("PATH=/x; cat > /tmp/f <<'EOF'\n{body}\nEOF")),
        "guard-write"
    );
    assert_eq!(
        v(&format!("LD_PRELOAD=/x; cat > /tmp/f <<'EOF'\n{body}\nEOF")),
        "guard-write"
    );
    assert_eq!(
        v(&format!(
            "work_dir=/x; S=/y; cat > $S/f <<'EOF'\n{body}\nEOF"
        )),
        "ok"
    );
    assert_eq!(v(&format!("cat <<'EOF' > ${{S}}/x\n{body}\nEOF\n")), "ok");
    assert_eq!(v(&format!("cat > /tmp/x <<-'EOF'\n{body}\n\tEOF")), "ok");
    assert_eq!(
        v(&format!("cat > /tmp/x <<'EOF'\n{body}\n\tEOF")),
        "guard-write"
    );
    assert_eq!(
        v(&format!("cat > /tmp/x <<'EOF'\na\nEOF\n{body}\nEOF")),
        "guard-write"
    );
    assert_eq!(
        v(&format!("cat > /tmp/x <<-'EOF'\na\n\tEOF\n{body}\nEOF")),
        "guard-write"
    );
}

// A guard file read, named in stored text, or a file that is not a guard written, is left alone. `review-gate.sh` and its suite are
// among the last: neither is on the guard list (`guard_file_hooks::held`).
#[test]
fn a_guard_file_read_or_mentioned_and_a_non_guard_written_are_left_alone() {
    // Asserts GUARD_EDIT_STATES_REASON.shell_route.
    for cmd in [
        "cp Makefile /tmp/x",
        "cp scripts/hooks/a-hooks.sh /tmp/x",
        "grep -n x Makefile > /tmp/out",
        "sed -n 1,5p Makefile",
        "cat .claude/settings.json | head",
        "diff .settings/switches.toml /tmp/x > /tmp/d",
        "cat > /tmp/notes <<'EOF'\nMakefile .settings/switches.toml\nEOF",
        "sed -i s/a/b/ tests/hooks/test-a-hooks.sh",
        "python3 - <<'EOF'\nprint(open('Makefile').read())\nEOF",
        "cd .settings && cat switches.toml > /tmp/x",
        "chmod +x scripts/hooks/a-hooks.sh",
        "echo 'sed -i s/a/b/ Makefile'",
        "make guard-edit FILE=Makefile WHY=\"a reason here\"",
        "python3 - <<'EOF'\np='rust/guard/src/guards/make_only_hooks/tests.rs'; s=open(p).read()\nopen(p,'w').write(s)\nEOF",
        "python3 -c \"open('rust/guard/src/shared/tests/tree.rs','w').write('x')\"",
        "python3 -c \"open('rust/guard/src/guards/tests.rs','w').write('x')\"",
        "cd /x && python3 - <<'EOF'\np='scripts/gates/review-gate.sh'; s=open(p).read()\nopen(p,'w').write(s)\nEOF",
        "cd /x && python3 - <<'EOF'\np='tests/hooks/test-review-gate.sh'; s=open(p).read()\nopen(p,'w').write(s)\nEOF",
        "cat > scripts/gates/review-gate.sh <<'EOF'\nx\nEOF",
        "cd .claude && cat > settings.local.json <<'EOF'\nx\nEOF",
        "cd tests/hooks && cat > test-a-hooks.sh <<'EOF'\nx\nEOF",
        // the dispatcher's suite is no dispatcher, nor is a hooks suite's scratch directory the launcher
        "python3 - <<'EOF'\np='tests/hooks/test-karo-guard.sh'; s=open(p).read()\nopen(p,'w').write(s)\nEOF",
        "sed -i s/a/b/ tests/hooks/test-karo-guard.sh",
        "echo x > /tmp/karo-hooks-suite-pair-hooks.sh-1/x",
    ] {
        assert_eq!(v(cmd), "ok", "{cmd}");
    }
}

#[test]
fn the_guards_own_sources_are_guard_writes_from_the_shell_but_their_tests_are_not() {
    // Asserts GUARD_EDIT_STATES_REASON.shell_route.
    // the walk judges by `guard_file_hooks::held`
    for cmd in [
        "sed -i s/a/b/ rust/guard/src/guards/make_only_hooks.rs",
        "cat > scripts/hooks/karo-guard.sh <<'EOF'\nx\nEOF",
        "cat > scripts/hooks/karo-hook <<'EOF'\nx\nEOF",
        "cat > scripts/hooks/karo-kept.sh <<'EOF'\nx\nEOF",
        "python3 - <<'EOF'\np='scripts/hooks/karo-hook'; s=open(p).read()\nopen(p,'w').write(s)\nEOF",
        "cd rust/guard && cat >> Cargo.toml <<'EOF'\nx\nEOF",
        "cd rust/guard/src/shared && tee tree.rs",
        "cd rust/guard/shared/src && tee tree.rs",
        "sed -i s/a/b/ rust/guard/shared/text/src/env.rs",
        "cd rust/guard/shared && cat >> Cargo.toml <<'EOF'\nx\nEOF",
        // a piece of the split shared crate
        "cd rust/guard/shared/queue/src && tee handout.rs",
        "cd rust/guard/shared/queue && cat >> Cargo.toml <<'EOF'\nx\nEOF",
        "sed -i s/a/b/ rust/guard/shared/hooks/src/guards/house_style_words.tsv",
        // a family of the split guard crate
        "cd rust/guard/session/src/guards && tee wake_calls_hooks.rs",
        "cd rust/guard/tree_rules && cat >> Cargo.toml <<'EOF'\nx\nEOF",
        "sed -i s/a/b/ rust/guard/run_state/src/guards/pair_hooks.rs",
        // four more families
        "cd rust/guard/command_rules/src/guards && tee no_poll_hooks.rs",
        "cd rust/guard/upkeep && cat >> Cargo.toml <<'EOF'\nx\nEOF",
        "cd rust/guard/builders/src/guards && tee pool_idle_hooks.rs",
        "cd rust/guard/questions && cat >> Cargo.toml <<'EOF'\nx\nEOF",
    ] {
        assert_eq!(v(cmd), "guard-write", "{cmd}");
    }
    for cmd in [
        "cat >> rust/guard/src/guards/make_only_hooks/tests.rs <<'EOF'\nx\nEOF",
        "cd rust/guard/src/shared/tests && tee tree.rs",
        "cd rust/guard/shared/lane/src/context && tee tests.rs",
        "cd rust/guard/questions/src/guards/wake_calls_hooks && tee tests.rs",
        "grep -n held rust/guard/src/guards/guard_file_hooks.rs",
    ] {
        assert_eq!(v(cmd), "ok", "{cmd}");
    }
}

// The guard files of the tree, as `guard_files::named` has them, tracked or not yet. They are looked for where guard files stand alone, which
// `karo_paths`' own tests hold to what it names: the other 20,000 files of the tree are none, and git reads every directory for the
// untracked ones, seconds of waiting on a busy disk.
fn held_files() -> Vec<String> {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../..");
    let mut git = std::process::Command::new("git");
    git.args(["-C", root, "ls-files", "--cached", "--others"]);
    git.args(["--exclude-standard", "--"]);
    let listed = git
        .args(karo_paths::guard_files::places())
        .output()
        .unwrap();
    let files = String::from_utf8_lossy(&listed.stdout);
    let held = files
        .lines()
        .filter(|p| karo_paths::guard_files::named(&format!("/{p}")));
    held.map(str::to_owned).collect()
}

// Catches a guard file that `guard_files::named` holds and `GUARD_FILE`, or `GUARD_NAMES` and `SOURCE_NAMES`, leave out, as `karo-kept.sh`
// was: every file of the tree that the list holds is asked of the pattern and of the names, so none of the lists can part from it.
// Asserts GUARD_EDIT_STATES_REASON.shell_route.
#[test]
fn every_guard_file_of_the_tree_is_in_the_pattern_and_in_the_names() {
    let held = held_files();
    for path in [
        "Makefile",
        ".claude/settings.json",
        "scripts/hooks/karo-guard.sh",
        "scripts/hooks/karo-kept.sh",
        "scripts/hooks/karo-hook",
        ".settings/project/guards.toml",
    ] {
        assert!(held.iter().any(|h| h == path), "{path}");
    }
    let whole = re(&format!("{}$", *GUARD_FILE));
    let moved = |path: &str| {
        let (dir, base) = path.rsplit_once('/').unwrap_or((".", path));
        format!("cd {dir} && cat > {base}")
    };
    let unlisted: Vec<&String> = held
        .iter()
        .filter(|p| !hit(&whole, p) || !names_guard(&moved(p)))
        .collect();
    assert!(unlisted.is_empty(), "{unlisted:#?}");
}

// These writes the walk does not place, so the pattern alone judges them, and the last form names the file by its own name after a `cd`. The
// first file that holds each set of the names is written by every form (538 T19: 700 files by four forms took 10 s).
// Asserts GUARD_EDIT_STATES_REASON.shell_route.
#[test]
fn a_write_the_walk_cannot_place_is_a_guard_write_for_every_kind_of_guard_file() {
    let held = held_files();
    let mut kinds = std::collections::BTreeMap::new();
    for path in &held {
        let all = GUARD_NAMES.iter().chain(SOURCE_NAMES);
        let holds: Vec<&&str> = all.filter(|n| path.contains(**n)).collect();
        kinds.entry(holds).or_insert(path);
    }
    assert!(kinds.len() >= 12, "{kinds:#?}");
    let mut passed = Vec::new();
    for path in kinds.into_values() {
        let (dir, base) = path.rsplit_once('/').unwrap_or((".", path));
        for cmd in [
            format!("find . -name x -exec sed -i s/a/b/ {path} \\;"),
            format!("D=$(git rev-parse --show-toplevel); sed -i s/a/b/ $D/{path}"),
            format!("uv run python - <<'EOF'\nopen('{path}','w').write('x')\nEOF"),
            format!("cd {dir} && cat > {base} <<'EOF'\nx\nEOF"),
        ] {
            if v(&cmd) != "guard-write" {
                passed.push(cmd);
            }
        }
    }
    assert!(passed.is_empty(), "{passed:#?}");
    // a suite whose name ends as a dispatcher's does is none
    let suite = "find . -name x -exec sed -i s/a/b/ tests/hooks/test-karo-kept.sh \\;";
    assert_eq!(v(suite), "ok", "{suite}");
}

// A Python program run from a script file is read as one run from stdin is - the command's own heredoc that writes its path, else the
// file as it stands at the call - so a script that writes a guard file is a guard write, and one that only reads a guard file, or whose
// path is computed or absent, is left alone.
#[test]
fn a_script_file_that_writes_a_guard_file_is_a_guard_write() {
    // Asserts GUARD_EDIT_STATES_REASON.shell_route.
    let d = karo_os::tempdir::TempDir::new("make-only-t02");
    let s = d.display().to_string();
    let edit = "p='scripts/hooks/karo-hook'; s=open(p).read()\nopen(p,'w').write(s)";
    std::fs::write(d.join("edit.py"), edit).unwrap();
    std::fs::write(
        d.join("read.py"),
        "print(open('scripts/hooks/karo-hook').read())",
    )
    .unwrap();
    let join = "import pathlib\nroot = pathlib.Path('.')\nhook = (root / 'scripts' / 'house-style-hooks.sh').read_text()\nif \"gm-request.md\" in hook: pass\nopen('/tmp/t45-o', 'w').write(hook)";
    std::fs::write(d.join("join.py"), join).unwrap();
    let argv = "import subprocess\nold = ['scripts/hooks/karo-guard.sh', '--only', 'x']\nsubprocess.run(old, input='{}')";
    for cmd in [
        format!("python3 {s}/edit.py"),
        format!("cat > {s}/fresh.py <<'EOF'\n{edit}\nEOF\npython3 {s}/fresh.py"),
    ] {
        assert_eq!(v(&cmd), "guard-write", "{cmd}");
    }
    for cmd in [
        format!("python3 {s}/read.py"),
        format!("cat > {s}/fresh2.py <<'EOF'\nprint(open('Makefile').read())\nEOF\npython3 {s}/fresh2.py"),
        "python3 $S/walk.py".to_owned(),
        format!("python3 {s}/absent.py"),
        // a guard file read through a join, and an argument list run, from a script file
        format!("python3 {s}/join.py"),
        format!("cat > {s}/join2.py <<'EOF'\n{join}\nEOF\npython3 {s}/join2.py"),
        format!("cat > {s}/argv.py <<'EOF'\n{argv}\nEOF\npython3 {s}/argv.py"),
    ] {
        assert_eq!(v(&cmd), "ok", "{cmd}");
    }
}

// What the interpreter readers must leave alone: a tee or a copy outside the guard files, a Python program that reads a guard file
// (where the shell stands in a guard directory too), one that reads a guard file and writes elsewhere, a shell or Perl body that only
// reads, a loop writing scratch.
#[test]
fn reads_and_writes_elsewhere_through_an_interpreter_are_left_alone() {
    for cmd in [
        "echo x | tee /tmp/t33/out.txt",
        "cp rust/guard/src/guards/make_only_hooks.rs /tmp/x",
        "cd rust/guard/src/guards && python3 -c \"print(open('make_only_hooks.rs').read()[:5])\"",
        "cd rust/guard/src/guards && python3 - <<'EOF'\nprint(open('make_only_hooks.rs').read())\nEOF",
        "python3 - <<'EOF'\nimport json\nd = json.load(open('.claude/settings.json'))\nprint(d)\nEOF",
        "python3 - <<'EOF'\ns = open('rust/guard/src/guards/make_only_hooks.rs').read()\nopen('/tmp/x', 'w').write(s)\nEOF",
        "python3 - <<'EOF'\nfrom pathlib import Path\nt = Path('Makefile').read_text()\nPath('/tmp/targets').write_text(t)\nEOF",
        "bash -c 'grep -n x Makefile'",
        "bash <<'EOF'\ncat Makefile > /tmp/x\nEOF",
        "for f in a b; do echo $f > /tmp/$f; done",
        "for f in Makefile .settings/switches.toml; do wc -l $f; done",
        "perl -ne 'print' Makefile",
        "sh -c 'echo hi'",
        // a hook run by subprocess, and a hook payload that names a file
        "python3 - <<'EOF'\nimport subprocess\nsubprocess.run(['scripts/hooks/a-hooks.sh', 'pretool'], input='{}', text=True)\nEOF",
        "cd /tmp && python3 -c \"import json; print(json.dumps({'file_path': '/x/scripts/hooks/gate-hooks.sh'}))\"",
    ] {
        assert_eq!(v(cmd), "ok", "{cmd}");
    }
}

// A guard file's name written in scratch is no guard write: a literal `/tmp` place, a `$(mktemp -d)` one, a copy of
// `rust/gate/crates/trials/work-budget.json` into a `$(mktemp -d ...)` preview, a scratch copy of a guard source, quoted or not, and a Python
// program's write standing in scratch. The same write is still judged by its name in a project tree, under a prefix nothing places
// (`$CLAUDE_PROJECT_DIR`, read as unassigned), and beside a write the walk cannot place or cannot see (a `find -exec`'s).
#[test]
fn a_guard_files_name_written_in_scratch_is_no_guard_write() {
    // Asserts GUARD_EDIT_STATES_REASON.scratch_free.
    for cmd in [
        "printf x > /tmp/q/Makefile",
        "T=$(mktemp -d); git init -q $T; printf 'all:\\n' > $T/Makefile",
        "S=$(mktemp -d /tmp/t226/preview.XXXX); mkdir -p $S/dev; cp rust/gate/crates/trials/work-budget.json $S/rust/gate/crates/trials/work-budget.json",
        "cd /tmp/q && sed -i s/a/b/ Makefile",
        "cp /tmp/x /tmp/t42/src/rust/guard/src/guards/a.rs",
        "printf 'all:\\n' > /tmp/q/Makefile",
        "sed -i 's/a/b/' /tmp/q/Makefile",
        "echo \"x\" > /tmp/q/Makefile 2>&1",
        "if true; then printf 'x' > /tmp/q/Makefile 2>/dev/null; fi",
        "echo x &>/tmp/q/Makefile",
        "cd /tmp/q && sed -i '491s|a = 0;|b|' rust/guard/src/guards/a_hooks.rs && sed -n 489,493p rust/guard/src/guards/a_hooks.rs",
        "cd /tmp/q && python3 -c \"import json;d=json.load(open('.settings/switches.toml'));json.dump(d,open('.settings/switches.toml','w'))\"",
    ] {
        let got = v(cmd);
        assert_eq!(got, "ok", "{cmd}");
    }
    for cmd in [
        "printf x > /karo/.clones/s/Makefile",
        "echo x > $CLAUDE_PROJECT_DIR/Makefile",
        "F=$(ls); sed -i s/a/b/ $F/Makefile",
        "printf x > /tmp/q/Makefile; F=$(ls); sed -i s/a/b/ $F/Makefile",
        "cp Makefile /tmp/q/Makefile; ls | xargs sed -i s/a/b/ Makefile",
        "cp Makefile /tmp/q/Makefile; ls | xargs sed -i 's/a/b/' Makefile",
        "sed -i 's/a/b/' /tmp/q/Makefile; F=$(ls); sed -i 's/a/b/' $F/Makefile",
        "sed -i s/a/b/ /tmp/q/Makefile; cd $X && sed -i s/a/b/ Makefile",
        "cd /tmp/q && python3 -c \"open('Makefile','w')\"; ls | xargs python3 -c \"open('Makefile','w')\"",
        "python3 -c \"open('Makefile','w').write('x')\"",
        "cd /tmp/q && python3 -c \"import os; os.chdir('/karo/.clones/s'); open('Makefile','w')\"",
        "cd /tmp/q && python3 - <<'EOF'\nimport os; os.chdir('/karo/.clones/s'); open('Makefile','w')\nEOF",
        "cd /tmp/q && CDPATH=/karo/.clones cd s && printf x > Makefile",
        "cd /tmp/q && CDPATH=/karo/.clones cd s && cp /tmp/x Makefile",
        "cd /tmp/q && CDPATH=/karo/.clones cd s && python3 -c \"open('Makefile','w')\"",
    ] {
        let got = v(cmd);
        assert_eq!(got, "guard-write", "{cmd}");
    }
}

// A builder's shell write of a guard's source in its own tree passes, and one that also writes a file that acts there at once, or another
// tree's guard, does not.
#[test]
fn a_builders_write_of_a_guards_source_in_its_tree_passes() {
    // Asserts GUARD_EDIT_STATES_REASON.builders_source_at_hand_in.
    let b = "cd /karo/.worktrees/b6;";
    let py = "python3 - <<'E'\ndef sub(p,a,b):\n    s=open(p).read(); open(p,'w').write(s.replace(a,b))\nsub('rust/guard/src/lib.rs','a','b')";
    for (cmd, want) in [
        (format!("{b} sed -i s/a/b/ rust/guard/src/lib.rs"), "ok"),
        (format!("{b} {py}\nE"), "ok"),
        (
            format!("{b} {py}\nsub('Makefile','a','b')\nsub('scripts/make/a.mk','a','b')\nE"),
            "ok",
        ),
        (
            format!("{b} {py}\nsub('.claude/settings.json','a','b')\nE"),
            "guard-write",
        ),
        (
            format!("cd /w/.worktrees/coordinator; {py}\nsub('Makefile','a','b')\nE"),
            "guard-write",
        ),
        (
            format!("{b} sed -i s/a/b/ rust/guard/src/lib.rs scripts/hooks/karo-hook"),
            "guard-write",
        ),
        (
            format!("cd /karo/.worktrees/coordinator; {py}\nE"),
            "guard-write",
        ),
        (
            format!("{b} sed -i s/a/b/ ../coordinator/rust/guard/src/lib.rs"),
            "guard-write",
        ),
    ] {
        let got = v(&cmd);
        assert_eq!(got, want, "{cmd}");
    }
}

// Catches a `sed -i` of an ordinary file refused for the guard file that the next line only reads, and one that a `\` carries onto the
// next line, where the guard file stands, let through.
#[test]
fn a_sed_is_read_to_the_end_of_its_own_command() {
    // Asserts GUARD_EDIT_STATES_REASON.shell_route.
    let c = "cd /w;";
    for (cmd, want) in [
        (
            "sed -i 's/a/b/' notes.md\ngrep -n x scripts/make/a.mk",
            "ok",
        ),
        (
            "sed -i 's/a/b/' notes.md\nsed -i 's/a/b/' scripts/make/a.mk",
            "guard-write",
        ),
        (
            "sed -i 's/a/b/' notes.md \\\n  scripts/make/a.mk",
            "guard-write",
        ),
        (
            "find . -name x -exec sed -i s/a/b/ \\\n Makefile \\;",
            "guard-write",
        ),
    ] {
        assert_eq!(v(&format!("{c} {cmd}")), want, "{cmd}");
    }
}

// A write into a scratch git worktree of a project repository is a guard write, since its commits reach that repository: the worktree
// on disk, its `.git` pointer read, and one the command itself makes, which no pointer shows yet, so a command naming a `worktree add`
// is judged by the file's name alone. Scratch beside it stays scratch.
#[test]
fn a_write_into_a_project_repositorys_worktree_in_scratch_is_a_guard_write() {
    // Asserts GUARD_EDIT_STATES_REASON.scratch_free.
    let d = world("worktree");
    let place = karo_os::tempdir::TempDir::new("guard-makeonly-worktree-place");
    let s = place.canonicalize().unwrap();
    karo_text::env::set("TMPDIR", std::env::temp_dir());
    std::fs::create_dir_all(d.join(".git/worktrees/w")).unwrap();
    std::fs::write(d.join(".git/worktrees/w/commondir"), "../..").unwrap();
    std::fs::create_dir_all(s.join("wt")).unwrap();
    std::fs::write(
        s.join("wt/.git"),
        format!("gitdir: {}/.git/worktrees/w\n", d.display()),
    )
    .unwrap();
    let w = s.join("wt").display().to_string();
    for cmd in [
        format!("printf x > {w}/Makefile"),
        format!("cp /tmp/x {w}/rust/guard/src/guards/a.rs"),
        format!("cd {w} && sed -i s/a/b/ Makefile"),
        format!("cd {w} && python3 -c \"open('Makefile','w')\""),
        "git -C /karo/.clones/s worktree add --detach /tmp/q HEAD && printf x > /tmp/q/Makefile"
            .to_owned(),
    ] {
        let got = v(&cmd);
        assert_eq!(got, "guard-write", "{cmd}");
    }
    let beside = v(&format!("printf x > {}/Makefile", s.display()));
    assert_eq!(beside, "ok");
}

// A walked write named like a guard file that is none (a `GUARD_NAMES` suffix, not `named`) clears only the text pattern's hit on its
// own statement, never one beside it that the walk cannot see or place. Were the whole command cleared,
// `echo x > /tmp/q/rolls.py; find . -name Makefile -exec sed -i s/a/b/ Makefile \;` would pass.
#[test]
fn a_name_like_a_guard_files_clears_only_its_own_write() {
    let missed: Vec<(&str, &str)> = [
        "cp a /tmp/q/settings.json; ls | xargs sed -i s/a/b/ .claude/settings.json",
        "cp a web/settings.json; ls | xargs sed -i s/a/b/ .claude/settings.json",
        "printf x > web/settings.json; F=$(ls); sed -i s/a/b/ $F/.claude/settings.json",
        "echo x > /tmp/q/rolls.py; find . -name Makefile -exec sed -i s/a/b/ Makefile \\;",
        "cd /tmp/q && CDPATH=/karo/.clones cd s && cp a web/settings.json; ls | xargs sed -i s/a/b/ .claude/settings.json",
    ]
    .map(|cmd| (cmd, "guard-write"))
    .into_iter()
    .chain(
        [
        "printf x > web/settings.json",
        "sed -i s/a/b/ web/settings.json",
        "echo x | tee web/settings.json",
        "cp a /tmp/q/settings.json; sed -i s/a/b/ web/settings.json",
        "echo x > /tmp/q/rolls.py && sed -i s/a/b/ /tmp/q/settings.json",
        ]
        .map(|cmd| (cmd, "ok")),
    )
    .filter(|(cmd, want)| v(cmd) != *want)
    .collect();
    assert_eq!(missed, Vec::<(&str, &str)>::new());
}

// A scratch write of a guard file's name is no guard write however long its statement: the hit pairs with the segment whole, so its last
// word, the path, is not lost to the walk's 120-character cut, which a long `TMPDIR` alone can reach. A long statement into a project
// tree stays a guard write.
#[test]
fn a_scratch_write_past_the_segments_cut_is_no_guard_write() {
    let deep = format!("/tmp/{}", "d".repeat(130));
    for cmd in [
        format!("printf x > {deep}/Makefile"),
        format!("sed -i s/a/b/ {deep}/Makefile"),
        format!("cp /tmp/x {deep}/rust/guard/src/guards/a.rs"),
    ] {
        assert!(cmd.chars().count() > 120);
        let got = v(&cmd);
        assert_eq!(got, "ok", "{cmd}");
    }
    let tree = v(&format!(
        "printf x > /karo/.clones/s/{}/../Makefile",
        "d".repeat(130)
    ));
    assert_eq!(tree, "guard-write");
}

// Ordinary work, a name only mentioned and a suite written are left alone, and the roll roster is held on the shell route (535 T11,
// from the guard's suite).
#[test]
fn mentions_and_suites_pass_and_the_roster_is_held() {
    // Asserts EVERYTHING_RUNS_THROUGH_MAKE.mention_passes.
    // Asserts GUARD_EDIT_STATES_REASON.shell_route.
    for cmd in [
        "make rust-test",
        "make done",
        "make done FULL=1",
        "make maps",
        "python3 -m ruff check . && pyrefly check",
        "git -C /gm-assistant/.worktrees/x status --porcelain",
        "./scripts/sync-with-main.sh done",
        "grep -n 'def stage_ways' map-data/hamletgen/ways.py",
        "tests/hooks/test-make-only-hooks.sh",
        "python3 -c 'print(1)'",
        "git commit -m 'cargo test now goes through make'",
        "make quote-verbatim Q=\"0018 0027\"",
        "make record-owed Q=0018 IN=ways",
        "make quote-verbatim Q=0018 && make quote-verbatim Q=0027",
        "git log --grep 'make x Q=1 Q=2'",
        "printf '5 mirror cd+write -> scripts/hooks/main-tree-hooks.sh (new)\\n'",
        "git commit -m 'edit scripts/hooks/gate-hooks.sh later'",
        "cat <<'EOF2' > /tmp/notes\nsee scripts/hooks/gate-hooks.sh\nEOF2",
        "python3 - <<PY\nimport pathlib; pathlib.Path('notes.md').write_text(x)\nPY",
        "python3 - <<PY\nimport pathlib; pathlib.Path('tests/hooks/test-pair-hooks.sh').write_text(x)\nPY",
        "cat >> tests/test_rolls.py <<EOF2\nx = 1\nEOF2",
        "grep -n Roll tests/rolls.py",
    ] {
        assert_eq!(v(cmd), "ok", "{cmd}");
    }
    for cmd in [
        "cat >> tests/rolls.py <<EOF2\nRoll(SPEC, 'x', 'y')\nEOF2",
        "python3 - <<PY\nimport pathlib; pathlib.Path('tests/rolls.py').write_text(x)\nPY",
    ] {
        assert_eq!(v(cmd), "guard-write", "{cmd}");
    }
    for cmd in [
        "make --file /tmp/evil.mk probe",
        "make --makefile=/tmp/evil.mk probe",
        "make probe -f /tmp/evil.mk",
    ] {
        assert_eq!(v(cmd), "foreign-makefile", "{cmd}");
    }
}
