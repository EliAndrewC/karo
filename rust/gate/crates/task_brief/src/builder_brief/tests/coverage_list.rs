use karo_gate_core::ci::fixtures::{git, put};

use super::super::coverage_list;
use super::{common_of, world};

// Asserts COVERAGE_FLOOR_FULL.own_lines_own_tests.
// Catches a list handed out under the numbers it was read at, or cut to the wrong crates, and a coverage task briefed without it.
#[test]
fn a_coverage_task_is_briefed_with_its_list_carried_to_the_trees_head() {
    let (_dir, root) = world("brief-coverage");
    let src = "fn f() {\n    one();\n    two();\n    let g = v.map(|x| x);\n}\n";
    for home in ["rust/a", "rust/a/nested", "rust/b"] {
        put(&root, &format!("{home}/Cargo.toml"), "[package]\n");
        put(&root, &format!("{home}/src/lib.rs"), src);
    }
    put(&root, "rust/a/src/m.rs", src);
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "read here"]);
    let read = git(&root, &["rev-parse", "HEAD"]);
    // a commit between the reading and the list moves the lines, and the list is committed after it
    put(&root, "rust/a/src/lib.rs", &format!("// one\n{src}"));
    git(&root, &["commit", "-qam", "moved before the list"]);
    let list = "specs/owed.txt";
    put(
        &root,
        list,
        &(format!("# Lines, at {} with mends:\n", read.trim())
            + "## rust/a 3\n  rust/a/src/lib.rs (3): 2, 3, 4\n  rust/a/nested/src/lib.rs (1): 2\n  rust/b/src/lib.rs (1): 2\n/karo/.worktrees/b2/rust/a/src/gone.rs - lines no test reaches: 7\n  rust/a/src/m.rs (1): 3\n"),
    );
    // the list's own commit mends a file before its line is read
    put(&root, "rust/a/src/m.rs", &format!("// mend\n{src}"));
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "the list"]);
    // two lines added above, and line 3 rewritten
    let now = "// one\n// two\n".to_owned() + &src.replace("two()", "three()");
    put(&root, "rust/a/src/lib.rs", &now);
    git(&root, &["commit", "-qam", "moved"]);
    let task = "specs/open/features/9001-x/tasks/F9001.T01.md";
    let text = std::fs::read_to_string(root.join(task)).unwrap();
    let text = text.replacen("\n---\n", "\ncoverage: yes\n---\n", 1)
        + &format!("\nThe lines: {list} (read before), crates rust/a.\n");
    put(&root, task, &text);
    let common = common_of(&root);
    let out = coverage_list::line(&root, &common, "9001", "T01,T02");
    let file = common.join("karo-coverage/9001-T01.md");
    // T02 is no coverage work and gets no line
    let line = format!(
        "LIST: {} - today's lines and code; start from it, no coverage run.\n",
        file.display()
    );
    assert_eq!(out, line);
    let got = std::fs::read_to_string(&file).unwrap();
    assert!(got.contains("3 listed, 2 dropped"), "{got}");
    let want = "  ~ rust/a/src/lib.rs\n  ~ in f:\n  ~ 4 [not run] one();\n  ~ 6 [not run, holds a closure] let g = v.map(|x| x);\n  ~ rust/a/src/m.rs\n  ~ in f:\n  ~ 3 [not run] one();\n";
    assert!(got.ends_with(want), "{got}");
    // a task that names a list that is not there gets no line
    let text = std::fs::read_to_string(root.join(task)).unwrap();
    put(&root, task, &text.replace(list, "specs/none.txt"));
    assert_eq!(coverage_list::line(&root, &common, "9001", "T01"), "");
    // a list that cannot be written is said, and the task's own is named
    put(&root, task, &text);
    std::fs::remove_dir_all(common.join("karo-coverage")).unwrap();
    std::fs::write(common.join("karo-coverage"), "").unwrap();
    let out = coverage_list::line(&root, &common, "9001", "T01");
    assert!(out.starts_with("LIST: not written ("), "{out}");
}
