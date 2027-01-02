// A filing that would leave a source file past the 1,000-line bar is refused, `staging` unmoved.

use karo_gate_core::ci::fixtures::{git, put};

use super::super::super::branches::STAGING;
use super::{World, UNSET};

const TOOL: &str = "rust/tool.rs";

// The clone's setting of where the bar is asked.
fn asked_at(w: &World, place: &str) {
    let list = r#"{"line-bar-at": {"takes": ["hand-in", "promotion", "validation"], "default": "validation"}}"#;
    put(&w.root, ".settings/knobs.json", list);
    let record = format!(r#"{{"line-bar-at": {{"state": "{place}"}}}}"#);
    karo_os::testkit::knobs::write(&w.root, &record);
}

// `n` lines of Rust, the first line `first`.
fn lines(first: &str, n: usize) -> String {
    format!("{first}\n{}", "// a line\n".repeat(n - 1))
}

// SLOW: a whole filing is run twice on a repository held in memory.
// A hand fix that grows a file past the bar would turn a whole promotion red after its builds. The refusal names the file and its
// length; a file past the bar that `staging` holds already and the filing leaves alone is no part of it; at the bar the filing goes.
// Asserts FILE_LINE_CAP.filing_asked.
#[test]
fn a_filing_that_leaves_a_source_file_past_the_line_bar_is_refused_and_one_at_the_bar_files() {
    let w = World::new("file-staged-scale", UNSET);
    asked_at(&w, "hand-in");
    put(&w.root, "rust/older.rs", &lines("// older", 1_200));
    git(&w.root, &["add", "-A"]);
    git(&w.root, &["commit", "-qm", "an older long file"]);
    git(&w.root, &["update-ref", *STAGING, "HEAD"]);
    let tip = w.rev(*STAGING);
    put(&w.root, TOOL, &lines("// tool", 1_032));
    let said = w.filed_answered("a hand fix", &[TOOL]);
    assert_eq!(said.code, 1, "{}", said.stdout);
    for part in [
        "file-staged: STOPPED - refs/heads/staging unmoved",
        "rust/tool.rs is 1032 lines (+32 past the bar)",
        "make file-staged MSG=\"<subject>\" again",
    ] {
        assert!(said.stderr.contains(part), "{part}\n{}", said.stderr);
    }
    assert!(!said.stderr.contains("older.rs"), "{}", said.stderr);
    assert_eq!(w.rev(*STAGING), tip);
    put(&w.root, TOOL, &lines("// tool", 1_000));
    let said = w.filed_answered("split", &[TOOL]);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert_ne!(w.rev(*STAGING), tip);
    // the line bar and the audit register look for the tree's new files once between them
    let _ = karo_base::untracked::scans();
    let stops = super::super::stopping(&w.root, &tip, &w.rev(*STAGING)).unwrap();
    assert!(stops.is_ok());
    assert_eq!(karo_base::untracked::scans(), 1);
}

// SLOW: a whole filing is run over two sides, on a repository held in memory.
// Two sides that each grow a file within the bar and pass it only together: the merged file is judged, not the clone's.
// Asserts FILE_LINE_CAP.filing_asked.
#[test]
fn a_file_past_the_bar_only_once_merged_with_staging_s_is_refused() {
    let w = World::new("file-staged-scale-merged", UNSET);
    asked_at(&w, "hand-in");
    put(&w.root, TOOL, &lines("// tool", 900));
    git(&w.root, &["add", "-A"]);
    git(&w.root, &["commit", "-qm", "the tool"]);
    let base = w.rev("HEAD");
    // `staging` adds 60 lines at the head
    let grown = format!("{}{}", "// theirs\n".repeat(60), lines("// tool", 900));
    put(&w.root, TOOL, &grown);
    git(&w.root, &["commit", "-qam", "theirs"]);
    git(&w.root, &["update-ref", *STAGING, "HEAD"]);
    git(&w.root, &["reset", "-q", "--hard", &base]);
    let tip = w.rev(*STAGING);
    // the clone adds 60 at the foot
    let mine = format!("{}{}", lines("// tool", 900), "// mine\n".repeat(60));
    put(&w.root, TOOL, &mine);
    let said = w.filed_answered("mine", &[TOOL]);
    assert_eq!(said.code, 1, "{}", said.stdout);
    assert!(
        said.stderr.contains("rust/tool.rs is 1020 lines"),
        "{}",
        said.stderr
    );
    assert_eq!(w.rev(*STAGING), tip);
}

// SLOW: a whole filing is run on a repository held in memory.
// Would catch a filing refused for a long file where the setting leaves the bar to validation.
// Asserts FILE_LINE_CAP.place_is_a_setting.
#[test]
fn a_long_file_is_filed_where_the_bar_is_asked_at_validation() {
    let w = World::new("file-staged-scale-later", UNSET);
    put(&w.root, TOOL, &lines("// tool", 1_032));
    let said = w.filed_answered("a hand fix", &[TOOL]);
    assert_eq!(said.code, 0, "{}", said.stderr);
}
