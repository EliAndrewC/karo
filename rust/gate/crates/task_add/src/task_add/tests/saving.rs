// `make task-add` asks a filing that names a cost what the task will save, whatever its kind.

use karo_gate_core::ci::fixtures::put;

use super::super::asks::Asks;
use super::super::saving::asked;
use super::super::speed_up::{CLOSE_OUT, WATCHDOG};
use super::own_file::{changed, file, put_lists, refused, world, AGAIN, KIND};
use crate::tests::env_of;

const STEPS: &str = "rust/gate/crates/checks/builder-steps.json";
const HOOK: [(&str, &str); 3] = [
    KIND,
    ("TASK_TYPE", "Hook"),
    ("TASK_RULE", "none: a test's own filing"),
];
const SORT: (&str, &str) = ("TASK_SORT", "changed");

// Would catch S2277 filed again, 531 builders' minutes in its title and no benefit, with nobody asked; a no left unread or written to the
// file; and a saving given that is not.
// Asserts BUILDER_SCHEDULING_POLICY.perf_by_benefit.
#[test]
fn a_filing_that_names_a_cost_says_what_it_saves_or_that_it_saves_nothing() {
    let (_dir, root) = world("saving-asked");
    put_lists(&root);
    let title = "a wait of the builders took 531 minutes on one day";
    let before = changed(&root);
    // the title's minutes are asked of speed too, which this answers
    let speed = ("TASK_SPEEDUP", "no: it ends a wait");
    let with = |more: &[(&'static str, &'static str)]| [&HOOK[..], &[SORT, speed], more].concat();
    let why = "its words name a cost, \"531 minutes\": what will the task save";
    refused(&root, &[], title, &with(&[]), why);
    refused(
        &root,
        &[],
        title,
        &with(&[]),
        "BENEFIT='<n min/day or n %/week, source; or no:why>'",
    );
    for (given, why) in [("no", "after the figure"), ("no: a", "after the figure")] {
        refused(&root, &[], title, &with(&[("TASK_BENEFIT", given)]), why);
    }
    refused(
        &root,
        &[],
        title,
        &with(&[("BENEFIT_OK", "x")]),
        "BENEFIT_OK needs a REASON",
    );
    assert_eq!(changed(&root), before);
    let filed = |more: (&'static str, &'static str)| {
        let (said, wrote) = file(&root, &[], title, &with(&[more, AGAIN]));
        assert_eq!(said.code, 0, "{}", said.stderr);
        wrote.moved[0].after.clone().unwrap()
    };
    let no = filed(("TASK_BENEFIT", "no: the wait is what the work needs"));
    assert!(!no.contains("benefit:"), "{no}");
    let said = filed(("TASK_BENEFIT", "90 min/day + 0.2 %/week, GUESS"));
    assert!(
        said.contains("\nbenefit: 90 min/day + 0.2 %/week, GUESS\n"),
        "{said}"
    );
    let unknown = filed(("BENEFIT_OK", "nobody has counted it"));
    assert!(unknown.contains("\nbenefit: unknown, GUESS\n"), "{unknown}");
}

// Would catch the minutes of a refused step's row left for the filer to look up, or taken from a step that its reader adopted.
// Asserts BUILDER_SCHEDULING_POLICY.perf_by_benefit.
#[test]
fn a_refused_step_s_own_minutes_stand_in_the_line_to_run_again() {
    let (_dir, root) = world("saving-step");
    put_lists(&root);
    let rows = r#"{"steps": [
        {"step": "read: a.md", "minutes_day": 22.4, "judged": {"verdict": "refuse"}},
        {"step": "read: b.md", "minutes_day": 4.9, "judged": {"verdict": "refuse"}},
        {"step": "read: c.md", "minutes_day": 70, "judged": {"verdict": "adopt"}},
        {"step": "read: d.md", "minutes_day": 0, "judged": {"verdict": "refuse"}},
        {"step": "read: e.md", "minutes_day": 80}
    ]}"#;
    put(&root, STEPS, rows);
    let env = [&HOOK[..], &[SORT]].concat();
    let title = "the steps \"read - b.md\" and \"read a.md\" are taken out";
    refused(
        &root,
        &[],
        title,
        &env,
        "BENEFIT='22.4 min/day, the row of read: a.md'",
    );
    refused(
        &root,
        &[],
        title,
        &env,
        "a refused step that takes builders 22.4 min/day",
    );
    let title = "the steps \"read c.md\", \"read d.md\" and \"read e.md\" are taken out";
    let (said, _) = file(&root, &[], title, &env);
    assert_eq!(said.code, 0, "{}", said.stderr);
}

// What the filing of `said` with `types` and `env` is told, "" where it is not asked.
fn told(said: &str, types: &str, env: &[(&str, &str)], (has, need): (bool, bool)) -> String {
    let env = env_of(env);
    let mut asks = Asks::of((&[], said), &env, need);
    let root = std::path::Path::new("/nowhere");
    assert_eq!(asked(root, (said, said), (types, has), &mut asks), "");
    asks.end()
        .map_or_else(|refused| refused.stderr, |()| String::new())
}

// Would catch a stretch, a limit or an hour of the clock taken for a cost, a cost in tokens or in builders' minutes passed over, a type that
// saves let off with a no, and a program or a filing that has its benefit asked.
// Asserts BUILDER_SCHEDULING_POLICY.perf_by_benefit.
#[test]
fn a_cost_is_told_from_a_stretch_and_a_type_that_saves_takes_no_no() {
    let hook = |said: &str| told(said, "Hook", &[], (false, true));
    for cost in [
        "790 builders' minutes of a wait",
        "24.8 process-minutes of reads",
        "it stood 2.5 h",
        "2.63 M tokens written again",
        "contexts of 104 thousand tokens",
        "0.5% of a week goes there",
    ] {
        assert!(hook(cost).contains("its words name a cost"), "{cost}");
    }
    for none in [
        "over 9 hours nothing came",
        "a limit of 40 minutes",
        "from 16h to 18h",
        "idle 5 minutes or more",
        "the ninth compiler token",
        "a page opens in 40 seconds",
    ] {
        assert_eq!(hook(none), "", "{none}");
    }
    let no = [("TASK_BENEFIT", "no: it is only tidier")];
    for types in ["Hook, Speed-up", "token-efficiency, Hook"] {
        let bare = told("a hook", types, &[], (false, true));
        assert!(bare.contains(&format!("TYPE=\"{types}\"")), "{bare}");
        let denied = told("a hook", types, &no, (false, true));
        assert!(
            denied.contains("a no does not go with that type"),
            "{denied}"
        );
        assert_eq!(told("a hook", types, &[], (true, true)), "");
        assert_eq!(told("a hook", types, &[], (false, false)), "");
        for program in [CLOSE_OUT, WATCHDOG] {
            let own = [("TASK_SPEEDUP", program)];
            assert_eq!(told("a hook", types, &own, (false, true)), "");
            let env = env_of(&[own[0], ("BENEFIT_OK", "the finding gives no size")]);
            let mut asks = Asks::of((&[], "a hook"), &env, true);
            let root = std::path::Path::new("/nowhere");
            let said = asked(root, ("a hook", "a hook"), (types, false), &mut asks);
            assert_eq!(said, "unknown, GUESS");
        }
    }
}
