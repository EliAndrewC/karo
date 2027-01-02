use super::{lines_kept, lines_slim};
use crate::lane_log::{batch_states, batches};
use karo_os::tempdir::TempDir;

// The slim reading holds every line the kept one does, each less the fields it names and no other; a line that is no object is none.
#[test]
fn a_slim_reading_leaves_out_the_words_alone() {
    let t = TempDir::new("kept-slim");
    let log = t.path().join("lane.jsonl");
    let text = "{\"event\":\"owed\",\"batch\":\"b\",\"line\":\"lane: words\",\"report\":\"/r\",\"n\":[1]}\n{\"event\":\"run\"}\n[\"batch\"]\n{\"event\":\"run\",\"batch\":\"b\",\"cmd\":\"make\"}\n";
    std::fs::write(&log, text).unwrap();
    let mut whole = lines_kept(&log, t.path(), &["\"batch\""]);
    for v in &mut whole {
        for k in super::UNREAD {
            v.as_object_mut().unwrap().shift_remove(k);
        }
    }
    let slim = lines_slim(&log, t.path(), &["\"batch\""]);
    assert_eq!(slim, whole);
    assert_eq!(slim.len(), 2);
    assert_eq!(slim[0]["n"][0], 1);
}

// The batches' states alone are those of the batches read whole, with no lines held.
#[test]
fn the_batches_states_are_read_the_same_without_their_lines() {
    let line = |t: &str| serde_json::from_str::<serde_json::Value>(t).unwrap();
    let log = [
        line(r#"{"event":"batch","batch":"b1","changes":["aaaaaaa"]}"#),
        line(r#"{"event":"landed","batch":"b1"}"#),
        line(r#"{"event":"batch","batch":"b2","changes":["bbbbbbb"]}"#),
        line(r#"{"event":"run","batch":"b2","code":1}"#),
        line(r#"{"event":"knob"}"#),
    ];
    let (whole, states) = (batches(&log), batch_states(&log));
    assert_eq!(
        whole.iter().map(|b| b.lines.len()).collect::<Vec<_>>(),
        [2, 2]
    );
    assert_eq!(states.len(), 2);
    for (w, s) in whole.iter().zip(&states) {
        assert_eq!((&w.id, &w.changes, &w.state), (&s.id, &s.changes, &s.state));
        assert!(s.lines.is_empty());
    }
}

// Would catch a line a hand-in's questions need passed over: the hand-ins with their kinds, the moots and the ejections told from the
// kept lines are those told from the logs whole, before and after each log grows.
#[test]
fn a_hand_in_s_questions_are_answered_the_same_from_the_kept_lines() {
    use super::{fate_lines, hand_in_lines, pool_lines};
    use crate::lane_log::{ejected_task, hand_ins, lines_of, mooted, write};
    use std::io::Write;
    let t = TempDir::new("kept-hand-in");
    let common = t.path();
    let pool = common.join(karo_text::names::POOL_LOG);
    let lane = write::path(common);
    std::fs::create_dir_all(lane.parent().unwrap()).unwrap();
    let grow = |file: &std::path::Path, text: &str| {
        let mut f = std::fs::File::options()
            .create(true)
            .append(true)
            .open(file)
            .unwrap();
        f.write_all(text.as_bytes()).unwrap();
    };
    let same = || {
        let (all, whole) = (hand_in_lines(common), lines_of(&pool));
        let hands = hand_ins(&all);
        assert_eq!(hands, hand_ins(&whole));
        assert_eq!(mooted(&all, "r7"), mooted(&whole, "r7"));
        let fates = fate_lines(common);
        let said = |task: &str| ejected_task(&hands, &fates, "standalone", task).map(|(_, r)| r);
        for task in ["S1", "S2"] {
            let told = ejected_task(&hands, &lines_of(&lane), "standalone", task).map(|(_, r)| r);
            assert_eq!(said(task), told);
        }
        (hands.len(), said("S1"), said("S2"), fates.len())
    };
    grow(&pool, "{\"event\":\"take\",\"tree\":\"/b1\"}\n{\"event\":\"brief\",\"tree\":\"/b1\",\"detail\":\"standalone S1\",\"kind\":\"build-half\"}\n{\"event\":\"prewarm\",\"tree\":\"/b1\"}\n{\"event\":\"done\",\"tree\":\"/b1\",\"detail\":\"standalone S1\",\"commit\":\"aaaaaaaaaa\",\"handed_in\":true}\n");
    grow(&lane, "{\"event\":\"heartbeat\"}\n{\"event\":\"eject\",\"change\":\"aaaaaaaaaa\",\"repair\":\"r7\"}\n");
    assert_eq!(same(), (1, Some("r7".to_owned()), None, 1));
    assert!(hand_ins(&hand_in_lines(common))[0].build_half);
    // each log grown: a second hand-in ejected by its landing's list, the first answered as landed, the repair moot
    grow(&pool, "{\"event\":\"done\",\"tree\":\"/b2\",\"detail\":\"standalone S2\",\"commit\":\"bbbbbbbbbb\",\"handed_in\":true}\n{\"event\":\"moot\",\"repair_of\":\"r7\",\"reason\":\"landed\"}\n");
    grow(
        &lane,
        "{\"event\":\"landed\",\"landed\":[\"aaaaaaaaaa\"],\"ejected\":[\"bbbbbbbbbb\"]}\n",
    );
    assert_eq!(same(), (2, None, Some(String::new()), 2));
    assert_eq!(pool_lines(common, &["\"done\""]).len(), 2);
}

// Would catch: the lane's runner reading its kept logs' hand-ins otherwise than a command reads them off the disk, or missing one added since.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_runner_s_done_lines_are_a_command_s() {
    let dir = karo_os::tempdir::TempDir::new("kept-done-lines");
    let log = dir.path().join(karo_text::names::POOL_LOG);
    let brief = r#"{"event": "brief", "tree": "/b1", "detail": "461 T1", "kind": "build-half"}"#;
    let done = r#"{"event": "done", "tree": "/b1", "detail": "461 T1", "commit": "aa", "handed_in": true}"#;
    let more = r#"{"event": "done", "tree": "/b2", "detail": "461 T2", "commit": "bb", "handed_in": true}"#;
    std::fs::write(&log, format!("{brief}\n{done}\n")).unwrap();
    let command = super::done_lines(dir.path());
    crate::lane_log::tail::enable();
    assert_eq!(super::done_lines(dir.path()), command);
    assert!(command.hand_ins(false)[0].build_half);
    std::fs::write(&log, format!("{brief}\n{done}\n{more}\n")).unwrap();
    assert_eq!(super::done_lines(dir.path()).hand_ins(false).len(), 2);
}

// Would catch the held hand-ins differing from those read of the log's lines, or the log parsed again by a second asker in one call.
// Asserts CONFLICT_ASKED_BEFORE_COMPILE.hand_in_question.
#[test]
fn the_pool_s_hand_ins_are_parsed_once_a_held_call() {
    let t = TempDir::new("kept-held-hand-ins");
    let line = r#"{"event":"done","handed_in":true,"tree":"a","detail":"standalone S1","commit":"abc","utc":"u"}"#;
    std::fs::write(
        t.path().join(karo_text::names::POOL_LOG),
        format!("{line}\n"),
    )
    .unwrap();
    let want = crate::lane_log::hand_ins(&super::hand_in_lines(t.path()));
    karo_os::held::held(|| {
        let first = super::pool_hand_ins(t.path());
        assert_eq!(*first, want);
        assert!(std::rc::Rc::ptr_eq(&first, &super::pool_hand_ins(t.path())));
    });
    assert_eq!(want.len(), 1);
}

// Catches a mark that stays through a hand-in or a batch, whose answer would then be read from an earlier log.
// Asserts CONFLICT_ASKED_BEFORE_COMPILE.hand_in_question.
// Asserts PARSE_ONCE_PER_COMMAND.kept_by_growth.
#[test]
fn a_log_s_mark_moves_with_the_lines_its_readers_read() {
    let t = TempDir::new("kept-marks");
    std::fs::create_dir_all(karo_text::names::lane_dir(t.path())).unwrap();
    let pool = t.path().join(karo_text::names::POOL_LOG);
    let lane = crate::lane_log::write::path(t.path());
    let marks = || (super::pool_mark(t.path()), super::lane_mark(t.path()));
    std::fs::write(&pool, "").unwrap();
    std::fs::write(&lane, "").unwrap();
    let before = marks();
    std::fs::write(&pool, "{\"event\": \"done\"}\n").unwrap();
    std::fs::write(&lane, "{\"event\": \"batch\"}\n").unwrap();
    let after = marks();
    assert_ne!(before.0, after.0);
    assert_ne!(before.1, after.1);
}

// Would catch: a command's ranking parsing the old lines that the runner's rows lack, or reading the log otherwise than the runner does; and
// a reader of every line given fewer.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_ranking_s_lines_are_the_runner_s() {
    use crate::lane_log::{tail, write};
    use crate::lane_wake::Reading;
    let t = TempDir::new("kept-trimmed");
    let log = write::path(t.path());
    std::fs::create_dir_all(log.parent().unwrap()).unwrap();
    let old = "{\"utc\":\"2026-12-01T00:00:00Z\",\"event\":\"snapshot\",\"tier\":\"check\",\"changes\":[\"a\"]}\n";
    let stays = "{\"utc\":\"2026-12-20T00:00:00Z\",\"event\":\"snapshot\",\"tier\":\"check\",\"changes\":[\"b\"]}\n{\"utc\":\"2026-12-20T00:00:01Z\",\"event\":\"moved\",\"tier\":\"check\",\"changes\":[\"b\"]}\n";
    std::fs::write(&log, format!("{old}{stays}")).unwrap();
    let common = || t.path().to_path_buf();
    let command = Reading::ranking(common()).lane().to_vec();
    assert_eq!(Reading::new(common()).lane().len(), 3);
    tail::enable();
    assert_eq!(Reading::ranking(common()).lane(), command);
    assert_eq!(command.len(), 2);
}
