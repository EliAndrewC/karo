use super::super::{pause, pause_as, paused, resume, run, Pause};
use super::{change, starts};

const NOW: &str = "2026-12-30T16:11:00Z";

fn soft(reason: &str) -> Pause {
    Pause {
        reason: reason.to_owned(),
        utc: NOW.to_owned(),
        soft_cap: Some(karo_base::soft_cap::SoftCap {
            account: "s3088-none".to_owned(),
            usage: 100.0,
            cap: 100.0,
            resets: None,
        }),
        start: Vec::new(),
        one_by_one: false,
    }
}

// Catches a name lost by a write of the hold's file, one that outlives its pause, and one started under the GM's own stop.
// Asserts POOL_TREES_KEPT_BUSY.soft_cap_starts_nothing.
#[test]
fn the_names_stand_as_long_as_the_soft_cap_s_pause() {
    let dir = karo_os::tempdir::TempDir::new("pool-hold-start");
    let common = dir.path();
    let name = "standalone S3083".to_owned();
    let add = |names: &mut Vec<String>| names.push(name.clone());
    assert!(change(common, &add).unwrap_err().contains("no pause"));
    pause(common, "the GM's stop", NOW).unwrap();
    assert!(change(common, &add).is_err());
    pause_as(common, &soft("the cap")).unwrap();
    assert_eq!(change(common, &add).unwrap(), vec![name.clone()]);
    // another write of the file, a run list's, and the same pause made again keep it
    run::set(
        common,
        &[("477 T1".to_owned(), None)],
        ("the run", NOW),
        (false, 2, 10),
    )
    .unwrap();
    pause_as(common, &soft("the cap again")).unwrap();
    let z = paused(common).unwrap();
    let ids = |all: &[&str]| all.iter().map(|t| (*t).to_owned()).collect::<Vec<_>>();
    assert!(starts(&z, "standalone", &ids(&["S3083"])));
    assert!(!starts(&z, "standalone", &ids(&["S3083", "S3084"])));
    assert!(!starts(&z, "standalone", &[]));
    // the GM's own stop starts nothing, and a later pause of the cap begins with none
    pause(common, "the GM's stop", NOW).unwrap();
    assert!(!starts(
        &paused(common).unwrap(),
        "standalone",
        &ids(&["S3083"])
    ));
    resume(common).unwrap();
    pause_as(common, &soft("a new week")).unwrap();
    assert!(paused(common).unwrap().start.is_empty());
}
