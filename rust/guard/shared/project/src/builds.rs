// Where a project's builds go, and what its compilers' processes are called: `builds` of `[folders]` and `compilers` of `[lists]` in its
// `names.toml`. Either may be left out: a project that names no folder has none to sweep, to place on a drive or to take away with a tree.
//
// THEY STAND WITH THE NAMES, not in `build.toml` with the commands: a build of the tools made before a key refuses that whole file for it, so
// each tree with the new line would have been refused at its hand-in until every kept build was made again. A name nobody knows is passed over.
//
// The tools' own programs are built where their launchers say ([`TOOLS`]), whatever the project names.
// PROCESS: DISK_SWEPT_BY_AGE.only_under_root

use std::path::{Component, Path, PathBuf};

use super::{here, Kept, Names};

// The folder the launchers build the tools in, from the account's home (`scripts/gates/karo-gate.sh`, `scripts/hooks/karo-guard.sh`): one
// folder a tree there, as in a project's own.
pub const TOOLS: &str = ".cache/l7r-cargo-target";
// The folder of a project that names none, for a reader that needs a path: nothing is there, and nobody can make it.
pub const NOWHERE: &str = "/no-name-given/folders.builds";

// The folder that `names` gives, from the account's home. One that is the home itself, or leads out of it, is said and taken for none: the
// sweeps remove what stands in it.
fn folder(names: &Names) -> Option<String> {
    let folder = names.folder_kept("builds")?;
    let mut parts = Path::new(&folder).components();
    if !folder.is_empty() && parts.all(|p| matches!(p, Component::Normal(_))) {
        return Some(folder);
    }
    eprintln!(
        "`builds` of [folders] is passed over, mend it: `{folder}` is no folder under the home"
    );
    None
}

// The folder under `home` that the project's builds go in, one folder a tree; none where it names none.
#[must_use]
pub fn named(home: &Path) -> Option<PathBuf> {
    static FOLDER: Kept<Option<String>> = Kept::new(|| folder(here()));
    FOLDER.as_ref().map(|f| home.join(f))
}

// The same, [`NOWHERE`] where it names none.
#[must_use]
pub fn or_nowhere(home: &Path) -> PathBuf {
    named(home).unwrap_or_else(|| PathBuf::from(NOWHERE))
}

// The same, the tools' own where it names none: for the Rust checks, which build somewhere always, and for a guard, which would else let
// through what it is there to refuse.
#[must_use]
pub fn or_tools(home: &Path) -> PathBuf {
    named(home).unwrap_or_else(|| home.join(TOOLS))
}

// What the processes of its builds are called, as `/proc/<pid>/comm` has them.
#[must_use]
pub fn compilers() -> &'static [String] {
    static COMPILERS: Kept<Vec<String>> = Kept::new(|| here().list_kept("compilers"));
    &COMPILERS
}

#[cfg(test)]
mod tests;
