// The open repairs as the lane's runner keeps them between its asks (`open_as`).

use super::*;

// Would catch: the runner's threads each reading every entry again at each ask, a line that answers one hidden from them by the kept
// entries, or a command given what a runner kept.
#[test]
fn the_runner_reads_the_entries_again_only_once_a_log_moves() {
    let dir = TempDir::new("builder-queue-repairs-kept");
    let clone = dir.join("c");
    std::fs::create_dir_all(&clone).unwrap();
    git(&clone, &["init", "-q"]);
    let who = ["-c", "user.name=t", "-c", "user.email=t@t"];
    let first = ["commit", "-q", "--allow-empty", "-m", "first"];
    git(&clone, &[&who[..], &first[..]].concat());
    let common = clone.join(".git");
    put(&common.join("karo-lane/repairs.jsonl"), ENTRIES);
    put(&common.join("karo-lane/lane.jsonl"), LANE);
    put(&common.join("builder-pool.log"), DONES);
    registry(&common, &[]);
    let reads = |held: bool| {
        let before = OPENED.get();
        let all = open_as(&common, held);
        (ids(&all).join(" "), OPENED.get() - before)
    };
    assert_eq!(reads(true), ("r1 r2 r3".to_owned(), 4));
    assert_eq!(reads(true), ("r1 r2 r3".to_owned(), 0));
    assert_eq!(reads(false), ("r1 r2 r3".to_owned(), 4));
    let moot = r#"{"utc": "2026-11-28T04:00:00Z", "event": "moot", "repair_of": "r1"}"#;
    put(
        &common.join("builder-pool.log"),
        &format!("{DONES}{moot}\n"),
    );
    assert_eq!(reads(true), ("r2 r3".to_owned(), 4));
}
