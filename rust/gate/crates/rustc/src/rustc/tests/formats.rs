// The mark of the formatter on the phase lines, by which `make format-repeats` knows its runs: written by where it starts, so that no step's name and
// no caller can leave it off.

use std::path::Path;
use std::time::SystemTime;

use super::phases::phases;
use super::{dispatch, scratch, two_crates, world_with};
use crate::rustc::cargo;
use crate::rustc::phase::{left_format, stopped, wrote_with};

// Catches a run that bears no mark under another step's name, one laid on a line whose span does not hold it, one told twice, and one that no line
// told lost at the command's end.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn the_line_whose_span_holds_a_start_is_marked_whatever_its_name() {
    let (root, a, _) = two_crates();
    super::fakes::held(&root);
    let world = world_with(&root, "exit 0");
    let before = SystemTime::now();
    let line = |step: &str, began| wrote_with(&world, step, (began, 0), serde_json::Map::new());
    cargo(&world, &["fmt", "--check"], &a, &[]);
    line(
        "after",
        SystemTime::now() + std::time::Duration::from_secs(1),
    );
    line("tidying", before);
    line("format", before);
    cargo(&world, &["fmt", "--check"], &a, &[]);
    cargo(&world, &["fmt"], &a, &[]);
    stopped(&world, "stopped", &[&a])(&karo_os::steps::Ended {
        step: "stopped".to_owned(),
        span: (before, SystemTime::now()),
        code: 143,
        cut: true,
    });
    left_format(&world, 0);
    cargo(&world, &["fmt"], &a, &[]);
    left_format(&world, 1);
    let told: Vec<(String, String)> = phases(&root)
        .iter()
        .map(|l| {
            let of = |k: &str| l[k].as_str().unwrap_or_default().to_owned();
            (of("step"), of("formatter"))
        })
        .collect();
    let want = [
        ("after", ""),
        ("tidying", "asked"),
        ("format", ""),
        ("stopped", "wrote"),
        ("format", "wrote"),
    ];
    assert_eq!(told, want.map(|(s, f)| (s.to_owned(), f.to_owned())));
}

// Catches a run over the files of a hand-in that bears no mark, and one that writes told as one that only asks.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn a_format_of_files_is_marked_by_what_it_did() {
    let (root, ..) = two_crates();
    super::fakes::held(&root);
    super::fakes::commit(&root, "base");
    let words = ["format", "--file", "rust/a/src/lib.rs", "--check"].map(str::to_owned);
    for check in [true, false] {
        let world = world_with(&root, "exit 0");
        super::fakes::rustfmt(&world);
        dispatch(&world, &words[..if check { 4 } else { 3 }]);
    }
    let marks: Vec<String> = phases(&root)
        .iter()
        .map(|l| l["formatter"].as_str().unwrap_or_default().to_owned())
        .collect();
    assert_eq!(marks, ["asked", "wrote"]);
}

// The lines of the code under `at` that start the formatter past the two marked starts; tests and comments are none.
fn strays(at: &Path) -> Vec<String> {
    let known = [
        "let installed = toolchain.join(\"rustfmt\");",
        "\"rustfmt\".to_owned()",
        ".map(|c| c.join(\"rustfmt\"));",
        "let exe = rustfmt_exe(&world.path_dir);",
        "pub(super) fn rustfmt_exe(toolchain: &Path) -> String {",
        "let compiles = args.first() != Some(&\"fmt\");",
        "if args.first() == Some(&\"fmt\") {",
    ];
    let mut files = Vec::new();
    crate::rustc::rust_sources(at, &mut files);
    files.retain(|f| !f.ends_with("tests.rs") && !f.iter().any(|part| part == "tests"));
    let mut out = Vec::new();
    for file in files {
        let text = std::fs::read_to_string(file).unwrap();
        let starts = |l: &&str| {
            ["\"fmt\"", "rustfmt\"", "rustfmt_exe("]
                .iter()
                .any(|w| l.contains(w))
                && !l.starts_with("//")
                && !l.contains("cargo(world, &[\"fmt\"")
                && !known.contains(l)
        };
        out.extend(
            text.lines()
                .map(str::trim)
                .filter(starts)
                .map(str::to_owned),
        );
    }
    out
}

// Every `cargo fmt` is words handed to `cargo`, which `cargo_call` notes, and the one rustfmt is started by `fmtfile.rs`'s `rustfmt`. Catches the
// formatter started in another way in this crate, where every start of the checks stands, whose runs `make format-repeats` would not know.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
// SLOW: it reads every source of the crate, which is the thing it judges
#[test]
fn no_start_of_the_formatter_passes_its_mark_by() {
    let own = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    assert_eq!(strays(&own), Vec::<String>::new());
    let dir = scratch("formats-strays");
    let stray = "fn f() {\n    run(None, \"cargo\", &[\"fmt\"]);\n    Command::new(\"/x/rustfmt\");\n    rustfmt_exe(a);\n    // rustfmt_exe(b)\n}\n";
    std::fs::write(dir.join("a.rs"), stray).unwrap();
    assert_eq!(strays(&dir).len(), 3);
}
