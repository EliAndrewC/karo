// A README written from a program or a command it runs, and the work trees and clones named by their options.

use super::copies::copies;
use super::*;

// A Python program `body` run in `standing`, after the command's own `before`.
fn program(before: &str, body: &str, standing: &str) -> Option<String> {
    at(
        &format!("{before}python3 - <<'EOF'\nimport pathlib, sys, os\n{body}\nEOF"),
        standing,
    )
}

// Would catch a work tree of this project missed because the call names its repository by a git directory and not by `-C` (524 T88).
// Asserts README_WRITTEN_BY_GM.tree_bounds.
#[test]
fn a_work_tree_added_through_a_git_directory_is_judged_by_that_repository() {
    let wt = Some("/tmp/q/wt/README.md");
    let write = "worktree add wt && echo x > wt/README.md";
    let cases: [(String, &str, Option<&str>); 12] = [
        (format!("git --git-dir=/repo/.git {write}"), "/tmp/q", wt),
        (format!("git --git-dir /repo/.git {write}"), "/tmp/q", wt),
        (format!("git --git-dir='/repo/.git' {write}"), "/tmp/q", wt),
        (format!("GIT_DIR=/repo/.git git {write}"), "/tmp/q", wt),
        (format!("export GIT_DIR=/repo/.git; git {write}"), "/tmp/q", wt),
        // relative to the call's `-C`s, each taken from the one before it
        ("git -C /repo --git-dir=.git worktree add /tmp/q/wt && echo x > /tmp/q/wt/README.md".to_owned(), "/tmp", wt),
        ("git -C /repo -C .clones/c worktree add /tmp/q/wt && echo x > /tmp/q/wt/README.md".to_owned(), "/tmp", wt),
        // one the walk cannot resolve fails closed
        (format!("read NEVER_SET_T88; git --git-dir=$NEVER_SET_T88 {write}"), "/tmp/q", wt),
        // a scratch repository's, though the command stands in the tree, and a README outside the place
        ("git --git-dir=/tmp/s/.git worktree add /tmp/q/wt && echo x > /tmp/q/wt/README.md".to_owned(), CLONE, None),
        (format!("GIT_DIR=/tmp/s/.git git {write}"), "/tmp/q", None),
        ("git --git-dir=/repo/.git worktree add wt && echo x > README.md".to_owned(), "/tmp/q", None),
        // a git directory of the work tree the command made before it
        ("git clone -q /repo /tmp/x && git --git-dir=/tmp/x/.git worktree add /tmp/q/wt && echo x > /tmp/q/wt/README.md".to_owned(), "/tmp", wt),
    ];
    let got = cases
        .each_ref()
        .map(|(cmd, standing, _)| (cmd, at(cmd, standing)));
    let want = cases
        .each_ref()
        .map(|(cmd, _, is)| (cmd, is.map(str::to_owned)));
    assert_eq!(got, want);
    // a git directory that is no work tree's `.git` is known by its own origin
    let root = std::env::temp_dir().join(format!("karo-readme-t88-{}", std::process::id()));
    copies(&root);
    let apart = root.join("apart");
    std::fs::create_dir_all(&apart).unwrap_or_default();
    std::fs::copy(root.join("gh/.git/config"), apart.join("config")).unwrap_or_default();
    let by = |git: &str| {
        let git = root.join(git);
        let mut e = event(
            "Bash",
            &json!({"command": format!("git --git-dir={} {write}", git.display())}),
        );
        e.input["cwd"] = json!("/tmp/q");
        hit(&e, &root.join("main").to_string_lossy(), "/home/u").is_some()
    };
    assert_eq!([by("apart"), by("bare.git")], [true, false]);
    std::fs::remove_dir_all(&root).unwrap_or_default();
}

// Would catch the value of a `clone` option read as its source, and the source as its place (524 T88).
// Asserts README_WRITTEN_BY_GM.tree_bounds.
#[test]
fn a_clone_options_separate_value_is_not_its_source() {
    let missed: Vec<&str> = [
        "--filter blob:none",
        "--shallow-since 2026-01-01",
        "--shallow-exclude v1",
        "--reference-if-able /tmp/r",
        "--server-option x",
        "--revision refs/heads/main",
        "--filter=blob:none --shallow-since=2026-01-01",
        "-b main --depth 1",
    ]
    .into_iter()
    .filter(|options| {
        let cmd =
            format!("git clone {options} /repo/.clones/c /tmp/x && echo x > /tmp/x/README.md");
        at(&cmd, "/tmp").as_deref() != Some("/tmp/x/README.md")
    })
    .collect();
    assert_eq!(missed, Vec::<&str>::new());
}

// Would catch a program at a plain scratch path refused because its own directory is unknown (524 T88).
// Asserts README_WRITTEN_BY_GM.tree_bounds.
// Asserts README_WRITTEN_BY_GM.unresolved_refused.
#[test]
fn a_program_in_an_unknown_directory_is_judged_by_the_place_it_spells() {
    let lost = |body: &str| program("read D; cd $D && ", body, CLONE);
    assert_eq!(
        lost("pathlib.Path('/tmp/x/README.md').write_text('x')"),
        None
    );
    assert_eq!(
        lost("(pathlib.Path('/tmp/x') / 'README.md').write_text('x')"),
        None
    );
    assert_eq!(
        lost("open('/repo/docs/README.md', 'w').write('x')").as_deref(),
        Some("/repo/docs/README.md")
    );
    // a relative path lands where nothing is known, however far up it goes
    assert_eq!(
        lost("open('docs/README.md', 'w').write('x')").as_deref(),
        Some("docs/README.md")
    );
    assert_eq!(
        lost("open('../../README.md', 'w').write('x')").as_deref(),
        Some("README.md")
    );
}

// Would catch one README at a scratch path letting through a second on a directory the program computes (524 T88).
// Asserts README_WRITTEN_BY_GM.unresolved_refused.
#[test]
fn each_readme_a_program_writes_is_asked_for_itself() {
    let py = |body: &str| program("", body, CLONE).is_some();
    let scratch = "pathlib.Path('/tmp/x/README.md').write_text('x')";
    let wrong: Vec<(&str, bool)> = [
        (
            "(pathlib.Path(sys.argv[1]) / 'README.md').write_text('x')",
            true,
        ),
        (
            "(pathlib.Path(sys.argv[1]) / 'README.md').write_bytes(b'x')",
            true,
        ),
        (
            "(pathlib.Path(sys.argv[1]) / 'README.md').open('w').write('x')",
            true,
        ),
        (
            "open(os.path.join(sys.argv[1], 'README.md'), 'w').write('x')",
            true,
        ),
        (
            "open(sys.argv[1] + '/README.md', mode='ab').write(b'x')",
            true,
        ),
        // each place known, or only read
        (
            "(pathlib.Path('/tmp/y') / 'README.md').write_text('x')",
            false,
        ),
        ("open('/tmp/y/README', 'w').write('x')", false),
        ("open(os.path.join(sys.argv[1], 'README.md')).read()", false),
        (
            "open(os.path.join(sys.argv[1], 'README.md'), 'rb').read()",
            false,
        ),
    ]
    .into_iter()
    .filter(|(second, is)| {
        [
            format!("{scratch}\n{second}"),
            format!("{second}\n{scratch}"),
            format!("{scratch}; {second}"),
            (*second).to_owned(),
        ]
        .iter()
        .any(|body| py(body) != *is)
    })
    .collect();
    assert_eq!(wrong, []);
}

// Would catch a path erased as text because its f-string's placeholder holds a quoted key (524 T88).
// Asserts README_WRITTEN_BY_GM.destination_judged.
// Asserts README_WRITTEN_BY_GM.unresolved_refused.
#[test]
fn an_f_strings_placeholder_is_code_and_not_its_text() {
    let wrong: Vec<(&str, bool)> = [
        (
            r#"pathlib.Path(f"{cfg['dir']}/README.md").write_text(s)"#,
            true,
        ),
        (
            r#"pathlib.Path(rf'{cfg["dir"]}/README.md').write_text(s)"#,
            true,
        ),
        (
            r#"pathlib.Path(F"{cfg["dir"]}/docs/README.md").write_text(s)"#,
            true,
        ),
        (
            r#"open(f"{cfg['a']['b']}/{x['c']}/README.md", 'w').write(s)"#,
            true,
        ),
        (
            r#"pathlib.Path(f"{ {'a': 1}['a'] }/README.md").write_text(s)"#,
            true,
        ),
        // its own text that quotes a write is text, a placeholder beside it or not, and so are `{{` and a plain string's braces
        (
            r#"open('t.py', 'w').write(f"(tmp / 'README.md').write_text({n['k']})")"#,
            false,
        ),
        (
            r#"open('t.py', 'w').write(f"{{(tmp / 'README.md').write_text(1)}}")"#,
            false,
        ),
        (
            r#"open('t.py', 'w').write("{(tmp / 'README.md').write_text(1)}")"#,
            false,
        ),
        (
            r#"open('t.py', 'w').write(self"{(tmp / 'README.md').write_text(1)}")"#,
            false,
        ),
        // a placeholder nothing closes, and one whose string nothing closes, leave their line as it is
        (r#"open('out.txt', 'w').write(f"{x README)"#, false),
        (r#"open('out.txt', 'w').write(f"{x['README)"#, false),
    ]
    .into_iter()
    .filter(|(body, is)| program("", body, CLONE).is_some() != *is)
    .collect();
    assert_eq!(wrong, []);
}

// A command a Python program runs is judged as the shell's own, where the program stands: it would catch `os.system` or an argv writing,
// taking or bringing a README that `open` is refused (S2807).
// Asserts README_WRITTEN_BY_GM.destination_judged.
// Asserts README_WRITTEN_BY_GM.unresolved_refused.
#[test]
fn a_command_a_python_program_runs_is_judged_as_the_shell_s_own() {
    let refused = [
        r#"python3 -c "import os; os.system('sed -i s/a/b/ README.md')""#,
        r#"python3 -c "import subprocess; subprocess.run(['sed','-i','s/a/b/','README.md'])""#,
        r#"python3 -c "import os; os.system('rm README.md')""#,
        r#"python3 -c "import os; os.system('git rm README.md')""#,
        r#"python3 -c "import os; os.system('cd docs && echo x > README.md')""#,
        r#"python3 -c "import subprocess; subprocess.run(['cp','a','README.md'], cwd='docs')""#,
        "python3 <<'EOF'\nimport os\nos.system('printf x | tee README.md')\nEOF",
        r#"bash -c "python3 -c \"import os; os.system('touch README.md')\"""#,
        r#"cd "$D" && python3 -c "import os; os.system('sed -i s/a/b/ README.md')""#,
    ];
    let passed: Vec<_> = refused.iter().filter(|c| bash(c).is_none()).collect();
    assert_eq!(passed, Vec::<&&str>::new());
    let allowed = [
        r#"python3 -c "import os; os.system('cat README.md')""#,
        r#"python3 -c "import os; os.system('sed -i s/a/b/ /tmp/s2807/README.md')""#,
        r#"cd /tmp/s2807 && python3 -c "import os; os.system('sed -i s/a/b/ README.md')""#,
        r#"cd "$D" && python3 -c "import os; os.system('sed -i s/a/b/ /tmp/s2807/README.md')""#,
    ];
    let hit: Vec<_> = allowed.iter().filter_map(|c| bash(c)).collect();
    assert_eq!(hit, Vec::<String>::new());
}

// A command a Perl, Ruby or Node program runs is judged as the shell's own, where the program stands: it would catch `system`, a
// backquote or an argv writing a README that the same line in a shell is refused (S2812).
// Asserts README_WRITTEN_BY_GM.destination_judged.
// Asserts README_WRITTEN_BY_GM.unresolved_refused.
#[test]
fn a_command_a_perl_ruby_or_node_program_runs_is_judged_as_the_shell_s_own() {
    let refused = [
        r#"node -e "require('child_process').execSync('sed -i s/a/b/ README.md')""#,
        r#"perl -e 'system("sed -i s/a/b/ README.md")'"#,
        r#"ruby -e 'system("sed -i s/a/b/ README.md")'"#,
        r#"perl -MFile::Copy -we 'system "rm", "README.md" or die'"#,
        r#"ruby -e 'system("sed -i '\''s/a/b/'\'' README.md")'"#,
        r#"ruby -e '`git rm README.md`'"#,
        r#"node -e "require('child_process').spawnSync('cp', ['a', 'README.md'], {cwd: 'docs'})""#,
        r#"cd docs && perl -e 'system("touch README.md")'"#,
        r#"cd "$D" && perl -e 'system("touch README.md")'"#,
        r#"bash -c "perl -e 'system(\"touch README.md\")'""#,
        r#"python3 -c "import subprocess; subprocess.run(['perl', '-e', 'system(\"touch README.md\")'])""#,
        "node <<'EOF'\nconst c = 'sed -i s/a/b/ README.md';\nrequire('child_process').execSync(c);\nEOF",
        "cat <<'EOF' | ruby\nsystem 'touch README.md'\nEOF",
        // written by the program itself
        r#"node -e "require('fs').writeFileSync('README.md', 'x')""#,
        r#"perl -e 'open(F, ">", "README.md"); print F 1'"#,
        r#"perl -e 'unlink "README.md"'"#,
        r#"ruby -e 'File.write("README.md", "x")'"#,
        r#"ruby -e 'open("README.md", "w") { |f| f.puts 1 }'"#,
        r#"ruby -e 'File.new("README.md", "w:utf-8").puts 1'"#,
        r#"perl -e 'open(F, ">README.md")'"#,
        r#"perl -e 'open(F, "| tee README.md")'"#,
        r#"perl -e 'open(F, "rm README.md |")'"#,
    ];
    let passed: Vec<_> = refused.iter().filter(|c| bash(c).is_none()).collect();
    assert_eq!(passed, Vec::<&&str>::new());
    let allowed = [
        r#"perl -e 'system("cat README.md")'"#,
        r#"perl -e 'print "system(q(touch README.md))"'"#,
        r#"perl -e 'open(F, "<", "README.md"); print <F>'"#,
        r#"node -e "console.log(require('fs').readFileSync('README.md'))""#,
        r#"ruby -e 'File.write("/tmp/a", File.read("README.md"))'"#,
        r#"ruby -e 'system("touch /tmp/s2812/README.md")'"#,
        r#"cd /tmp/s2812 && node -e "require('child_process').execSync('touch README.md')""#,
        r#"node -e "require('child_process').execSync('touch README.md', {cwd: '/tmp/s2812'})""#,
        r#"git commit -m "perl -e 'system(q(touch README.md))' passed""#,
        "perl -ne 'print' README.md <<'EOF'\nsystem 'touch README.md'\nEOF",
    ];
    let hit: Vec<_> = allowed.iter().filter_map(|c| bash(c)).collect();
    assert_eq!(hit, Vec::<String>::new());
}
