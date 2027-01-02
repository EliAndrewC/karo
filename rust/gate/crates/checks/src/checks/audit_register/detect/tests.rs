// The readers of the delta's items on text: the landing's steps as they stand in the tree, and `git grep`'s lines.

use std::path::Path;

// Would catch a landing step written in this repository in a form its reader takes no name from: nothing would then ask an entry for it.
// Asserts MECHANISM_ARRIVES_WITH_AUDIT.landing_step.
#[test]
fn each_landing_steps_reader_finds_the_steps_that_stand_in_the_tree() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../..");
    for &(path, opener, kind) in super::STEPS {
        let text = std::fs::read_to_string(root.join(path)).unwrap();
        let names = super::step_names(&text, opener);
        assert!(names.len() > 1, "{kind}: {names:?}");
    }
    for (name, file) in [("push", "lib.rs"), ("carry", "carry_done.rs")] {
        let path = root.join("rust/gate/crates/land_run/src").join(file);
        let names = super::phase_names(&std::fs::read_to_string(path).unwrap());
        assert!(names.iter().any(|n| n == name), "{name}: {names:?}");
    }
    let one = "const GATES: [&str; 2] = [\"a.sh\", \"b.sh\"];\nconst X: &str = \"c.sh\";\n";
    assert_eq!(super::step_names(one, "const GATES").len(), 2);
    // a project's list in its settings, in any spelling of its key; the next list's names are no gates
    for key in ["push-gates = ", "push-gates=", "'push-gates'  =  "] {
        let theirs =
            format!("[lists]\n{key}[\n  'a.sh', # \"c.sh\"\n]\nderived-targets = [\"b\"]\n");
        let said = super::step_names(&theirs, super::PUSH_GATES);
        assert_eq!(said, ["a.sh".to_owned()].into(), "{key}");
    }
}

// `git grep`'s lines read to each constant's first file, at a revision (its `<rev>:` stripped) and in the tree.
// Asserts MECHANISM_ARRIVES_WITH_AUDIT.adder_named_last.
#[test]
fn a_constants_file_is_read_from_git_greps_lines() {
    let at = super::const_files(
        "abc:rust/gate/a.rs:const TRIES: usize = 3;\nabc:rust/gate/b.rs:const TRIES: usize = 4;\nno colon\nabc:rust/gate/c.rs:const NAME: &str = \"x\";\n",
        Some("abc"),
    );
    assert_eq!(at.len(), 1);
    assert_eq!(at["TRIES"], "rust/gate/a.rs");
    let tree = super::const_files("rust/gate/d.rs:pub const MAX_WAIT_SECS: u64 = 9;\n", None);
    assert_eq!(tree["MAX_WAIT_SECS"], "rust/gate/d.rs");
}

// Catches an agent file linked to another project's read as this one's own at a revision.
// Asserts MECHANISM_ARRIVES_WITH_AUDIT.agent_file.
#[test]
fn a_link_to_a_full_path_leads_out_at_a_revision_too() {
    use std::os::unix::process::ExitStatusExt;
    let before = karo_os::spawn::answering(None);
    let given = |cmd: &std::process::Command, _: &str| {
        let tree = cmd.get_args().any(|a| a == "ls-tree");
        let said: &[u8] = if tree {
            b"120000 blob 0\ta.md"
        } else {
            b"/elsewhere/a.md"
        };
        Some(std::process::Output {
            status: std::process::ExitStatus::from_raw(0),
            stdout: said.to_vec(),
            stderr: Vec::new(),
        })
    };
    karo_os::spawn::answering(Some(std::rc::Rc::new(given)));
    let root = std::path::Path::new("/reached/nowhere");
    let out = super::leads_out(root, &super::Head::Rev("HEAD"), "a.md");
    karo_os::spawn::answering(before);
    assert!(out);
}
