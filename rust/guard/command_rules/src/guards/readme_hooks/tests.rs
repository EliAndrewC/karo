// The decider on the shapes a session writes.

use serde_json::{json, Value};

use super::{decide, hit};
use karo_hooks::protocol::{Answer, Event};
use karo_os::session::Session;

mod copies;
mod programs;

// The tree the cases are judged against, and a clone of it.
const MAIN: &str = "/repo";
const CLONE: &str = "/repo/.clones/c";

fn event(tool: &str, input: &Value) -> Event {
    karo_os::log::quiet();
    Event {
        name: "PreToolUse".to_owned(),
        input: json!({"tool_name": tool, "tool_input": input}),
    }
}

// A Bash call standing in `standing` ("" for an event with no `cwd`).
fn at(cmd: &str, standing: &str) -> Option<String> {
    let mut e = event("Bash", &json!({"command": cmd}));
    if !standing.is_empty() {
        e.input["cwd"] = json!(standing);
    }
    hit(&e, MAIN, "/home/u")
}

fn bash(cmd: &str) -> Option<String> {
    at(cmd, CLONE)
}

// Asserts README_WRITTEN_BY_GM.readme_refused.
// Asserts README_WRITTEN_BY_GM.destination_judged.
#[test]
fn a_write_of_a_readme_is_a_hit_and_a_read_or_mention_is_not() {
    let tool = |name: &str, path: &str| hit(&event(name, &json!({"file_path": path})), MAIN, "/");
    assert_eq!(tool("Write", "a/README.md").as_deref(), Some("a/README.md"));
    assert_eq!(tool("Edit", "readme").as_deref(), Some("readme"));
    assert_eq!(tool("Write", "a/READMEX.md"), None);
    assert_eq!(
        tool("Write", "/repo/.clones/c/x/../README.md").as_deref(),
        Some("/repo/.clones/c/x/../README.md")
    );
    // a file tool's README outside the tree is let through, as a command's is
    assert_eq!(tool("Write", "/tmp/scratch/README.md"), None);
    assert_eq!(
        bash("echo x > dev/README.md").as_deref(),
        Some("/repo/.clones/c/dev/README.md")
    );
    assert!(bash("sed -i s/a/b/ README.md").is_some());
    assert!(bash("printf x | tee -a docs/README").is_some());
    assert!(bash("cp a README.txt").is_some());
    assert!(
        bash("python3 -c \"import pathlib; pathlib.Path('x/README.md').write_text('y')\"")
            .is_some()
    );
    assert_eq!(bash("cat README.md"), None);
    assert_eq!(bash("grep -n x README.md"), None);
    assert_eq!(
        hit(
            &Event {
                name: "PreToolUse".to_owned(),
                input: json!({})
            },
            MAIN,
            "/"
        ),
        None
    );
}

// A README that git takes away, renames or puts in place is refused as `rm`'s and `mv`'s is, and a git call that leaves it be is not
// (524 T43).
// Asserts README_WRITTEN_BY_GM.readme_refused.
// Asserts README_WRITTEN_BY_GM.destination_judged.
// Asserts README_WRITTEN_BY_GM.unresolved_refused.
#[test]
fn a_readme_git_removes_renames_or_puts_in_place_is_a_hit() {
    const README: &str = "/repo/.clones/c/docs/README.md";
    for cmd in [
        "git rm docs/README.md",
        "git rm -q --cached -- a.md docs/README.md",
        "git mv a.md docs/README.md",
        "git mv docs/README.md b.md",
        "git checkout HEAD~1 -- docs/README.md",
        "git restore --source=HEAD~1 docs/README.md",
        "git clean -f docs/README.md",
        "for f in a.md docs/README.md; do git rm $f; done",
        "bash -c 'git rm docs/README.md'",
        "D=docs; git rm $D/README.md",
        "git rm ':(top)docs/README.md'",
        "git rm :/docs/README.md",
        "git merge-file -L x docs/README.md base.md other.md",
        "git restore -SW -s HEAD~1 docs/README.md",
        "git checkout --theirs -- docs/README.md",
        "git mv /repo/.clones/c/docs/README.md b.md",
        "cd /tmp && git -C /repo/.clones/c rm docs/README.md",
    ] {
        let got = bash(cmd);
        assert_eq!(got.as_deref(), Some(README), "{cmd}");
    }
    // a destination read from input fails closed, as a plain `mv`'s does
    assert!(bash("read D; git mv a.md $D/README.md").is_some());
    for cmd in [
        "git add docs/README.md",
        "git diff docs/README.md",
        "git restore --staged -s HEAD~1 docs/README.md",
        "git restore -S -s HEAD~1 docs/README.md",
        // the committed text put back is none the session wrote
        "git checkout -- docs/README.md",
        "git restore docs/README.md",
        "git clean -nfd docs/README.md",
        "git merge-file -p docs/README.md base.md other.md",
        "git merge-file mine.md docs/README.md other.md",
        "git clean -fd -e docs/README.md",
        "git clean -fdeREADME.md docs",
        "git rm -r docs ':!docs/README.md' ':^docs/README' ':(exclude)docs/README.md'",
        "read D; git rm $D/README.md",
        "read D; git mv $D/README.md b.md",
        "read D; git -C $D rm README.md",
        "git rm -n docs/README.md",
        "git rm docs/readme-notes.md",
        "git commit -m 'git rm docs/README.md'",
        "git -C /tmp/scratch rm README.md",
        "read D; git rm $D/a.md; cat README.md",
    ] {
        assert_eq!(bash(cmd), None, "{cmd}");
    }
}

// A notebook's path stands in `notebook_path`: read from `file_path` alone, one named as a README passed (524 T43).
// Asserts README_WRITTEN_BY_GM.readme_refused.
#[test]
fn a_notebook_named_as_a_readme_is_a_hit() {
    let book = |path: &str| {
        let input = json!({"notebook_path": path, "new_source": "x"});
        hit(&event("NotebookEdit", &input), MAIN, "/")
    };
    assert_eq!(
        book("/repo/README.ipynb").as_deref(),
        Some("/repo/README.ipynb")
    );
    assert_eq!(book("/tmp/scratch/README.ipynb"), None);
    assert_eq!(book("/repo/notes.ipynb"), None);
}

// Asserts README_WRITTEN_BY_GM.destination_judged.
// Asserts README_WRITTEN_BY_GM.tree_bounds.
#[test]
fn the_destination_in_the_tree_is_judged_never_a_name_the_command_holds() {
    // the destination is a README by its name, but it stands in scratch
    assert_eq!(
        bash(
            "cd /tmp/t58/wt && cp rust/guard/src/guards/readme_hooks.rs /tmp/t58/readme.keep && printf '\\n#[allow(dead_code)]\\n' \
             >> rust/guard/src/guards/readme_hooks.rs && cp /tmp/t58/readme.keep rust/guard/src/guards/readme_hooks.rs"
        ),
        None
    );
    assert_eq!(bash("cp -p docs/README.md /tmp/x.md"), None);
    assert_eq!(
        bash("cp rust/guard/src/guards/readme_hooks.rs rust/guard/x.rs"),
        None
    );
    // the sed script names a README, the file it edits is a test's
    assert_eq!(
        bash("sed -i 's/(README 1, docs 2)/(README 1)/' rust/x/tests.rs"),
        None
    );
    // a scratch repository's README; git's own writes
    assert_eq!(
        bash("d=/tmp/s && mkdir -p $d && cd $d && git init -q && printf 'x\\n' > README && git add README"),
        None
    );
    assert_eq!(bash("git add README.md"), None);
    assert_eq!(
        bash("cat > docs/notes.md <<'EOF'\ncat > docs/README.md\nEOF"),
        None
    );
    // a program whose triple-quoted text writes a fixture README; a program that only reads one
    assert_eq!(
        bash("python3 - <<'EOF'\nimport pathlib\npathlib.Path('t.py').write_text('''(tmp / \"README.md\").write_text(\"n\")''')\nEOF"),
        None
    );
    assert_eq!(bash("python3 -c \"print(open('README.md').read())\""), None);
    // a heredoc onto a README by a relative path
    assert_eq!(
        at(
            "git rm -q tests/py_driver.py; cat > ../parked/README.md <<'EOF'\n# Parked\nEOF",
            "/repo/.clones/c/rust/phases"
        )
        .as_deref(),
        Some("/repo/.clones/c/rust/parked/README.md")
    );
    assert!(at("cp /tmp/x.md /repo/.clones/c/docs/README.md", "/tmp").is_some());
    assert!(at("cd /repo/.clones/c && cp /tmp/x.md docs/README.md", "/tmp").is_some());
    assert!(at("cp /tmp/x.md README.md", "/repo").is_some());
    // an event with no cwd stands in the tree
    assert!(at("cp a.md dev/README.md", "").is_some());
    // what the walk cannot resolve fails closed: a name read from input, a program standing where nothing is known; a variable
    // never set is empty, as bash reads it, so its README is `/README.md`, not the tree's
    assert_eq!(
        bash("read NEVER_SET_T67; echo x > $NEVER_SET_T67/README.md").as_deref(),
        Some("> $NEVER_SET_T67/README.md")
    );
    assert_eq!(bash("echo x > $NEVER_SET_T67/README.md"), None);
    assert!(bash("read NEVER_SET_T67; cd $NEVER_SET_T67 && cat > README.md").is_some());
    assert!(bash(
        "read NEVER_SET_T67; cd $NEVER_SET_T67 && python3 -c \"open('README.md', 'w').write('x')\""
    )
    .is_some());
    // ...but a README a copy only reads is not its destination
    assert_eq!(bash("cp docs/README.md $NEVER_SET/x.md"), None);
    assert_eq!(bash("d=$(mktemp -d) && cp docs/README.md $d/x.md"), None);
    // removing a README is a write of it
    assert!(bash("rm docs/README.md").is_some());
}

// Asserts README_WRITTEN_BY_GM.destination_judged.
// Asserts README_WRITTEN_BY_GM.unresolved_refused.
#[test]
fn a_git_redirect_a_shell_program_and_a_python_program_are_judged_by_where_they_write() {
    let py = |body: &str| {
        bash(&format!(
            "python3 - <<'EOF'\nimport pathlib, sys, os\n{body}\nEOF"
        ))
    };
    assert_eq!(
        bash("git show HEAD:a.md > docs/README.md").as_deref(),
        Some("/repo/.clones/c/docs/README.md")
    );
    assert_eq!(bash("git -C /tmp/s commit -qm x README"), None);
    assert_eq!(
        bash("bash -c 'echo x > docs/README.md'").as_deref(),
        Some("/repo/.clones/c/docs/README.md")
    );
    assert_eq!(bash("/bin/sh -c 'cat README.md'"), None);
    assert_eq!(bash("bash -c 'unclosed"), None);
    // a literal compared or read is no destination; a literal path, alone or joined onto a literal base, is resolved
    assert_eq!(
        py("if name == 'README.md':\n    open('out.txt', 'w').write('x')"),
        None
    );
    assert_eq!(py("print(os.path.exists('README.md'))"), None);
    assert_eq!(
        py("(pathlib.Path('docs') / 'README.md').write_text('x')").as_deref(),
        Some("/repo/.clones/c/docs/README.md")
    );
    assert_eq!(
        py("(pathlib.Path('/tmp/x') / 'README.md').write_text('x')"),
        None
    );
    // joined onto a base the program computes, it is written where nothing is known, so it fails closed
    assert_eq!(
        py("(pathlib.Path(sys.argv[1]) / 'README.md').write_text('x')").as_deref(),
        Some("README.md').write_text")
    );
    // a literal passed on to a helper is no destination; a mktemp directory is scratch
    assert_eq!(
        py("def put(d, rel):\n    open(os.path.join(d, rel), 'w').write('x')\nput(sys.argv[1], 'questions/README.txt')"),
        None
    );
    assert_eq!(
        bash("d=$(mktemp -d -p /tmp/s) && cd $d; echo seed > README; git add README"),
        None
    );
    assert_eq!(bash("cd $(mktemp -d) && echo x > README.md"), None);
    // a README's write held as a one-line string's text is the program's text, as the triple-quoted one is, whichever quote
    // holds it; a string holding no quoted string of its own is still read (an f-string's base the program computes refused)
    assert_eq!(
        py("pathlib.Path('t.py').write_text('(tmp / \"README.md\").write_text(1)')"),
        None
    );
    assert_eq!(
        py("pathlib.Path('t.py').write_text(\"(tmp / \\\"README.md\\\").write_text(1)\")"),
        None
    );
    assert!(py("d = sys.argv[1]\npathlib.Path(f\"{d}/README.md\").write_text('x')").is_some());
    assert!(py("pathlib.Path(\"it's/README.md\").write_text('x')").is_some());
    // a comment's apostrophe opens no string; a string left open at its line's end is left as it is
    assert_eq!(
        py("open('out.txt', 'w').write('x')  # don't name README.md"),
        None
    );
    assert_eq!(
        py("s = 'unterminated README.md\nopen('out.txt', 'w').write(s)"),
        None
    );
}

// A README's write that a program only quotes - in a comment on a line that writes, or inside another string - is no write of it; the
// README it writes is.
// Asserts README_WRITTEN_BY_GM.destination_judged.
#[test]
fn a_readme_quoted_in_a_programs_comment_or_string_is_no_write() {
    let py = |body: &str| {
        bash(&format!(
            "python3 - <<'EOF'\nimport pathlib, sys, os\n{body}\nEOF"
        ))
    };
    // each body that was refused, with what it was refused as
    let wrong: Vec<(&str, Option<String>)> = [
        "open('out.txt', 'w').write('x')  # not open('README.md','w')",
        "open('out.txt', 'w').write('x')  # README.md",
        "open('out.txt', 'w').write(\"x\") ; # open('docs/README.md', 'w')",
        "open('out.txt', 'w').write(\"a 'README.md' b\")",
    ]
    .into_iter()
    .map(|body| (body, py(body)))
    .filter(|(_, got)| got.is_some())
    .collect();
    assert!(wrong.is_empty(), "{} wrong: {wrong:#?}", wrong.len());
    let written = "open('README.md', 'w').write('x')  # not open('out.txt','w')";
    let got = py(written);
    assert_eq!(got.as_deref(), Some("/repo/.clones/c/README.md"));
}

// A Python program's triple-quoted text that nothing closes, forty escapes after its opening: a backtracking pattern in place of the
// scan would try 2^40 readings and never answer. The lone quote after them does not close the text. Judged in a child under a deadline.
// Asserts README_WRITTEN_BY_GM.destination_judged.
#[test]
fn a_triple_quote_nothing_closes_is_judged_in_time() {
    const CHILD: &str = "KARO_README_TRIPLE_IN_TIME";
    let cmd = format!(
        "python3 - <<'EOF'\nopen('README.md', 'w').write('x')\ns = '''it {} '\nEOF",
        "\\n".repeat(40)
    );
    if std::env::var_os(CHILD).is_some() {
        println!("T113 answered {:?}", bash(&cmd));
        return;
    }
    let (passed, said) = karo_os::testkit::passes_in_time(
        "guards::readme_hooks::tests::a_triple_quote_nothing_closes_is_judged_in_time",
        CHILD,
        30,
    );
    assert!(passed, "the guard did not answer in 30 s: {said}");
    let hit = said.contains("T113 answered Some(\"/repo/.clones/c/README.md\")");
    assert!(hit, "{said}");
}

// The program's text without its triple-quoted strings is what a pattern would leave with `replace_all`, on every text of up to 3
// pieces of a double quote, three, a single quote, three, a backslash, a letter, a newline and a character of two bytes and a spread of
// longer ones; the spans themselves are held to the pattern in `karo_text::shape`'s tests.
#[test]
fn the_text_without_its_triples_is_the_patterns() {
    let pattern =
        karo_text::regex::build(r#"(?s)"""(?:\\.|(?!""").)*"""|'''(?:\\.|(?!''').)*'''"#).unwrap();
    let pieces = ["\"", "\"\"\"", "'", "'''", "\\", "a", "\n", "é"];
    for text in karo_os::testkit::texts_by(&pieces, 3) {
        let without = super::without_triples(&text);
        assert_eq!(without, pattern.replace_all(&text, "\"\""), "{text:?}");
    }
}

// The mirror holds the common git directory and every tree is a `.worktrees/<role>` whose `.git` is a file. A README in the
// coordinator's tree or a builder's is then the tree's; a worktree of the mirror made anywhere is a copy (its pointer followed by the
// resolver to the mirror's common directory), and so is a clone of the mirror's origin; a scratch repository beside it is not.
// Asserts README_WRITTEN_BY_GM.tree_bounds.
#[test]
fn in_the_develop_branch_layout_a_tree_and_a_worktree_of_the_mirror_are_the_tree() {
    let root = std::env::temp_dir().join(format!("karo-readme-t022-{}", std::process::id()));
    let p = |rel: &str| format!("{}/{rel}", root.display());
    let pointer = |tree: &str, id: &str| {
        let gd = root.join("main/.git/worktrees").join(id);
        std::fs::create_dir_all(&gd).unwrap();
        std::fs::create_dir_all(root.join(tree)).unwrap();
        std::fs::write(gd.join("commondir"), "../..\n").unwrap();
        std::fs::write(
            root.join(tree).join(".git"),
            format!("gitdir: {}\n", gd.display()),
        )
        .unwrap();
    };
    std::fs::create_dir_all(root.join("main/.git")).unwrap();
    std::fs::write(
        root.join("main/.git/config"),
        "[remote \"origin\"]\n\turl = https://example.invalid/owner/project\n",
    )
    .unwrap();
    pointer("main/.worktrees/coordinator", "coordinator");
    pointer("main/.worktrees/b1", "b1");
    pointer("t022/wt", "wt");
    std::fs::create_dir_all(root.join("gh/.git")).unwrap();
    std::fs::write(
        root.join("gh/.git/config"),
        "[remote \"origin\"]\n\turl = git@example.invalid:owner/project.git\n",
    )
    .unwrap();
    std::fs::create_dir_all(root.join("scratch/.git")).unwrap();
    let main = p("main");
    let entry = karo_text::builder_pool::Tree {
        tree: root.join("main/.worktrees/coordinator"),
        feature: String::new(),
        tasks: vec![karo_text::builder_pool::COORDINATOR.to_owned()],
        since: String::new(),
    };
    karo_text::builder_pool::write(&root.join("main/.git"), &[entry]).unwrap();
    let at = |cmd: &str, standing: &str| {
        let mut e = event("Bash", &json!({"command": cmd}));
        e.input["cwd"] = json!(standing);
        hit(&e, &main, "/home/u")
    };
    let coord = p("main/.worktrees/coordinator");
    assert!(at("echo x > README.md", &coord).is_some());
    assert!(at("echo x > docs/README.md", &p("main/.worktrees/b1")).is_some());
    for rel in ["t022/wt", "gh"] {
        let got = at(&format!("echo x > {}/README.md", p(rel)), "/tmp");
        assert!(got.is_some(), "{rel}");
    }
    assert_eq!(
        at(&format!("echo x > {}/README.md", p("scratch")), "/tmp"),
        None
    );
    // a worktree the coordinator's tree makes, and a clone of its origin by another scheme: made trees of this project
    assert!(at(
        "git worktree add /tmp/t022q/w && echo x > /tmp/t022q/w/README.md",
        &coord
    )
    .is_some());
    assert!(at(
        "git clone -q git@example.invalid:owner/project.git /tmp/t022q/c && echo x > /tmp/t022q/c/README.md",
        "/tmp"
    )
    .is_some());
    std::fs::remove_dir_all(&root).unwrap_or_default();
}
