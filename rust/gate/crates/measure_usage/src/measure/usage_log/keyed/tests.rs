// What launches on a key paid for, over records and transcripts written here. NOW is 14:00:00Z on the hour.

use karo_os::iso::utc;
use karo_os::tempdir::TempDir;

use super::super::tests::{every, put, row, NOW};
use super::super::{after, Homes};
use super::*;

const MODEL: &str = "claude-opus-5-5";

fn secs(t: u64) -> f64 {
    super::super::secs(t)
}

// An answer at `t` that took `fresh` tokens.
fn answer(t: u64, id: &str, fresh: u64) -> String {
    let message = json!({"id": id, "model": MODEL, "usage": {"input_tokens": fresh}});
    row(t, json!({"type": "assistant", "message": message}))
}

// A home and a clone under `dir`, the lane's record holding `lane` and the record by hand `hand`.
fn world(dir: &TempDir, lane: &[Value], hand: &str) -> (PathBuf, Vec<PathBuf>) {
    let (common, home) = (dir.join("git"), dir.join("home"));
    let lines: Vec<String> = lane.iter().map(Value::to_string).collect();
    put(&launched::path(&common), &lines.join("\n"));
    put(&home.join(BY_HAND), hand);
    (common, vec![home.join(".claude/projects")])
}

fn fresh(paid: &Paid, hour: u64) -> Value {
    let own = paid.of_hour(secs(hour)).unwrap_or_default();
    own["models"][MODEL]["fresh"].clone()
}

// Catches a session that went on from a key to the login counted whole, its sub-agents' left out, and an answer in two hours' figures.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn a_session_moved_from_a_key_to_the_login_is_the_key_s_till_then_and_once() {
    let dir = TempDir::new("keyed-moved");
    let at = |ago: u64| utc(NOW - ago);
    let lane = [
        json!({"utc": at(7000), "tree": "/t", "account": "eli"}),
        json!({"utc": at(1800), "tree": "/t", "session": "s"}),
        // a login's own, in another tree
        json!({"utc": at(7000), "tree": "/u"}),
    ];
    let (common, projects) = world(&dir, &lane, "");
    let text = [
        answer(NOW - 6990, "a", 5),
        answer(NOW - 3000, "b", 7),
        answer(NOW - 1700, "c", 100),
    ];
    put(&projects[0].join("-t/s.jsonl"), &text.join("\n"));
    let review = [answer(NOW - 2900, "r", 20), answer(NOW - 2800, "r", 20)];
    put(
        &projects[0].join("-t/s/subagents/agent-r.jsonl"),
        &review.join("\n"),
    );
    put(
        &projects[0].join("-u/o.jsonl"),
        &answer(NOW - 6990, "o", 900),
    );
    let paid = read((&common, &projects), (secs(NOW - 7200), secs(NOW)));
    assert_eq!(
        [NOW - 7200, NOW - 3600].map(|h| fresh(&paid, h)),
        [json!(5), json!(27)]
    );
    // the stretch's ends cut what is counted, and an hour before every launch says nothing of a key
    let paid = read((&common, &projects), (secs(NOW - 3600), secs(NOW - 2950)));
    assert_eq!(fresh(&paid, NOW - 3600), json!(7));
    assert!(paid.of_hour(secs(NOW - 10_800)).is_none());
}

// Catches a start by hand that went on with a session told as lost, or its session's whole use counted from its beginning; and a launch whose
// transcript is not there passed over in an hour it may have run in.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
// Asserts TASK_USAGE_LOGGED.unread_is_unknown.
#[test]
fn a_start_by_hand_is_matched_or_goes_on_with_a_session_and_one_not_found_is_lost() {
    let dir = TempDir::new("keyed-by-hand");
    let at = |ago: u64| utc(NOW - ago);
    let hand = format!(
        "{} eli /new\n{} eli /on\nno time\n{} julie /gone\n{} julie /old\n",
        at(3000),
        at(2000),
        at(1000),
        at(200_000)
    );
    let lane = [json!({"utc": at(900), "tree": "/on", "account": "julie", "session": "away"})];
    let (common, projects) = world(&dir, &lane, &hand);
    put(
        &projects[0].join("-new/n.jsonl"),
        &answer(NOW - 2990, "n", 1),
    );
    let text = [answer(NOW - 2500, "o", 10), answer(NOW - 1990, "p", 30)];
    put(&projects[0].join("-on/s.jsonl"), &text.join("\n"));
    let paid = read((&common, &projects), (secs(NOW - 3600), secs(NOW)));
    assert_eq!(fresh(&paid, NOW - 3600), json!(31));
    let own = paid.of_hour(secs(NOW - 3600)).unwrap();
    let lost = [(900, "/on"), (1000, "/gone")]
        .map(|(ago, tree)| format!("{} on julie's key in {tree}", at(ago)));
    assert_eq!(own["lost"], json!(lost));
    // it may still run three hours on, and no longer
    let lost = |h: u64| {
        paid.of_hour(secs(NOW + h * 3600))
            .map(|o| o["lost"].clone())
    };
    assert!(lost(1).is_some() && lost(3).is_none());
}

// Catches the key's share lost with the transcripts, some ten days on: the hour's line keeps it as it is written and as it is written again.
// Asserts TASK_USAGE_LOGGED.week_and_hours_logged.
#[test]
fn an_hours_line_keeps_what_keys_paid_for_in_it() {
    let dir = TempDir::new("keyed-kept");
    let lane = [json!({"utc": utc(NOW + 60), "tree": "/karo/.worktrees/b1", "account": "eli"})];
    let (common, projects) = world(&dir, &lane, "");
    let path = projects[0].join("-karo--worktrees-b1/s.jsonl");
    put(&path, &answer(NOW + 70, "a", 5));
    let homes = Homes {
        projects: Some(projects[0].clone()),
        ..Homes::default()
    };
    after::sweep(&common, &homes, NOW + 4200);
    let own = json!({"models": {MODEL: {"turns": 1, "fresh": 5, "write_5m": 0, "write_1h": 0, "cache_read": 0, "output": 0}}, "lost": []});
    let rows = every(&common);
    assert_eq!(rows.last().unwrap()[FIELD], own);
    assert!(rows[0].get(FIELD).is_none());
    let hour = [secs(NOW)];
    let rows = super::super::log(&common);
    super::super::sources::again((&common, &projects), &rows, &hour, NOW + 4200).unwrap();
    let again = every(&common);
    assert_eq!(again.len(), rows.len() + 1);
    assert_eq!(again.last().unwrap()[FIELD], own);
}
