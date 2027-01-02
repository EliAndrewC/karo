// The `--root` that a check over a whole tree takes.

use std::path::Path;

use super::Outcome;

// PROCESS: CHECK_PROVEN_TO_FIRE.subjects_counted
// The tree a check's `--root` names, `root` where none is given; the refusal of one that is not there, which holds no fault to find, and
// of another project's, since a check reads its project's names from the current folder.
pub(super) fn named_root<'a>(args: &'a [String], root: &'a Path) -> Result<&'a Path, Outcome> {
    let at = args.iter().position(|a| a == "--root");
    let Some(given) = at.and_then(|at| args.get(at + 1)) else {
        return Ok(root);
    };
    match karo_gate_core::record::args::given_root(given) {
        Ok(_) if karo_project::here().are_another_s(Path::new(given)) => Err(Outcome::refuse(
            format!("--root {given}: another project than the current folder's, whose names this check would judge it by - run it from inside {given}\n"),
        )),
        Ok(_) => Ok(Path::new(given)),
        Err(said) => Err(Outcome {
            stdout: said.stdout,
            stderr: said.stderr,
            code: said.code,
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::Path;

    // Asserts CHECK_PROVEN_TO_FIRE.subjects_counted.
    // Catches a mistyped root read as a tree with no fault in it.
    #[test]
    fn a_check_asked_of_a_root_that_is_not_there_is_refused() {
        for name in [
            "coverage-marks",
            "guard-deps",
            "pipe-race",
            "rust-tooling",
            "audit-register",
        ] {
            let words = [name, "--root", "/nonexistent/at/all"].map(str::to_owned);
            let said = super::super::tests::cli(&words, Path::new("/nonexistent"));
            assert_eq!((said.code, said.stdout.as_str()), (1, ""), "{name}");
            assert!(said.stderr.starts_with("FileNotFoundError"), "{name}");
        }
    }

    // Catches another project's tree judged by the current folder's names.
    // Asserts CHECK_PROVEN_TO_FIRE.subjects_counted.
    #[test]
    fn a_check_asked_of_another_project_s_tree_is_refused() {
        let dir = crate::checks::tests::repo("named-root-other");
        let names = "[folders]\ndata = \"elsewhere\"\n";
        crate::checks::tests::put(&dir, karo_project::FILE, names);
        let at = dir.to_string_lossy().into_owned();
        for name in ["tree-scans", "rust-tooling"] {
            let words = [name, "--root", &at].map(str::to_owned);
            let said = super::super::tests::cli(&words, Path::new("/nonexistent"));
            assert_eq!((said.code, said.stdout.as_str()), (1, ""), "{name}");
            assert!(said.stderr.contains("run it from inside"), "{name}");
        }
    }
}
