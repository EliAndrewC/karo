// The build folders, on the external drive but for those the setting `builds-inside` keeps on the laptop's. A tree's folder in the build
// cache (`~/.cache/l7r-cargo-target/<tree>`) is then a link to one of the same name under the drive's (`builds-outside-at`). [`placed`] is
// asked as a tree is handed to a builder and before each run of the runners' trees; [`begun`] as a run begins in any other tree, the
// coordinator's, a clone or a copy; and the launchers' `build_folder` (`scripts/hooks/lib/build-folder.sh`) before a tool is built into a
// folder that is not there. So the share is changed by the setting alone and the container stays as it is. The shared tools' compile
// folders are linked by their own refresh (`tools_target`, `scripts/hooks/lib/tool-refresh.sh`).
//
// - The drive is there where its [`MARKER`] is and a small file written beside it reads back once synced ([`there`]). The folder says
//   nothing, since it stands empty with the drive away, and a dead drive still answers some reads out of memory. Each ask writes a file
//   of its own, and a drive is gone only where a second ask says so too: promotion's checks ask at once from two threads (S3563).
// - One thread at a time moves a folder, since those two move the same one.
// - With no drive a link gives way to a plain folder at once, whatever runs: nothing is moved, and a build through the link fails anyway.
//   Every other move waits until no process uses the folder.
// - A folder changed over starts empty, one full rebuild. What an unplugged drive last took may be half written, and cargo judges a file
//   by its time, not by what it holds.
// - A run that ended red in a folder of the drive asks [`lost`] whether the drive went away under it. If so the folder is on the laptop's
//   drive by then, and the run is made again there: it is no red. It stays there for [`HOME_S`], so a loose cable costs one rebuild an hour.
// - Whoever takes a build folder away uses [`removed`], since `remove_dir_all` of a link leaves what it leads to.

use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, SystemTime};

use karo_project::{builds, Kept};
use karo_text::builder_pool;

use crate::knobs;

// The settings: the trees whose folder stays on the laptop's drive, or [`ALL`]; and the external drive's folder.
pub const INSIDE: &str = "builds-inside";
pub const ALL: &str = "all";
pub const AT: &str = "builds-outside-at";
// The file that says the drive is mounted.
pub const MARKER: &str = ".karo-drive-present";
// The folder beside the trees' in which builders' large scratch stands (`builder_brief/scratch.rs`).
pub const SCRATCH: &str = "scratch";
// The file written, synced and read back beside it.
const TRIED: &str = ".karo-drive-tried";
// The asks this process has made, so that no two of its threads write one file.
// PROCESS: NONE - a count, no setting
static ASKED: AtomicU64 = AtomicU64::new(0);
// Held while a folder is changed over, from the look at its link to the end of the move.
static MOVING: Mutex<()> = Mutex::new(());
// The folder of the shared tools, on the laptop and on the drive, whose targets `tools_target` (`scripts/hooks/lib/tool-refresh.sh`) links.
pub(crate) const TOOLS: &str = "l7r-tools";
// A build's line for a folder on the machine's own drive.
pub const LAPTOP: &str = "laptop";

// The runners' trees, placed before each run: validation's and promotion's two.
pub const RUNNERS: [&str; 3] = ["land", builder_pool::CHECK, builder_pool::CHECK_DEVELOP];
// The file in a folder that says the drive went away under it, and for how many seconds it then stays on the laptop's drive.
const LOST: &str = ".karo-drive-lost";
// PROCESS: GUESS - an hour, unmeasured: each move costs a full rebuild
const HOME_S: u64 = 3600;
// What a compiler or cargo says of a disk that is gone, for a drive that is back by the time it is looked for.
const GONE: [&str; 6] = [
    WENT,
    "Input/output error",
    "Read-only file system",
    "(os error 5)",
    "(os error 30)",
    "No such device",
];

// The words of [`lost`]'s line by which a runner knows it in a gate's output.
pub const WENT: &str = "the external drive went away under this run";

// The names on the drive that are no build folder's: a copy named so would empty them.
const NO_TREES: [&str; 3] = [SCRATCH, TOOLS, "lost+found"];
// The folder of large scratch on the repository's own disk, whose copies build beside themselves (`scripts/gates/karo-gate.sh`).
const KEPT: &str = "karo-tmp-kept";

// The name of the folder every build cache stands in.
#[must_use]
pub fn caches() -> &'static str {
    static NAME: Kept<String> = Kept::new(|| {
        let root = builds::or_tools(Path::new(""));
        root.file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned()
    });
    &NAME
}

// What the settings say.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Share {
    pub at: PathBuf,
    pub inside: Vec<String>,
}

impl Share {
    // The settings of the clone whose git common directory is `common`; none where they do not read, or no drive's folder is named.
    #[must_use]
    pub fn of(common: &Path) -> Option<Self> {
        let clone = knobs::clone_of(common);
        let at = knobs::value(&clone, AT).ok()?;
        let inside = knobs::value(&clone, INSIDE).ok()?;
        Some(Self {
            at: PathBuf::from(at),
            inside: inside.split(' ').map(str::to_owned).collect(),
        })
    }

    // Whether the folder of this name belongs on the external drive.
    // PROCESS: BUILD_CACHE_OUTLIVES_CONTAINER.outside_by_setting
    fn sends(&self, name: &str) -> bool {
        // another project's folder is `<project>.<tree>` (`cache_name`), and its settings name its trees
        let tree = name.rsplit('.').next();
        let kept = |t: &String| t == ALL || t == name || Some(t.as_str()) == tree;
        !NO_TREES.contains(&name) && !self.inside.iter().any(kept)
    }
}

// Why the drive at `at` cannot be built on; Ok where it can.
//
// # Errors
// No marker, or a file that could not be written, synced and read back.
// PROCESS: BUILD_CACHE_OUTLIVES_CONTAINER.outside_by_setting
pub fn there(at: &Path) -> Result<(), String> {
    asked(at).or_else(|_| asked(at))
}

// One ask of [`there`].
fn asked(at: &Path) -> Result<(), String> {
    if !at.join(MARKER).is_file() {
        return Err(format!("no {MARKER} in {}", at.display()));
    }
    let n = ASKED.fetch_add(1, Ordering::Relaxed);
    let path = at.join(format!("{TRIED}-{}-{n}", std::process::id()));
    let tried = || -> std::io::Result<bool> {
        let mut file = std::fs::File::create(&path)?;
        file.write_all(b"tried")?;
        file.sync_all()?;
        Ok(std::fs::read(&path)? == b"tried")
    };
    let got = tried();
    let _ = std::fs::remove_file(&path);
    read_back(at, got)
}

// What the file tried in `at` answered, as [`there`] says it.
// PROCESS: COVERAGE_FLOOR_FULL.own_lines_own_tests
fn read_back(at: &Path, got: std::io::Result<bool>) -> Result<(), String> {
    match got {
        Ok(true) => Ok(()),
        Ok(false) => Err(format!("{} gave back other bytes", at.display())),
        Err(e) => Err(format!("{}: {e}", at.display())),
    }
}

// The folder of large scratch on the drive of the clone whose git common directory is `common`, None while the marker is not there. The
// marker alone is read, since the builder guard asks this at each write.
// PROCESS: WHO_MAY_WRITE_WHERE.builder_confined
#[must_use]
pub fn scratch(common: &Path) -> Option<PathBuf> {
    let at = Share::of(common)?.at;
    at.join(MARKER).is_file().then(|| at.join(SCRATCH))
}

// The same folder where `path` lies in it, told by the marker beside it and no setting.
#[must_use]
pub fn scratch_over(path: &Path) -> Option<&Path> {
    path.ancestors()
        .filter(|a| a.ends_with(SCRATCH))
        .find(|a| a.with_file_name(MARKER).is_file())
}

// Where the build folder `cache` leads, if it is a link.
fn link(cache: &Path) -> Option<PathBuf> {
    std::fs::read_link(cache).ok()
}

// The build folder `cache` as a process's paths in `/proc` name it: with its link followed.
#[must_use]
pub fn real(cache: &Path) -> PathBuf {
    link(cache).unwrap_or_else(|| cache.to_path_buf())
}

// The drive's folder that `to`, a folder a link leads to, stands in: the one the marker is in. A copy in the large scratch builds beside
// itself, some folders further down.
fn root(to: &Path) -> &Path {
    let scratch = to.ancestors().skip(1).filter(|a| a.ends_with(SCRATCH));
    scratch.last().unwrap_or(to).parent().unwrap_or(to)
}

// Where the build folder `cache` leads on an external drive: none for a plain one, or a link to the repository's own disk.
fn abroad(cache: &Path) -> Option<PathBuf> {
    link(cache).filter(|to| !to.iter().any(|part| part == KEPT))
}

// The drive a build into `target` writes to, read from the folder and not the setting: [`LAPTOP`], or the drive's own folder.
// PROCESS: BUILD_CACHE_OUTLIVES_CONTAINER.build_names_drive
#[must_use]
pub fn drive(target: &Path) -> String {
    let in_caches = |p: &&Path| p.parent().is_some_and(|d| d.ends_with(caches()));
    let to = target.ancestors().find(in_caches).and_then(abroad);
    let tools = target.ancestors().find_map(link);
    let tools = tools.as_deref().and_then(tools_on);
    to.as_deref()
        .map(root)
        .or(tools)
        .map_or_else(|| LAPTOP.to_owned(), |at| at.display().to_string())
}

// The drive's folder that `to`, a target of the shared tools, stands in; none for any other folder.
fn tools_on(to: &Path) -> Option<&Path> {
    let tools = to.ancestors().find(|a| a.ends_with(TOOLS));
    tools.and_then(Path::parent)
}

// The build folder `cache` taken away: a link with the folder it leads to, where that bears the same name, as every one made here does.
//
// # Errors
// What the disk said of it; the link goes first, so a dead drive leaves none.
// PROCESS: BUILD_CACHE_OUTLIVES_CONTAINER.outside_by_setting
pub fn removed(cache: &Path) -> std::io::Result<()> {
    let Some(to) = link(cache) else {
        return std::fs::remove_dir_all(cache);
    };
    std::fs::remove_file(cache)?;
    if to.file_name() == cache.file_name() && to.is_dir() {
        std::fs::remove_dir_all(to)?;
    }
    Ok(())
}

// Whether a process under `proc` stands in `dir`, runs a program of it or has a file of it open.
fn used(proc: &Path, dir: &Path) -> bool {
    let to = |p: PathBuf| std::fs::read_link(p).is_ok_and(|t| t.starts_with(dir));
    let all = std::fs::read_dir(proc).into_iter().flatten().flatten();
    all.map(|e| e.path())
        .filter(|p| p.join("cwd").symlink_metadata().is_ok())
        .any(|p| {
            let fds = std::fs::read_dir(p.join("fd"));
            to(p.join("cwd"))
                || to(p.join("exe"))
                || fds.into_iter().flatten().flatten().any(|f| to(f.path()))
        })
}

// `tree`'s build folder under `caches` put where `share` says: what was done or found, a line, empty where it stood right.
// PROCESS: BUILD_CACHE_OUTLIVES_CONTAINER.outside_by_setting
#[must_use]
pub fn placed(share: &Share, caches: &Path, tree: &Path, proc: &Path) -> String {
    let cache = builder_pool::cache(caches, tree);
    // the project names no folder
    if caches == Path::new(builds::NOWHERE) {
        return String::new();
    }
    let busy = || used(proc, &real(&cache)) || used(proc, tree);
    moved(share, &cache, &busy)
}

// The same as a run in `tree` begins, for the trees nobody hands out; nothing with no marker there, a lost drive being [`away`]'s to see. A
// folder something uses is left, and, in a tree of the pool (`held`), any that is there: its builder would lose its builds in the middle
// of its work. A link stays, to a folder that stands, unless the setting keeps this tree inside.
// PROCESS: BUILD_CACHE_OUTLIVES_CONTAINER.outside_by_setting
#[must_use]
pub fn begun(share: &Share, caches: &Path, tree: &Path, held: bool, proc: &Path) -> String {
    let cache = builder_pool::cache(caches, tree);
    if !share.at.join(MARKER).is_file() || (held && cache.exists()) || used(proc, &real(&cache)) {
        return String::new();
    }
    let name = cache.file_name().unwrap_or_default().to_string_lossy();
    if let Some(to) = link(&cache).filter(|to| share.sends(&name) || *to != share.at.join(&*name)) {
        // one that a sweep took from under its link
        let _ = std::fs::create_dir_all(to);
        return String::new();
    }
    moved(share, &cache, &|| false)
}

fn moving() -> MutexGuard<'static, ()> {
    MOVING.lock().unwrap_or_else(PoisonError::into_inner)
}

// The folder `cache` put where `share` says, but left while `busy`.
fn moved(share: &Share, cache: &Path, busy: &dyn Fn() -> bool) -> String {
    let _one = moving();
    let name = cache.file_name().unwrap_or_default().to_string_lossy();
    let (named, stands) = (share.sends(&name), link(cache));
    if !named && stands.is_none() {
        return String::new();
    }
    let say = |what: &str| format!("build folder: {} {what}\n", cache.display());
    if named && stands.is_none() && kept_home(cache) {
        return say("stays on the laptop's drive: the external drive went away under it less than an hour ago");
    }
    let to = share.at.join(&*name);
    let from = stands.as_deref().map(root);
    let drive = there(from.filter(|_| !named).unwrap_or(&share.at));
    let done = match &drive {
        Ok(()) if named && stands.as_ref() == Some(&to) => {
            return match std::fs::create_dir_all(&to) {
                Ok(()) => String::new(),
                Err(e) => say(&format!(
                    "leads to {}, which cannot be made: {e}",
                    to.display()
                )),
            };
        }
        Ok(()) if busy() => {
            return say(
                "stays where it is: a process uses it or its tree; the next handout moves it",
            );
        }
        Ok(()) if named => {
            outward(cache, &to).map(|()| format!("is on {} now, empty", share.at.display()))
        }
        Ok(()) => removed(cache)
            .and_then(|()| std::fs::create_dir_all(cache))
            .map(|()| {
                "is on the laptop's drive again, empty: the setting keeps it there".to_owned()
            }),
        Err(why) if stands.is_some() => home(cache).map(|()| {
            format!(
                "is on the laptop's drive again, empty: the external drive is not there ({why})"
            )
        }),
        Err(why) => {
            return say(&format!(
                "stays on the laptop's drive: the external drive is not there ({why})"
            ))
        }
    };
    say(&done.unwrap_or_else(|e| format!("could not be moved: {e}")))
}

// `cache` a plain empty folder of the laptop's drive in place of its link; what the link led to is left, as its drive is not to be trusted.
fn home(cache: &Path) -> std::io::Result<()> {
    std::fs::remove_file(cache)?;
    std::fs::create_dir_all(cache)
}

// Whether the drive went away under `cache` less than [`HOME_S`] ago. A time ahead of the clock counts as now.
fn kept_home(cache: &Path) -> bool {
    let at = cache.join(LOST).metadata().and_then(|m| m.modified());
    at.is_ok_and(|t| {
        let since = SystemTime::now().duration_since(t).unwrap_or_default();
        since < Duration::from_secs(HOME_S)
    })
}

// The drive's folder that the build folder `cache` leads to, asked as a run begins: what [`lost`] is told at its end. None on the laptop.
#[must_use]
pub fn outside(cache: &Path) -> Option<PathBuf> {
    abroad(cache)
}

// Whether `cache` leads to a drive that is not there.
#[must_use]
pub fn away(cache: &Path) -> bool {
    abroad(cache).is_some_and(|to| there(root(&to)).is_err())
}

// Whether the drive went away under a run that ended red, `was` the folder of it that `cache` led to as the run began ([`outside`]) and
// `said` what the run printed: a line that says so, the folder then an empty one on the laptop's drive, where the run is to be made again.
// None where the drive is there and the run named no such trouble, or the folder could not be made.
// PROCESS: BUILD_CACHE_OUTLIVES_CONTAINER.lost_drive_is_no_red
#[must_use]
pub fn lost(cache: &Path, was: &Path, said: &str) -> Option<String> {
    let named = || {
        let of = |l: &&str| GONE.iter().any(|g| l.contains(g));
        said.lines().find(of).map(|l| l.trim().to_owned())
    };
    let why = there(root(was)).err().or_else(named)?;
    // a run beside this one may have brought it home first
    let _one = moving();
    if link(cache).is_some_and(|to| to == was) {
        home(cache).ok()?;
    }
    std::fs::write(cache.join(LOST), &why).ok()?;
    Some(format!(
        "build folder: {}: {WENT} ({why}), which is no red: it is made again on the laptop's drive\n",
        cache.display()
    ))
}

// `cache` made a link to an emptied `to`. The folder that stood there is set aside until the link is, so a failure puts it back.
fn outward(cache: &Path, to: &Path) -> std::io::Result<()> {
    if to.symlink_metadata().is_ok() {
        std::fs::remove_dir_all(to)?;
    }
    std::fs::create_dir_all(to)?;
    let name = cache.file_name().unwrap_or_default().to_string_lossy();
    let aside = cache.with_file_name(format!("{name}-going"));
    // one that a move cut short left
    let _ = std::fs::remove_dir_all(&aside);
    let stood = if link(cache).is_some() {
        // to another folder of the drive's, before the setting moved it
        removed(cache)?;
        false
    } else {
        std::fs::rename(cache, &aside).is_ok()
    };
    if let Err(e) = std::os::unix::fs::symlink(to, cache) {
        return put_back(stood, &aside, cache, e);
    }
    let _ = std::fs::remove_dir_all(&aside);
    Ok(())
}

// A link that was not made: the folder that `stood` at `cache`, set `aside`, put back, and the link's error.
fn put_back(stood: bool, aside: &Path, cache: &Path, e: std::io::Error) -> std::io::Result<()> {
    if stood {
        std::fs::rename(aside, cache)?;
    }
    Err(e)
}

#[cfg(test)]
mod tests;
