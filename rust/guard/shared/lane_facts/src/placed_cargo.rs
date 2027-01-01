// The `cargo` of ours that stands ahead of the account's on the `PATH` of a session the project starts (`scripts/gates/placed/cargo`): a
// build that a script or a scratch copy starts by that name takes a compiler place, and stopping it ends its compilers. The make-only
// guard reads the command alone, never a script it runs, and a replay's runs have no guard at all (S3448).
//
// Beside it stand the `python3` and `node` that hold a script of an agent's own to its memory bound (`own-script`, S3504).
//
// A cargo called by its full path, or by a crate's test, never meets it. Cargo reads a compiler wrapper from the environment by whatever name
// it was called, so those compiles take their places by `scripts/gates/rustc-placed.sh` ([`wrapper`], S3489).
// PROCESS: COMPILER_PLACES_SHARED.every_cargo_joins

use std::ffi::OsString;
use std::path::{Path, PathBuf};

// Its folder in a tree.
pub const DIR: &str = "scripts/gates/placed";

// The wrapper of a cargo that took no place, and the variable that names it to cargo: not `RUSTC_WRAPPER`, which stands over it, so that a
// build with a wrapper of its own keeps that.
const WRAPPER: &str = "scripts/gates/rustc-placed.sh";
pub const WRAPS: &str = "CARGO_BUILD_RUSTC_WRAPPER";

// [`WRAPS`] and the wrapper of `tree`; none in a tree without it, where cargo would find no compiler.
#[must_use]
pub fn wrapper(tree: &Path) -> Option<(&'static str, PathBuf)> {
    let at = tree.join(WRAPPER);
    at.exists().then_some((WRAPS, at))
}

// `path`, or the system's own where there is none, with the folder of `tree` ahead; in a tree without one, as another project's is, that of the
// tools' kept build, or what its agents start would have no bound and no place.
// PROCESS: MEMORY_BOUGHT_WITH_TIME.own_script_bounded
//
// # Errors
//
// A tree whose path holds the separator, which no `PATH` can name.
pub fn ahead(tree: &Path, path: Option<OsString>) -> Result<OsString, String> {
    let rest = path.unwrap_or_else(|| "/usr/local/bin:/usr/bin:/bin".into());
    let cargo = karo_os::kept_build::script(tree, &format!("{DIR}/cargo"));
    let all: Vec<PathBuf> = cargo
        .parent()
        .map(Path::to_path_buf)
        .into_iter()
        .chain(std::env::split_paths(&rest))
        .collect();
    std::env::join_paths(all).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::{ahead, wrapper, DIR};
    use std::path::Path;

    // Catches a session whose cargo, called by its full path, compiles outside the places, and a tree without the wrapper told of one.
    // Asserts COMPILER_PLACES_SHARED.every_cargo_joins.
    #[test]
    fn the_wrapper_is_named_to_cargo_where_the_tree_has_it() {
        let t = karo_os::tempdir::TempDir::new("placed-wrapper");
        assert_eq!(wrapper(t.path()), None);
        let at = t.path().join("scripts/gates/rustc-placed.sh");
        std::fs::create_dir_all(at.parent().unwrap()).unwrap();
        std::fs::write(&at, "").unwrap();
        assert_eq!(wrapper(t.path()), Some(("CARGO_BUILD_RUSTC_WRAPPER", at)));
    }

    // Catches a session whose scripts find the account's cargo first, and so compile outside the places.
    // Asserts COMPILER_PLACES_SHARED.every_cargo_joins.
    #[test]
    fn the_placed_cargo_stands_first_on_the_path() {
        let t = karo_os::tempdir::TempDir::new("placed-first");
        let own = |tree: &Path| {
            std::fs::create_dir_all(tree.join(DIR)).unwrap();
            std::fs::write(tree.join(DIR).join("cargo"), "").unwrap();
            tree.join(DIR).display().to_string()
        };
        let placed = own(t.path());
        let got = ahead(t.path(), Some("/a:/b".into())).unwrap();
        assert_eq!(got, format!("{placed}:/a:/b").as_str());
        let got = ahead(t.path(), None).unwrap();
        assert_eq!(
            got,
            format!("{placed}:/usr/local/bin:/usr/bin:/bin").as_str()
        );
        own(&t.path().join("a:b"));
        assert!(ahead(&t.path().join("a:b"), None).is_err());
    }

    // Catches another project's agents, whose trees hold no folder of ours, left with no bound: a folder that is not there named first.
    // Asserts MEMORY_BOUGHT_WITH_TIME.own_script_bounded.
    #[test]
    fn a_tree_without_the_folder_has_the_kept_build_s() {
        let t = karo_os::tempdir::TempDir::new("placed-none");
        let (tree, build) = (t.path().join("tree"), t.path().join("build"));
        std::fs::create_dir_all(tree.join(DIR)).unwrap();
        std::fs::write(tree.join(DIR).join("cargo"), "").unwrap();
        karo_os::testkit::tools_elsewhere(&tree, &build);
        let got = ahead(&tree, Some("/a".into())).unwrap();
        assert_eq!(got, format!("{}:/a", build.join(DIR).display()).as_str());
    }
}
