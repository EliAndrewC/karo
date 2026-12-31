// A red promotion given whole to one builder (`snapshot/whole.rs`): one repair, no search and no ejection, no snapshot while it is open, and
// one line once it is late.

use serde_json::json;

use super::direct::{handed_in, BLOCKING};
use super::*;
use crate::snapshot::{polled, Rest};
use crate::tier::TAKEN;

// The setting of these worlds taken back to its default, the one builder.
pub(super) fn one_builder(w: &World) {
    let layout = karo_text::layout::Layout::from_common(&w.common);
    karo_os::testkit::knobs::write(&layout.switch_home(), "{}");
}

// What a red given whole leaves in the log: no line of a search or an ejection.
pub(super) fn unsearched(w: &World) {
    for none in ["attribute", "probe", "bisect", "eject", "revert"] {
        assert!(of(w, none).is_empty(), "{none}: {:?}", of(w, none));
    }
    assert!(of(w, "run").iter().all(|l| l["prefix"].is_null()));
}

// The one open repair.
fn repair(w: &World) -> karo_queue::builder_queue::repairs::Repair {
    let mut open = karo_queue::builder_queue::repairs::open(&w.common);
    assert_eq!(open.len(), 1);
    assert!(open[0].promotion());
    open.remove(0)
}

fn red_in(codes: &[(&'static str, i32)]) -> Make {
    Make {
        codes: codes.to_vec(),
        calls: RefCell::new(Vec::new()),
    }
}

// Would catch a red searched for its change, a second run of the set, and a snapshot taken of what lands beside the repair.
// Asserts RED_BATCH_SEARCH.red_promotion_given_whole.
#[test]
fn a_red_files_one_repair_and_no_snapshot_is_taken_while_it_is_open() {
    let w = World::new("whole-red");
    one_builder(&w);
    let d = w.tip(DEVELOP);
    w.hand_in("b.txt");
    let s = w.hand_in("c.txt");
    let m = red_in(&[("rust-test", 2)]);
    assert!(one_step(&w, &m, 0.0, 100.0, &mut None));
    let r = repair(&w);
    assert_eq!(
        (r.batch.as_str(), &r.units[..]),
        ("check-1", &["rust-test".to_owned()][..])
    );
    let owed = &of(&w, "owed")[0];
    assert_eq!(
        (&owed["repair"], &owed["snapshot"]),
        (&json!(r.id), &json!(s))
    );
    assert_eq!(owed["why"], RED);
    let said = owed["line"].as_str().unwrap();
    assert!(
        said.contains(&format!(
            "is red in rust-test - filed as the promotion's ONE repair {}",
            r.id
        )),
        "{said}"
    );
    unsearched(&w);
    let ran = m.calls.borrow().len();
    let later = w.hand_in("d.txt");
    assert!(!one_step(&w, &m, 0.0, 100.0, &mut None));
    assert_eq!(m.calls.borrow().len(), ran);
    assert_eq!((w.tip(STAGING), w.tip(DEVELOP)), (later, d));
}

// A quick check that fails ends the run: nothing compiles, and `develop` is not asked whether it fails there too.
// Asserts RED_BATCH_SEARCH.red_promotion_given_whole.
#[test]
fn a_red_quick_check_goes_to_the_builder_at_once() {
    let w = super::order::world("whole-quick");
    one_builder(&w);
    w.hand_in("b.txt");
    let ran = RefCell::new(Vec::new());
    let make = |_: &Path, target: &str, _: &Path| {
        ran.borrow_mut().push(target.to_owned());
        i32::from(target == "noted")
    };
    let checks = ["builder-steps", "noted", "rust-changed"];
    assert!(super::order::stepped(&w, &checks, &make));
    let mut ran = ran.into_inner();
    ran.sort();
    assert_eq!(ran, ["builder-steps", "noted"]);
    assert_eq!(repair(&w).units, ["noted"]);
    assert!(of(&w, "asked-develop").is_empty());
    unsearched(&w);
}

// Would catch a snapshot held for a doubled task id that waits for the session and has no builder.
// Asserts RED_BATCH_SEARCH.red_promotion_given_whole.
#[test]
fn a_snapshot_held_by_the_runner_s_questions_goes_to_the_builder_too() {
    let w = World::new("whole-held");
    one_builder(&w);
    let task = "specs/open/features/464-x/tasks/F464.T126.md";
    let done = "specs/open/features/464-x/tasks-done.md";
    let m = red_in(&[]);
    w.hand_in_files(&[(
        task,
        "---\nid: F464.T126\ntitle: b\ntype: Lane\n---\n\nWhy.\n",
    )]);
    assert!(one_step(&w, &m, 0.0, 100.0, &mut None));
    w.hand_in_files(&[(done, "- [x] T126 b\n")]);
    assert!(one_step(&w, &m, 0.0, 100.0, &mut None));
    assert_eq!(repair(&w).units, [TAKEN]);
    assert_eq!(of(&w, "owed").len(), 1);
    unsearched(&w);
}

// Would catch the whole of `staging` run after a red prefix of it, beside the builder who has it.
// Asserts RED_BATCH_SEARCH.red_promotion_given_whole.
#[test]
fn a_blocking_prefix_that_is_red_is_the_builder_s_with_the_rest() {
    let (w, _origin) = super::direct::world("whole-first");
    one_builder(&w);
    handed_in(&w, "T01", BLOCKING, "fix.txt");
    handed_in(&w, "T07", "T07 another task", "z.txt");
    let red = |_: &Path, _: &str| 2;
    let push = crate::snapshot::direct::push;
    assert!(super::direct::stepped(&w, &red, &push, &|_| Ok(())));
    assert_eq!(of(&w, "snapshot").len(), 1);
    repair(&w);
    unsearched(&w);
}

// One poll at `now` that must run no check.
fn poll(w: &World, now: f64, rest: &mut Rest) {
    let checks = checks();
    let t = |c: &str| brought(&w.common, c);
    let make = |_: &Path, _: &str, _: &Path| 2;
    let clock = move || now;
    let tier = Tier {
        now: &clock,
        ..super::order::tier(w, &checks, &t, &make)
    };
    assert!(!polled(&tier, &mut None, rest).unwrap());
}

// Would catch a repair told as late at every poll or never, since nothing moves while its builder works; a line that names the repair as its
// own, which would hide the builder's; and a runner that idles out under the repair.
// Asserts RED_BATCH_SEARCH.red_promotion_given_whole.
#[test]
fn a_repair_open_for_45_minutes_is_told_once() {
    let w = World::new("whole-late");
    one_builder(&w);
    w.hand_in("b.txt");
    assert!(one_step(
        &w,
        &red_in(&[("rust-test", 2)]),
        0.0,
        100.0,
        &mut None
    ));
    let id = repair(&w).id;
    let entry = &crate::repairs::read(&w.common)[0];
    let filed = karo_os::iso::parse(entry["utc"].as_str().unwrap()).unwrap();
    let mut rest = Rest::default();
    let late = || -> Vec<Value> {
        let all = of(&w, "owed");
        all.into_iter()
            .filter(|l| l["late"] == id.as_str())
            .collect()
    };
    for s in [0.0, 60.0, 2699.0] {
        poll(&w, filed + s, &mut rest);
    }
    assert!(rest.holds() && late().is_empty());
    for s in [2700.0, 2760.0, 9000.0] {
        poll(&w, filed + s, &mut rest);
    }
    assert_eq!(late().len(), 1);
    assert!(late()[0]["repair"].is_null());
    let said = late()[0]["line"].as_str().unwrap().to_owned();
    assert!(
        said.contains(&format!("{id}, is still open 45 min after")),
        "{said}"
    );
    // answered: promotion goes on
    let done = json!({"event": "done", "repair_of": id, "utc": "2026-12-30T22:00:00Z"});
    let log = w.common.join(karo_text::names::POOL_LOG);
    let had = std::fs::read_to_string(&log).unwrap_or_default();
    std::fs::write(&log, format!("{had}{done}\n")).unwrap();
    poll(&w, filed + 9000.0, &mut rest);
    assert!(!rest.holds());
}

// Would catch a late repair of the other project worked told in its own log alone, which no session reads, or told with no project's name;
// one of the factory's own told twice; and a line there that would pass for the factory's own late repair.
// Asserts POOL_TREES_KEPT_BUSY.two_projects_one_scheduler.
#[test]
fn a_late_repair_of_the_other_project_is_told_to_the_factory_by_the_project_s_name() {
    let w = World::new("whole-late-other");
    let factory = w.common.with_file_name("factory.git");
    let pair = |other: &Path| karo_lane::pair::Pair {
        factory: factory.clone(),
        other: other.to_path_buf(),
        name: "sample".to_owned(),
    };
    let checks = Vec::new();
    let t = |c: &str| brought(&w.common, c);
    let make = |_: &Path, _: &str, _: &Path| 0;
    let tier = super::order::tier(&w, &checks, &t, &make);
    let told = |p: Option<&karo_lane::pair::Pair>| {
        crate::snapshot::whole::factory_told(&tier, p, "lane: r2 is late").unwrap();
        crate::log::read(&factory).to_vec()
    };
    assert!(told(None).is_empty());
    assert!(told(Some(&pair(&factory))).is_empty());
    let lines = told(Some(&pair(&w.common)));
    assert_eq!(lines.len(), 1);
    assert_eq!(
        (&lines[0]["event"], &lines[0]["late"]),
        (&json!("owed"), &Value::Null)
    );
    let said = lines[0]["line"].as_str().unwrap();
    assert!(
        said.contains("project worked, sample (") && said.ends_with("lane: r2 is late"),
        "{said}"
    );
}
