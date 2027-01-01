// The priority's list as each write leaves it: the GM's own names, the tasks that take refused steps out, the rest by their number.

use karo_gate_core::ci::fixtures::{git, put};
use karo_lane::pool_hold::{self, named, run as lists};

use super::super::prioritize::{filed, run as prioritize};
use super::super::{run as pool_run, Words};
use super::*;
use crate::told::{layout_world, Told};
use crate::world::common_of;

const QUOTE: &str = "The GM, 2026-12-28: \"do this one\"";

struct World {
    _dir: Told,
    root: std::path::PathBuf,
}

impl World {
    // Standalone tasks, each its id, type and further fields; a repository with no `staging`, whose files are read as they stand.
    fn new(tag: &str, tasks: &[(&str, &str, &str)]) -> Self {
        let (dir, root) = layout_world(tag);
        for (id, of, more) in tasks {
            let own = format!("---\nid: {id}\ntitle: a task\ntype: {of}\n{more}---\n");
            put(&root, &format!("specs/open/standalone-tasks/{id}.md"), &own);
        }
        git(&root, &["add", "-A"]);
        git(&root, &["commit", "-qm", "the tasks"]);
        Self { _dir: dir, root }
    }

    fn first(&self, id: &str) -> String {
        let got = prioritize(&self.root, (id, "standalone", false), "u");
        assert_eq!(got.code, 0, "{}", got.stderr);
        got.stdout
    }

    fn list(&self) -> Vec<String> {
        let common = common_of(&self.root);
        let list =
            lists::read(&common).map_or_else(|| lists::standing_priority(&common), |r| r.priority);
        list.iter().map(|n| n.replace("standalone ", "")).collect()
    }
}

// Would catch: the last name put first whatever it saves; the GM's own behind another's; a name ahead of what it waits on; two alike in the
// order they were put.
// Asserts BUILDER_SCHEDULING_POLICY.rank_order.
#[test]
fn the_gm_s_own_stay_first_and_the_rest_go_by_their_number() {
    let w = World::new(
        "order-number",
        &[
            (
                "S1",
                "Lane",
                &format!("description: {}\n", QUOTE.replace('"', "'")),
            ),
            ("S2", "Measurement", ""),
            ("S3", "Speed-up", ""),
            ("S4", "Lane", ""),
            ("S5", "Lane", ""),
            ("S6", "Lane", ""),
            ("S7", "Measurement", "waits-on: S5\n"),
            ("S8", "Lane", ""),
        ],
    );
    let said = w.first("S1");
    let held = said.contains("stands at place 1 of the priority's list (the GM's own");
    assert!(held, "{said}");
    w.first("S2");
    w.first("S3");
    w.first("S6");
    let said = w.first("S4");
    assert!(said.contains("S4 stands at place 4 of the priority's list (by its number 100 (other work), behind the GM's own"), "{said}");
    assert_eq!(w.list(), ["S1", "S2", "S3", "S4", "S6"]);
    // what a name waits on goes with it, whatever its own number
    w.first("S7");
    assert_eq!(w.list(), ["S1", "S2", "S5", "S7", "S3", "S4", "S6"]);
    // one marked with his words goes ahead of his earlier ones
    named::set(&common_of(&w.root), "standalone S8", "this first", "u").unwrap();
    w.first("S8");
    assert_eq!(w.list()[..3], ["S8", "S1", "S2"]);
}

// Would catch: the list ordered with no run list alone; a name that is not prioritized moved among them.
// Asserts BUILDER_SCHEDULING_POLICY.rank_order.
#[test]
fn a_run_list_s_prioritized_names_are_ordered_so_too() {
    let w = World::new(
        "order-run",
        &[
            ("S1", "Lane", ""),
            ("S2", "Measurement", ""),
            ("S3", "Speed-up", ""),
            ("S4", "Lane", ""),
        ],
    );
    let words = Words {
        tasks: "S4 S1 S2 S3".to_owned(),
        ..Words::default()
    };
    assert_eq!(pool_run(&w.root, &words, "u").code, 0);
    w.first("S2");
    w.first("S3");
    let said = w.first("S1");
    let held = said.contains("standalone S1 stands at place 3 of the run list");
    assert!(held, "{said}");
    assert_eq!(w.list(), ["S2", "S3", "S1"]);
    let r = lists::read(&common_of(&w.root)).unwrap();
    assert_eq!(
        r.tasks,
        ["S2", "S3", "S1", "S4"].map(|t| format!("standalone {t}"))
    );
}

// Would catch: a task whose filing says that his quoted words are of something else put among his own by the quote, or left at the list's end
// behind work that saves less; one just filed ranked with no type, its file being on no branch; put first later and still held back.
// Asserts BUILDER_SCHEDULING_POLICY.priority_asked.
#[test]
fn one_filed_last_goes_by_its_number_whatever_it_quotes() {
    let w = World::new("order-last", &[("S1", "Lane", ""), ("S2", "Speed-up", "")]);
    w.first("S1");
    w.first("S2");
    let own = "---\nid: S3\ntitle: a task\ntype: Measurement\n---\n";
    put(&w.root, "specs/open/standalone-tasks/S3.md", own);
    let said = filed(&w.root, ("standalone", "S3", QUOTE), true, "u");
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert_eq!(w.list(), ["S3", "S2", "S1"]);
    assert!(
        said.stdout.contains("(by its number 350 (measurement)"),
        "{}",
        said.stdout
    );
    let common = common_of(&w.root);
    assert_eq!(named::filed(&common, named::PUT_OFF), ["standalone S3"]);
    // no mark of the GM's, which the watchdog would wake for
    assert_eq!(named::read(&common), []);
    // a note folded into one that stands there says where it stands
    let fold = filed(&w.root, ("standalone", "S2", ""), true, "u").stdout;
    let held = fold.contains("S2 stands at place 2 of the priority's list (where it stood)");
    assert!(held, "{fold}");
    w.first("S3");
    assert_eq!(named::filed(&common, named::PUT_OFF), Vec::<String>::new());
}

// Would catch: a task the GM called a priority, his words not quoted, placed by its number; and a mark with his words lost to what a filing said.
// Asserts BUILDER_SCHEDULING_POLICY.priority_asked.
#[test]
fn one_filed_first_is_the_gm_s_own_with_no_quote() {
    let w = World::new(
        "order-filed-first",
        &[("S1", "Lane", ""), ("S2", "Measurement", "")],
    );
    w.first("S2");
    let file = |line: &str| filed(&w.root, ("standalone", "S1", line), false, "u").stdout;
    let said = file("he asked for it");
    let held = said.contains("S1 stands at place 1 of the priority's list (the GM's own");
    assert!(held, "{said}");
    w.first("S2");
    assert_eq!(w.list(), ["S1", "S2"]);
    let common = common_of(&w.root);
    assert_eq!(named::filed(&common, named::FILED_FIRST), ["standalone S1"]);
    named::set(&common, "standalone S1", "this first", "u").unwrap();
    file("");
    assert_eq!(named::read(&common).len(), 1);
}

// Would catch: a put-off mark that cannot be taken off or made passed over in silence.
// Asserts BUILDER_SCHEDULING_POLICY.priority_asked.
#[test]
fn a_mark_that_cannot_be_written_stops_the_place() {
    let w = World::new("order-unwritten", &[("S1", "Lane", "")]);
    let common = common_of(&w.root);
    named::set(&common, "standalone S1", named::PUT_OFF, "u").unwrap();
    std::fs::create_dir(common.join(format!("{}.{}.tmp", named::FILE, std::process::id())))
        .unwrap();
    let got = prioritize(&w.root, ("S1", "standalone", false), "u");
    assert!(
        got.code == 1 && got.stderr.contains("not written - "),
        "{}",
        got.stderr
    );
    let got = filed(&w.root, ("standalone", "S1", QUOTE), true, "u");
    assert!(
        got.code == 1 && got.stderr.contains("not written - "),
        "{}",
        got.stderr
    );
}

// Would catch: a lane repair or a name with no open box losing its place on the list, or waits that name each other going round for ever.
// Asserts BUILDER_SCHEDULING_POLICY.rank_order.
#[test]
fn a_repair_goes_first_an_unread_name_last_and_a_ring_of_waits_ends() {
    let w = World::new(
        "order-odd",
        &[
            ("S1", "Lane", "waits-on: S2\n"),
            ("S2", "Lane", "waits-on: S1\n"),
        ],
    );
    let p = crate::builder_tree::pool(&w.root).unwrap();
    let names = ["standalone S9", "standalone S2", "r4", "standalone S1"].map(str::to_owned);
    let load = |k: &str| run::feature(&p.clone, k);
    let every = names[1..].iter().cloned().collect();
    let order = Order::read(&p, &mut Lines::new(&load), &every, None);
    let want = ["r4", "standalone S2", "standalone S1", "standalone S9"];
    assert_eq!(order.of(names.to_vec()), want);
    assert!(order
        .said("standalone S9")
        .contains("its line on no branch read yet"));
    assert!(pool_hold::read(&p.common).is_empty());
}

// Would catch: a feature's task looked for among the standalone ones, a row taken out or adopted counted, two rows of one task not summed.
// Asserts BUILDER_STEP_WEIGHED.refused_taken_out_next
#[test]
fn the_tasks_that_take_refused_steps_out_go_by_their_minutes() {
    let row = |task: &str, min: f64, verdict: &str, state: &str| serde_json::json!({"task": task, "minutes_day": min, "state": state, "judged": {"verdict": verdict}});
    let steps = [
        row("S9", 3.0, "refuse", ""),
        row("F529.T05", 2.0, "refuse", ""),
        row("529.T05", 2.0, "refuse", ""),
        row("S7", 90.0, "refuse", "out"),
        row("S8", 90.0, "adopt", ""),
    ];
    let text = serde_json::json!({ "steps": steps }).to_string();
    assert_eq!(removals(&text), ["529 T05", "standalone S9"]);
    assert_eq!(removals(""), Vec::<String>::new());
}

// Would catch a task that takes a refused step out ordered by its number, or not said to be one.
// Asserts BUILDER_STEP_WEIGHED.refused_taken_out_next
#[test]
fn a_task_that_takes_a_refused_step_out_goes_ahead_and_is_said_so() {
    let w = World::new("order-removal", &[("S1", "Lane", ""), ("S2", "Lane", "")]);
    let steps = serde_json::json!({"steps": [{"task": "S2", "minutes_day": 3.0, "judged": {"verdict": "refuse"}}]});
    put(&w.root, super::STEPS, &steps.to_string());
    git(&w.root, &["add", "-A"]);
    git(&w.root, &["commit", "-qm", "a refused step"]);
    git(&w.root, &["update-ref", "refs/heads/staging", "HEAD"]);
    w.first("S1");
    let said = w.first("S2");
    assert!(said.contains("it takes a refused step out"), "{said}");
    assert_eq!(w.list()[0], "S2");
    // a task filed while another feature's names stand on the list reads each name's line in its own feature
    let r = filed(&w.root, ("9001", "T9", "- [ ] T9 new"), false, "u");
    assert_eq!(r.code, 0, "{}", r.stderr);
}
