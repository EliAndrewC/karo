// `builder-confine-hooks` on a clone and a linked pool tree, git held in memory: a builder's write outside its tree - in the session's clone, elsewhere,
// in the git directory's other state - is refused naming its tree; its tree, the open places, its handoff and report directories pass;
// the main session, an agent with no marker and a clone with no registry pass; the escapes.

use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use super::{judge, GUARD, OPEN};
use karo_hooks::protocol::{Answer, Event};
use karo_os::session::Session;
use karo_os::tempdir::TempDir;

pub(crate) struct World {
    _dir: TempDir,
    pub(crate) base: PathBuf,
    pub(crate) clone: PathBuf,
    pub(crate) tree: PathBuf,
}

pub(crate) fn put(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

// A clone with a pool tree held by task T06 of feature 470, and the builder `a1`'s brief naming it (`extra` lines after the marker).
pub(crate) fn world(tag: &str, holder: &[&str], extra: &str) -> World {
    let trees = karo_os::testkit::held_linked_worktree;
    world_on(trees, tag, holder, extra)
}

// [`world`] on the real git, for a test whose child asks git itself.
pub(crate) fn real_world(tag: &str, holder: &[&str], extra: &str) -> World {
    world_on(karo_os::testkit::linked_worktree, tag, holder, extra)
}

fn world_on(
    trees: fn(&Path) -> (PathBuf, PathBuf),
    tag: &str,
    holder: &[&str],
    extra: &str,
) -> World {
    let dir = TempDir::new(&format!("guard-confine-{tag}"));
    let base = dir.path().canonicalize().unwrap();
    // no load but what a test writes there, whatever the machine's is
    karo_text::env::set("KARO_LOADAVG", base.join("loadavg"));
    let (clone, tree) = trees(&base);
    let pool = json!({"trees": [{"tree": tree, "feature": "470", "tasks": holder, "since": ""}]});
    put(&clone.join(".git/builder-pool.json"), &pool.to_string());
    let brief = format!(
        "BUILDER-BRIEF 470 T06 KIND=build-half JOBS=1 TREE={}\nSTOP POINT (build half)\n{extra}",
        tree.display()
    );
    let row = json!({"type": "user", "message": {"role": "user", "content": brief}});
    put(
        &base.join("s/subagents/agent-a1.jsonl"),
        &format!("{row}\n"),
    );
    World {
        _dir: dir,
        base,
        clone,
        tree,
    }
}

impl World {
    fn open(&self) -> Vec<String> {
        vec![
            format!("{}/scratch/", self.base.display()),
            format!("{}/karo-check", self.base.display()),
            "/dev/".to_owned(),
        ]
    }

    fn ask(&self, agent: &str, tool: &str, input: &Value, cwd: &Path) -> Vec<Answer> {
        karo_os::log::quiet();
        let mut payload = json!({"tool_name": tool, "tool_input": input, "cwd": cwd,
            "transcript_path": self.base.join("s.jsonl")});
        if !agent.is_empty() {
            payload["agent_id"] = json!(agent);
            payload["agent_type"] = json!("general-purpose");
        }
        let e = Event {
            name: "PreToolUse".to_owned(),
            input: payload,
        };
        judge(&e, &Session::from_input(&e.input), &self.open(), "/home/x")
    }

    fn write(&self, file: &Path) -> Vec<Answer> {
        let input = json!({"file_path": file, "content": "x\n"});
        self.ask("a1", "Write", &input, &self.clone)
    }

    fn bash(&self, cmd: &str) -> Vec<Answer> {
        self.ask("a1", "Bash", &json!({ "command": cmd }), &self.clone)
    }
}

fn refusal(a: &[Answer]) -> Option<&str> {
    a.iter().find_map(|x| match x {
        Answer::Refuse(t) => Some(t.as_str()),
        _ => None,
    })
}

#[test]
fn the_guard_takes_the_writing_tools_before_a_call() {
    assert_eq!(GUARD.name, "builder-confine-hooks");
    assert_eq!(GUARD.events, &["PreToolUse"]);
    assert_eq!(GUARD.matcher, "Bash|Edit|Write|NotebookEdit|Read|Grep");
}

// Asserts WHO_MAY_WRITE_WHERE.builder_confined.
#[test]
fn a_write_in_the_session_s_clone_is_refused_naming_the_same_path_in_its_tree() {
    let w = world("clone", &["T06"], "");
    let file = w.clone.join("rust/x.rs");
    let said = w.write(&file);
    let text = refusal(&said).expect("refused");
    assert!(text.contains(&w.tree.display().to_string()), "{text}");
    let own = w.tree.join("rust/x.rs").display().to_string();
    assert!(text.contains(&own), "{text}");
    assert!(text.contains("470 T06"), "{text}");
    // the Edit and NotebookEdit tools alike
    let e = json!({"file_path": file, "old_string": "a", "new_string": "b"});
    assert!(refusal(&w.ask("a1", "Edit", &e, &w.tree)).is_some());
    let n = json!({"notebook_path": w.clone.join("n.ipynb"), "new_source": "x"});
    assert!(refusal(&w.ask("a1", "NotebookEdit", &n, &w.tree)).is_some());
}

// Asserts WHO_MAY_WRITE_WHERE.builder_confined.
#[test]
fn a_write_elsewhere_or_in_the_git_directory_s_other_state_is_refused() {
    let w = world("elsewhere", &["T06"], "");
    assert!(refusal(&w.write(&w.base.join("other/x.txt"))).is_some());
    assert!(refusal(&w.write(&w.clone.join(".git/builder-pool.json"))).is_some());
}

// Asserts WHO_MAY_WRITE_WHERE.builder_confined.
#[test]
fn its_tree_the_open_places_and_its_handoff_and_report_pass() {
    let w = world("pass", &["T06"], "");
    for file in [
        w.tree.join("rust/x.rs"),
        w.base.join("scratch/t06-notes.txt"),
        w.base.join("karo-check/out.log"),
        w.clone.join(".git/karo-handoffs/T06-build.md"),
        w.clone.join(".git/karo-reports/470-T06.md"),
    ] {
        assert!(w.write(&file).is_empty(), "{}", file.display());
    }
}

// The guard's own list of open places, which `World::open` stands in for elsewhere. Catches a place dropped from it, or one that opens more.
// Asserts WHO_MAY_WRITE_WHERE.builder_confined.
#[test]
fn the_guard_s_own_open_places_are_the_scratch_roots_and_the_devices() {
    let w = world("open", &["T06"], "");
    let open: Vec<String> = OPEN.iter().map(|p| (*p).to_owned()).collect();
    let said = |file: &str| {
        let e = Event {
            name: "PreToolUse".to_owned(),
            input: json!({"tool_name": "Bash", "tool_input": {"command": format!("echo x > {file}")}, "cwd": w.tree,
                "transcript_path": w.base.join("s.jsonl"), "agent_id": "a1", "agent_type": "general-purpose"}),
        };
        judge(&e, &Session::from_input(&e.input), &open, "/home/x")
    };
    for file in [
        "/dev/tty",
        "/tmp/claude-1000/x/scratchpad/n.txt",
        "/tmp/karo-check/out.log",
    ] {
        assert!(said(file).is_empty(), "{file}");
    }
    for file in ["/zz/f", "/tmp/other/f"] {
        assert!(matches!(&said(file)[..], [Answer::Refuse(_)]), "{file}");
    }
}

// Asserts WHO_MAY_WRITE_WHERE.builder_confined.
#[test]
fn a_shell_write_is_judged_where_it_lands() {
    let w = world("shell", &["T06"], "");
    // the shell stands in the session's clone (a builder's cwd is reset there): a relative write lands in it
    let said = w.bash("echo x > notes.txt");
    let text = refusal(&said).expect("refused");
    assert!(text.contains(&format!("cd {}", w.tree.display())), "{text}");
    assert!(refusal(&w.bash(&format!("sed -i s/a/b/ {}/f.rs", w.clone.display()))).is_some());
    // in its own tree, to the open places and to /dev/null it passes
    let tree = w.tree.display();
    assert!(w
        .bash(&format!("cd {tree} && echo x > notes.txt"))
        .is_empty());
    assert!(w
        .bash(&format!("echo x > {tree}/notes.txt 2>/dev/null"))
        .is_empty());
    assert!(w
        .bash(&format!(
            "make rust-test > {}/scratch/t06-run.log",
            w.base.display()
        ))
        .is_empty());
    // a read writes nothing
    assert!(w
        .bash(&format!("cat {}/rust/x.rs", w.clone.display()))
        .is_empty());
}

// Asserts WHO_MAY_WRITE_WHERE.builder_confined.
#[test]
fn the_escapes_pass_with_a_reason_and_the_bare_token_is_refused() {
    let w = world("escape", &["T06"], "");
    let reason = w.bash("echo x > notes.txt  # BUILDER_CONFINE_OK: the fixture asks it");
    assert!(reason.is_empty(), "{reason:?}");
    let bare = w.bash("echo x > notes.txt  # BUILDER_CONFINE_OK");
    assert!(refusal(&bare).is_some_and(|t| t.contains("no reason")));
    // the session's grant in the brief opens the Edit and Write tools, and a shell write that gives no reason of its own
    let g = world(
        "grant",
        &["T06"],
        "BUILDER_CONFINE_OK: the job edits the clone's notes\n",
    );
    assert!(g.write(&g.clone.join("notes.txt")).is_empty());
    assert!(g.bash("echo x > notes.txt").is_empty());
}

// A directory a file tool names is written, where the command puts it and where a failed `cd` would have.
// Asserts WHO_MAY_WRITE_WHERE.builder_confined and WHO_MAY_WRITE_WHERE.git_writes_placed.
#[test]
fn a_directory_a_file_tool_names_is_a_write_and_the_place_a_make_runs_in_is_not() {
    let w = world("dir", &["T06"], "");
    for dir in [&w.clone, &w.tree] {
        std::fs::create_dir_all(dir.join("rust")).unwrap();
    }
    let (tree, named) = (w.tree.display(), w.clone.join("rust"));
    for cmd in [
        "rm -r rust".to_owned(),
        format!("cp {tree}/x.rs {}", named.display()),
        format!("tool; cd {tree}; rm -r rust"),
    ] {
        let said = w.bash(&cmd);
        let names = refusal(&said).is_some_and(|t| t.contains(&named.display().to_string()));
        assert!(names, "{cmd}");
    }
    for cmd in [
        format!("cd {tree} && rm -r rust"),
        // a `cd` to a directory that stands cannot fail
        format!("cd {tree}; rm -r rust"),
        // the directory a make or a Python program runs in is no file it names
        format!("cd {tree}; make plan-section T=T06"),
        "make -C rust x".to_owned(),
        format!("cd {tree}; python3 - <<'PY'\nopen('x','w').write('y')\nPY"),
        // bash refuses a redirect onto a directory
        "echo x > rust".to_owned(),
    ] {
        assert!(w.bash(&cmd).is_empty(), "{cmd}");
    }
}

// A loop whose path is built from `set --`'s words, and the other words the walk reads only in part, are each judged by the known start;
// a word wholly unread names nothing.
// Asserts WHO_MAY_WRITE_WHERE.builder_confined.
#[test]
fn a_write_whose_path_is_known_in_part_is_judged_by_its_start() {
    let w = world("begun", &["T06"], "");
    let (clone, tree) = (w.clone.display(), w.tree.display());
    let looped = |to: &str| {
        format!("cd {tree}; for p in \"T1 461\" \"T7 477\"; do set -- $p; make x > {to}; done")
    };
    for (cmd, start) in [
        (
            looped("/tmp/470-t07-$2-$1.txt 2>&1"),
            "/tmp/470-t07-...".to_owned(),
        ),
        (
            looped(&format!("{clone}/docs/$1.md")),
            format!("{clone}/docs/..."),
        ),
        // a relative word, where the shell stands; a file tool's; a name read from input; a substitution
        (
            "while read n; do rm notes-$n.md; done < l".to_owned(),
            format!("{clone}/notes-..."),
        ),
        (
            format!("cp a {clone}/rust/$(date +%s).rs"),
            format!("{clone}/rust/..."),
        ),
        // what goes on the tree's own name may be another tree
        (looped(&format!("{tree}$1/f")), format!("{tree}...")),
    ] {
        let said = w.bash(&cmd);
        let text = refusal(&said).expect(&cmd);
        assert!(text.contains(&start), "{cmd}: {text}");
        assert!(!text.contains("For git, `git -C"), "{text}");
    }
    // after a `cd` that may fail a relative one is judged where the shell stood too, as a plain one is
    let said = w.bash(&format!("cd {tree}/none; echo x > notes-$1.md"));
    let stray = format!("{clone}/notes-...");
    let text = refusal(&said).expect("refused");
    assert!(text.contains(&stray), "{text}");
    let said = w.bash(&looped(&format!("{clone}/docs/$1.md")));
    let own = format!("-> write {tree}/docs/...");
    assert!(refusal(&said).is_some_and(|t| t.contains(&own)), "{said:?}");
    for cmd in [
        looped("/tmp/470-t06-$2-$1.txt"),
        looped(&format!("{tree}/docs/$1.md")),
        format!("cd {tree} && echo x > docs-$1.md"),
        looped("$1/x.md"),
        // where a make or a Python program runs is no file it names
        "make -C /srv/$1 x".to_owned(),
    ] {
        assert!(w.bash(&cmd).is_empty(), "{cmd}");
    }
}

// Asserts WHO_MAY_WRITE_WHERE.builder_confined.
#[test]
fn a_tree_the_registry_no_longer_holds_for_the_task_is_not_its_own() {
    // released at the hand-in and handed to another task: the marker's tree is that task's now
    let w = world("released", &["T07"], "");
    let said = w.write(&w.tree.join("rust/x.rs"));
    let none = refusal(&said).is_some_and(|t| t.contains("no pool tree"));
    assert!(none, "{said:?}");
    // its report still passes
    assert!(w
        .write(&w.clone.join(".git/karo-reports/470-T06.md"))
        .is_empty());
    // a bundle's tree is held by each of its tasks
    let b = world("bundle", &["T05", "T06"], "");
    assert!(b.write(&b.tree.join("rust/x.rs")).is_empty());
}

// Asserts WHO_MAY_WRITE_WHERE.builder_confined.
#[test]
fn who_is_not_a_builder_passes() {
    let w = world("who", &["T06"], "");
    let input = json!({"file_path": w.clone.join("x.txt"), "content": "x"});
    // the main session, through the guard's own entry too
    assert!(w.ask("", "Write", &input, &w.clone).is_empty());
    let e = Event {
        name: "PreToolUse".to_owned(),
        input: json!({"tool_name": "Write", "tool_input": input, "cwd": w.clone}),
    };
    assert!((GUARD.decide)(&e, &Session::from_input(&e.input)).is_empty());
    assert_eq!(refusal(&[Answer::Notice("n".to_owned())]), None);
    // an agent whose brief holds no marker, or whose transcript will not read
    let row = json!({"message": {"content": "Review the plan section of T06"}});
    put(
        &w.base.join("s/subagents/agent-a2.jsonl"),
        &format!("{row}\n"),
    );
    assert!(w.ask("a2", "Write", &input, &w.clone).is_empty());
    assert!(w.ask("a3", "Write", &input, &w.clone).is_empty());
    // a clone with no registry
    std::fs::remove_file(w.clone.join(".git/builder-pool.json")).unwrap();
    assert!(w.write(&w.clone.join("x.txt")).is_empty());
}

// A test fixture in a fresh `$(mktemp -d)` is in a place no tree holds, so its writes pass.
// Asserts WHO_MAY_WRITE_WHERE.builder_confined.
#[test]
fn a_fresh_mktemp_place_in_no_git_tree_passes_and_one_in_a_tree_is_refused() {
    let w = world("mktemp", &["T06"], "");
    let fixture = "T=$(mktemp -d) && mkdir -p $T/scripts && echo x > $T/scripts/f.sh; rm -rf $T";
    let said = w.bash(fixture);
    assert!(said.is_empty(), "{said:?}");
    let template = "d=$(mktemp -d /tmp/t06.XXXXXX) && git -C $d init -q r";
    let said = w.bash(template);
    assert!(said.is_empty(), "{said:?}");
    // made inside the session's clone, it dirties the clone
    let inside = format!("D=$(mktemp -d -p {}) && echo x > $D/f", w.clone.display());
    assert!(refusal(&w.bash(&inside)).is_some());
}

// Asserts WHO_MAY_WRITE_WHERE.builder_confined.
#[test]
fn a_file_in_the_clone_s_git_directory_is_pointed_at_the_scratchpad_not_the_tree_s_git_file() {
    let w = world("gitdir", &["T06"], "");
    let said = w.write(&w.clone.join(".git/t102-done.log"));
    let text = refusal(&said).expect("refused");
    assert!(!text.contains("-> write"), "{text}");
    let tree_git = format!("{}/.git", w.tree.display());
    assert!(!text.contains(&tree_git), "{text}");
}

// The lane runner's headless builder - no `agent_id`, `KARO_LANE_AGENT` on its process, its marker in its session transcript's first
// prompt after rows that carry no message - is confined as a dispatched one; without the lane's marker the same call is the main
// session's and passes.
// Asserts WHO_MAY_WRITE_WHERE.builder_confined.
#[test]
fn the_lane_runner_s_headless_builder_is_confined() {
    let w = world("headless", &["T06"], "");
    let brief = format!(
        "BUILDER-BRIEF 470 T06 KIND=fixup JOBS=1 TREE={}\nSTOP POINT (fixup)",
        w.tree.display()
    );
    let rows = [
        json!({"type": "queue-operation", "operation": "enqueue"}),
        json!({"type": "user", "message": {"role": "user", "content": brief}}),
    ];
    put(
        &w.base.join("s.jsonl"),
        &rows
            .iter()
            .map(|r| r.to_string() + "\n")
            .collect::<String>(),
    );
    let ask = || {
        karo_os::log::quiet();
        let input = json!({"file_path": w.clone.join("x.txt"), "content": "x"});
        let e = Event {
            name: "PreToolUse".to_owned(),
            input: json!({"tool_name": "Write", "tool_input": input, "cwd": w.clone,
                "session_id": "9dc7a22a", "transcript_path": w.base.join("s.jsonl")}),
        };
        judge(&e, &Session::from_input(&e.input), &w.open(), "/home/x")
    };
    assert!(ask().is_empty());
    karo_text::env::set("KARO_LANE_AGENT", "lane-9");
    let refused = ask();
    karo_text::env::unset("KARO_LANE_AGENT");
    assert!(refusal(&refused).is_some_and(|t| t.contains(&w.tree.display().to_string())));
    // a child session (`claude -p --agent builder`, no lane marker) is confined the same
    let builder = karo_lane_facts::agent::testkit::hook(true);
    let child = ask();
    drop(builder);
    assert_eq!(child, refused);
    // the main session, whose hooks carry the same variable, is no builder
    let _main = karo_lane_facts::agent::testkit::hook(false);
    assert!(ask().is_empty());
}

// Catches a commit in the session's clone: a `cd` to a scratch directory that is not there fails, and the next lines' `> t.md`, `git add
// -A` and `git commit` run in the builder's reset shell. A git write is judged where it runs, and a line after a `cd` that may fail where
// the shell stood before it too.
// Asserts WHO_MAY_WRITE_WHERE.git_writes_placed.
#[test]
fn a_git_write_after_a_cd_that_may_fail_is_judged_in_the_clone_too() {
    let w = world("cd-fails", &["T06"], "");
    let exp = w.base.join("scratch/477-t226-exp");
    let cmd = format!(
        "cd {} && rm -rf r && git init -q r && cd r\nmk(){{ printf x > t.md; git add -A; git commit -qm c; }}\nd=$(mk)",
        exp.display()
    );
    let text = refusal(&w.bash(&cmd)).map(str::to_owned).expect("refused");
    let stray = w.clone.join("t.md").display().to_string();
    assert!(text.contains(&stray), "{text}");
    assert!(text.contains("|| exit 1"), "{text}");
    // a git write standing in the clone, no cd at all
    assert!(refusal(&w.bash("git add -A && git commit -qm c")).is_some());
    assert!(refusal(&w.bash(&format!("git -C {} reset --hard", w.clone.display()))).is_some());
}

// Asserts WHO_MAY_WRITE_WHERE.git_writes_placed.
#[test]
fn a_git_write_in_its_tree_or_scratch_and_a_cd_that_cannot_go_on_failed_pass() {
    let w = world("cd-sure", &["T06"], "");
    let (tree, exp) = (w.tree.display(), w.base.join("scratch/exp"));
    let exp = exp.display();
    for cmd in [
        format!("cd {tree} && git add -A && git commit -qm c"),
        format!("git -C {tree} add -A"),
        format!("mkdir -p {exp} && cd {exp} || exit 1\ngit init -q r && cd r\nprintf x > t.md; git add -A"),
        format!("cd {tree} || exit 1\ngit add -A"),
        format!("(cd {exp} && git init -q r)\ngit -C {tree} status"),
    ] {
        assert!(w.bash(&cmd).is_empty(), "{cmd}");
    }
    // a cd that may fail with a write after it in the same and-list only: the list stops with it
    assert!(w
        .bash(&format!("cd {exp} && git init -q r && cd r && git add -A"))
        .is_empty());
}

// Catches a builder refused its own scratch directory, made and entered in one command, for a `cd` whose failure could touch no tree (S2621);
// and a removal, or a write in a tree, let through with it.
// Asserts WHO_MAY_WRITE_WHERE.git_writes_placed.
#[test]
fn a_cd_that_may_fail_where_no_tree_stands_is_doubted_for_a_removal_alone() {
    let w = world("cd-scratch", &["T06"], "");
    let own = w.base.join("scratch/g").display().to_string();
    let from = |place: &Path, then: &str| {
        let cmd = format!(
            "cd {}; mkdir {own}; rm -f {own}/x; cd {own}; {then}",
            place.display()
        );
        refusal(&w.bash(&cmd)).map(str::to_owned)
    };
    let none = w.base.join("s");
    assert_eq!(from(&none, "echo a > a; git add a"), None);
    assert!(from(&none, "rm -rf out").is_some_and(|t| t.contains("/s/out")));
    assert!(from(&w.clone, "echo a > a").is_some());
}

// Catches the misread commands of 2026-12-22 to 12-28 (S2632) refused again, each by its form, and a write outside the tree in the same
// form let through.
// PROCESS: WHO_MAY_WRITE_WHERE.builder_confined
// Asserts WHO_MAY_WRITE_WHERE.builder_confined.
#[test]
fn a_command_misread_as_a_write_outside_passes() {
    let w = world("misread", &["T06"], "");
    let (tree, clone) = (w.tree.display(), w.clone.display());
    std::fs::create_dir_all(w.tree.join("d")).unwrap();
    let out = w.base.join("out");
    std::fs::create_dir_all(&out).unwrap();
    std::fs::write(out.join("a.log"), "x").unwrap();
    let out = out.display();
    let py =
        |body: &str| format!("cd {tree}; python3 - <<'E'\n{body}\nopen('k.txt','w').write(x)\nE");
    for cmd in [
        format!("cd {tree}/d; cd {out}; a=$(grep -l x a.log | wc -l); cd - >/dev/null; echo $a | tee n.tsv"),
        format!("cd {out}; for f in a.log; do [ \"$(date -r $f +%F)\" \\> 2026-12-23 ] && cat $f; done"),
        format!("cat > {tree}/t.py <<'E'\nrun \"bash -s <<'E'\necho x\nE\"\necho x >{out}/new\nE"),
        // a quoted message holding a quote, a redirect after it
        format!("cd {tree} && make x MSG='it'\\''s; echo x > /zz/f' > /dev/null"),
        // the word behind blanks ends no body (S2656)
        format!("cat > {tree}/t.sh <<'E'\ncat <<E\n  E\necho x >{out}/new\nE"),
        py(&format!("import subprocess\nf='{out}/a.log'\nx=subprocess.run(['tail','-c','9',f],capture_output=True)")),
        py(&format!("x=open('{out}/a.log' if n else '{out}/b.log').read()")),
        py(&format!("R='{out}/a.log'\nx=\"\"\"see %s\"\"\" % R")),
        format!("cd {tree}; mkdir -p {tree}/m/n; cd $_; cat > compare.py <<'E'\nE"),
        // a patch tried on another tree changes nothing there, and a `sed` takes no directory away (S2985)
        format!("git -C {clone} apply --check /tmp/470-t06.patch"),
        format!("cd {clone}; git apply --stat /tmp/470-t06.patch"),
        format!("cd {clone}; sed -n 1p a.log; cd {tree}/d; echo x > n.tsv"),
    ] {
        assert_eq!(refusal(&w.bash(&cmd)), None, "{cmd}");
    }
    for cmd in [
        format!("cd {out}; cd {tree}/d; cd -; touch n.tsv"),
        format!("cd {out}; [ a \\> b ] && echo x > n"),
        format!("cat > {tree}/t.py <<'E'\nE\necho x >{out}/new"),
        format!("cat > {tree}/t.sh <<-'E'\n\tE\necho x >{out}/new"),
        py(&format!(
            "x=1\nopen('{out}/a.log' if n else '{out}/b.log','a').write('x')"
        )),
        format!("ls {clone}; cd $_; touch compare.py"),
        format!("git -C {clone} apply /tmp/470-t06.patch"),
        format!("git -C {clone} apply --stat --apply /tmp/470-t06.patch"),
        format!("cd {clone}; sed -n 1p a.log; rm -r {tree}/d; cd {tree}/d; echo x > n.tsv"),
    ] {
        assert!(refusal(&w.bash(&cmd)).is_some(), "{cmd}");
    }
}

mod background;
mod capture;
mod estimate;
mod light;
mod own_cargo;
mod plan;
mod repeat;
mod scratch;
mod sleep;
mod trial;
mod whole;

// Asserts AGENT_SHARED_PROMPT_IN_FILE.cache_kept_as_needed.
// Catches: a runner-started builder's wait given past its five-minute cache, alone or second in one message; another caller's cut.
#[test]
fn a_runner_started_builder_s_wait_ends_before_its_cache_does() {
    let w = world("wait", &["T06"], "");
    let brief = format!(
        "BUILDER-BRIEF 470 T06 KIND=fix JOBS=1 TREE={}\nSTOP POINT (fix)",
        w.tree.display()
    );
    let call = |message: &str, id: &str, ago: f64| {
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "a time past the epoch, its whole seconds wanted"
        )]
        let at = karo_os::iso::utc((karo_os::iso::now() - ago) as u64);
        json!({"type": "assistant", "timestamp": at,
            "message": {"id": message, "content": [{"type": "tool_use", "id": id}]}})
    };
    let rows = [
        json!({"type": "user", "message": {"role": "user", "content": brief}}),
        call("m1", "a", 2.0),
        call("m2", "b", 170.0),
        call("m2", "c", 169.0),
        call("m3", "d", 500.0),
        call("m3", "e", 1.0),
    ];
    let rows: String = rows.iter().map(|r| r.to_string() + "\n").collect();
    put(&w.base.join("s.jsonl"), &rows);
    let ask = |id: &str, input: Value| {
        karo_os::log::quiet();
        let e = Event {
            name: "PreToolUse".to_owned(),
            input: json!({"tool_name": "Bash", "tool_input": input, "cwd": w.tree, "tool_use_id": id,
                "session_id": "9dc7a22a", "transcript_path": w.base.join("s.jsonl")}),
        };
        judge(&e, &Session::from_input(&e.input), &w.open(), "/home/x")
    };
    let given = |a: &[Answer]| {
        a.iter().find_map(|x| match x {
            Answer::Rewrite(ti) => ti["timeout"].as_u64(),
            _ => None,
        })
    };
    assert_eq!(given(&[Answer::Notice(String::new())]), None);
    let check = |timeout: u64| json!({"command": "timeout 170 make builder-checks CRATE=x", "timeout": timeout});
    let _runner = karo_lane_facts::agent::testkit::hook(true);
    // one call given 590 s is cut to 240; an id the transcript does not hold yet likewise
    assert_eq!(given(&ask("zz", check(590_000))), Some(240_000));
    let told = ask("zz", check(590_000));
    let says =
        |a: &Answer| matches!(a, Answer::Notice(t) if t.contains("this wait is cut to 240 s"));
    assert!(told.iter().any(says), "{told:?}");
    // within the 240 s nothing is changed, the default timeout among it
    assert!(ask("a", check(200_000)).is_empty());
    assert!(ask("zz", json!({"command": "make wait-reply FORM=x"})).is_empty());
    // the second wait of a message has what the first left of the 240 s
    let second = given(&ask("c", check(200_000))).expect("cut");
    assert!((60_000..=70_000).contains(&second), "{second}");
    // and never under the floor
    let late = json!({"command": "timeout 170 tail --pid=4 -f /dev/null"});
    assert_eq!(given(&ask("e", late)), Some(30_000));
    // a call that waits on nothing and a background call are left alone; `lint-fix` goes on without its call, so it is cut as any check
    assert!(ask("zz", json!({"command": "ls", "timeout": 590_000})).is_empty());
    let lint = json!({"command": "make lint-fix CRATE=x", "timeout": 590_000});
    assert_eq!(given(&ask("zz", lint)), Some(240_000));
    let aside = json!({"command": "tail --pid=4 -f /dev/null", "run_in_background": true, "timeout": 590_000});
    assert!(ask("zz", aside).is_empty());
    // a run of the builder's own, which a cut would lose, is refused: it says it waits past the limit, or its message has waited
    let own = |cmd: &str, ms: u64| json!({"command": cmd, "timeout": ms});
    let long = ask("zz", own("timeout 590 bash /tmp/run.sh", 600_000));
    let held = refusal(&long).is_some_and(|t| t.contains("600 s after"));
    assert!(held, "{long:?}");
    assert!(refusal(&ask("c", own("bash /tmp/run.sh", 178_000))).is_some());
    for quiet in [
        own("git status", 600_000),
        own("timeout 170 bash /tmp/run.sh", 178_000),
    ] {
        assert!(ask("zz", quiet).is_empty());
    }
    assert!(ask("c", json!({"command": "git status"})).is_empty());
    let why = "timeout 590 bash /tmp/run.sh # BUILDER_CONFINE_OK=\"a trial that must hold\"";
    assert!(ask("zz", own(why, 600_000)).is_empty());
    let bare = own("timeout 590 bash /tmp/run.sh # BUILDER_CONFINE_OK", 600_000);
    assert!(refusal(&ask("zz", bare)).is_some());
    // a background long make moves to the foreground with the cut timeout
    let moved = |t: &str| json!({"command": format!("make {t}"), "run_in_background": true});
    assert_eq!(given(&ask("zz", moved("builder-checks"))), Some(240_000));
    assert_eq!(given(&ask("zz", moved("lint-fix"))), Some(240_000));
    // a subagent's call is not the runner's
    assert!(w.ask("a1", "Bash", &check(590_000), &w.tree).is_empty());
}

// Catches a load read from no file where no knob names one, a call's time not found past a row with none, a name taken by a
// pattern longer than it, and a quiet `sed` read as one that prints its whole file.
// Asserts WHO_MAY_WRITE_WHERE.builder_confined.
#[test]
fn the_small_readers_answer_what_their_callers_ask() {
    karo_text::env::unset("KARO_LOADAVG");
    let (load, cores) = super::trial::load();
    assert!(load.parse::<f64>().is_ok() && cores > 0);
    assert!(!super::whole::takes(&['a', '?'], &['a']));
    let (parts, files) = super::whole::asked("sed", &["--quiet", "1,5p", "f"].map(str::to_owned));
    assert_eq!((parts.len(), files), (1, vec!["f".to_owned()]));
    let d = karo_os::tempdir::TempDir::new("message-began");
    let own = d.path().join("own.jsonl");
    let row = |at: &str| {
        format!("{{{at}\"message\":{{\"id\":\"m\",\"content\":[{{\"type\":\"tool_use\",\"id\":\"u\"}}]}}}}\n")
    };
    std::fs::write(
        &own,
        row("") + &row("\"timestamp\":\"1970-01-01T00:00:07Z\","),
    )
    .unwrap();
    assert_eq!(super::wait::message_began(&own, "u"), Some(7.0));
}

// Catches a builder of two tasks held to replays where one of them is a speed-up.
// Asserts WHO_MAY_WRITE_WHERE.builder_confined.
#[test]
fn one_speed_up_among_two_tasks_holds_the_builder_to_trials() {
    let d = karo_os::tempdir::TempDir::new("held-two");
    let tasks = d.path().join("specs/open/features/470-x/tasks");
    std::fs::create_dir_all(&tasks).unwrap();
    for (t, kind) in [("T01", "Bug"), ("T02", "Speed-up")] {
        let text = format!("---\nid: F470.{t}\ntitle: t\ntype: {kind}\n---\n");
        std::fs::write(tasks.join(format!("F470.{t}.md")), text).unwrap();
    }
    let held = super::trial::held(d.path(), "470", "T01,T02");
    assert!(matches!(held, Some(super::trial::Held::Trials)));
}
