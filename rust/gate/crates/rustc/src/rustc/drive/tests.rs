// A run over a build folder on a drive played by a folder.

use std::cell::RefCell;
use std::path::Path;

use karo_lane_facts::builds_outside::MARKER;
use karo_os::tempdir::TempDir;

use super::{placed, run, Reply};

// What `codes`' runs, one each, came to over a folder that is on the drive (`out`), whose marker goes before the first (`before`) or under
// it: the exit, how often it ran, the lines said, and whether the folder is on the drive still.
fn ran(name: &str, codes: &[i32], out: bool, gone: Option<&str>) -> (i32, usize, usize, bool) {
    let dir = TempDir::new(name);
    let (ext, cache) = (dir.path().join("ext"), dir.path().join("b1"));
    std::fs::create_dir_all(ext.join("b1")).unwrap();
    std::fs::write(ext.join(MARKER), "").unwrap();
    if out {
        std::os::unix::fs::symlink(ext.join("b1"), &cache).unwrap();
    }
    let go = |at: &Path| std::fs::remove_file(at.join(MARKER)).unwrap();
    if gone == Some("before") {
        go(&ext);
    }
    let (times, lines) = (RefCell::new(0), RefCell::new(0));
    let one = || {
        let n = times.replace_with(|n| *n + 1);
        if n == 0 && gone == Some("under") {
            go(&ext);
        }
        Reply {
            stdout: String::new(),
            stderr: String::new(),
            code: codes[n],
        }
    };
    let reply = run(&cache, &one, &|_| *lines.borrow_mut() += 1);
    (
        reply.code,
        times.into_inner(),
        lines.into_inner(),
        cache.is_symlink(),
    )
}

// Would catch: a builder at work whose every run fails once the drive is unplugged, a red of its own run twice, or a green one.
// Asserts BUILD_CACHE_OUTLIVES_CONTAINER.lost_drive_is_no_red.
#[test]
fn a_run_goes_on_at_home_where_the_drive_went_away_and_any_other_red_stands() {
    assert_eq!(ran("drive-home", &[1], false, None), (1, 1, 0, false));
    assert_eq!(ran("drive-green", &[0], true, None), (0, 1, 0, true));
    assert_eq!(ran("drive-red", &[1], true, None), (1, 1, 0, true));
    assert_eq!(
        ran("drive-under", &[1, 0], true, Some("under")),
        (0, 2, 1, false)
    );
    assert_eq!(
        ran("drive-before", &[0], true, Some("before")),
        (0, 1, 1, false)
    );
}

// Would catch: the coordinator's folder left on the laptop, one of a tree of the pool emptied under its builder, or a target given by name or
// in a test's home led to the drive.
// Asserts BUILD_CACHE_OUTLIVES_CONTAINER.outside_by_setting.
#[test]
fn a_run_places_the_folder_of_a_tree_that_nobody_hands_out() {
    let w = karo_os::testkit::knobs::outside("drive-placed", "b1");
    assert_eq!(placed(&w.tree, &w.cache, &w.caches), "");
    let main = w.repo.checkout.canonicalize().unwrap();
    let own = w.caches.join(main.file_name().unwrap());
    assert_eq!(placed(&main, &own, Path::new("/home/x")), "");
    assert_eq!(placed(Path::new("/"), &own, &w.caches), "");
    assert!(placed(&main, &own, &w.caches).contains("now, empty"));
    assert!(own.is_symlink() && !w.cache.is_symlink());
}
