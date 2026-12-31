// The labels' weights in the ranking: a task whose label weighs `next` stands right after the showstoppers, before the names of `make
// prioritize` and on a run list too, and any other weight multiplies the number.

use super::super::run::{order, prioritized};
use super::{names, work};
use crate::builder_queue::policy::labels::{Carried, Label, Labels, Set, Weight, FILE};
use crate::builder_queue::policy::{place, rank, read, Class, Form, Policy, Ranked, Source, Work};

fn set(weight: Weight) -> Set {
    Set {
        weight,
        words: "the GM: his words".to_owned(),
        who: String::new(),
        utc: String::new(),
    }
}

// The policy `p` with a label `status-line`, its bugs weighing `next`, and `ttt` of the weight `ttt`.
fn labeled(p: Policy, ttt: Option<Set>) -> Policy {
    let of = |name: &str, weight, bugs| Label {
        name: name.to_owned(),
        weight,
        bugs,
        ..Label::default()
    };
    Policy {
        labels: Labels(vec![
            of("status-line", None, Some(set(Weight::Next))),
            of("ttt", ttt, None),
        ]),
        ..p
    }
}

fn carry(label: &str, bug: bool) -> Vec<Carried> {
    let label = label.to_owned();
    vec![Carried { label, bug }]
}

fn some() -> Vec<Work> {
    let plain = |key: &str, task: &str| work(key, task, Source::Unlisted(0), false, false);
    vec![
        plain("462", "T9"),
        work("477", "T5", Source::Unlisted(0), true, false),
        plain("491", "T1"),
        Work {
            labels: carry("status-line", true),
            ..plain("470", "T3")
        },
        Work {
            blocking: true,
            labels: carry("status-line", true),
            ..plain("464", "T2")
        },
        Work {
            detection: true,
            ..plain("477", "T6")
        },
        work("461", "T2", Source::Repair("r1".to_owned()), false, false),
    ]
}

// Would catch: such a bug ranked before a showstopper or behind any other work, a feature `first` and what was put first among them, one
// that blocks too ranked down, and one put first by name losing its place.
// Asserts BUILDER_SCHEDULING_POLICY.status_line_bug_next, BUILDER_SCHEDULING_POLICY.rank_order.
#[test]
fn a_status_line_bug_ranks_right_after_the_showstoppers() {
    let mut policy = labeled(super::classes(), None);
    policy.features.insert("491".to_owned(), Form::First);
    let ranked = || rank(&policy, some(), &[], "");
    let r = ranked();
    let all = names(&r);
    let ahead = ["461 T2", "477 T6", "464 T2", "470 T3", "491 T1", "477 T5"];
    assert_eq!(all[..6], ahead, "{all:?}");
    assert_eq!(r[3].class, Some(Class::Next));
    assert!(r[3]
        .why
        .starts_with("label status-line, its weight next, first"));
    let put = |first: &[&str]| {
        let mut r: Vec<Ranked> = ranked();
        let first: Vec<String> = first.iter().map(|n| (*n).to_owned()).collect();
        prioritized(&mut r, &first);
        names(&r)
    };
    let all = put(&["462 T9"]);
    assert_eq!(all[..5], ["461 T2", "464 T2", "470 T3", "462 T9", "477 T6"]);
    let all = put(&["462 T9", "470 T3"]);
    assert_eq!(all[..4], ["461 T2", "464 T2", "470 T3", "462 T9"]);
}

// Would catch: such a bug left behind the names at a run list's head, or a list with none worked out of its order.
// Asserts BUILDER_SCHEDULING_POLICY.status_line_bug_next.
#[test]
fn on_a_run_list_it_stands_before_the_names_put_first() {
    let mut run = karo_lane::pool_hold::run::Run {
        tasks: ["462 T9", "477 T5", "470 T3", "464 T2"]
            .map(str::to_owned)
            .to_vec(),
        ..Default::default()
    };
    let ordered = |run: &karo_lane::pool_hold::run::Run| {
        let mut r = rank(&labeled(super::classes(), None), some(), &[], "");
        order(&mut r, run);
        names(&r)[1..5].to_vec()
    };
    assert_eq!(ordered(&run), ["462 T9", "477 T5", "470 T3", "464 T2"]);
    run.priority = vec!["462 T9".to_owned()];
    assert_eq!(ordered(&run), ["464 T2", "470 T3", "462 T9", "477 T5"]);
}

// Tasks of 100 points, but T3 of 200, T2 labeled `ttt`; their order under the weight `ttt`, and what is said of T2.
fn order_of(ttt: Option<Set>) -> (Vec<String>, String) {
    let of = |task: &str, kind| Work {
        worth: place::Worth {
            kind,
            ..place::Worth::default()
        },
        ..work("462", task, Source::Unlisted(0), false, false)
    };
    let labeled_one = Work {
        labels: carry("ttt", false),
        ..of("T2", place::Kind::Rest)
    };
    let all = vec![
        of("T1", place::Kind::Rest),
        labeled_one,
        of("T3", place::Kind::Bug),
        Work {
            blocking: true,
            ..of("T4", place::Kind::Rest)
        },
    ];
    let r = rank(&labeled(Policy::default(), ttt), all, &[], "");
    let said = r.iter().find(|r| r.work.tasks == ["T2"]).unwrap();
    (names(&r), said.short.clone())
}

// Would catch: a larger weight that puts a task later, one that passes the showstoppers, a label with no weight or one of 1 changing
// anything, and the label and weight not said.
// Asserts BUILDER_SCHEDULING_POLICY.label_weighted.
#[test]
fn a_larger_weight_never_puts_a_task_later() {
    let weights = [0, 500, 1000, 1001, 1999, 2001, 1_000_000].map(Weight::Times);
    let at = |w| {
        let (all, _) = order_of(Some(set(w)));
        assert_eq!(all[0], "462 T4", "{all:?}");
        all.iter().position(|n| n == "462 T2").unwrap()
    };
    let places = weights.into_iter().chain([Weight::Next]).map(at);
    let places: Vec<usize> = places.collect();
    assert_eq!(places, [3, 3, 3, 2, 2, 1, 1, 1]);
    let plain = order_of(None);
    assert_eq!(plain, order_of(Some(set(Weight::ONE))));
    assert_eq!(plain.1, "number 100 (other work), then share");
    let (_, said) = order_of(Some(set(Weight::Times(2500))));
    let want = "number 250 (x2.5 by label ttt: number 100 (other work)), then share";
    assert_eq!(said, want);
}

// Would catch: a weight that waits for a landing, and a record that does not read ranking in silence.
// Asserts BUILDER_SCHEDULING_POLICY.label_weighted.
#[test]
fn a_weight_set_holds_at_the_next_reading() {
    let (_dir, clone) = super::world("policy-labels", "");
    let settings = "[[label]]\nname = \"ttt\"\nnames = [\"ttt\"]\n";
    super::put(&clone.join(karo_text::settings_file::LABELS), settings);
    let weight = || {
        let l = read(&clone).policy.labels;
        l.heaviest(&l.carried("the ttt page is slow"))
    };
    assert_eq!(weight(), None);
    let row =
        |label: &str| format!("{{\"label\":\"{label}\",\"weight\":\"4\",\"words\":\"the GM\"}}\n");
    super::put(&clone.join(".git").join(FILE), &(row("ttt") + &row("gone")));
    assert_eq!(weight(), Some(("ttt".to_owned(), Weight::Times(4000))));
    assert!(read(&clone).why.contains("there is no label `gone`"));
}
