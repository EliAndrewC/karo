// The one format of a task's code, at its hand-in: the files of code about to be committed go through `make format FILE=`'s own program, which
// runs the project's `format-files` where its `build.toml` is of another language (`rust/gate/crates/rustc/src/rustc/listed.rs`). Rust's own
// is the case below:
// which mends an assert's message as well (`rust/gate/crates/rustc/src/rustc/fmtfile.rs`). The commit then skips the formatting hook, which
// would run a second rustfmt over each.

use std::path::Path;

use karo_gate_core::Reply;
use karo_project::build::{Build, Kind};

use super::super::unfinished::lines;
use super::super::Land;
use super::{must, rerun, said, Hand};

// Whether every Rust file about to be committed is as a commit of this run already formatted it: a lost swap's carry applies that commit
// (`hand.sha`), and only a file `staging`'s move changed too is new to the formatting hook, a rustfmt a file.
// PROCESS: RUST_FORMATTED_ON_COMMIT.staged_formatted
fn formatted(hand: &Hand) -> Result<bool, String> {
    if !hand.carried {
        return Ok(false);
    }
    let diff = ["diff", "--cached", "--name-only", "--no-renames"];
    let ours = [&diff[..], &["--diff-filter=ACMR", "HEAD", "--", "*.rs"]].concat();
    let ours = lines(&must(&hand.tree, &ours)?);
    let since = [&diff[..], &[&hand.sha, "--", "*.rs"]].concat();
    let since = lines(&must(&hand.tree, &since)?);
    Ok(!ours.iter().any(|f| since.contains(f)))
}

// Whether a crate of `tree` owns `file`: a manifest above it holds a package. The program refuses a run that names a file no crate owns,
// such as a measurement's loose one.
fn owned(tree: &Path, file: &str) -> bool {
    let above = Path::new(file).ancestors().skip(1);
    let mut manifests = above.map(|d| tree.join(d).join("Cargo.toml"));
    manifests.any(|m| std::fs::read_to_string(m).is_ok_and(|t| t.contains("[package]")))
}

// The files of `staged` that the format takes: Rust that a crate owns, or in a project of another language what its settings call code.
fn taken(tree: &Path, mut staged: Vec<String>) -> Vec<String> {
    match Build::found(tree) {
        Ok(Some(build)) if !build.ours("test") => {
            staged.retain(|f| build.kind(f) == Some(Kind::Code));
        }
        _ => staged.retain(|f| f.ends_with(".rs") && owned(tree, f)),
    }
    staged
}

// What the format did.
pub(super) struct Format {
    // whether every file of code in the commit is formatted, so that the hook need not run
    pub(super) whole: bool,
    // what it says of the messages it mended, "" where it mended none
    pub(super) mended: String,
}

// PROCESS: RUST_FORMATTED_ON_COMMIT.once_at_commit
// PROCESS: COVERAGE_FLOOR_FULL.unrun_message_named
// The staged files of code formatted, their asserts' messages mended, and staged again. `Err` is the refusal where a file does not parse or
// holds a message no mend reaches: the landing's coverage would refuse it, with every other task of the batch waiting. Where the program
// cannot answer (a tree with no launcher or no build), the hook formats, as at any other commit.
pub(super) fn format(hand: &Hand) -> Result<Result<Format, Reply>, String> {
    let mut done = Format {
        whole: formatted(hand)?,
        mended: String::new(),
    };
    if done.whole {
        return Ok(Ok(done));
    }
    let diff = ["diff", "--cached", "--name-only", "--no-renames"];
    let ours = [&diff[..], &["--diff-filter=ACMR", "HEAD", "--"]].concat();
    let files = taken(&hand.tree, lines(&must(&hand.tree, &ours)?));
    if files.is_empty() {
        return Ok(Ok(done));
    }
    let own = Land::own_tools(&hand.tree, karo_gate_land_filing::file_staged::file_rows);
    own.export("KARO_GATE_AS_BUILT", "1");
    // where there is no build, none is made: the hook formats
    own.export("KARO_GATE_NO_BUILD", "1");
    let gate = own.gate();
    let mut cmd = vec![gate.as_str(), "rust", "format"];
    cmd.extend(files.iter().flat_map(|f| ["--file", f.as_str()]));
    let (code, told) = own.run(&cmd, &[]).unwrap_or((2, String::new()));
    let ours = told.lines().any(|l| l.starts_with("rust-checks: "));
    if code == 1 && ours {
        let (tree, base) = (hand.tree.display(), Hand::short(&hand.base));
        let left = |l: &&str| !l.contains(": format on ");
        let left: Vec<&str> = told.lines().filter(left).collect();
        return Ok(Err(said(format!("hand-in: refused by the format - nothing committed, the work applied onto {tree}'s base {base} uncommitted; mend each, run make builder-checks for its crate, then run it again ({}):\n  {}\n", rerun(hand), left.join("\n  ")), 2)));
    }
    if code == 0 {
        let add = ["add", "--"].into_iter();
        let add: Vec<&str> = add.chain(files.iter().map(String::as_str)).collect();
        must(&hand.tree, &add)?;
        let mends = |l: &&str| l.starts_with("rust-checks: ") && l.contains(" assert ");
        done.whole = true;
        for line in told.lines().filter(mends) {
            done.mended += &format!("{line}\n");
        }
    }
    Ok(Ok(done))
}
