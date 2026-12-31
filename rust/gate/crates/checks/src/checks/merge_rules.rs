// `karo-gate check merge-rules --delta ROOT`, a step of `make builder-checks` where the work adds a file: each file it adds has a rule by which
// two versions of it are merged, or a reason that none is needed (`karo_gate_core::merge_rules`). It compiles nothing and reads the names of
// the added files alone, a moved file's new name among them, and the two lists from the tree. The base is the hand-in's (`KARO_DELTA_BASE`),
// else the merge base with `develop`. A file that stood at the base is another change's; `land_carry`'s tests hold every file at promotion.
// PROCESS: CHECK_RUN_AT_LATEST_STAGE.merge_rules_in_builder

use std::fmt::Write as _;
use std::path::Path;

use karo_gate_core::merge_rules::{unruled, REASONS};

use super::{git_z, Outcome};

// The name the runs of `cli` are recorded under in the `usage_log`.
pub(super) const USAGE_LOG_TOOL: &str = "check-merge-rules";
const USAGE: &str = "usage: karo-gate check merge-rules --delta ROOT\n";

// The files the change since `base` adds, each that is there now and is no link, which holds a path alone; None where git cannot say. As in
// `make_lists`, the tree a builder's checks have read holds the files new to git, and only with no such reading is the disk asked.
fn added(root: &Path, base: &str) -> Option<Vec<String>> {
    let since = karo_base::untracked::since(root, base);
    let mut args = vec![
        "diff",
        "--no-renames",
        "--diff-filter=A",
        "--name-only",
        "-z",
    ];
    args.extend(since.iter().map(String::as_str));
    let mut out = git_z(root, &args)?;
    if since.len() == 1 {
        out.extend(karo_base::untracked::files(root)?);
    }
    out.retain(|p| {
        let at = root.join(p).symlink_metadata();
        at.is_ok_and(|m| !m.is_symlink())
    });
    Some(out)
}

pub(super) fn cli(args: &[String]) -> Outcome {
    let root = match args {
        [flag, root] if flag == "--delta" => Path::new(root),
        _ => return Outcome::usage(USAGE),
    };
    let base = Some(karo_gate_core::delta_base::of(root))
        .filter(|b| !b.is_empty())
        .unwrap_or_else(|| "HEAD".to_owned());
    let Some(added) = added(root, &base) else {
        return Outcome::refuse(format!(
            "check-merge-rules: git could not say which files the change since {base} adds\n"
        ));
    };
    let paths: Vec<&str> = added.iter().map(String::as_str).collect();
    match unruled(root, &paths) {
        Ok(None) => Outcome::out(format!(
            "check-merge-rules: this project keeps no {REASONS}, so nothing was asked\n"
        )),
        Ok(Some(none)) if none.is_empty() => Outcome::out(format!(
            "check-merge-rules: {} file(s) added, each with a merge rule or a reason for none\n",
            paths.len()
        )),
        Ok(Some(found)) => {
            let mut said = String::new();
            for path in found {
                let _ = writeln!(said, "check-merge-rules: {path}: a new file with no rule for merging two versions of it");
            }
            let _ = writeln!(said, "For each, add one line. A person writes it, or it is written once: `\"<path>\"` in {REASONS}, under the reason that fits or a new one. Commands append lines to it: `<path> merge=union` in .gitattributes. A command writes it as records under keys: `<path> merge=keyed` there, and its kind in rust/gate/crates/land_carry/src/carry/keyed.rs.");
            Outcome::refuse(said)
        }
        Err(why) => Outcome::refuse(format!("check-merge-rules: {why}\n")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::checks::tests::{commit, put, reading, repo};

    fn asked(root: &Path) -> Outcome {
        cli(&["--delta".to_owned(), root.display().to_string()])
    }

    // Would catch the fault of check-5085 and check-5089 handed in: a file added with neither a rule nor a reason; and a builder refused for a
    // file that stood before the change, or a link.
    // Asserts CHECK_RUN_AT_LATEST_STAGE.merge_rules_in_builder.
    #[test]
    fn a_file_the_change_adds_is_asked_for_its_rule_and_one_that_stood_is_not() {
        let dir = repo("merge-rules-delta");
        put(&dir, REASONS, "{\"a person's\": [\"LICENSE\"]}");
        put(&dir, "stood.bin", "a\n");
        commit(&dir);
        put(&dir, "stood.bin", "b\n");
        put(&dir, "LICENSE", "a\n");
        std::os::unix::fs::symlink("stood.bin", dir.join("link.bin")).unwrap();
        let green =
            "check-merge-rules: 1 file(s) added, each with a merge rule or a reason for none\n";
        assert_eq!(asked(&dir).stdout, green);
        put(&dir, "scripts/gates/any-tree.mk", "a\n");
        let got = asked(&dir);
        assert_eq!((got.code, got.stdout.as_str()), (1, ""));
        let first = "check-merge-rules: scripts/gates/any-tree.mk: a new file with no rule for merging two versions of it\nFor each, add one line. ";
        assert!(got.stderr.starts_with(first), "{}", got.stderr);
        // by the reading of the tree handed on: the same answer, and the disk not scanned
        let told = reading(&dir);
        let _ = karo_base::untracked::scans();
        let by_read = karo_base::untracked::given(&told, || asked(&dir));
        assert_eq!((by_read.code, &by_read.stderr), (1, &got.stderr));
        assert_eq!(karo_base::untracked::scans(), 0);
        // the line the refusal names, added in the tree
        let mended = "{\"a person's\": [\"LICENSE\", \"scripts/gates/any-tree.mk\"]}";
        put(&dir, REASONS, mended);
        assert_eq!(asked(&dir).code, 0);
    }

    // Would catch a project with no such list refused for each file it adds, and a list or a change that cannot be read passed.
    // Asserts CHECK_RUN_AT_LATEST_STAGE.merge_rules_in_builder.
    #[test]
    fn a_project_with_no_list_is_asked_nothing_and_what_cannot_be_read_is_refused() {
        let dir = repo("merge-rules-none");
        let got = asked(&dir);
        let unsaid =
            "check-merge-rules: git could not say which files the change since HEAD adds\n";
        assert_eq!((got.code, got.stderr.as_str()), (1, unsaid));
        put(&dir, "a.md", "a\n");
        commit(&dir);
        put(&dir, "new.bin", "a\n");
        let got = asked(&dir);
        assert_eq!(got.code, 0);
        assert!(got.stdout.contains(&format!("keeps no {REASONS}")));
        put(&dir, REASONS, "[]");
        let got = asked(&dir);
        assert_eq!(got.code, 1);
        assert!(got.stderr.starts_with("check-merge-rules: rust/gate/"));
        assert_eq!(cli(&["--delta".to_owned()]).code, 2);
        assert_eq!(cli(&["--all".to_owned(), ".".to_owned()]).code, 2);
    }
}
