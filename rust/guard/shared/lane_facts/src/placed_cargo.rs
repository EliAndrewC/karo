// The `cargo` of ours that stands ahead of the account's on the `PATH` of a session the project starts (`scripts/gates/placed/cargo`): a
// build that a script or a scratch copy starts by that name takes a compiler place, and stopping it ends its compilers. The make-only
// guard reads the command alone, never a script it runs, and a replay's runs have no guard at all (S3448).
// PROCESS: COMPILER_PLACES_SHARED.every_cargo_joins

use std::ffi::OsString;
use std::path::{Path, PathBuf};

// Its folder in a tree.
pub const DIR: &str = "scripts/gates/placed";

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
    use super::ahead;
    use std::path::Path;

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
