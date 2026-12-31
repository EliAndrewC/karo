// `make pool-start` with no pause standing: the tasks the GM names are put first and each that a free builder can take is started at once, by the
// runner's own walk and brief; the last lines say of each what became of it. A stand-in shell answers the brief and takes the tree.

use karo_gate_lane_dispatch::dispatch::builder::SHELL;
use karo_gate_lane_dispatch::dispatch::run::named::{by_the_gm, NAMED};
use karo_gate_lane_dispatch::dispatch::run::REFUSED;
use karo_gate_lane_dispatch::dispatch::PROGRAM;
use karo_gate_task_brief::pool_hold::run::start;
use karo_lane::tiers;
use karo_text::builder_pool::{self, Tree};

use super::light::world;

const NOW: &str = "2026-12-31T23:24:00Z";
const GM: &str = "please start both of these now";

// Catches a named task left unstarted beside a free builder, one started past the count, a refusal logged of a full pool (which would hold the
// task back once a place is free), and a task left with no reason said.
// Asserts POOL_TREES_KEPT_BUSY.soft_cap_starts_nothing.
#[test]
fn each_named_task_a_free_builder_can_take_starts_and_the_rest_say_why_not() {
    let w = world(
        "flow-start-named",
        &[
            "T08 [kind: local/tooling] more code",
            "T09 [kind: local/tooling] other code",
            "T10 [kind: local/tooling] after T09",
        ],
    );
    let clone = karo_lane_facts::knobs::clone_of(&w.common);
    let set = |knob: &str, to: &str| {
        let by = tiers::By {
            why: "the flow's places",
            who: "t",
            utc: NOW,
        };
        tiers::set(&clone, knob, to, by).unwrap();
    };
    set(tiers::RUN_DISPATCH, "runner");
    // 900 T01 holds the one place there is
    let dir = w.root.parent().unwrap().to_path_buf();
    let free = dir.join("b2");
    std::fs::create_dir_all(&free).unwrap();
    let mut trees = builder_pool::read_all(&w.common);
    let at = |feature: &str, tasks: &[&str]| Tree {
        tree: free.clone(),
        feature: feature.to_owned(),
        tasks: tasks.iter().map(|t| (*t).to_owned()).collect(),
        since: String::new(),
    };
    trees.push(at("900", &["T08"]));
    builder_pool::write(&w.common, &trees).unwrap();
    let pool = w.common.join(builder_pool::FILE);
    std::fs::copy(&pool, dir.join("taken")).unwrap();
    trees.pop();
    trees.push(at("", &[]));
    builder_pool::write(&w.common, &trees).unwrap();
    let shell = dir.join("shell");
    let (d, tree) = (dir.display(), free.display());
    let script = format!(
        "#!/bin/sh\necho \"$2\" >> {d}/asked\n[ -e {d}/refuse ] && {{ echo 'builder-brief: refused - its files are held'; exit 2; }}\ncp {d}/taken {d}/next; mv {d}/next {}\necho \"BUILDER-BRIEF 900 T08 KIND=fix JOBS=1 TREE={tree}\"\n",
        pool.display()
    );
    karo_gate_core::write_executable(&shell, &script);
    let env = |k: &str| match k {
        PROGRAM => Some("true".to_owned()),
        SHELL => Some(shell.display().to_string()),
        "HOME" => Some(dir.display().to_string()),
        _ => None,
    };
    let coordinator = karo_text::layout::Layout::from_common(&w.common).coordinator();
    let ask = |words: &str| {
        let put = start::run(&coordinator, (words, GM, false), NOW);
        assert_eq!(put.code, 0, "{}", put.stderr);
        let names = karo_lane::pool_hold::parse(words).unwrap();
        by_the_gm(&w.common, &env, NOW, (&names, GM))
    };
    let asked = || std::fs::read_to_string(dir.join("asked")).unwrap_or_default();
    let moves = |m: &str| {
        let lines = crate::log::read(&w.common);
        lines.iter().filter(|l| l["move"] == m).count()
    };
    let said = ask("900 T08");
    assert!(said.contains("900 T08 - not started, at the front of the queue - no free builder can take it (places open: 0 for code"), "{said}");
    assert_eq!((asked().as_str(), moves(REFUSED), moves(NAMED)), ("", 0, 1));
    // a place free, and the brief refused: its own words, and the next one named still tried
    set(tiers::BUILDER_COUNT, "2");
    std::fs::write(dir.join("refuse"), "").unwrap();
    let said = ask("900 T08 T09");
    assert_eq!(said.matches("its files are held").count(), 2, "{said}");
    std::fs::remove_file(dir.join("refuse")).unwrap();
    // the lane wound down starts nothing
    let hold = karo_lane::lane_hold::Hold {
        reason: "a stop".to_owned(),
        who: "test".to_owned(),
        utc: NOW.to_owned(),
        wind_down: true,
    };
    karo_lane::lane_hold::write(&w.common, &hold).unwrap();
    let said = ask("900 T08");
    assert!(said.contains("the lane is wound down"), "{said}");
    karo_lane::lane_hold::remove(&w.common).unwrap();
    // the first takes the place left, the others say what they wait for
    let said = ask("900 T08 T10");
    let lines: Vec<&str> = said.lines().collect();
    let started = format!("pool-start: 900 T08 - started, in {tree}");
    assert_eq!(lines[0], started);
    let waits = "pool-start: 900 T10 - not started, at the front of the queue - not offered now: ";
    assert!(lines[1].starts_with(waits) && lines.len() == 2, "{said}");
    let said = ask("900 T08");
    let there = format!("pool-start: 900 T08 - in hand already, in {tree}\n");
    assert_eq!(said, there);
}
