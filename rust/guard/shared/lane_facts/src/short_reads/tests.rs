// A short read's tokens kept as its reply says them, the model's answers given by the test.

use std::cell::RefCell;
use std::time::Duration;

use karo_os::tempdir::TempDir;
use karo_os::testkit;
use serde_json::{json, Value};

use super::{ask, efforts, kept, times, Asker, Effort, FILE};

const BY: Asker = Asker {
    name: "a-test",
    model: "haiku",
    effort: None,
    limit: Duration::from_secs(1),
};

// Catches a read whose tokens are lost, a refused one's among them, a cache write counted twice, and a read that fails for its record.
// Asserts TASK_USAGE_LOGGED.week_and_hours_logged.
#[test]
fn each_reply_s_tokens_are_kept_whatever_it_says() {
    let dir = TempDir::new("short-reads");
    let (tree, common) = (dir.join("tree"), dir.join("tree/.git"));
    std::fs::create_dir_all(&common).unwrap();
    let used = json!({"claude-haiku-5-5": {"inputTokens": 2, "outputTokens": 4, "cacheReadInputTokens": 7,
        "cacheCreationInputTokens": 612, "cacheCreationEphemeral1hInputTokens": 12}});
    let replies = [
        json!({"result": "yes", "modelUsage": used}).to_string(),
        json!({"is_error": true, "modelUsage": used}).to_string(),
        json!({"result": "no figures"}).to_string(),
        "stopped at its limit".to_owned(),
        json!({"result": "no clone", "modelUsage": used}).to_string(),
    ];
    let left = RefCell::new(replies.into_iter());
    testkit::program("claude", move |_, _| {
        testkit::says(0, &left.borrow_mut().next().unwrap())
    });
    let asked = |tree| ask(tree, &BY, "system", "prompt");
    assert_eq!(asked(&tree).as_deref(), Some("yes"));
    assert_eq!(asked(&tree), None);
    assert_eq!(asked(&tree).as_deref(), Some("no figures"));
    assert_eq!(asked(&tree), None);
    // outside every clone there is no log to keep it in, and the read is answered
    assert_eq!(asked(&dir.join("bare")).as_deref(), Some("no clone"));

    let file = common.join(FILE);
    let text = std::fs::read_to_string(&file).unwrap();
    let first: Value = serde_json::from_str(text.lines().next().unwrap()).unwrap();
    assert_eq!(first["reader"], "a-test");
    std::fs::write(&file, format!("torn\n{{}}\n{{\"utc\": \"x\"}}\n{text}")).unwrap();
    assert_eq!(
        (times(&common, "a-test").len(), times(&common, "x").len()),
        (2, 0)
    );
    let all: Vec<_> = efforts(&common).into_iter().map(|r| (r.1, r.2)).collect();
    assert_eq!(
        all,
        [
            ("a-test".to_owned(), Effort::Unset),
            ("a-test".to_owned(), Effort::Unset)
        ]
    );
    let kept = kept(&common);
    let counts = json!({"turns": 1, "fresh": 2, "write_5m": 600, "write_1h": 12, "cache_read": 7, "output": 4});
    assert_eq!(kept.len(), 2);
    for (at, models) in kept {
        assert!((karo_os::iso::now() - at).abs() < 60.0);
        assert_eq!(models["claude-haiku-5-5"], counts);
    }
}

// Catches a read whose effort is lost, and one that set none, or whose line is older than the key, told as some effort.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn a_read_s_line_keeps_the_effort_it_asked_for() {
    let dir = TempDir::new("short-reads-effort");
    let common = dir.join(".git");
    std::fs::create_dir_all(&common).unwrap();
    testkit::program("claude", |_, _| {
        let used = json!({"m": {"inputTokens": 1}});
        testkit::says(0, &json!({"result": "yes", "modelUsage": used}).to_string())
    });
    let high = Asker {
        effort: Some("high"),
        ..BY
    };
    assert!(ask(&dir, &high, "system", "prompt").is_some());
    let file = common.join(FILE);
    let text = std::fs::read_to_string(&file).unwrap();
    let old = r#"{"utc": "2026-12-29T00:00:00Z", "models": {}}"#;
    std::fs::write(
        &file,
        format!("torn\n{{}}\n{{\"utc\": \"x\"}}\n{old}\n{text}"),
    )
    .unwrap();
    let told: Vec<_> = efforts(&common).into_iter().map(|r| (r.1, r.2)).collect();
    let old = ("a reader with no name".to_owned(), Effort::NotKept);
    let new = ("a-test".to_owned(), Effort::At("high".to_owned()));
    assert_eq!(told, [old, new]);
}
