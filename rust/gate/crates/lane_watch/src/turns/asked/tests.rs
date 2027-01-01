// The GM's asks for the breakdown: which messages ask, what meets one, and what stands in neither figure. The words are the GM's own.

use karo_os::tempdir::TempDir;
use serde_json::{json, Value};

use super::cli;
use crate::turns::screen::tests::{copied, from, sent, world, wrote};

const ASK: &str = "Thanks. Can you give me a TTT report on the tasks worked after those performance changes went in?";
const FOUR: &str = "can you show me TTT breakdowns for the 10th percentile, median, 90th percentile, and largest task in the after category?";
const PAGE: &str = "file:///home/x/.git/karo-ttt-pages/ttt.p.html";

// `r` at `time` of 2026-12-30, before the GM wanted the link where that is before 19:10.
fn at(time: &str, mut r: Value) -> Value {
    r["timestamp"] = json!(format!("2026-12-30T{time}:00.000Z"));
    r
}

fn gm(said: &str) -> Value {
    let mut r = from("human");
    r["message"]["content"] = json!(said);
    r
}

fn queued(said: &str) -> Value {
    json!({"type": "attachment", "attachment": {"type": "queued_command", "origin": {"kind": "human"}, "prompt": said}})
}

fn list(head: &str) -> String {
    format!("**{head}, 1m 10s**\n- **20s: reading**\n- **5s: planning**\n- **30s: writing**\n- **10s: tests**\n- **5s: handing in**\n")
}

fn four() -> String {
    [
        "10th percentile: S1",
        "Median: S2",
        "90th percentile: S3",
        "Largest: S4",
    ]
    .map(list)
    .concat()
}

// The page as `make ttt` writes it for the tasks `heads`.
fn paged(d: &TempDir, heads: &[&str]) {
    let one = |h: &&str| {
        format!("<h2>1 min 10 s: {h}</h2>\n<ul>\n<li>2 turns of the model</li>\n</ul>\n<p>What happened, in order:</p>\n<ul>\n<li><b>30.0 s: reading</b> (1 turn)</li>\n<li><b>40.0 s: writing</b> (1 turn)</li>\n</ul>\n")
    };
    std::fs::create_dir_all(d.join("karo-ttt-pages")).unwrap();
    let html: String = heads.iter().map(one).collect();
    std::fs::write(d.join("karo-ttt-pages/ttt.p.html"), html).unwrap();
}

fn told(d: &TempDir) -> (String, String) {
    let r = cli(d, ("2026-12-30T01:00:00Z", ""), "2026-12-30T23:00:00Z");
    assert_eq!(r.code, 0, "{}", r.stderr);
    let last = r.stdout.lines().last().unwrap().to_owned();
    (r.stdout, last)
}

fn said(tag: &str, records: &[Value]) -> (String, String) {
    told(&world(tag, records))
}

// Would catch the number calling the moment good at which the GM asked "why am I not seeing this here?": what stands in place of the report
// taken for it, or one that came late, in part, or in a tool's output alone.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn an_ask_is_met_by_the_report_alone() {
    let prose = "- **10th (S2954, 6m 40s):** no compiling.\n- **Median (S2715, 15m 18s):** 3 minutes of sleeping.\n| a | 5m |\nIn `/karo/ttt-report/after.txt`.";
    let tables = "**10th percentile: S2954, 6m 40s**\n\n| Step | Time |\n|---|---|\n| Reading | 20s |\n| Checks | 6s |\n";
    let three = ["10th percentile: S1", "Median: S2", "90th percentile: S3"]
        .map(list)
        .concat();
    let cases = [
        (ASK, four(), "met at 2026-12-30T04:16:00"),
        (
            ASK,
            prose.to_owned(),
            "NOT MET at 2026-12-30T04:16:00, one bullet of prose a task",
        ),
        (
            FOUR,
            tables.to_owned(),
            "NOT MET at 2026-12-30T04:16:00, tables in its place",
        ),
        (
            FOUR,
            three,
            "NOT MET at 2026-12-30T04:16:00, some of the tasks missing: slowest",
        ),
        (
            ASK,
            format!("It is at {PAGE}"),
            "NOT MET at 2026-12-30T04:16:00, a link alone",
        ),
        (
            ASK,
            "It is in `/karo/ttt-report/after.txt`.".to_owned(),
            "NOT MET at 2026-12-30T04:16:00, a path alone",
        ),
        (
            ASK,
            "I will show it later.".to_owned(),
            "NOT MET, no answer",
        ),
    ];
    for (n, (ask, answer, end)) in cases.into_iter().enumerate() {
        let result = json!({"type": "user", "message": {"content": [{"type": "tool_result", "content": four()}]}});
        let records = [
            at("04:15", gm(ask)),
            at("04:15", result),
            at("04:16", wrote(&answer)),
        ];
        let (all, last) = said(&format!("asked-{n}"), &records);
        let opening: String = ask.chars().take(100).collect();
        let held = all.starts_with(&format!("2026-12-30T04:15:00 \"{opening}\": {end}\n"));
        assert!(held, "{all}");
        assert_eq!(
            last,
            format!("NUMBER {} WORK 1", u8::from(!end.starts_with("met")))
        );
    }
    let late = [
        at("04:15", gm(ASK)),
        at("04:16", queued("Oh, and hurry.")),
        at("04:17", gm("Well?")),
        at("04:18", wrote(&four())),
    ];
    let (all, last) = said("asked-late", &late);
    let held_2 =
        all.contains("NOT MET, shown only after the GM wrote again, at 2026-12-30T04:18:00");
    assert!(held_2, "{all}");
    assert_eq!(last, "NUMBER 1 WORK 1");
    // of several answers the best counts
    let better = [
        at("04:15", gm(ASK)),
        at("04:16", wrote(&four())),
        at("04:17", wrote(tables)),
    ];
    assert_eq!(said("asked-best", &better).1, "NUMBER 0 WORK 1");
}

// Would catch a message about the report counted as an ask, one quoted by a summary, one in two copies of a transcript twice, or a day with no ask
// read as a good one.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn only_what_the_gm_asks_for_is_an_ask() {
    let none = [
        "I'd also like to see the task title in the report.  So like where we say 28 min 55 s: S2457 (3 crates changed).",
        "And am I correct that the TTT report itself is mechanically generated?",
        "What other token saving tasks do we have?",
        "Whatever happened to that report where you were gonna be showing me bulleted lists when I asked for the TTT breakdown?",
    ];
    let mut records: Vec<Value> = none.iter().map(|s| at("04:15", gm(s))).collect();
    records.push(at("04:15", sent(ASK)));
    records.push(at(
        "04:15",
        json!({"type": "user", "isCompactSummary": true, "message": {"content": ASK}}),
    ));
    let (all, last) = said("asked-none", &records);
    assert_eq!(last, "NUMBER 0 WORK 0");
    assert!(all.starts_with("0 of 0 asks"), "{all}");
    // what a program cannot tell is printed whole
    let maybe = [
        at("04:15", gm("Can you give me a report?")),
        at(
            "04:16",
            gm("I'm looking forward to having the new task time breakdown\nas soon as that lands."),
        ),
    ];
    let (all, last) = said("asked-maybe", &maybe);
    assert!(all.starts_with("DOUBTFUL 2026-12-30T04:15:00: Can you give me a report?\nDOUBTFUL 2026-12-30T04:16:00: I'm looking forward to having the new task time breakdown / as soon"), "{all}");
    assert_eq!(last, "NUMBER 0 WORK 0");
    let mut ask = at("04:15", gm(ASK));
    ask["uuid"] = json!("one");
    let d = copied("asked-copied", &[ask.clone()], &[ask]);
    assert_eq!(told(&d).1, "NUMBER 1 WORK 1");
}

// Would catch an ask for later called unmet while its tasks are at work, judged by a report on others, or lost once it is answered in later hours;
// and the GM's complaint of what was shown left unsaid.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn an_ask_for_later_is_judged_by_the_report_when_it_comes() {
    let later = "I wonder whether 2457 and 2431 might be worth pulling in, and then we can kind of just do TTT breakdowns on the two of them after they're done.";
    let mut records = vec![
        at("00:39", gm(later)),
        at(
            "00:56",
            queued("and then we can do TTT breakdowns on them to see how that kind of task looks"),
        ),
        at("01:12", wrote(&list("S1"))),
        at(
            "01:48",
            gm("okay, when those land please show me the latest report"),
        ),
    ];
    let (all, last) = said("asked-waits", &records);
    let waiting = all.matches("WAITING, asked for later, ").count();
    assert_eq!(waiting, 3, "{all}");
    let held = all.contains("WAITING, asked for later, 21.2 hours by now");
    assert!(held, "{all}");
    assert_eq!(last, "NUMBER 0 WORK 0");
    let packed = "**S2457 (the tests), 5m**\n- **2m: ran 470 tests (29s); then a script (1m 7s)**\n- **3m: writing**\n**S2431, 1m**\n- **1m: writing**\n";
    records.push(at("07:50", wrote(packed)));
    records.push(at("16:08", gm("Yes please to both.\n\nAlso, I do not like this short report.  It puts too much on each individual bullet point.")));
    let (all, last) = said("asked-shown", &records);
    let end = "NOT MET at 2026-12-30T07:50:00, packed, 1 of 2 bullets hold several steps (S2457)\n  COMPLAINT 2026-12-30T16:08:00: \"Also, I do not like this short report.\"";
    assert_eq!(all.matches(end).count(), 3, "{all}");
    assert_eq!(last, "NUMBER 3 WORK 3");
    let pronoun = "And then after you have done the kind of short report, can you show me that so that I can look at it?";
    let records = [
        at("04:21", wrote("The TTT is being mended.")),
        at("05:21", gm(pronoun)),
    ];
    assert!(said("asked-that", &records).0.contains(": WAITING"));
}

// Would catch the number holding the session to the lists the GM no longer wants, or passing them where nobody asked.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn since_the_gm_wants_the_page_its_link_meets_an_ask() {
    let end = |tag: &str, ask: &str, answer: &str, heads: &[&str]| {
        let d = world(tag, &[at("20:00", gm(ask)), at("20:01", wrote(answer))]);
        paged(&d, heads);
        let (all, last) = told(&d);
        let line = all.lines().next().unwrap();
        let end = line
            .split_once("\": ")
            .unwrap()
            .1
            .replace(" at 2026-12-30T20:01:00", "");
        (end, last)
    };
    let ranks = [
        "S1, 10th percentile",
        "S2, median",
        "S3, 90th percentile, and the slowest",
    ];
    let link = format!("* S1: 1 min 10 s\n\nThe report: {PAGE}");
    let met = ("met".to_owned(), "NUMBER 0 WORK 1".to_owned());
    assert_eq!(end("link", ASK, &link, &ranks), met);
    assert_eq!(end("link-few", ASK, &link, &["S1", "S2"]), met);
    let missed = |why: &str| (format!("NOT MET, {why}"), "NUMBER 1 WORK 1".to_owned());
    let of = "Can you show me the TTT breakdown of S1 and S9?";
    assert_eq!(
        end("link-other", of, &link, &["S1", "S2"]),
        missed("some of the tasks missing: S9")
    );
    let both = format!("{}{link}", list("S1"));
    assert_eq!(
        end("link-lists", ASK, &both, &ranks),
        missed("the lists on the screen too")
    );
    assert_eq!(
        end("lists", ASK, &four(), &ranks),
        missed("lists and no link")
    );
    // asked for on the screen, they are what is wanted
    let here = "Can you show me the TTT breakdown on the screen?";
    let d = world(
        "lists-asked",
        &[at("20:00", gm(here)), at("20:01", wrote(&four()))],
    );
    assert_eq!(told(&d).1, "NUMBER 0 WORK 1");
    // a page the machine no longer has
    let d = world(
        "link-gone",
        &[at("20:00", gm(ASK)), at("20:01", wrote(&link))],
    );
    let (all, last) = told(&d);
    let held =
        all.contains("NOT KNOWN, the page linked at 2026-12-30T20:01:00 is gone: ttt.p.html");
    assert!(held, "{all}");
    assert_eq!(last, "NUMBER 0 WORK 0");
    let d = world(
        "lists-unasked",
        &[
            at("18:00", wrote(&four())),
            at("20:01", wrote(&four())),
            at("20:02", wrote("**S1**\n- 5s: a\n")),
        ],
    );
    let (all, last) = told(&d);
    let held_2 = all.starts_with(
        "2026-12-30T20:01:00 UNASKED, lists on the screen: \"**10th percentile: S1, 1m 10s**",
    );
    assert!(held_2, "{all}");
    assert_eq!(last, "NUMBER 0 WORK 0");
}

// Would catch a list held to no record though a page has the task, a report of few tasks with one left out called whole, and an ask from before the
// hours counted in them.
#[test]
fn a_list_is_held_to_the_page_that_has_its_task() {
    let short = list("S1").replace("- **30s: writing**\n", "");
    let d = world(
        "asked-record",
        &[at("04:15", gm(ASK)), at("04:16", wrote(&short))],
    );
    paged(&d, &["S1", "S2"]);
    assert!(told(&d)
        .0
        .contains("steps left out, 1 of the record's 2 are told (S1)"));
    let part = format!("{}{PAGE}", list("S1"));
    let d = world(
        "asked-part",
        &[
            at("00:15", gm(ASK)),
            at("04:15", gm(ASK)),
            at("04:16", wrote(&part)),
        ],
    );
    paged(&d, &["S1", "S2"]);
    let (all, last) = told(&d);
    assert!(all.contains("some of the tasks missing: S2"), "{all}");
    assert_eq!(last, "NUMBER 1 WORK 1");
    let refused = cli(&d, ("x", ""), "2026-12-30T23:00:00Z");
    assert_eq!(refused.code, 2);
    assert!(refused.stderr.starts_with("ttt-shown: SINCE="));
}

// Would catch another report's page, which stands in the same folder, taken for the breakdown shown, and an ask for that report for an ask for it.
// Asserts TASK_USAGE_LOGGED.ttt_told_one_way.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn another_reports_page_and_an_ask_for_it_are_not_the_breakdowns() {
    let other = PAGE.replace("ttt.p", "promotion-report.p");
    let old = PAGE.replace("ttt.p", "promotions-2026-12-30T210553Z");
    let dated = PAGE.replace("ttt.p", "2026-12-30T180000Z");
    let end = |tag: &str, time: &str, ask: &str, answer: &str| {
        let later = format!("{}:01", &time[..2]);
        let d = world(tag, &[at(time, gm(ask)), at(&later, wrote(answer))]);
        paged(&d, &["S1", "S2"]);
        let dir = d.join("karo-ttt-pages");
        std::fs::copy(dir.join("ttt.p.html"), dir.join("2026-12-30T180000Z.html")).unwrap();
        for page in ["promotion-report.p", "promotions-2026-12-30T210553Z"] {
            std::fs::write(dir.join(page).with_extension("html"), "<h2>S1</h2>").unwrap();
        }
        told(&d)
    };
    for (n, link) in [&other, &old].into_iter().enumerate() {
        for time in ["20:00", "04:00"] {
            let (all, last) = end(&format!("other-{n}-{}", &time[..2]), time, ASK, link);
            assert!(all.contains("NOT MET, no answer"), "{all}");
            assert_eq!(last, "NUMBER 1 WORK 1");
        }
    }
    let both = format!("{other} and {PAGE}");
    for (n, link) in [&both, &dated].into_iter().enumerate() {
        let (all, last) = end(&format!("own-{n}"), "20:00", ASK, link);
        assert_eq!(last, "NUMBER 0 WORK 1", "{all}");
    }
    let asks = [
        ("Can you show me the HTML report for the promotion report?", 0, false),
        ("Now, as far as validation generally and promotion generally, then can you give me some breakdowns, like essentially TTT breakdowns?", 0, true),
        ("Can you show me the promotion report and the TTT report?", 1, false),
        ("Can you show me a TTT breakdown of the tasks since the last promotion?", 1, false),
    ];
    for (n, (ask, count, doubtful)) in asks.into_iter().enumerate() {
        let records = [
            at("20:00", wrote("The TTT is being mended.")),
            at("20:10", gm(ask)),
            at("20:11", wrote(PAGE)),
        ];
        let d = world(&format!("ask-other-{n}"), &records);
        paged(&d, &["S1", "S2"]);
        let (all, last) = told(&d);
        assert_eq!(last, format!("NUMBER 0 WORK {count}"), "{all}");
        assert_eq!(all.contains("DOUBTFUL"), doubtful, "{all}");
    }
}

// Would catch a list on the screen held to another report's page that names its task.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn a_list_is_held_to_no_other_reports_page() {
    let records = [at("04:15", gm(ASK)), at("04:16", wrote(&list("S1")))];
    let d = world("other-record", &records);
    paged(&d, &["S1"]);
    let dir = d.join("karo-ttt-pages");
    std::fs::rename(dir.join("ttt.p.html"), dir.join("usage-report.p.html")).unwrap();
    let (all, last) = told(&d);
    assert_eq!(last, "NUMBER 0 WORK 1", "{all}");
}
