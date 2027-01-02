// The longest wait for `develop`: what counts as a wait, where it ends, and what held it.

use super::super::waited;
use super::*;

const SINCE: &str = "2026-12-28T10:00:00Z";
const UNTIL: &str = "2026-12-28T14:00:00Z";

pub(super) fn at(time: &str) -> String {
    format!("2026-12-28T{time}:00Z")
}

// A world whose `develop` stood at the tip of `staging` at 08:00.
pub(super) fn world(tag: &str) -> (World, String) {
    let w = World::new(tag);
    git(&w.place.tree, &["checkout", "-q", "-b", "staging"]).unwrap();
    let base = w.lands("rust/guard/src/base.rs", "S0: base", &at("07:59"));
    w.moves(&at("08:00"), "0000000", &base);
    (w, base)
}

fn asked(w: &World, since: &str, until: &str) -> String {
    waited::cli(
        &w.place.common,
        (since, until),
        time("2026-12-28T20:00:00Z"),
    )
    .unwrap()
}

fn said(w: &World) -> String {
    asked(w, SINCE, UNTIL)
}

fn holds(text: &str, all: &[&str]) {
    for has in all {
        assert!(text.contains(has), "{has}\n{text}");
    }
}

// A change `n` minutes of code, landed at `time`.
pub(super) fn change(w: &World, n: u32, time: &str) -> String {
    w.lands(
        &format!("rust/guard/src/{n}.rs"),
        &format!("S{n}: work"),
        &at(time),
    )
}

fn taken_out(w: &World, hash: &str, file: &str, time: &str) -> String {
    std::fs::remove_file(w.place.tree.join(file)).unwrap();
    git(&w.place.tree, &["add", "."]).unwrap();
    git_at(w, &["commit", "-q", "-m", "the revert"], time);
    let back = w.tip();
    w.lane(&at(time), "eject", &json!({"change": hash, "revert": back}));
    w.lane(&at(time), "revert", &json!({"reverted": hash, "to": back}));
    back
}

// `git` with `words` at `time`.
fn git_at(w: &World, words: &[&str], time: &str) {
    let mut c = Command::new("git");
    c.arg("-C").arg(&w.place.tree).args(words);
    c.env("GIT_COMMITTER_DATE", at(time));
    assert!(karo_os::spawn::output(&mut c).unwrap().status.success());
}

// The branch `side` merged into the one checked out, under the subject `what`.
pub(super) fn merged(w: &World, side: &str, what: &str, time: &str) {
    git_at(w, &["merge", "-q", "--no-ff", "-m", what, side], time);
}

// Catches a change that has not arrived left out of the figure or counted past UNTIL, one landed before SINCE counted from SINCE, a small
// change let past it bettering the figure, a move of filings alone ending its wait, and an arrival after UNTIL known to it.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn the_longest_wait_counts_whole_and_up_to_the_end_of_the_hours() {
    let (w, base) = world("waited-longest");
    let filed = w.lands("specs/open/S9.md", "S9 filed", &at("08:30"));
    change(&w, 1, "09:00");
    w.moves(&at("09:30"), &base, &filed);
    let text = said(&w);
    holds(&text, &[
        "300.0 minutes: ",
        " S1: work; landed 2026-12-28T09:00:00Z, still waiting; 300.0 with a runner and no run\n",
        "develop took no change for 300.0 minutes, 2026-12-28T09:00:00Z to 2026-12-28T14:00:00Z, 1 waiting at the end\n",
        "0 changes landed on staging from 2026-12-28T10:00:00Z to 2026-12-28T14:00:00Z and 1 waited there from before, 0 more were paperwork laid onto develop past promotion; the middle wait 300.0 minutes, the longest 300.0\n",
    ]);
    assert!(text.ends_with("\nNUMBER 300.0 WORK 0\n"), "{text}");
    // a small one is put there past it, and both arrive after the hours
    let second = change(&w, 2, "11:00");
    w.lane(&at("11:10"), "develop-fix", &json!({"change": second}));
    w.moves(&at("15:00"), &filed, &second);
    let text = said(&w);
    holds(
        &text,
        &[
            "10.0 minutes: ",
            " S2: work; landed 2026-12-28T11:00:00Z, arrived 2026-12-28T11:10:00Z",
        ],
    );
    assert!(text.ends_with("\nNUMBER 300.0 WORK 1\n"), "{text}");
    // asked of later hours, it had arrived: one that ended before them is not in them
    let later = asked(&w, &at("14:30"), &at("16:00"));
    assert!(later.ends_with("\nNUMBER 360.0 WORK 0\n"), "{later}");
    let quiet = asked(&w, &at("15:30"), "");
    assert!(quiet.ends_with("\nNUMBER 0.0 WORK 0\n"), "{quiet}");
}

// Catches a change taken out for its own fault that goes on waiting, one put back unchanged whose wait begins again, its wait joined before it
// was put back, and one that came back with other lines passed over in silence.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn a_change_put_back_unchanged_waits_from_its_first_landing() {
    let (w, _) = world("waited-out");
    let one = change(&w, 1, "10:00");
    taken_out(&w, &one, "rust/guard/src/1.rs", "10:30");
    let text = said(&w);
    holds(
        &text,
        &[
            "S1: work; landed 2026-12-28T10:00:00Z, taken out 2026-12-28T10:30:00Z",
            "taken out 2026-12-28T10:30:00Z: ",
            "after 30.0 minutes; not landed again\n",
        ],
    );
    assert!(text.ends_with("\nNUMBER 30.0 WORK 1\n"), "{text}");
    // another change at the same file, then the same one again
    let other = w.lands("rust/guard/src/1.rs", "S3: other", &at("11:00"));
    taken_out(&w, &other, "rust/guard/src/1.rs", "11:10");
    w.file("specs/open/S1.md", "ticked again");
    change(&w, 1, "12:00");
    let text = said(&w);
    holds(
        &text,
        &[
            "240.0 minutes: ",
            "landed 2026-12-28T10:00:00Z, taken out since and put back unchanged, still waiting",
        ],
    );
    assert!(text.ends_with("\nNUMBER 240.0 WORK 2\n"), "{text}");
    // as it was before it was put back
    let then = asked(&w, SINCE, &at("11:30"));
    assert!(then.ends_with("\nNUMBER 30.0 WORK 2\n"), "{then}");
    // mended and landed again: a wait of its own, told with its whole time
    w.lands("rust/guard/src/2.rs", "S3: other", &at("13:00"));
    holds(&said(&w), &["landed again with other lines 2026-12-28T13:00:00Z as ",
        "S3: other, 180.0 minutes from the first landing to its end",
        "1 changes taken out and not put back unchanged, 1 of them landed again with other lines\n"]);
    // what was taken out before the hours is not told in them
    let late = asked(&w, &at("13:30"), UNTIL);
    assert!(!late.contains("taken out 2026"), "{late}");
}

// Catches a change that the lane blamed and could not revert, which stays on `staging`, read as taken out: its wait would end there, before
// `develop` has it (four of 2026-12-29 did, `29ba251a5a` after 60.5 minutes); and one reverted together with another that goes on waiting.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn a_blamed_change_that_was_not_reverted_waits_on() {
    let (w, _) = world("waited-blamed");
    let stays = change(&w, 1, "10:00");
    w.lane(
        &at("10:10"),
        "eject",
        &json!({"change": stays, "why": "revert", "on_top": true, "repair": "r1"}),
    );
    w.lane(
        &at("10:12"),
        "eject",
        &json!({"change": stays, "why": "red"}),
    );
    let text = said(&w);
    holds(&text, &["still waiting", "0 changes taken out"]);
    assert!(text.ends_with("\nNUMBER 240.0 WORK 1\n"), "{text}");
    let (w, _) = world("waited-with");
    let (one, two) = (change(&w, 1, "10:00"), change(&w, 2, "10:05"));
    let back = w.lands(
        "rust/guard/src/2.rs",
        "eject: revert S2 with S1",
        &at("10:30"),
    );
    w.lane(
        &at("10:30"),
        "revert",
        &json!({"reverted": two, "to": back, "with": [one]}),
    );
    let text = said(&w);
    holds(&text, &["2 changes taken out"]);
    assert!(text.ends_with("\nNUMBER 30.0 WORK 2\n"), "{text}");
}

// Catches a wait's minutes that do not add up, a red run not named, a stop by hand that excuses or is not said, a stop that no start followed,
// and a runner stopped for its tools told as stopped by hand.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn waits_are_split_by_what_held_them() {
    let (w, _) = world("waited-held");
    change(&w, 1, "10:00");
    let run = |time: &str, id: &str, code: u32| {
        w.lane(
            &at(time),
            "run",
            &json!({"id": id, "code": code, "minutes": 10.0}),
        );
    };
    run("10:20", "check-1", 2);
    w.lane(
        &at("11:00"),
        "stop",
        &json!({"why": "make lane-stop NOW=1"}),
    );
    w.lane(&at("11:05"), "stop", &json!({"why": "idle"}));
    w.lane(&at("11:30"), "start", &json!({"why": "make lane-start"}));
    run("12:00", "check-2", 0);
    w.lane(
        &at("13:30"),
        "stop",
        &json!({"why": "the lane's tree's tool moved"}),
    );
    let text = said(&w);
    holds(&text, &[
        "; 10.0 red in check-1; 60.0 after a red run, till the next; 10.0 in other runs; 60.0 with no runner; 100.0 with a runner and no run\n",
        "promotion stopped by hand 2026-12-28T11:00:00Z to 2026-12-28T11:30:00Z: 30.0 minutes, which excuse nothing here\n",
    ]);
    assert_eq!(text.matches("stopped by hand").count(), 1);
    assert!(text.ends_with("\nNUMBER 240.0 WORK 1\n"), "{text}");
}

// Catches a mended promotion, a commit beside `staging`'s line, that ends no wait; the merge that brings it back counted as a change; and a move
// that git has lost passed over in silence.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn a_mended_promotion_carries_what_it_holds_of_the_line() {
    let (w, base) = world("waited-mended");
    change(&w, 1, "10:00");
    git(&w.place.tree, &["checkout", "-q", "-b", "mend"]).unwrap();
    let mend = w.lands("rust/guard/src/m.rs", "r1: mended", &at("10:40"));
    git(&w.place.tree, &["checkout", "-q", "staging"]).unwrap();
    change(&w, 2, "10:45");
    merged(
        &w,
        "mend",
        "take develop: the fixed promotion merged into staging",
        "10:50",
    );
    w.moves(&at("10:50"), &base, &mend);
    w.moves(&at("10:55"), "1111111", "2222222");
    let text = said(&w);
    holds(
        &text,
        &[
            "50.0 minutes: ",
            "arrived 2026-12-28T10:50:00Z",
            "1 moves of develop that git cannot read any more",
        ],
    );
    assert!(text.ends_with("\nNUMBER 195.0 WORK 2\n"), "{text}");
}

// Catches hours that are none read as quiet ones, hours before the log's first move read as good, and a log gone.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn hours_that_cannot_be_read_give_no_number() {
    let (w, _) = world("waited-none");
    let why = |since: &str, until: &str| {
        waited::cli(&w.place.common, (since, until), time(UNTIL)).unwrap_err()
    };
    assert!(why("", UNTIL).contains("is no stretch of time"));
    assert!(why(UNTIL, SINCE).contains("is no stretch of time"));
    assert!(why(&at("07:00"), UNTIL).contains("no move of develop before"));
    std::fs::remove_file(w.place.common.join("karo-lane/lane.jsonl")).unwrap();
    assert!(why(SINCE, UNTIL).contains("cannot be read"));
    assert!(w.cli(&["wait", SINCE, UNTIL]).1 == 1);
}

// Catches records laid onto `develop` past the waiting work still counted as waiting, by a commit beside the line or by a `laid` line, work with
// a file that was not laid ended by it, and a move by hand, which writes no line, that ends no wait.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn what_develop_was_given_past_promotion_waits_no_longer() {
    let (w, base) = world("waited-laid");
    change(&w, 1, "10:00");
    let record = w.lands(
        "docs/process/looks.jsonl",
        "process-looks: taken",
        &at("10:05"),
    );
    w.lands(
        "docs/process/late.jsonl",
        "process-looks: later",
        &at("10:20"),
    );
    git(
        &w.place.tree,
        &["checkout", "-q", "-b", "develop-side", &base],
    )
    .unwrap();
    let subject = |of: &str| {
        format!(
            "file-staged: staging's {} laid onto develop {}, records alone",
            &of[..10],
            &base[..10]
        )
    };
    w.file("docs/process/looks.jsonl", "// process-looks: taken\n");
    git(&w.place.tree, &["add", "."]).unwrap();
    git_at(&w, &["commit", "-q", "-m", &subject(&record)], "10:06");
    w.lands(
        "docs/process/other.jsonl",
        &subject("0123456789"),
        &at("10:07"),
    );
    git(&w.place.tree, &["checkout", "-q", "staging"]).unwrap();
    merged(
        &w,
        "develop-side",
        "file-staged: develop's side taken into staging",
        "10:21",
    );
    let text = said(&w);
    holds(&text, &[
        "240.0 minutes: ",
        "S1: work; landed 2026-12-28T10:00:00Z, still waiting",
        "process-looks: taken; landed 2026-12-28T10:05:00Z, laid there past promotion 2026-12-28T10:06:00Z; 1.0 with",
        "develop took no change for 240.0 minutes",
        "1 more were paperwork laid",
        "process-looks: later; landed 2026-12-28T10:20:00Z, still waiting",
    ]);
    // the lane's own line of it, as far as a commit on the line
    w.lane(
        &at("10:30"),
        "laid",
        &json!({"from": base, "to": record, "snapshot": record}),
    );
    holds(
        &said(&w),
        &["S1: work; landed 2026-12-28T10:00:00Z, laid there past promotion 2026-12-28T10:30:00Z"],
    );
    // laid at once
    let now = w.lands("docs/process/now.jsonl", "process-looks: now", &at("10:40"));
    w.lane(
        &at("10:40"),
        "laid",
        &json!({"from": record, "to": now, "snapshot": now}),
    );
    holds(
        &said(&w),
        &["laid there past promotion 2026-12-28T10:40:00Z; under 0.1 in all\n"],
    );
}

// Catches a move of `develop` by hand that ends no wait.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn a_move_by_hand_ends_the_wait_of_what_it_carried() {
    let (w, _) = world("waited-hand");
    change(&w, 1, "10:00");
    git(&w.place.tree, &["checkout", "-q", "-b", "hand"]).unwrap();
    w.lands("rust/guard/src/h.rs", "by hand", &at("10:40"));
    git(&w.place.tree, &["checkout", "-q", "staging"]).unwrap();
    merged(
        &w,
        "hand",
        "staging linked to develop 0123456789, moved by hand",
        "10:50",
    );
    let text = said(&w);
    holds(&text, &["arrived 2026-12-28T10:50:00Z"]);
    assert!(text.ends_with("\nNUMBER 50.0 WORK 1\n"), "{text}");
}

// Catches a change that came back mended under another subject told as not landed again, by the repair's name, by its task's and by its lines,
// and another work at the same file, or one before it, taken for it.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn a_change_come_back_under_another_subject_is_known() {
    let (w, _) = world("waited-again");
    let body = |n: u32, own: &str| {
        let lines: String = (0..6)
            .map(|i| format!("fn the_work_{n}_number_{i}() {{}}\n"))
            .collect();
        format!("{lines}// {own}\n")
    };
    // as `lands`, with the text given
    let lands = |file: &str, text: &str, what: &str, time: &str| {
        w.file(file, text);
        git(&w.place.tree, &["add", "."]).unwrap();
        git_at(&w, &["commit", "-q", "-m", what], time);
        w.tip()
    };
    for (n, time) in [(1, "10:00"), (2, "10:01"), (3, "10:02"), (4, "10:03")] {
        let file = format!("rust/guard/src/{n}.rs");
        let hash = lands(&file, &body(n, "first"), &format!("work {n}"), time);
        taken_out(&w, &hash, &file, "10:10");
        w.lane(
            &at("10:10"),
            "eject",
            &json!({"change": hash, "repair": format!("r{n}"), "ticked": format!("S{n}")}),
        );
    }
    lands(
        "rust/guard/src/1.rs",
        "another\n",
        "the first, repair r1 - mended",
        "11:00",
    );
    lands("rust/guard/src/2.rs", "another\n", "S2: mended", "11:01");
    lands(
        "rust/guard/src/3.rs",
        &body(3, "mended"),
        "all new words",
        "11:02",
    );
    lands(
        "rust/guard/src/4.rs",
        &body(9, "other"),
        "S40: other work at the file",
        "11:03",
    );
    let text = said(&w);
    for (n, by) in [
        (1, "the first, repair r1"),
        (2, "S2: mended"),
        (3, "all new words"),
    ] {
        let line = text
            .lines()
            .find(|l| l.starts_with("taken out") && l.contains(&format!("work {n},")))
            .unwrap();
        assert!(line.contains(by), "{line}");
    }
    holds(&text, &["4 changes taken out and not put back unchanged, 3 of them landed again with other lines\n"]);
}
