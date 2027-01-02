// A builder's call whose reads of files pass the bar together (the knob `builder-read-bar`, set to 8,000 bytes here) - a Read, what each `cat`, `nl`,
// `sed`, `head` and `tail` shows - is refused naming each file's bytes and the ranged read; a call under it, an image, a file the brief
// orders read, a read piped on or written away, the escapes, the main session and a bar of 0 pass.

use serde_json::json;
use std::fmt::Write as _;

use super::super::whole::{globbed, read as read_of, FILES};
use super::{put, refusal, World};

// A builder's world whose bar is 8,000 bytes, which the files of these cases are sized for.
fn world(tag: &str, tasks: &[&str], brief: &str) -> World {
    let w = super::world(tag, tasks, brief);
    karo_os::testkit::knobs::write(
        &w.clone,
        &json!({"builder-read-bar": {"state": "8000"}}).to_string(),
    );
    w
}

// A file of `lines` lines of 100 bytes each in the builder's tree, at `name`.
fn file(w: &World, name: &str, lines: usize) -> std::path::PathBuf {
    let path = w.tree.join(name);
    put(&path, &format!("{}\n", "x".repeat(99)).repeat(lines));
    path
}

fn read(w: &World, input: &serde_json::Value) -> Vec<karo_hooks::protocol::Answer> {
    w.ask("a1", "Read", input, &w.clone)
}

// Asserts BUILDER_CONTEXT_CAP.call_reads_barred.
#[test]
fn a_whole_read_over_the_bar_is_refused_naming_its_size_and_the_ranged_read() {
    let w = world("whole", &["T06"], "");
    let big = file(&w, "src/big.rs", 120);
    let said = read(&w, &json!({ "file_path": big }));
    let text = refusal(&said).expect("a whole Read refused");
    assert!(
        text.contains(&format!(
            "{}: 12000 of 12000 bytes, 120 lines",
            big.display()
        )),
        "{text}"
    );
    assert!(
        text.contains("at most 8000 bytes of files in all; this one reads 12000"),
        "{text}"
    );
    assert!(text.contains("grep -n '<words>' <file>"), "{text}");
    assert!(text.contains("sed -n '<a>,<b>p'"), "{text}");
    assert!(text.contains("Read's offset and limit"), "{text}");
    assert!(
        text.contains("the brief line `WHOLE_READ_OK: <reason: 2+ words, 8+ characters>`"),
        "{text}"
    );
    let tree = w.tree.display();
    for cmd in [
        format!("cd {tree} && cat src/big.rs"),
        format!("cat -n {}", big.display()),
        format!("cd {tree} && cat src/big.rs; echo done"),
    ] {
        let said = w.bash(&cmd);
        let text = refusal(&said).unwrap_or_else(|| panic!("refused: {cmd}"));
        assert!(text.contains("12000 bytes"), "{text}");
        assert!(!text.contains("offset and limit"), "{text}");
        assert!(
            text.contains("WHOLE_READ_OK=\"<reason: 2+ words, 8+ characters>\" in the command"),
            "{text}"
        );
    }
}

// Asserts BUILDER_CONTEXT_CAP.call_reads_barred.
#[test]
fn a_part_read_a_small_file_an_image_and_a_cat_piped_on_pass() {
    let w = world("whole-pass", &["T06"], "");
    let big = file(&w, "src/big.rs", 120);
    file(&w, "src/small.rs", 80);
    let png = file(&w, "map.PNG", 200);
    let tree = w.tree.display();
    assert!(read(&w, &json!({"file_path": big, "offset": 1, "limit": 50})).is_empty());
    assert!(read(&w, &json!({"file_path": big, "limit": 50})).is_empty());
    assert!(read(&w, &json!({ "file_path": png })).is_empty());
    assert!(read(&w, &json!({"file_path": w.tree.join("src/small.rs")})).is_empty());
    assert!(read(&w, &json!({"file_path": w.tree.join("src/none.rs")})).is_empty());
    assert!(read(&w, &json!({ "file_path": "" })).is_empty());
    for cmd in [
        format!("cd {tree} && cat src/big.rs | grep -n x"),
        format!("cd {tree} && cat src/big.rs > copy.rs 2>/dev/null"),
        format!("cd {tree} && cat src/small.rs"),
        format!("cd {tree} && cat < src/big.rs | wc -l"),
        format!("cd {tree} && cat <<'X'\nsrc/big.rs\nX"),
        format!("cd {tree} && sed -n '1,40p' src/big.rs"),
        "cat /none/x".to_owned(),
        "cd && cat".to_owned(),
        "echo 'unclosed".to_owned(),
        // a segment of assignments alone, and one shlex cannot read, name no file
        format!("cd {tree} && X=1 && cat src/small.rs"),
        format!("cd {tree} && cat src/small.rs && echo \"open"),
    ] {
        let said = w.bash(&cmd);
        assert!(said.is_empty(), "{cmd}: {said:?}");
    }
    // the main session and an agent with no marker are no builder
    assert!(w
        .ask("", "Read", &json!({ "file_path": big }), &w.clone)
        .is_empty());
    assert!(w
        .ask("a9", "Read", &json!({ "file_path": big }), &w.clone)
        .is_empty());
}

// Asserts BUILDER_CONTEXT_CAP.call_reads_barred.
#[test]
fn a_file_the_brief_orders_read_whole_is_read_whole() {
    let w = world(
        "whole-named",
        &["T06"],
        "Read first: docs/instructions/builder/common.md, fix.md.\nREPORT to x/470-T06.md as docs/instructions/builder-report-format.md says.\nTHE TASK: mend src/big.rs, its figures in results.md",
    );
    let common = file(&w, "docs/instructions/builder/common.md", 200);
    let fix = file(&w, "docs/instructions/builder/fix.md", 200);
    let format = file(&w, "docs/instructions/builder-report-format.md", 200);
    assert!(read(&w, &json!({ "file_path": common })).is_empty());
    assert!(read(&w, &json!({ "file_path": format })).is_empty());
    assert!(w
        .bash(&format!("cat {} {}", common.display(), fix.display()))
        .is_empty());
    // a near name, and files the brief names outside the lines that order a read: working reads, refused
    for name in [
        "docs/instructions/builder/prefix.md",
        "src/big.rs",
        "results.md",
    ] {
        let other = file(&w, name, 200);
        assert!(
            refusal(&read(&w, &json!({ "file_path": other }))).is_some(),
            "{name}"
        );
    }
}

// Asserts BUILDER_CONTEXT_CAP.call_reads_barred.
// It would catch a procedure the brief says to read whole refused, in a task's own line or a fix-up's, and a line that lets through
// the other files it names.
#[test]
fn the_file_of_a_procedure_the_brief_runs_is_read_whole() {
    let w = world(
        "whole-procedure",
        &["T06"],
        "PROCEDURE conversion (docs/process/procedures/conversion.md, read it whole first): its Opening check passed, src/big.rs found.\nPROCEDURE close-out: T26,9001:T20.",
    );
    for (name, refused) in [
        ("docs/process/procedures/conversion.md", false),
        ("docs/process/procedures/close-out.md", false),
        ("docs/process/procedures/verdict-apply.md", true),
        ("docs/process/conversion.md", true),
        ("src/big.rs", true),
    ] {
        let path = file(&w, name, 200);
        let said = read(&w, &json!({ "file_path": path }));
        assert_eq!(refusal(&said).is_some(), refused, "{name}");
    }
}

// Asserts BUILDER_CONTEXT_CAP.call_reads_barred.
#[test]
fn the_escapes_and_a_bar_of_0_pass_the_read() {
    let w = world(
        "whole-escape",
        &["T06"],
        "WHOLE_READ_OK: the whole table is compared",
    );
    let big = file(&w, "big.md", 120);
    assert!(read(&w, &json!({ "file_path": big })).is_empty());
    let cat = format!("cat {}", big.display());
    assert!(w
        .bash(&format!(
            "{cat}  # WHOLE_READ_OK: the whole table is compared"
        ))
        .is_empty());
    let bare = w.bash(&format!("{cat}  # WHOLE_READ_OK"));
    assert!(refusal(&bare).is_some_and(|t| t.contains("WHOLE_READ_OK")));
    // the shell has no brief grant: the token goes in the command
    assert!(refusal(&w.bash(&cat)).is_some());
    karo_os::testkit::knobs::write(
        &w.clone,
        &json!({"builder-read-bar": {"state": "0"}}).to_string(),
    );
    assert!(w.bash(&cat).is_empty());
}

// Asserts BUILDER_CONTEXT_CAP.call_reads_barred.
// Catches an early builder refused a read of the knob's bar and half again, and a later one let through it.
#[test]
fn a_builder_under_a_third_of_its_cap_reads_half_as_much_again() {
    let w = world("whole-early", &["T06"], "");
    let within = format!("cat {}", file(&w, "src/within.rs", 120).display());
    let past = format!("cat {}", file(&w, "src/past.rs", 121).display());
    let at = |tokens: u64| {
        let own = w.base.join("s/subagents/agent-a1.jsonl");
        let row = json!({"type": "assistant", "message": {"usage": {"input_tokens": tokens}}});
        let rows = std::fs::read_to_string(&own).unwrap();
        std::fs::write(&own, format!("{}\n{row}\n", rows.trim_end())).unwrap();
    };
    at(99_999);
    assert!(w.bash(&within).is_empty());
    let said = w.bash(&past);
    let text = refusal(&said).expect("past the bar and half again");
    assert!(text.contains("reads at most 12000 bytes"), "{text}");
    at(100_000);
    let said = w.bash(&within);
    let text = refusal(&said).expect("a third of the cap reached");
    assert!(text.contains("reads at most 8000 bytes"), "{text}");
}

// Asserts BUILDER_CONTEXT_CAP.call_reads_barred.
#[test]
fn one_calls_reads_are_counted_together() {
    let w = world("whole-sum", &["T06"], "Read first: rules.md");
    for name in ["a.rs", "b.rs", "c.rs", ".hidden.rs"] {
        file(&w, &format!("src/{name}"), 50);
    }
    file(&w, "src/big.rs", 120);
    for n in 1..=3 {
        file(&w, &format!("num/{n}.txt"), 30);
    }
    file(&w, "rules.md", 200);
    let tree = w.tree.display();
    // each file or range under the bar, the call over it: the bytes it would read
    for (cmd, total) in [
        ("cat src/a.rs src/b.rs", 10_000),
        ("cat src/a.rs; echo; nl src/b.rs", 10_000),
        ("sed -n '1,45p' src/a.rs && sed -n '1,45p' src/b.rs", 9_000),
        ("sed -n '1,420p' src/big.rs", 12_000),
        ("sed -n '30,$p' src/big.rs", 9_100),
        ("sed -n '1,40p;60,+49p' src/big.rs", 9_000),
        ("sed -n -e 1,40p -e '71,111 p' src/big.rs", 8_100),
        ("sed 's/x/y/' src/big.rs", 12_000),
        ("sed 90q src/big.rs", 9_000),
        ("head -90 src/big.rs", 9_000),
        ("head -n 90 src/big.rs", 9_000),
        ("head --lines=90 src/big.rs 2>/dev/null", 9_000),
        ("head -c 8500 src/big.rs", 8_500),
        ("tail --bytes=8500 src/big.rs", 8_500),
        ("tail -n 90 src/big.rs", 9_000),
        ("tail -n +31 src/big.rs", 9_000),
        ("cat < src/big.rs", 12_000),
        ("cat src/?.rs", 15_000),
        ("cat src/*.rs", 27_000),
        // a wildcard in any part of the path, a set and a brace
        ("cat s*/a.rs s?c/b.rs", 10_000),
        ("cat */[ab].rs", 10_000),
        ("cat src/[a-c].rs", 15_000),
        ("cat src/[!a].rs", 10_000),
        ("cat src/[]a]*.rs src/b.rs", 10_000),
        ("cat src/{a,b}.rs", 10_000),
        ("cat {src/{a,b},src/c}.rs", 15_000),
        ("cat num/{3..1}.txt", 9_000),
        ("for i in {1..3}; do cat num/$i.txt; done", 9_000),
        ("for f in a b c; do echo $f; cat src/$f.rs; done", 15_000),
        ("D=src; if true; then cat ${D}/a.rs $D/b.rs; fi", 10_000),
        (
            "if x; then y; elif cat src/a.rs src/b.rs; then z; fi",
            10_000,
        ),
        ("until cat src/a.rs src/b.rs; do z; done", 10_000),
        ("D=src && cd $D && cat a.rs b.rs", 10_000),
        ("cat rules.md src/a.rs src/b.rs", 10_000),
        // a sed counts its lines on over its files
        ("sed -n '1,100p' src/a.rs src/b.rs src/c.rs", 10_000),
    ] {
        let said = w.bash(&format!("cd {tree} && {cmd}"));
        let text = refusal(&said).unwrap_or_else(|| panic!("refused: {cmd}"));
        assert!(
            text.contains(&format!("this one reads {total}:")),
            "{cmd}: {text}"
        );
        assert!(!text.contains("rules.md"), "{text}");
    }
    let ranged = json!({"file_path": w.tree.join("src/big.rs"), "offset": 1, "limit": 420});
    let from = json!({"file_path": w.tree.join("src/big.rs"), "offset": 30});
    assert!(refusal(&read(&w, &ranged)).is_some_and(|t| t.contains("this one reads 12000")));
    assert!(refusal(&read(&w, &from)).is_some_and(|t| t.contains("this one reads 9100")));
}

// Asserts BUILDER_CONTEXT_CAP.call_reads_barred.
#[test]
fn a_call_under_the_bar_or_one_that_cannot_be_sized_passes() {
    let w = world("whole-under", &["T06"], "");
    file(&w, "src/a.rs", 50);
    file(&w, "src/big.rs", 120);
    file(&w, "map.pdf", 200);
    let tree = w.tree.display();
    for cmd in [
        "sed -n '1,20p' src/a.rs; sed -n '100,120p' src/big.rs; tail -5 src/big.rs; head src/big.rs",
        "sed -n '1,40p' src/big.rs; sed -n '41,120p' src/big.rs | grep x",
        "{ cat src/a.rs; cat src/big.rs; } | wc -l",
        "sed -n '$p' src/big.rs; sed -n '9,2p' src/big.rs; sed -n 7p src/big.rs",
        "sed -n '100,150p' src/a.rs src/big.rs",
        "sed -n '/fn a/,/^}/p' src/big.rs",
        "sed -n '3,xp;3,+xp;5=' src/big.rs",
        "sed '1,40d' src/big.rs",
        "sed xq src/big.rs",
        "sed -i 's/x/y/' src/none.rs",
        "sed --in-place 's/x/y/' src/none.rs",
        "sed -n --quiet",
        "tail -c +9 src/big.rs",
        "tail -n x src/big.rs",
        "tail -q src/big.rs",
        "tail -n",
        "cat $X/src/big.rs ${X src/a.rs",
        "cat none/*.rs map.pdf src/z*",
        "ls src/big.rs && echo cat src/big.rs",
        "cat /",
        "cat src/[a.rs src/{big}.rs src/{big,x src/b?? src/{1..x}",
        "cat src/a.rs/*.rs src/.*",
    ] {
        let said = w.bash(&format!("cd {tree} && {cmd}"));
        assert!(said.is_empty(), "{cmd}: {said:?}");
    }
    let paged = json!({"file_path": w.tree.join("src/big.rs"), "pages": "1-2"});
    assert!(read(&w, &paged).is_empty());
}

// Catches a refusal that grows with its files, or that spends its words on the tree's own path.
// Asserts BUILDER_CONTEXT_CAP.call_reads_barred, GUARD_MESSAGE_TERSE.list_capped.
#[test]
fn the_refusal_names_the_two_most_read_by_their_paths_in_the_tree_and_counts_the_rest() {
    let w = world("whole-many", &["T06"], "");
    for n in 1..=7 {
        file(&w, &format!("src/f{n}.rs"), 10 * n);
    }
    let said = w.bash(&format!("cd {} && cat src/f*.rs", w.tree.display()));
    let text = refusal(&said).expect("the sum refused");
    let lines: Vec<&str> = text.lines().collect();
    assert!(lines[0].ends_with("this one reads 28000:"), "{text}");
    assert_eq!(
        lines[1..4],
        [
            "  src/f7.rs: 7000 of 7000 bytes, 70 lines",
            "  src/f6.rs: 6000 of 6000 bytes, 60 lines",
            "  and 5 more: `wc -c <files>`",
        ]
    );
    assert!(lines[4].starts_with("Find the lines ("), "{text}");
    // a file outside the tree is named in full
    let out = w.base.join("out.rs");
    std::fs::write(&out, "x\n".repeat(6000)).unwrap();
    let said = w.bash(&format!("cat {}", out.display()));
    let text = refusal(&said).expect("refused");
    assert!(
        text.contains(&format!("\n  {}: 12000 of", out.display())),
        "{text}"
    );
}

// Catches a refusal that leaves the builder to look for a Rust file's functions, one whose list outgrows its budget, and a list made of
// comments, of strings or of a file that is not Rust.
// Asserts BUILDER_CONTEXT_CAP.call_reads_barred.
#[test]
fn the_refusal_lists_a_rust_files_functions_with_their_lines() {
    let w = world("whole-functions", &["T06"], "");
    let pad = format!("// {}\n", "x".repeat(96)).repeat(85);
    let code = "pub(crate) fn first(a: u8) -> u8 {\n    a\n}\n\n// a fn of prose\nimpl X {\n    const fn inner(\n        b: u8,\n    ) {\n    }\n    fn owed(&self);\n    fn short() {}\n    let s = \"fn no\";\n}\ntype F = fn (u8);\n";
    put(&w.tree.join("src/a.rs"), &format!("{code}{pad}"));
    let ask = |cmd: &str| {
        let said = w.bash(&format!("cd {} && {cmd}", w.tree.display()));
        refusal(&said).expect("past the bar").to_string()
    };
    let text = ask("cat src/a.rs");
    assert!(
        text.contains("\nFunctions of src/a.rs: first 1-3, inner 7-10, owed 11-11, short 12-12\nFind the lines"),
        "{text}"
    );
    // many functions of long names, in the two most read of three files
    let long = "a_test_whose_name_is_a_sentence_of_the_kind_we_write_here_always";
    let many: String = (0..90).fold(String::new(), |mut folded, n| {
        let _ = writeln!(folded, "fn t{n}_{long}() {{\n    x();\n}}");
        folded
    });
    for name in ["m.rs", "n.rs", "o.rs"] {
        put(&w.tree.join("src").join(name), &many);
    }
    let text = ask("cat src/m.rs src/n.rs src/o.rs");
    assert_eq!(text.matches("\nFunctions of ").count(), 2, "{text}");
    assert!(
        text.contains("t0_a_test_whose_name_is_a_sentence_of_th 1-3,"),
        "{text}"
    );
    assert!(text.contains(" more: `grep -n 'fn ' src/m.rs`"), "{text}");
    assert!(text.chars().count() < 1_800, "{text}");
    // no Rust, no list; nor for a Rust file with no function
    put(&w.tree.join("src/a.md"), &format!("{code}{pad}"));
    file(&w, "src/none.rs", 120);
    for name in ["a.md", "none.rs"] {
        assert!(
            !ask(&format!("cat src/{name}")).contains("Functions of"),
            "{name}"
        );
    }
}

// Catches a reading that grows with the product of a command's braces or variables: the Perl script of S1833, which took the
// guard to 5 GB, and a name built from itself.
// Asserts BUILDER_CONTEXT_CAP.call_reads_barred.
#[test]
fn a_command_whose_words_multiply_is_read_within_bounds() {
    let w = world("whole-bounded", &["T06"], "");
    file(&w, "src/big.rs", 120);
    let script = include_str!("fixtures/s1833-perl-script.sh");
    let cwd = w.tree.display().to_string();
    assert!(read_of("Bash", &json!({ "command": script }), &cwd).len() < 100);
    let doubled = "p=$p$p; ".repeat(60);
    let crossed = "for q in $q$q$q; do ".repeat(20);
    let done = "; done".repeat(20);
    let tree = w.tree.display();
    for cmd in [
        format!("p=ab; {doubled}cat $p src/big.rs"),
        format!("for q in a b c; do {crossed}cat $q src/big.rs{done}; done"),
    ] {
        let said = w.bash(&format!("cd {tree} && {cmd}"));
        let text = refusal(&said).unwrap_or_else(|| panic!("refused: {cmd}"));
        assert!(text.contains("src/big.rs: 12000"), "{text}");
    }
}

// Catches a wildcard, or many braces beside each other, naming files without end: here ten links of a directory to itself, five parts
// deep, name 100,000.
// Asserts BUILDER_CONTEXT_CAP.call_reads_barred.
#[test]
fn a_command_is_read_as_a_bounded_number_of_files() {
    let w = world("whole-files", &["T06"], "");
    let links = w.tree.join("links");
    std::fs::create_dir_all(&links).unwrap();
    for n in 0..10 {
        std::os::unix::fs::symlink(".", links.join(format!("l{n}"))).unwrap();
    }
    assert_eq!(globbed(&links.join("*/*")).len(), 100);
    assert_eq!(globbed(&links.join("*/*/*/*/*")).len(), FILES);
    let cmd = format!("cat {}", "n{1..1000} ".repeat(11));
    let cwd = w.tree.display().to_string();
    assert_eq!(
        read_of("Bash", &json!({ "command": cmd }), &cwd).len(),
        FILES
    );
}
