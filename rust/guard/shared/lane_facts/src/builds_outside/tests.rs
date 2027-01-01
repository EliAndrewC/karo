// The external drive, played by a folder: which trees may have one, whether the drive is there, and a build folder moved out and back.

use std::os::unix::fs::{symlink, PermissionsExt as _};
use std::path::{Path, PathBuf};

use karo_os::tempdir::TempDir;
use karo_os::testkit::knobs::recorded;
use serde_json::json;

use super::{
    away, begun, drive, lost, outside, placed, removed, there, Share, LAPTOP, LOST, MARKER, WENT,
};

struct World {
    dir: TempDir,
    share: Share,
}

// A drive with its marker, a build cache with a warm `b1`, and a process table with nobody in it; the coordinator's tree is kept inside.
fn world(name: &str) -> World {
    let dir = TempDir::new(name);
    let at = dir.path().join("ext/builds");
    for d in ["ext/builds", "l7r-cargo-target/b1/debug", "proc/7/fd", "b1"] {
        std::fs::create_dir_all(dir.path().join(d)).unwrap();
    }
    std::fs::write(at.join(MARKER), "").unwrap();
    symlink("/", dir.path().join("proc/7/cwd")).unwrap();
    World {
        share: Share {
            at,
            inside: vec!["coordinator".to_owned()],
        },
        dir,
    }
}

impl World {
    fn at(&self, path: &str) -> PathBuf {
        self.dir.path().join(path)
    }

    fn cache(&self) -> PathBuf {
        self.at("l7r-cargo-target/b1")
    }

    fn placed(&self, tree: &str) -> String {
        let (caches, proc) = (self.at("l7r-cargo-target"), self.at("proc"));
        placed(&self.share, &caches, &self.at(tree), &proc)
    }
}

fn empty(dir: &Path) -> bool {
    std::fs::read_dir(dir).unwrap().next().is_none()
}

// Would catch: a tree left on the laptop, one moved again at each handout and so always cold, old builds taken over from a drive
// that was away, or the laptop's copy left to fill its disk.
// Asserts BUILD_CACHE_OUTLIVES_CONTAINER.outside_by_setting.
#[test]
fn a_tree_is_moved_out_empty_once_and_back_when_the_setting_names_it() {
    let mut w = world("outside-move");
    let out = w.at("ext/builds/b1");
    std::fs::create_dir_all(out.join("half-written")).unwrap();
    std::fs::create_dir_all(w.at("l7r-cargo-target/b1-going")).unwrap();
    let said = w.placed("b1");
    let held = said.contains("is on ") && said.contains("ext/builds now, empty");
    assert!(held, "{said}");
    assert_eq!(std::fs::read_link(w.cache()).unwrap(), out);
    assert!(empty(&out) && !w.at("l7r-cargo-target/b1-going").exists());
    // built in: the next handout leaves it warm and says nothing
    std::fs::create_dir_all(w.cache().join("debug")).unwrap();
    assert_eq!(w.placed("b1"), "");
    assert!(out.join("debug").is_dir());
    // its folder gone from the drive, the link standing: made again, so a build finds one
    std::fs::remove_dir_all(&out).unwrap();
    assert_eq!(w.placed("b1"), "");
    assert!(out.is_dir());
    // the cache removed and made again as a plain folder: the link comes back
    removed(&w.cache()).unwrap();
    std::fs::create_dir_all(w.cache()).unwrap();
    assert!(w.placed("b1").contains("now, empty"));
    // the setting moves the drive's folder: the link follows, and nothing is left behind
    let other = w.at("ext/other");
    std::fs::create_dir_all(&other).unwrap();
    std::fs::write(other.join(MARKER), "").unwrap();
    let first = std::mem::replace(&mut w.share.at, other.clone());
    assert!(w.placed("b1").contains("ext/other now"));
    assert!(!first.join("b1").exists() && other.join("b1").is_dir());
    // kept by the setting: a plain folder, the drive's copy gone
    w.share.inside = vec!["all".to_owned()];
    assert!(w.placed("b1").contains("keeps it there"));
    assert!(!w.cache().is_symlink() && empty(&w.cache()) && !other.join("b1").exists());
    assert_eq!(w.placed("b1"), "");
}

// Would catch: a builder sent into a dead drive's folder, a build folder emptied under a running build, or a dead drive waited on while
// something still holds it.
// Asserts BUILD_CACHE_OUTLIVES_CONTAINER.outside_by_setting.
#[test]
fn a_drive_away_gives_a_plain_folder_at_once_and_a_folder_in_use_is_not_moved() {
    let mut w = world("outside-away");
    let marker = w.share.at.join(MARKER);
    std::fs::remove_file(&marker).unwrap();
    assert!(w.placed("b1").contains("stays on the laptop's drive"));
    assert!(w.at("l7r-cargo-target/b1/debug").is_dir());
    std::fs::write(&marker, "").unwrap();
    for held in ["l7r-cargo-target/b1/debug/x", "b1/rust"] {
        symlink(w.at(held), w.at("proc/7/fd/3")).unwrap();
        assert!(w.placed("b1").contains("a process uses it"), "{held}");
        std::fs::remove_file(w.at("proc/7/fd/3")).unwrap();
    }
    assert!(w.placed("b1").contains("now, empty"));
    // held on the drive by its real path, as /proc names it, when the setting keeps it inside
    symlink(w.at("ext/builds/b1/debug"), w.at("proc/7/exe")).unwrap();
    let inside = std::mem::replace(&mut w.share.inside, vec!["b1".to_owned()]);
    assert!(w.placed("b1").contains("a process uses it"));
    w.share.inside = inside;
    // the drive away: the holder does not matter
    std::fs::remove_file(&marker).unwrap();
    let said = w.placed("b1");
    let held_2 =
        said.contains("on the laptop's drive again") && said.contains("no .karo-drive-present");
    assert!(held_2, "{said}");
    assert!(!w.cache().is_symlink() && empty(&w.cache()));
}

// Would catch: a tree the setting keeps inside moved, or a copy named as another folder of the drive's, which it would empty.
// Asserts BUILD_CACHE_OUTLIVES_CONTAINER.outside_by_setting.
#[test]
fn a_tree_kept_inside_or_named_as_another_folder_of_the_drive_never_moves() {
    let w = world("outside-roles");
    for tree in ["coordinator", "scratch", "l7r-tools", "lost+found"] {
        std::fs::create_dir_all(w.at("l7r-cargo-target").join(tree)).unwrap();
        assert_eq!(w.placed(tree), "");
        assert!(!w.at("l7r-cargo-target").join(tree).is_symlink());
    }
}

// Would catch: a drive taken as there by its marker alone, though it takes no write, and a move that fails said to have been made.
// Asserts BUILD_CACHE_OUTLIVES_CONTAINER.outside_by_setting.
#[test]
fn a_drive_that_takes_no_write_is_not_there_and_a_failed_move_is_said() {
    let w = world("outside-deaf");
    let mode = |path: &Path, m: u32| {
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(m)).unwrap();
    };
    assert_eq!(there(&w.share.at), Ok(()));
    mode(&w.share.at, 0o555);
    assert!(there(&w.share.at)
        .unwrap_err()
        .contains("Permission denied"));
    mode(&w.share.at, 0o755);
    // a file where the tree's folder would be: neither the move nor, through a link, the folder made
    std::fs::write(w.at("ext/builds/b1"), "").unwrap();
    assert!(w.placed("b1").contains("could not be moved"));
    assert!(w.at("l7r-cargo-target/b1/debug").is_dir());
    std::fs::remove_dir_all(w.cache()).unwrap();
    symlink(w.at("ext/builds/b1"), w.cache()).unwrap();
    assert!(w.placed("b1").contains("cannot be made"));
    // no cache folder at all: the link cannot be made
    std::fs::remove_file(w.at("ext/builds/b1")).unwrap();
    std::fs::remove_dir_all(w.at("l7r-cargo-target")).unwrap();
    assert!(w.placed("b1").contains("could not be moved"));
    // the laptop's side takes no link: the build folder stands as it stood
    std::fs::create_dir_all(w.cache().join("debug")).unwrap();
    mode(&w.at("l7r-cargo-target"), 0o555);
    assert!(w.placed("b1").contains("could not be moved"));
    mode(&w.at("l7r-cargo-target"), 0o755);
    assert!(w.cache().join("debug").is_dir());
}

// Would catch: the builds of a dropped tree left on the drive, or a folder emptied that a hand-made link led to.
// Asserts BUILD_CACHE_OUTLIVES_CONTAINER.outside_by_setting.
#[test]
fn a_folder_taken_away_takes_what_its_link_leads_to_only_where_that_bears_its_name() {
    let w = world("outside-removed");
    assert!(w.placed("b1").contains("now, empty"));
    removed(&w.cache()).unwrap();
    assert!(!w.cache().is_symlink() && !w.at("ext/builds/b1").exists());
    symlink(w.at("proc"), w.cache()).unwrap();
    removed(&w.cache()).unwrap();
    assert!(!w.cache().is_symlink() && w.at("proc/7").is_dir());
    assert!(removed(&w.cache()).is_err());
}

// Would catch: a build's line that names the drive the setting asks for and not the one written to.
// Asserts BUILD_CACHE_OUTLIVES_CONTAINER.build_names_drive.
#[test]
fn a_build_names_the_drive_its_folder_is_on() {
    let w = world("outside-drive");
    let deep = w.cache().join("tool/deps/x.rlib");
    assert_eq!(
        (drive(&w.cache()), drive(&deep)),
        (LAPTOP.to_owned(), LAPTOP.to_owned())
    );
    assert!(w.placed("b1").contains("now, empty"));
    let out = w.share.at.display().to_string();
    assert_eq!((drive(&w.cache()), drive(&deep)), (out.clone(), out));
    assert_eq!(drive(Path::new("/scratch/target")), LAPTOP);
}

// Would catch: the settings not read from the record, or a repository without them given a drive.
// Asserts BUILD_CACHE_OUTLIVES_CONTAINER.outside_by_setting.
#[test]
fn the_share_is_the_records() {
    let set = json!({"builds-inside": {"state": "b3 b4"}, "builds-outside-at": {"state": "/x"}});
    let (t, common) = recorded("outside-share", &set);
    assert_eq!(Share::of(&common), None);
    let rows = json!({
        "builds-inside": {"takes": "trees", "default": "none"},
        "builds-outside-at": {"takes": "folder", "default": "/ext"},
    });
    std::fs::write(t.path().join(crate::knobs::list::LIST), rows.to_string()).unwrap();
    let inside = ["b3", "b4"].map(str::to_owned).to_vec();
    let at = PathBuf::from("/x");
    assert_eq!(Share::of(&common), Some(Share { at, inside }));
}

// A tool build's line that called the drive the laptop would hide what the tools' targets write there.
// Asserts BUILD_CACHE_OUTLIVES_CONTAINER.build_names_drive.
#[test]
fn a_tool_build_names_the_drive_its_target_leads_to() {
    let d = TempDir::new("tools-drive");
    let (tools, out) = (d.path().join("cache/l7r-tools"), d.path().join("ext"));
    let made = out.join("l7r-tools/side/target");
    std::fs::create_dir_all(&made).unwrap();
    std::fs::create_dir_all(tools.join("side")).unwrap();
    std::fs::create_dir(tools.join("target")).unwrap();
    std::os::unix::fs::symlink(&made, tools.join("side/target")).unwrap();
    let on = |t: &str| drive(&tools.join(t).join("tool/deps/x.rlib"));
    assert_eq!(on("side/target"), out.display().to_string());
    assert_eq!(on("target"), LAPTOP);
}

// Would catch: a red run on a drive that went away read as a red, its folder left on the dead drive, or the tree sent out again at once.
// Asserts BUILD_CACHE_OUTLIVES_CONTAINER.lost_drive_is_no_red.
#[test]
fn a_drive_gone_under_a_run_leaves_the_folder_at_home_for_an_hour() {
    let w = world("outside-lost");
    assert_eq!(outside(&w.cache()), None);
    assert!(w.placed("b1").contains("now, empty"));
    let was = outside(&w.cache()).unwrap();
    // the drive there and nothing said of a disk: the red is the run's own
    assert_eq!(lost(&w.cache(), &was, "error[E0308]"), None);
    assert!(!away(&w.cache()));
    std::fs::remove_file(w.share.at.join(MARKER)).unwrap();
    assert!(away(&w.cache()));
    let said = lost(&w.cache(), &was, "").unwrap();
    assert!(said.contains(WENT), "{said}");
    assert!(!w.cache().is_symlink() && !away(&w.cache()));
    // a second run that began beside the first is told the same
    assert!(lost(&w.cache(), &was, "").is_some());
    // back again: it stays home, and goes out once the hour is over
    std::fs::write(w.share.at.join(MARKER), "").unwrap();
    assert!(w.placed("b1").contains("less than an hour ago"));
    let mut stamp = std::fs::File::options();
    let stamp = stamp.write(true).open(w.cache().join(LOST)).unwrap();
    let old = std::time::SystemTime::now() - std::time::Duration::from_secs(3700);
    stamp.set_modified(old).unwrap();
    assert!(w.placed("b1").contains("now, empty"));
}

// Would catch: a drive that was gone for a moment, back by the time it is looked for, its builds' errors taken for the change's.
// Asserts BUILD_CACHE_OUTLIVES_CONTAINER.lost_drive_is_no_red.
#[test]
fn a_drive_back_already_is_known_by_what_the_run_said() {
    let w = world("outside-back");
    assert!(w.placed("b1").contains("now, empty"));
    let was = outside(&w.cache()).unwrap();
    let said = "ok\n  error: could not write: Input/output error (os error 5)\n";
    let line = lost(&w.cache(), &was, said).unwrap();
    assert!(line.contains("(error: could not write"), "{line}");
    assert!(!w.cache().is_symlink());
    // where the laptop takes no folder either, the red stands
    std::fs::remove_dir_all(w.at("l7r-cargo-target")).unwrap();
    assert_eq!(lost(&w.cache(), &was, said), None);
}

// Would catch: a runner's folder that is not moved, though the drive is there.
// Asserts BUILD_CACHE_OUTLIVES_CONTAINER.outside_by_setting.
#[test]
fn a_runners_tree_is_moved_as_a_builders_is() {
    let w = world("outside-runners");
    for tree in super::RUNNERS {
        assert!(w.placed(tree).contains("now, empty"), "{tree}");
        assert!(w.at("ext/builds").join(tree).is_dir());
    }
}

// Would catch: a copy that builds in the drive's large scratch taken for one whose drive is away, for want of a marker beside its folder, and
// brought to the laptop by its first run; or one in the repository's own scratch asked for a drive.
// Asserts BUILD_CACHE_OUTLIVES_CONTAINER.outside_by_setting.
// Asserts BUILD_CACHE_OUTLIVES_CONTAINER.build_names_drive.
#[test]
fn a_copy_that_builds_in_the_large_scratch_is_on_the_drive_its_scratch_is_on() {
    let w = world("outside-copy");
    let build = |of: &str| w.at(of).join("s1-copy-target/s1-copy-build");
    let (out, kept) = (build("ext/builds/scratch"), build("karo-tmp-kept/builders"));
    std::fs::remove_dir_all(w.cache()).unwrap();
    symlink(&out, w.cache()).unwrap();
    assert!(!away(&w.cache()));
    assert_eq!(drive(&w.cache()), w.share.at.display().to_string());
    let was = outside(&w.cache()).unwrap();
    assert_eq!(lost(&w.cache(), &was, "error[E0308]"), None);
    std::fs::remove_file(w.share.at.join(MARKER)).unwrap();
    assert!(away(&w.cache()));
    std::fs::remove_file(w.cache()).unwrap();
    symlink(&kept, w.cache()).unwrap();
    assert!(!away(&w.cache()));
    assert_eq!(
        (outside(&w.cache()), drive(&w.cache())),
        (None, LAPTOP.to_owned())
    );
}

// Would catch: a clone's or a copy's folder made on the laptop because no list names it, a builder's emptied in the middle of its work or one
// something runs from, a copy's link in the scratch led elsewhere, or the coordinator's left outside once the setting keeps it in.
// Asserts BUILD_CACHE_OUTLIVES_CONTAINER.outside_by_setting.
#[test]
fn a_run_in_a_tree_nobody_hands_out_places_its_folder() {
    let mut w = world("outside-begun");
    let caches = w.at("l7r-cargo-target");
    let run =
        |w: &World, tree: &str, held| begun(&w.share, &caches, &w.at(tree), held, &w.at("proc"));
    // new, whoever holds its tree: outside at once
    assert!(run(&w, "copy", false).contains("now, empty"));
    assert!(run(&w, "b2", true).contains("now, empty"));
    // there already: a builder's stays, another's moves unless something runs from it
    assert_eq!(run(&w, "b1", true), "");
    symlink(w.cache().join("debug/x"), w.at("proc/7/exe")).unwrap();
    assert_eq!(run(&w, "b1", false), "");
    std::fs::remove_file(w.at("proc/7/exe")).unwrap();
    assert!(run(&w, "b1", false).contains("now, empty"));
    // outside: left with its builds, and made again where a sweep took it from under its link
    std::fs::create_dir(w.cache().join("debug")).unwrap();
    assert_eq!(run(&w, "b1", false), "");
    assert!(w.cache().join("debug").is_dir());
    std::fs::remove_dir_all(w.at("ext/builds/b1")).unwrap();
    assert_eq!(run(&w, "b1", false), "");
    assert!(empty(&w.cache()));
    // a move cut short, the old folder set aside and the link not made: the next run makes it, and nothing is left behind
    std::fs::remove_file(w.cache()).unwrap();
    std::fs::create_dir_all(caches.join("b1-going/debug")).unwrap();
    assert!(run(&w, "b1", false).contains("now, empty"));
    assert!(w.cache().is_symlink() && !caches.join("b1-going").exists());
    // the drive away: nothing is done or said, the run's own look bringing it home
    let marker = w.share.at.join(MARKER);
    std::fs::remove_file(&marker).unwrap();
    assert_eq!(run(&w, "b1", false) + &run(&w, "new", false), "");
    std::fs::write(&marker, "").unwrap();
    // kept inside from now on: brought home, but a link into the scratch is its copy's own
    w.share.inside = vec!["all".to_owned()];
    assert!(run(&w, "b1", false).contains("keeps it there"));
    symlink(
        w.at("ext/builds/scratch/c-target/c-build"),
        caches.join("c"),
    )
    .unwrap();
    assert_eq!(run(&w, "c", false), "");
    assert!(caches.join("c").is_symlink());
}

// Would catch: another project's tree that its settings keep inside sent out, its folder being named for the project too (S2896).
// Asserts BUILD_CACHE_OUTLIVES_CONTAINER.outside_by_setting.
#[test]
fn another_projects_tree_is_kept_inside_by_its_own_name() {
    let share = Share {
        at: PathBuf::from("/ext"),
        inside: vec!["land".to_owned()],
    };
    assert!(!share.sends("land") && !share.sends("diagram.land"));
    assert!(share.sends("diagram.b1"));
}

// Would catch a folder made on the drive, at each handout and each run, for a project that names no place for its builds.
// Asserts BUILD_CACHE_OUTLIVES_CONTAINER.outside_by_setting.
#[test]
fn a_project_that_names_no_build_folder_has_none_placed() {
    let w = world("outside-none");
    let caches = Path::new(karo_project::builds::NOWHERE);
    let said = placed(&w.share, caches, &w.at("b1"), &w.at("proc"));
    assert_eq!(said, "");
    assert!(!w.at("ext/builds/b1").exists());
}

// Would catch: one thread's ask taking another's file, so that a drive that is there reads as gone and a warm folder is dropped.
// Asserts BUILD_CACHE_OUTLIVES_CONTAINER.outside_by_setting.
#[test]
fn many_threads_asking_at_once_all_find_the_drive() {
    let w = world("outside-many-asks");
    std::thread::scope(|s| {
        let asking = || (0..50).find_map(|_| there(&w.share.at).err());
        let all: Vec<_> = (0..8).map(|_| s.spawn(asking)).collect();
        for one in all {
            assert_eq!(one.join().unwrap(), None);
        }
    });
    let left = std::fs::read_dir(&w.share.at).unwrap().count();
    assert_eq!(left, 1);
}

// Would catch: two checks of one tree moving its folder at once, so that one fails on what the other half did or leaves a dead link.
// Asserts BUILD_CACHE_OUTLIVES_CONTAINER.outside_by_setting.
#[test]
fn threads_placing_one_tree_at_once_move_it_once() {
    let w = world("outside-many-moves");
    let said: Vec<String> = std::thread::scope(|s| {
        let all: Vec<_> = (0..8).map(|_| s.spawn(|| w.placed("b1"))).collect();
        all.into_iter().map(|one| one.join().unwrap()).collect()
    });
    let lines: Vec<_> = said.iter().filter(|l| !l.is_empty()).collect();
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(lines[0].contains("now, empty"), "{lines:?}");
    assert!(w.cache().is_dir());
}

// Would catch a drive that gives back other bytes taken as there.
// Asserts BUILD_CACHE_OUTLIVES_CONTAINER.outside_by_setting.
#[test]
fn a_drive_that_gives_back_other_bytes_is_not_there() {
    let said = super::read_back(Path::new("/d"), Ok(false)).unwrap_err();
    assert_eq!(said, "/d gave back other bytes");
}

// Would catch a build folder left under its aside name where the link to the drive failed.
// Asserts BUILD_CACHE_OUTLIVES_CONTAINER.outside_by_setting.
#[test]
fn a_link_that_fails_puts_the_folder_back() {
    let d = TempDir::new("outside-back");
    let (aside, cache) = (d.join("aside"), d.join("cache"));
    std::fs::create_dir(&aside).unwrap();
    let no = std::io::Error::other("no link");
    let said = super::put_back(true, &aside, &cache, no).unwrap_err();
    assert_eq!(said.to_string(), "no link");
    assert!(cache.is_dir() && !aside.exists());
}
