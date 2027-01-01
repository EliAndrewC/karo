// The `cargo` of ours that stands ahead of the account's on the `PATH` of a session the project starts (`scripts/gates/placed/cargo`): a
// build that a script or a scratch copy starts by that name takes a compiler place, and stopping it ends its compilers. The make-only
// guard reads the command alone, never a script it runs, and a replay's runs have no guard at all (S3448).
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

// `path`, or the system's own where there is none, with the folder of `tree` ahead. In a tree without the folder the shell passes it over.
//
// # Errors
//
// A tree whose path holds the separator, which no `PATH` can name.
pub fn ahead(tree: &Path, path: Option<OsString>) -> Result<OsString, String> {
    let rest = path.unwrap_or_else(|| "/usr/local/bin:/usr/bin:/bin".into());
    let all: Vec<PathBuf> = std::iter::once(tree.join(DIR))
        .chain(std::env::split_paths(&rest))
        .collect();
    std::env::join_paths(all).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::{ahead, wrapper};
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
        let got = ahead(Path::new("/w/b2"), Some("/a:/b".into()));
        assert_eq!(got, Ok("/w/b2/scripts/gates/placed:/a:/b".into()));
        let got = ahead(Path::new("/w"), None).unwrap();
        assert_eq!(got, "/w/scripts/gates/placed:/usr/local/bin:/usr/bin:/bin");
        assert!(ahead(Path::new("/a:b"), None).is_err());
    }
}
