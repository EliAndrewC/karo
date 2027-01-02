// The session claim map: a directory in the main checkout holding one file a session, named by the session's id, its text the tree
// the session works in. The clone-sync guard writes it and reads it for another live session's claim; the stall watchdog reads it too, all
// by the paths here. `scripts/hooks/lib/failed-open-log.sh`, which runs where no binary does, spells the same path, held by a test.

use std::path::{Path, PathBuf};

// The map, under the main checkout.
pub const DIR: &str = ".tooling/session-claims";

// The directory a claim is written in.
#[must_use]
pub fn dir(main: &Path) -> PathBuf {
    main.join(DIR)
}

// The file `name` of the map.
#[must_use]
pub fn file(main: &Path, name: &str) -> PathBuf {
    dir(main).join(name)
}

#[cfg(test)]
mod tests;
