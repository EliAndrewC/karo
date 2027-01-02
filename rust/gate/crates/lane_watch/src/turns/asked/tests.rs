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

// The page as `make ttt` writes it for the tasks `heads`, made at 20:00:30 of the half hour before 20:00.
fn paged(d: &TempDir, heads: &[&str]) {
    page_of(d, "ttt.p", heads, ("19:30", "20:00", "20:00:30"));
}

// The page `name` of the tasks `heads`, finished between two times of 2026-12-30, its file written at a third.
fn page_of(d: &TempDir, name: &str, heads: &[&str], (from, to, made): (&str, &str, &str)) {
    let count = heads.len();
    let one = |h: &&str| {
        format!("<h2>1 min 10 s: {h}</h2>\n<ul>\n<li>2 turns of the model</li>\n</ul>\n<p>What happened, in order:</p>\n<ul>\n<li><b>30.0 s: reading</b> (1 turn)</li>\n<li><b>40.0 s: writing</b> (1 turn)</li>\n</ul>\n")
    };
    std::fs::create_dir_all(d.join("karo-ttt-pages")).unwrap();
    let told: String = heads.iter().map(one).collect();
    let html = format!("<h1>The time, turns and tokens of the {count} tasks finished 2026-12-30T{from}:00Z to 2026-12-30T{to}:00Z</h1>\n{told}");
    let at = d.join("karo-ttt-pages").join(format!("{name}.html"));
    std::fs::write(&at, html).unwrap();
    let secs = karo_os::iso::parse(&format!("2026-12-30T{made}Z")).unwrap();
    let time = std::time::UNIX_EPOCH + std::time::Duration::from_secs_f64(secs);
    std::fs::File::options()
        .append(true)
        .open(&at)
        .unwrap()
        .set_modified(time)
        .unwrap();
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
    let met = |count: usize| {
        (
            format!("met, {count} tasks finished 2026-12-30T19:30:00Z to 2026-12-30T20:00:00Z"),
            "NUMBER 0 WORK 1".to_owned(),
        )
    };
    assert_eq!(end("link", ASK, &link, &ranks), met(3));
    assert_eq!(end("link-few", ASK, &link, &["S1", "S2"]), met(2));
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
        page_of(&d, "ttt.p", &["S1", "S2"], ("19:30", "20:10", "20:10:30"));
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

// One ask at 20:10 answered at 20:20 with the page `name`, of `hours` and made at a third time: how it was judged, and the last line.
fn judged(tag: &str, ask: &str, hours: (&str, &str, &str)) -> (String, String) {
    let claim = format!("The report covers 28 tasks finished since 3:30 PM: {PAGE}");
    let records = [at("20:10", gm(ask)), at("20:20", wrote(&claim))];
    let d = world(tag, &records);
    page_of(&d, "ttt.p", &["S1", "S2"], hours);
    told(&d)
}

const RECENT: &str = "I would love to see a TTT breakdown of what we have recently done.";
const OLD: (&str, &str, &str) = ("07:20", "07:50", "07:51:00");

// Would catch one old link given to every ask passing as an answer, whatever the message beside it claims, and an honest page refused.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
// SLOW: each case is a transcript and its pages written and read as the target reads them, a page's own time among them
#[test]
fn a_page_meets_an_ask_by_the_tasks_it_tells() {
    let any = "Can you show me the TTT report?";
    let fresh = ("18:00", "20:11", "20:12:00");
    let cases = [
        (RECENT, OLD, "NOT MET"),
        (RECENT, ("07:20", "07:50", "20:12:00"), "NOT MET"),
        (RECENT, fresh, "met"),
        (RECENT, ("18:00", "20:05", "20:06:00"), "DOUBTFUL"),
        (any, OLD, "NOT MET"),
        (any, fresh, "met"),
        (any, ("07:20", "07:50", "20:12:00"), "DOUBTFUL"),
        // made again after it was shown: only its own hours can say that it stood
        (any, ("18:00", "20:11", "22:00:00"), "met"),
        (any, ("18:00", "20:05", "22:00:00"), "DOUBTFUL"),
        // the GM, 2027-01-01T14:08:51Z
        ("Can you prepare me a TTT report, a promotion report, and a usage report for the past ~6 hours?", ("14:00", "20:00", "20:12:00"), "met"),
        ("Can you show me the TTT report of S1?", OLD, "met"),
        (
            "Can you show me a TTT report of the tasks since S1 landed?",
            OLD,
            "NOT MET",
        ),
    ];
    for (n, (ask, hours, end)) in cases.into_iter().enumerate() {
        let (all, last) = judged(&format!("covers-{n}"), ask, hours);
        assert!(all.contains(&format!("\": {end}")), "{n}: {all}");
        let stated = format!("2 tasks finished 2026-12-30T{}:00Z to", hours.0);
        assert!(all.contains(&stated), "{all}");
        let figures = [
            ("met", "0 WORK 1"),
            ("NOT MET", "1 WORK 1"),
            ("DOUBTFUL", "0 WORK 0"),
        ];
        let figure = figures.iter().find(|f| f.0 == end).unwrap().1;
        assert_eq!(last, format!("NUMBER {figure}"), "{all}");
        let counted = all.contains(&format!(
            "neither figure: {} doubtful",
            u8::from(end == "DOUBTFUL")
        ));
        assert!(counted, "{all}");
    }
    let (all, _) = judged("covers-words", any, ("07:20", "07:50", "20:12:00"));
    let whole = "a new page that ends long before the ask: 2 tasks finished 2026-12-30T07:20:00Z to 2026-12-30T07:50:00Z; asked: \"Can you show me the TTT report?\"";
    assert!(all.contains(whole), "{all}");
}

// Would catch the older page named beside the one that answers judged in its place, and a page with no task on it called whole.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
// SLOW: each case is a transcript and its pages written and read as the target reads them, a page's own time among them
#[test]
fn the_best_of_the_pages_linked_answers() {
    let both = format!(
        "{PAGE} and, as before, {}",
        PAGE.replace("ttt.p", "ttt.old")
    );
    let swapped = format!("{} and {PAGE}", PAGE.replace("ttt.p", "ttt.old"));
    for (n, said) in [both, swapped].into_iter().enumerate() {
        let records = [at("20:10", gm(RECENT)), at("20:20", wrote(&said))];
        let d = world(&format!("covers-two-{n}"), &records);
        page_of(&d, "ttt.p", &["S1"], ("18:00", "20:11", "20:12:00"));
        page_of(&d, "ttt.old", &["S2"], OLD);
        assert_eq!(told(&d).1, "NUMBER 0 WORK 1");
    }
    let records = [at("20:10", gm(RECENT)), at("20:20", wrote(PAGE))];
    let d = world("covers-none", &records);
    page_of(&d, "ttt.p", &[], ("18:00", "20:11", "20:12:00"));
    let (all, last) = told(&d);
    let held = all.contains("no task on the page linked: ttt.p.html");
    assert!(held, "{all}");
    assert_eq!(last, "NUMBER 1 WORK 1");
}

// Would catch a link to nothing counted as unknown, where the GM opens it and sees nothing, and one swept by its age counted as never there.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
// SLOW: each case is a transcript and its pages written and read as the target reads them, a page's own time among them
#[test]
fn a_page_that_is_gone_is_not_met_unless_it_was_swept() {
    let d = world(
        "covers-gone",
        &[at("20:10", gm(ASK)), at("20:20", wrote(PAGE))],
    );
    let (all, last) = told(&d);
    let end = "NOT MET at 2026-12-30T20:20:00, the page linked does not stand: ttt.p.html";
    assert!(all.contains(end), "{all}");
    assert_eq!(last, "NUMBER 1 WORK 1");
    let window = ("2026-12-30T01:00:00Z", "2026-12-30T23:00:00Z");
    let later = cli(&d, window, "2027-01-08T00:00:00Z").stdout;
    let end = "NOT KNOWN, the page linked at 2026-12-30T20:20:00 is gone, older than pages are kept: ttt.p.html";
    assert!(later.contains(end), "{later}");
    let held = later.contains(" 0 waiting, 1 not known, 0 lists unasked\nNUMBER 0 WORK 0\n");
    assert!(held, "{later}");
}

// Would catch an ask for later that is never answered waiting for good in neither figure, or counted in two stretches of hours.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
// SLOW: each case is a transcript and its pages written and read as the target reads them, a page's own time among them
#[test]
fn an_ask_for_later_waits_a_day_and_no_more() {
    let ask = "Okay, when those land please show me the TTT report.";
    let mut late = wrote(PAGE);
    late["timestamp"] = json!("2026-12-31T21:00:00.000Z");
    let d = world("covers-late", &[at("20:10", gm(ask)), late]);
    page_of(&d, "ttt.p", &["S1"], OLD);
    let read = |since: &str, until: &str| cli(&d, (since, until), until).stdout;
    let waits = read("2026-12-30T20:00:00Z", "2026-12-31T20:00:00Z");
    let held_2 = waits.contains("WAITING, asked for later, 23.8 hours by now");
    assert!(held_2, "{waits}");
    let held_3 = waits.contains(" 1 waiting, 0 not known, 0 lists unasked\nNUMBER 0 WORK 0\n");
    assert!(held_3, "{waits}");
    let over = read("2026-12-31T20:00:00Z", "2026-12-31T22:00:00Z");
    let end = "NOT MET, asked for later and not shown in 24 hours, by 2026-12-31T20:10:00Z";
    assert!(over.contains(end), "{over}");
    assert!(over.ends_with("NUMBER 1 WORK 1\n"), "{over}");
    let after = read("2026-12-31T20:30:00Z", "2026-12-31T22:00:00Z");
    assert!(after.ends_with("NUMBER 0 WORK 0\n"), "{after}");
    // what it waited for finished after the ask, so the page is held to the time it was shown
    for (n, (hours, number)) in [
        (("18:00", "20:11", "20:12:00"), 1),
        (("18:00", "22:30", "22:31:00"), 0),
    ]
    .into_iter()
    .enumerate()
    {
        let ask = format!("{ask} Of what we have recently done, I mean.")
            .replace("report. Of", "report of");
        let d = world(
            &format!("covers-later-{n}"),
            &[at("20:10", gm(&ask)), at("22:40", wrote(PAGE))],
        );
        page_of(&d, "ttt.p", &["S1"], hours);
        assert_eq!(told(&d).1, format!("NUMBER {number} WORK 1"));
    }
}

// Would catch the link that the GM asks for once more, in their words of 2026-12-31T16:27:39Z, passed over, or any old link taken for it.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
// SLOW: each case is a transcript and its pages written and read as the target reads them, a page's own time among them
#[test]
fn a_link_asked_for_again_is_the_one_given_last() {
    let again = "Thanks. And I can't find the link to the TTT report that I had you prepare for our overnight work. Can you give me that link again to the file in the local file system that has it? Thanks.";
    let remind = "Also, can you remind me of the link to the TTT report for the tasks that I asked for a while back?";
    let [old, last, other] = ["ttt.old", "ttt.p", "ttt.x"].map(|n| PAGE.replace("ttt.p", n));
    let night = "Can you give me the link to the overnight TTT report again?";
    for (n, ask) in [again, remind, night].into_iter().enumerate() {
        let ends = [
            (&last, "met at"),
            (&old, "DOUBTFUL at"),
            (&other, "NOT MET at"),
        ];
        for (m, (link, end)) in ends.into_iter().enumerate() {
            let records = [
                at("19:20", wrote(&old)),
                at("19:30", wrote(&last)),
                at("21:10", gm(ask)),
                at("21:11", wrote(link)),
            ];
            let d = world(&format!("covers-again-{n}-{m}"), &records);
            for name in ["ttt.p", "ttt.old", "ttt.x"] {
                page_of(&d, name, &["S1", "S2"], OLD);
            }
            let (all, _) = told(&d);
            let held = all.contains(&format!("\": {end} 2026-12-30T21:11:00"));
            assert!(held, "{all}");
        }
    }
    // a new report asked for with the same words is no link given before
    let new = "Remind me how we are doing: can you show me a TTT report of what we recently did, as I asked a while ago?";
    let records = [
        at("19:30", wrote(&last)),
        at("21:10", gm(new)),
        at("21:11", wrote(&last)),
    ];
    let d = world("covers-again-new", &records);
    page_of(&d, "ttt.p", &["S1", "S2"], OLD);
    assert_eq!(told(&d).1, "NUMBER 1 WORK 1");
    // another thing's link asked for again, the breakdown named nowhere near
    let none = [at(
        "20:10",
        gm("The report is fine. Can you give me the link to the queue again?"),
    )];
    assert_eq!(said("covers-other-link", &none).1, "NUMBER 0 WORK 0");
}

// Would catch the breakdown of a gap between builders, in the GM's words of 2026-12-31T21:08:44Z, counted as an ask for the tasks' own.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
// SLOW: each case is a transcript and its pages written and read as the target reads them, a page's own time among them
#[test]
fn the_breakdown_of_another_time_is_doubtful() {
    let gap = "Can you pick some median case that was around 38 seconds and then show me what the actual breakdown of that time is?";
    let records = [at("20:10", gm(gap)), at("20:11", wrote("| a | 7 s |"))];
    let (all, last) = said("covers-gap", &records);
    let held = all.starts_with("DOUBTFUL 2026-12-30T20:10:00: Can you pick");
    assert!(held, "{all}");
    assert_eq!(last, "NUMBER 0 WORK 0");
    let ours = [at(
        "20:10",
        gm("Can you show me the breakdown of what we did?"),
    )];
    assert_eq!(said("covers-ours", &ours).1, "NUMBER 1 WORK 1");
}

// Would catch `them` in another sentence taking the tasks of an ask before, so that the new page of old hours that the GM was shown on
// 2026-12-30T22:07:13Z passes as the tasks they named.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
// SLOW: two transcripts and their pages written and read as the target reads them, a page's own time among them
#[test]
fn them_means_the_tasks_before_in_the_asking_sentence_alone() {
    let asks = [
        ("Take those off the list, I do not need them. I would like to see another TTT report after we have addressed all known issues with it.", "DOUBTFUL"),
        ("I would like to see another TTT report on them after we have addressed all known issues with it.", "met"),
    ];
    for (n, (ask, end)) in asks.into_iter().enumerate() {
        let records = [
            at("20:01", gm("Can you show me the TTT report of S1 and S2?")),
            at("20:10", gm(ask)),
            at("20:20", wrote(PAGE)),
        ];
        let d = world(&format!("covers-them-{n}"), &records);
        page_of(&d, "ttt.p", &["S1", "S2"], ("07:20", "07:50", "20:12:00"));
        let (all, _) = told(&d);
        let held = all.contains(&format!("\": {end} at 2026-12-30T20:20:00"));
        assert!(held, "{all}");
    }
}
