// PROCESS: `POOL_TREES_KEPT_BUSY.runner_dispatches`
// A LIGHT BUILDER'S SEARCHES, THEIR MEMORY CAPPED. A builder of documents or measurements searches over the whole record. On 2026-12-22 one
// pattern of a `grep` took 2.7 GB, and the memory guard killed other sessions' work. So a builder started in a light tree finds a `grep` of
// the lane's own ahead on its `PATH`, which holds the program to a bound of address space: past it the search fails by itself, with an error
// its builder reads, and nothing else is touched. Its scripts are bounded as every agent's are, by `scripts/gates/placed/own-script` (S3504).
//
// The program is written here as the builder is started, into [`DIR`] of the lane's directory, so that it can be neither missing nor behind.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

// Their directory, in the lane's.
pub const DIR: &str = "capped";
// Each by name, the program it runs and its bound in KiB: 1 GiB for a search.
// PROCESS: `POOL_TREES_KEPT_BUSY.runner_dispatches`
const PROGRAMS: [(&str, &str, u32); 1] = [("grep", "/usr/bin/grep", 1_048_576)];

// The `PATH` of a builder started in `tree` whose starter's is `path`: the tree's placed cargo ahead (`karo_lane_facts::placed_cargo`), and in
// a light tree the capped programs before it.
//
// # Errors
//
// A program that cannot be written.
pub fn path(common: &Path, tree: &Path, path: Option<OsString>) -> Result<OsString, String> {
    let rest = karo_lane_facts::placed_cargo::ahead(tree, path)?;
    if !karo_text::builder_pool::is_light(tree) {
        return Ok(rest);
    }
    let dir = karo_text::names::lane_dir(common).join(DIR);
    written(&dir).map_err(|e| format!("its capped programs could not be written: {e}"))?;
    let all = std::iter::once(dir).chain(std::env::split_paths(&rest).collect::<Vec<PathBuf>>());
    std::env::join_paths(all).map_err(|e| e.to_string())
}

// Each program written into `dir` where it is not there as it should be.
fn written(dir: &Path) -> std::io::Result<()> {
    use std::os::unix::fs::PermissionsExt as _;
    std::fs::create_dir_all(dir)?;
    // the lane's own of before S3504 stand here yet, ahead of the placed ones, with their wider bound
    for old in ["python3", "python"] {
        let _ = std::fs::remove_file(dir.join(old));
    }
    for (name, program, kib) in PROGRAMS {
        let at = dir.join(name);
        let text = format!("#!/bin/sh\nulimit -v {kib}\nexec {program} \"$@\"\n");
        if std::fs::read_to_string(&at).is_ok_and(|t| t == text) {
            continue;
        }
        // put in place whole, since a builder may be running the one before
        let new = dir.join(format!(".{name}.{}", std::process::id()));
        std::fs::write(&new, text)?;
        std::fs::set_permissions(&new, std::fs::Permissions::from_mode(0o755))?;
        std::fs::rename(&new, &at)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests;
