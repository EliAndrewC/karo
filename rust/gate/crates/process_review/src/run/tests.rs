// The daily review on a made-up project: a run from its first row to its end, what it files and leaves, and how it judges what it filed.

use std::cell::RefCell;
use std::collections::BTreeMap;

use karo_lane_facts::watch_filing::waiting;
use karo_os::tempdir::TempDir;
use serde_json::{json, Value};

use super::settings::Settings;
use super::{begin, cli, rows, said, take, Place};

mod changes;
mod judged;
mod sifted;
mod start;
mod words;

const NOW: &str = "2026-12-31T12:00:00Z";
const CHECKLIST: &str =
    "# A list\n\n- **T1. Has it one cause?** Ask.\n- **T2. How much?** Ask.\n- **Note.** None.\n";

// The project, what `make` and `git` print there by their words, and what `make` was asked.
struct World {
    dir: TempDir,
    prints: RefCell<BTreeMap<String, String>>,
    asked: RefCell<Vec<String>>,
}

impl World {
    fn new(tag: &str) -> Self {
        let w = Self {
            dir: TempDir::new(tag),
            prints: RefCell::default(),
            asked: RefCell::default(),
        };
        for agent in [
            "process-review",
            "process-review-cause",
            "step-sentence",
            "step-estimate",
        ] {
            w.write(&format!(".claude/agents/{agent}.md"), "");
        }
        w.write("lists/tasks.md", CHECKLIST);
        w.write(
            "lists/sizes.md",
            "| size | up to |\n|---|---|\n| some tenths | 0.7 s |\n",
        );
        w.write(".settings/estimates.json", "[]");
        w.write("git/karo-lane/none", "");
        w.set(&json!({}));
        w.prints("tasks 2026-12-30T12:00:00Z", "see: made it TEXT=a-page");
        w.prints("tasks TEXT=a-page", "the report\n");
        w.prints("limits", "its figures");
        w
    }

    // The settings, with `more` over them.
    fn set(&self, more: &Value) {
        let mut set = json!({"on": true, "least-hours": 12, "days": 14, "tokens": 1000, "shares": {"process-review": 300}, "steps-an-asking": 2, "tokens-a-point": 100, "findings-an-asking": 8, "judged": 2, "look-after-hours": 48, "look-tail-after-hours": 96, "varies-too-much": 0.5, "settled-after-hours": 408, "steps": "steps", "sizes": "lists/sizes.md", "estimates": ".settings/estimates.json", "reports": [
            {"name": "tasks", "holds": "", "checklist": "lists/tasks.md", "commands": ["tasks {since}", "tasks TEXT={TEXT}", "limits"], "nothing": ""},
            {"name": "moves", "holds": "move:", "checklist": "lists/tasks.md", "commands": ["moves"], "nothing": "no moves"}]});
        for (k, v) in more.as_object().into_iter().flatten() {
            set[k] = v.clone();
        }
        self.write(".settings/process-review.json", &set.to_string());
    }

    fn write(&self, path: &str, text: &str) {
        let at = self.dir.path().join(path);
        std::fs::create_dir_all(at.parent().unwrap()).unwrap();
        std::fs::write(at, text).unwrap();
    }

    fn read(&self, path: &str) -> String {
        std::fs::read_to_string(self.dir.path().join(path)).unwrap()
    }

    fn prints(&self, words: &str, text: &str) {
        self.prints
            .borrow_mut()
            .insert(words.to_owned(), text.to_owned());
    }

    // What `make` and `git` say of `words`, which is kept as asked.
    fn asks(&self) -> impl Fn(&[&str]) -> Result<String, String> + '_ {
        |words| {
            let words = words.join(" ");
            self.asked.borrow_mut().push(words.clone());
            let found = self.prints.borrow().get(&words).cloned();
            found.ok_or_else(|| "No rule to make target".to_owned())
        }
    }

    fn with<T>(&self, run: impl Fn(&Place<'_>) -> T) -> T {
        let asks = self.asks();
        let (common, tree) = (self.dir.path().join("git"), self.dir.path().to_path_buf());
        run(&Place {
            common,
            tree,
            make: &asks,
            git: &asks,
        })
    }

    fn begin(&self, now: &str) -> String {
        self.with(|p| begin(p, now)).unwrap()
    }

    // The last row's agent has said `text` for `tokens`; the line on the run.
    fn answer(&self, text: &str, tokens: u64, capped: bool) -> String {
        let last = self.last();
        let (run, n) = (last["run"].as_str().unwrap(), last["n"].as_u64().unwrap());
        self.write("said", text);
        let log = self.dir.path().join("said");
        self.with(|p| {
            take(
                p,
                (run, usize::try_from(n).unwrap()),
                &log,
                (tokens, capped),
            )
        })
        .unwrap()
    }

    fn last(&self) -> Value {
        rows(&self.dir.path().join("git")).pop().unwrap()
    }

    fn page(&self) -> String {
        self.read(&format!(
            "git/karo-lane/process-review-{}.md",
            self.last()["run"].as_str().unwrap().replace(':', "")
        ))
    }

    fn filed(&self) -> Vec<String> {
        waiting(&self.dir.path().join("git"))
            .into_iter()
            .map(|f| f.title)
            .collect()
    }
}

// A flag of `step` that loses `loss` seconds a day.
fn flag(step: &str, flag: &str, loss: u32) -> String {
    format!(
        "FLAG {}\n",
        json!({"step": step, "flag": flag, "figure": 5.8, "should": "some tenths", "runs": 340, "longest": 60, "past": 1.2, "since": "2026-12-29", "loss_s": loss, "waited": true, "task": ""})
    )
}

fn task(of: &str, title: &str) -> String {
    format!("{of}: TASK {title} | NOW 5.8 s | SHOULD 0.3 s | BY make step-times STEP=a | WHY open.rs, line 40\n")
}

const ALL_WRONG: &str = "1: WRONG slow\n2: WRONG slow\n3: WRONG slow\n4: WRONG slow\n5: FINE it waits\nT1: WRONG one cause\nT2: FINE 3 of 40\n";

fn four() -> String {
    let flags = [
        ("a", "above", 10),
        ("b", "slower", 40),
        ("c", "tail", 30),
        ("d", "above", 20),
        ("e", "below", 1),
    ];
    let flags: String = flags.iter().map(|(s, f, l)| flag(s, f, *l)).collect();
    flags + "TOTAL 1000\n"
}

// Catches an agent asked out of its turn, a finding asked out of the order of what it loses, and a task cut by a count.
// Asserts PROCESS_REVIEWED_DAILY.run_after_a_days_tasks.
#[test]
fn a_run_goes_through_its_agents_and_files_every_task() {
    let w = World::new("review-run");
    w.prints("steps", &(four() + "UNESTIMATED new\n"));
    assert!(w.begin(NOW).contains("waiting for step-sentence; 0.00 million tokens; skipped: moves: there is no such report yet"));
    // a sentence with a time in it is sent back, once
    w.answer("`new` | every page is known in 3 s", 1, false);
    assert!(w.last()["ask"]["say"]
        .as_str()
        .unwrap()
        .contains("your sentence held a time"));
    w.answer("`new` | every page is known", 1, false);
    let ask = w.last()["ask"].clone();
    assert_eq!(ask["agent"], "step-estimate");
    assert!(ask["say"]
        .as_str()
        .unwrap()
        .ends_with("- `new`: every page is known\n"));
    w.prints(
        "file-staged FILES=.settings/estimates.json MSG=chore: the daily review's estimates: 1 steps",
        "",
    );
    w.answer("`new` | some tenths | page | 10 pages read", 1, false);
    let estimates: Value = serde_json::from_str(&w.read(".settings/estimates.json")).unwrap();
    assert_eq!(
        (&estimates[0]["size"], &estimates[0]["accomplishes"]),
        (&json!("some tenths"), &json!("every page is known"))
    );
    let ask = w.last()["ask"].clone();
    assert_eq!(
        (&ask["agent"], &ask["of"], &ask["share"]),
        (
            &json!("process-review"),
            &json!(["1", "2", "3", "4", "5", "T1", "T2"]),
            &json!(300)
        )
    );
    assert!(w.page().contains("2. `b`: 340 runs, median 5.8 s, longest 60 s; slower than its own past; expected some tenths; the week before 1.2 s; since 2026-12-29; a day loses 40 s, someone waited\n"));
    w.answer(ALL_WRONG, 97, false);
    // those that lose most first, and no bound of tokens for it
    let ask = w.last()["ask"].clone();
    assert_eq!(
        (&ask["agent"], &ask["of"], &ask["share"]),
        (
            &json!("process-review-cause"),
            &json!(["2", "3", "T1", "4", "1"]),
            &Value::Null
        )
    );
    let said = [
        task("1", "A"),
        task("2", "B"),
        task("3, T1", "C"),
        task("4", "D"),
    ]
    .concat();
    let line = w.answer(&said, 100, false);
    assert_eq!(line, "RUN 2026-12-31T12:00:00Z: 5 findings, 4 tasks filed, 0 left; 0.00 million tokens; skipped: moves: there is no such report yet\n");
    assert_eq!(w.filed(), ["B", "C", "D", "A"]);
    // what the session is woken with: the run's line and its page
    let tell = w.last()["tell"].as_str().unwrap().to_owned();
    assert!(tell.starts_with(line.trim_end()));
    assert!(tell.ends_with("/karo-lane/process-review-2026-12-31T120000Z.md"));
    assert!(w
        .page()
        .contains("## The review itself\n\n- 2026-12-31T12:00:00Z: 0.00 of 0.00 million tokens"));
    assert!(w.page().contains(
        "Tasks the review filed: 4; landed and judged: 0; of those, lowered their figure: 0\n"
    ));
}

// Catches a finding dropped at the limit, an asking of causes that takes all at once or stops after one, one cause filed twice, and a carried
// finding asked after the day's own or twice.
// Asserts PROCESS_REVIEWED_DAILY.checklist_read_cheaply.
#[test]
fn what_the_limit_leaves_is_carried_to_the_next_run_and_asked_first() {
    let w = World::new("review-carried");
    w.set(&json!({"findings-an-asking": 2}));
    w.prints("steps", &(four() + "TOTAL 1000\n"));
    w.begin(NOW);
    w.answer(
        "1, 2, 3, 4: WRONG slow\n5: FINE it waits\nT1: WRONG `e` is one cause\nT2: FINE no",
        1,
        false,
    );
    assert_eq!(w.last()["ask"]["of"], json!(["2", "3"]));
    w.answer(&task("2, 3", "one cause"), 1, false);
    assert_eq!(w.last()["ask"]["of"], json!(["4", "1"]));
    // the limit is met by this asking: T1 is never asked
    let line = w.answer(
        &(task("4", "one cause") + "1: PROPOSE the limit is too low"),
        1000,
        false,
    );
    assert!(line.contains("1 tasks filed, 0 left;"), "{line}");
    assert!(line.contains("; carried to the next run: 1;"), "{line}");
    // what was carried is not dropped
    let told = w.with(|p| cli(&["report".to_owned()], p)).stdout;
    assert!(told.contains("DROPPED 0\n"), "{told}");
    let page = w.page();
    assert!(page.contains("## Carried to the next run, which asks them first\n\n- T1: T1 of the report tasks, WRONG `e` is one cause; waiting for 1 runs"), "{page}");
    assert!(page.contains("the limit met; carried over 1 findings, the oldest for 1 runs; not answered or failed: none\n"), "{page}");
    // the next run: limit met again before any cause is asked
    w.prints("tasks 2026-12-31T12:00:00Z", "TEXT=a-page");
    w.prints("steps", &flag("a", "above", 10));
    w.begin("2027-01-01T12:00:00Z");
    assert!(w
        .page()
        .contains("## Carried from the run before\n\n- K1: T1 of the report tasks"));
    w.answer("1: WRONG slow\nT1: WRONG again\nT2: FINE no", 1000, false);
    assert_eq!(w.last()["carried"][0]["runs"], 2);
    assert_eq!(w.last()["carried"].as_array().unwrap().len(), 2);
    // then asked, and first; the question wrong again is not asked twice
    w.prints("tasks 2027-01-01T12:00:00Z", "TEXT=a-page");
    w.begin("2027-01-02T12:00:00Z");
    w.answer("1: WRONG slow\nT1: WRONG again\nT2: FINE no", 1, false);
    assert_eq!(w.last()["ask"]["of"], json!(["K1", "K2"]));
    // the step wrong again is K2, so nothing more is asked
    w.answer("K1, K2: NOTHING one cause", 1, false);
    assert_eq!(w.last()["carried"], json!([]));
    let report = w.with(|p| cli(&["report".to_owned()], p)).stdout;
    assert!(report.contains("DROPPED 0\nASKINGS 1\n"), "{report}");
    let held = report.contains("Tasks the review filed: 1; landed and judged: 0");
    assert!(held, "{report}");
}

// Catches every new step asked of in one go, where an agent ended at its share loses them all; the steps with the most time not asked of first; and a
// size asked for before the last sentence, or for a step that got none.
// Asserts PROCESS_REVIEWED_DAILY.expected_time_blind.
#[test]
fn sentences_are_asked_for_a_few_steps_at_a_time_and_a_lost_asking_loses_only_its_own() {
    let w = World::new("review-few");
    let new = ["z", "c", "y", "b", "x"].map(|s| format!("UNESTIMATED {s}\n"));
    w.prints("steps", &new.concat());
    w.begin(NOW);
    let ask = w.last()["ask"].clone();
    assert_eq!(
        (&ask["agent"], &ask["of"]),
        (&json!("step-sentence"), &json!(["z", "c"]))
    );
    // ended at its share: it said nothing, and it is not asked again in this run
    w.answer("", 1, false);
    assert_eq!(w.last()["ask"]["of"], json!(["y", "b"]));
    // the one sent back goes with the next step
    w.answer("`y` | every page is known\n`b` | known in 3 s", 1, false);
    assert_eq!(w.last()["ask"]["of"], json!(["b", "x"]));
    w.answer("`b` | a page is known\n`x` | a link is known", 1, false);
    let ask = w.last()["ask"].clone();
    assert_eq!(
        (&ask["agent"], &ask["of"]),
        (&json!("step-estimate"), &json!(["y", "b", "x"]))
    );
}

// Catches an Opus reader started for nothing, and a finding filed past the week's cap or gone from the page.
// Asserts PROCESS_REVIEWED_DAILY.checklist_read_cheaply.
#[test]
fn nothing_wrong_starts_no_second_reader_and_past_the_cap_none_is_filed() {
    let w = World::new("review-cap");
    w.prints("steps", &flag("a", "slower", 10));
    w.begin(NOW);
    let line = w.answer("1: FINE it waits\nT1: FINE no\nT2: FINE no", 5, false);
    assert!(line.starts_with(
        "RUN 2026-12-31T12:00:00Z: 0 findings, 0 tasks filed, 0 left; 0.00 million tokens; skipped"
    ));
    w.prints("tasks 2026-12-31T12:00:00Z", "TEXT=a-page");
    w.begin("2027-01-01T12:00:00Z");
    w.answer("1: WRONG slow\nT1: FINE no\nT2: FINE no", 5, false);
    w.answer(&task("1", "A"), 5, true);
    assert!(w.filed().is_empty());
    assert!(w
        .page()
        .contains("the week's soft cap is reached, so none is filed\n\n- A: now"));
}

// Catches a run that starts agents past its limit of tokens, and one cut short that reads as a clean one.
// Asserts PROCESS_REVIEWED_DAILY.run_after_a_days_tasks.
#[test]
fn past_its_limit_a_run_ends_and_says_what_nobody_answered() {
    let w = World::new("review-limit");
    w.prints("steps", &flag("a", "above", 10));
    w.prints("moves", "a move");
    w.begin(NOW);
    let line = w.answer("1: WRONG slow\nT1: FINE no", 1000, false);
    assert!(line.contains("1 findings, 0 tasks filed, 0 left; 0.00 million tokens; not answered: the checklist moves, T2"));
    assert!(line.contains("; carried to the next run: 1"));
    assert!(w
        .page()
        .contains("- not answered: the checklist moves, T2\n"));
    assert!(w.page().ends_with(
        "Its agents used 1000 tokens of 1000, 10.00 points of the week; its reports took 0 s.\n"
    ));
}

// Catches answers counted twice where the runner was cut off after they were taken, and a row that asks nobody answered.
// Asserts PROCESS_REVIEWED_DAILY.run_after_a_days_tasks.
#[test]
fn an_answer_handed_over_twice_is_taken_once() {
    let w = World::new("review-twice");
    w.prints("steps", &flag("a", "above", 10));
    w.begin(NOW);
    w.answer("1: WRONG slow", 5, false);
    let log = w.dir.path().join("said");
    let n = rows(&w.dir.path().join("git")).len();
    w.with(|p| take(p, (NOW, 0), &log, (5, false))).unwrap();
    assert_eq!(rows(&w.dir.path().join("git")).len(), n);
    let none = w.with(|p| take(p, ("2020-01-01T00:00:00Z", 0), &log, (5, false)));
    assert_eq!(
        none.unwrap_err(),
        "row 0 of the run 2020-01-01T00:00:00Z asks for no agent"
    );
}

// Catches a step answered as doing more that is not estimated anew, or whose estimator is told anything but the new sentence.
// Asserts PROCESS_REVIEWED_DAILY.run_after_a_days_tasks.
#[test]
fn a_step_found_to_do_more_is_estimated_again_and_one_that_got_slower_is_let_be() {
    let w = World::new("review-more");
    w.write(
        ".settings/estimates.json",
        &json!([{"step": "a", "accomplishes": "one page is known", "size": "x", "raised": []}])
            .to_string(),
    );
    w.prints("steps", &(flag("a", "above", 10) + &flag("b", "slower", 5)));
    w.begin(NOW);
    w.answer("1: WRONG slow\n2: WRONG slow", 5, false);
    w.answer(
        "1: ESTIMATE it also knows the links\n2: NOTHING one day's build",
        5,
        false,
    );
    assert_eq!(w.last()["nothing"], json!(["b"]));
    let say = w.last()["ask"]["say"].as_str().unwrap().to_owned();
    assert!(say.ends_with("- `a`; its old sentence: one page is known; found to accomplish more: it also knows the links"));
    w.answer("`a` | one page and its links are known", 5, false);
    // the filing fails: the run goes on and its page says so
    let line = w.answer("`a` | some tenths | run | a page", 5, false);
    assert!(line.contains("0 tasks filed"));
    assert!(w
        .page()
        .contains("- the estimates were not filed: No rule to make target\n"));
    let kept: Value = serde_json::from_str(&w.read(".settings/estimates.json")).unwrap();
    assert_eq!(kept[0]["raised"][0]["more"], "it also knows the links");
}

// Catches a task filed for a step that only a processor held back by its heat made slow, one withheld whose other step ran at full speed, and the slow
// time of such hours taken as what the step takes from then on.
// Asserts PROCESS_REVIEWED_DAILY.wide_gap_flagged.
#[test]
fn a_step_slow_under_a_low_power_cap_alone_gets_no_task() {
    let w = World::new("review-cap");
    let low = |step: &str, kind: &str, loss: u32| {
        flag(step, kind, loss).replacen('{', "{\"low_cap\":true,", 1)
    };
    w.prints(
        "steps",
        &(low("a", "above", 40) + &low("b", "slower", 30) + &flag("c", "above", 20)),
    );
    w.begin(NOW);
    w.answer("1: WRONG slow\n2: WRONG slow\n3: WRONG slow", 5, false);
    let said = task("1", "the cap alone") + "2: NOTHING a hot night\n" + &task("3", "a real one");
    w.answer(&said, 5, false);
    assert_eq!(w.filed().len(), 1, "{:?}", w.filed());
    assert!(w.filed()[0].contains("a real one"));
    assert_ne!(w.last()["nothing"], json!(["b"]));
    assert!(w.page().contains("LOW POWER CAP"));
    // a step of which it is not known is said to be so, and its task is filed where the reader asks one
    let w = World::new("review-cap-unknown");
    w.prints(
        "steps",
        &flag("a", "above", 40).replacen('{', "{\"kind_unknown\":true,", 1),
    );
    w.begin(NOW);
    w.answer("1: WRONG slow", 5, false);
    w.answer(&task("1", "it waits"), 5, false);
    assert_eq!(w.filed().len(), 1);
    assert!(w.page().contains("UNKNOWN KIND"));
}

// Catches a run begun while it is off, words of the command misread, and a run that never closed called whole.
// Asserts PROCESS_REVIEWED_DAILY.run_after_a_days_tasks.
#[test]
fn the_commands_say_how_it_stands() {
    let w = World::new("review-cli");
    let ask = |words: &[&str]| {
        let words: Vec<String> = words.iter().map(|w| (*w).to_owned()).collect();
        w.with(|p| cli(&words, p))
    };
    w.set(&json!({"on": false}));
    assert_eq!(
        ask(&["keep"]).stdout,
        "it is off (\"on\": false in .settings/process-review.json)\n"
    );
    assert!(ask(&["show"])
        .stdout
        .contains("- skipped: the steps' own times: No rule to make target\n"));
    assert!(rows(&w.dir.path().join("git")).is_empty());
    w.set(&json!({}));
    w.prints("steps", "");
    w.prints("tasks 2025-12-31T00:00:00Z", "TEXT=a-page");
    w.begin("2026-01-01T00:00:00Z");
    assert!(ask(&["report"])
        .stdout
        .ends_with("RUNS 1\nUNCLOSED 1\nMOST-TOKENS 0.00\nUNTOLD 0\nDROPPED 0\nASKINGS 0\n"));
    let log = w.dir.path().join("none").display().to_string();
    assert_eq!(
        ask(&["answered", "2026-01-01T00:00:00Z", "0", &log, "7", "0"]).code,
        0
    );
    assert_eq!(ask(&["answered", NOW, "x", &log, "7", "0"]).code, 1);
    assert!(ask(&[]).stderr.starts_with("process-review: usage: "));
}

// Catches a later report that takes the place of the one before, or a `TEXT=` that stays beside the page it names.
// Asserts PROCESS_REVIEWED_DAILY.one_judge_a_figure.
#[test]
fn a_report_ends_with_its_judges_figures() {
    let w = World::new("review-joined");
    let set = super::settings::Settings::read(w.dir.path()).unwrap();
    let hours = ("2026-12-30T12:00:00Z", NOW);
    let (text, _) = w
        .with(|p| super::printed(p, &set.reports()[0], hours))
        .unwrap();
    assert_eq!(text, "the report\nits figures");
}

// Would catch a review of an evening under a low power cap that calls its steps slow and says nothing of the processor.
// Asserts DECISION_REMEASURED_AT_TRIGGER.time_judged_with_load.
#[test]
fn the_page_says_near_its_top_how_fast_the_processor_was_let_run() {
    let w = World::new("review-unsampled");
    w.begin(NOW);
    let none = "\nThe processor: no sample of its speed, temperature and power cap was kept.\n";
    assert!(w.page().contains(none), "{}", w.page());
    // a run that an older build opened says nothing of it
    let set = super::Settings::read(w.dir.path()).unwrap();
    let old = super::page::text(&set, &[json!({"run": NOW, "since": NOW})]);
    assert!(!old.contains("The processor"), "{old}");
    let hour = |n: u32| 10 + n / 60;
    let line = |n: u32| {
        let (ghz, cap) = [(1.4, 25.0), (0.6, 17.5)][usize::from(n >= 60)];
        let at = format!("2026-12-31T{}:{:02}:00Z", hour(n), n % 60);
        format!(
            "{{\"utc\":\"{at}\",\"cpu_ghz\":{ghz},\"cpu_temp_c\":81.0,\"cpu_limit_w\":{cap}}}\n"
        )
    };
    let lines: String = (0..120).map(line).collect();
    let w = World::new("review-processor");
    w.write("git/karo-events/samples/mem-samples.jsonl", &lines);
    w.begin(NOW);
    let page = w.page();
    let (top, _) = page.split_once("\n## ").unwrap();
    for one in ["at the mean of 2.0 h: 1.00 GHz, 81 C, power cap 21.2 W; 1.0 h at a cap of 20 W or less.\n- ", ": 1.40 GHz, 81 C, power cap 25.0 W\n", ": 0.60 GHz, 81 C, power cap 17.5 W\n"] {
        assert!(top.contains(one), "{one}\n{page}");
    }
}

// Would catch: the count of the GM's wishes that nobody designated left off the page, or given where the whole queue is handed out.
// Asserts POOL_TREES_KEPT_BUSY.wishes_outside_said.
#[test]
fn the_page_counts_the_wishes_nobody_designated() {
    let w = World::new("review-wishes");
    w.begin(NOW);
    assert!(!w.page().contains("Wishes of the GM's"));
    let set = super::Settings::read(w.dir.path()).unwrap();
    let mut row = w.last();
    row["wishes"] = json!(["standalone S1", "standalone S2"]);
    let page = super::page::text(&set, &[row]);
    let held_2 = page.contains("designated nor held: 2. standalone S1, standalone S2\n");
    assert!(held_2, "{page}");
}

// Catches a question that names step lines weighed as losing nothing, its figures read as line numbers, and one that names no line put last.
// Asserts PROCESS_REVIEWED_DAILY.checklist_read_cheaply.
#[test]
fn a_question_is_weighed_by_the_largest_line_it_names() {
    let items = json!([{"id": "1", "step": "a", "loss_s": 10}, {"id": "2", "step": "b", "loss_s": 40}, {"id": "3", "step": "c", "loss_s": 30}, {"step": "small", "loss_s": 5}]);
    let answers = json!({"1": "WRONG slow", "3": "WRONG slow", "T1": "WRONG lines 2 and 1 are one", "T2": "WRONG 2 of 3 took long", "T3": "WRONG `small` is over"});
    let of = [
        json!({"items": items, "total": 100}),
        json!({"answers": answers}),
    ];
    // T2 names no line: it stands as the middle of the others
    assert_eq!(crate::run::wrong(&of), ["T1", "3", "T2", "1", "T3"]);
}

// Catches a report read before what it counts is caught up, one lost where the catching up failed, and `make process-review`, which keeps
// nothing, asking a model.
// Asserts PROCESS_REVIEWED_DAILY.bugs_against_fixes.
#[test]
fn a_report_is_caught_up_before_it_is_read_and_read_where_that_failed() {
    let w = World::new("review-before");
    w.set(&json!({"reports": [
        {"name": "bugs", "holds": "bugs:", "checklist": "lists/tasks.md", "before": ["origins"], "commands": ["counted"], "nothing": ""}]}));
    w.prints("steps", "");
    w.prints("counted", "the count\n");
    w.with(|p| cli(&["show".to_owned()], p));
    assert!(!w.asked.borrow().contains(&"origins".to_owned()));
    w.asked.borrow_mut().clear();
    w.begin(NOW);
    let asked = w.asked.borrow().clone();
    let at = |words: &str| asked.iter().position(|a| a == words).unwrap();
    assert!(at("origins") < at("counted"));
    let first = rows(&w.dir.path().join("git")).remove(0);
    let lacks = first["reports"][0]["lacks"].to_string();
    let held = lacks.contains("make origins failed, so this is read without it");
    assert!(held, "{lacks}");
}

// Catches a report that fails told as one that does not exist, and settings that are not there or do not read taken for some.
// Asserts PROCESS_REVIEWED_DAILY.run_after_a_days_tasks.
#[test]
fn settings_and_a_report_that_fail_say_why() {
    let w = World::new("review-fails");
    let set = Settings::read(w.dir.path()).unwrap();
    let boom = |_: &[&str]| Err("boom".to_owned());
    let place = Place {
        common: w.dir.path().join("git"),
        tree: w.dir.path().to_path_buf(),
        make: &boom,
        git: &boom,
    };
    let told = super::printed(&place, &set.reports()[0], ("a", "b"));
    assert_eq!(told.unwrap_err(), "its report failed: boom");
    w.write(".settings/process-review.json", "{");
    assert!(Settings::read(w.dir.path()).is_err());
    let none = Settings::read(&w.dir.path().join("none")).err().unwrap();
    assert!(none.contains("process-review.json: "), "{none}");
}

// Catches a row, a report's text or a page that could not be written passed over.
// Asserts PROCESS_REVIEWED_DAILY.run_after_a_days_tasks.
#[test]
fn what_cannot_be_written_is_said() {
    assert!(super::keep(std::path::Path::new("/nonexistent"), &json!({})).is_err());
    let w = World::new("review-unwritten");
    w.prints("steps", &four());
    let stem = format!("git/karo-lane/process-review-{}", NOW.replace(':', ""));
    std::fs::create_dir_all(w.dir.path().join(format!("{stem}-tasks.txt"))).unwrap();
    assert!(w
        .begin(NOW)
        .contains("tasks: its text could not be written"));
    let w = World::new("review-no-page");
    w.prints("steps", &four());
    std::fs::create_dir_all(w.dir.path().join(format!("{stem}.md"))).unwrap();
    let why = w.with(|p| begin(p, NOW)).unwrap_err();
    assert!(why.contains(".md: "), "{why}");
}

// Catches the rows of one run counted as two.
// Asserts PROCESS_REVIEWED_DAILY.run_after_a_days_tasks.
#[test]
fn the_report_takes_the_rows_of_a_run_together() {
    let w = World::new("review-report");
    let run = "2026-12-01T00:00:00Z";
    let rows = [
        json!({"run": run, "n": 0, "items": []}),
        json!({"run": run, "n": 1, "took": super::READER}),
        json!({"run": run, "n": 2, "closed": true}),
    ];
    let text: String = rows.iter().map(|r| format!("{r}\n")).collect();
    w.write(&format!("git/karo-lane/{}", super::ROWS), &text);
    let now = karo_os::iso::parse(NOW).unwrap();
    let said = w.with(|p| super::report(p, now)).unwrap();
    let held = said.contains("1 run(s) begun") || said.contains(run);
    assert!(held, "{said}");
}

// Catches an agent asked for where the project has none, the project's size told wrong, and estimates lost unsaid.
// Asserts PROCESS_REVIEWED_DAILY.run_after_a_days_tasks.
#[test]
fn estimates_are_asked_of_agents_there_and_kept_in_order() {
    let w = World::new("review-estimates");
    let set = Settings::read(w.dir.path()).unwrap();
    w.prints("ls-files", "a\nb\n");
    w.with(|p| {
        assert!(super::estimates::counts(p).contains("files that git tracks: 2"));
        let of = ["b".to_owned(), "a".to_owned()];
        let text = "`b` | some tenths | page | read\n`a` | some tenths | page | read\n";
        let kept = |of: &[String], text: &str| {
            super::estimates::keep(p, &set, (text, of, NOW), (&[], &[]))
        };
        assert_eq!(kept(&of, "nothing"), Ok(Vec::new()));
        std::fs::remove_file(w.dir.path().join(".settings/estimates.json")).unwrap();
        std::fs::create_dir(w.dir.path().join(".settings/estimates.json")).unwrap();
        let why = kept(&of, text).unwrap_err();
        assert!(why.contains("estimates.json: "), "{why}");
    });
    std::fs::remove_dir_all(w.dir.path().join(".claude")).unwrap();
    let asked = w.with(|p| super::estimates::ask(p, &set, &[], &[]));
    assert_eq!(asked, None);
}

// Catches a task's findings left in their asked order, and a filing that could not be written passed over.
// Asserts PROCESS_REVIEWED_DAILY.run_after_a_days_tasks.
#[test]
fn a_filing_that_cannot_be_written_is_said() {
    let w = World::new("review-unfiled");
    let set = Settings::read(w.dir.path()).unwrap();
    let items = json!([{"id": "1", "loss_s": 1}, {"id": "2", "loss_s": 9}]);
    let causes = json!([{"kind": "TASK", "title": "t", "of": ["1", "2"]}]);
    let of = [
        json!({"run": NOW, "n": 0, "total": 10, "items": items}),
        json!({"run": NOW, "n": 1, "took": super::CAUSE, "causes": causes}),
    ];
    w.write("not-a-directory", "");
    let none = w.asks();
    let place = Place {
        common: w.dir.path().join("not-a-directory"),
        tree: w.dir.path().to_path_buf(),
        make: &none,
        git: &none,
    };
    let mut row = json!({});
    let why = super::filed::close(&place, &set, &of, &mut row, false).unwrap_err();
    assert!(why.starts_with("a filing could not be written: "), "{why}");
}

// Catches a line of the page that says someone waited where nobody did, or drops the task open for a step.
// Asserts PROCESS_REVIEWED_DAILY.run_after_a_days_tasks.
#[test]
fn the_page_words_each_line_and_each_task_read_again() {
    let w = World::new("review-page");
    let set = Settings::read(w.dir.path()).unwrap();
    let item = json!({"id": "1", "report": "tasks", "step": "a", "flag": "odd", "waited": false, "task": "T1"});
    let landed = json!({"helped": true, "task": "T9", "step": "a", "after": 1, "should": "2 s"});
    let first = json!({"run": NOW, "reports": [{"name": "tasks", "file": "f"}], "items": [item], "landed": [landed]});
    let page = super::page::text(&set, &[first]);
    for words in [
        "; odd; expected",
        "nobody waited",
        "; T1 is open for it",
        "it helped",
    ] {
        assert!(page.contains(words), "{words} in {page}");
    }
}
