use super::Recent;
use karo_os::tempdir::TempDir;

const TAKE: &str = "{\"event\":\"take-main\",\"main\":\"m\"}\n";
const BATCH: &str = "{\"event\":\"batch\",\"batch\":\"lane-1\"}\n";
const RUN: &str = "{\"event\":\"run\",\"batch\":\"lane-1\"}\n";
const SNAPSHOT: &str = "{\"event\":\"snapshot\",\"tier\":\"check\",\"id\":\"check-1\"}\n";
const MOVED: &str = "{\"event\":\"moved\",\"tier\":\"check\",\"id\":\"check-1\"}\n";
const START: &str = "{\"event\":\"start\",\"pid\":1}\n";
const KNOB: &str = "{\"event\":\"knob\"}\n";

// The parts read of a lane's log of `text`, 200 bytes back at least: promotion's, validation's and the conflict's.
fn read(text: &str) -> [String; 3] {
    let t = TempDir::new("segment-recent");
    let log = crate::log::path(t.path());
    std::fs::create_dir_all(log.parent().unwrap()).unwrap();
    std::fs::write(&log, text).unwrap();
    let r = Recent::back(t.path(), 200);
    [r.promotion, r.validation, r.conflict]
}

// Would catch: a part reading lines it has no use for, or going back past its own newest line for another part's (S3349: promotion's
// lines of 16 MB searched, for a take of main that far back).
// Asserts STATUS_SEGMENT_KEPT.refresh_beside.
#[test]
fn each_part_reads_its_own_lines_back_to_its_own_newest() {
    let old = KNOB.repeat(500);
    let since = KNOB.repeat(100);
    let log = format!("{MOVED}{old}{TAKE}{since}{BATCH}{RUN}{since}{START}{SNAPSHOT}");
    let [promotion, validation, conflict] = read(&log);
    assert_eq!(promotion, SNAPSHOT);
    assert_eq!(validation, format!("{BATCH}{RUN}{START}"));
    assert_eq!(conflict, format!("{TAKE}{BATCH}"));
}

// A tier's own batch line is no validation batch: with none in the log, all of it is read. A missing log reads as nothing.
// Asserts STATUS_SEGMENT_KEPT.refresh_beside.
#[test]
fn a_part_with_no_newest_line_reads_back_to_the_log_s_start() {
    let tier = "{\"event\":\"batch\",\"tier\":\"check\",\"batch\":\"x\"}\n";
    let old = KNOB.repeat(500);
    let [_, validation, _] = read(&format!("{START}{old}{tier}"));
    assert_eq!(validation, format!("{START}{tier}"));
    let none = TempDir::new("segment-recent-none");
    assert_eq!(Recent::of(none.path()).promotion, "");
}
