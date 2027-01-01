// A made-up project, whose commands, stages and folders are none of ours: its settings, logs and samples are written here, and every form is read.

use std::path::PathBuf;

use karo_os::tempdir::TempDir;
use karo_text::names::lane_dir;
use serde_json::{json, Value};

use super::day::{begins, name, Row};
use super::read::stamp;
use super::settings::{estimates, fits, Estimate, Settings, FILE};
use super::{cli, day, Place};

mod cap_tests;
mod flags_tests;
mod forms_tests;
mod line_tests;
mod read_tests;
mod worked_tests;

// 2026-03-02
const DAY: i64 = 20_514;

// The limits of the made-up project, those that this one starts with.
fn limits() -> Value {
    json!({
        "sizes": [["under 0.1 s", 0.1], ["some tenths", 0.7], ["about 1 s", 2], ["some seconds", 10], ["tens of seconds", 60], ["minutes", 600]],
        "estimates": "conf/guesses.json", "answers": "said.jsonl", "open-tasks": "todo", "fill-days": 14, "runs": 5, "trusted": 2.24, "gone-days": 7, "grows": {},
        "above": {"raised": 3, "ended": 2, "days": 2, "of": 3}, "below": {"sizes": 2, "ended": 1.5},
        "slower": {"raised": 1.5, "ended": 1.2, "week": 7, "week-least": 2, "loses": 10},
        "tail": {"times": 10, "runs": 3, "days": 3}, "in-common": {"slow": 0.8, "all": 0.5},
        "unestimated": {"share": 0.97, "runs-a-day": 100, "days": 3},
        "events": {"leave-out": ["note *", "call make:errand"], "each": {"step": "bake", "field": "loaves", "as": "loaf", "unless": "part"}, "apart": {"steps": ["stall *:taste"], "field": "what"},
            "whole": "all", "followed": ["oven"], "about": ["light", "clean"], "amounts": {"a loaf": ["loaves", 1], "* of one or two loaves": ["loaves", 2], "a guest": ["guests", 1]},
            "worked": {"field": "loaves", "steps": ["bake", "trim:cut"], "stages": [["mend", "patch"], ["", "fair"]], "built": {"field": "made", "name": "what", "why": "for", "only": ["with *"]}}, "named": {"step": "serve", "field": "what", "as": "guests"}, "mixed": {"steps": ["feast:all"], "with": ["serve", "seat"], "as": "of-guests"}, "in-common": ["clone", "code"]},
        "hooks": {"whole": ["Stop"], "guards": ["Stop"]}, "stages": {"taste": "tasting"}, "in-another": ["make:*", "loaf:*"]
    })
}

fn set() -> Settings {
    serde_json::from_value(limits()).unwrap()
}

struct World {
    t: TempDir,
    events: Vec<String>,
}

fn no_git(_: &[&str]) -> Result<String, String> {
    Err("no git here".to_owned())
}

impl World {
    // With a quiet machine sampled in every minute of the last 14 days.
    fn new(tag: &str) -> Self {
        let w = Self::unsampled(tag);
        w.samples(|_| 0.0);
        w
    }

    fn unsampled(tag: &str) -> Self {
        let w = Self {
            t: TempDir::new(tag),
            events: Vec::new(),
        };
        w.put(&format!("tree/{FILE}"), &limits().to_string());
        w.put("git/karo-events/other.txt", "no log");
        w
    }

    fn at(&self, path: &str) -> PathBuf {
        self.t.path().join(path)
    }

    fn put(&self, path: &str, text: &str) {
        std::fs::create_dir_all(self.at(path).parent().unwrap()).unwrap();
        std::fs::write(self.at(path), text).unwrap();
    }

    // A sample every ten minutes, of the stall that `cpu` says for its day.
    fn samples(&self, cpu: impl Fn(i64) -> f64) {
        self.sampled(begins(DAY - 14), 14 * 144, cpu);
    }

    // `n` of them from `from` on.
    fn sampled(&self, from: f64, n: i32, cpu: impl Fn(i64) -> f64) {
        let mut all = String::new();
        for tens in 0..n {
            let at = from + 600.0 * f64::from(tens);
            let line = format!(
                "{{\"utc\":\"{}\",\"own\":{{\"cpu_some\":[0,{},0]}}}}\n",
                stamp(at),
                cpu(day::number(at))
            );
            all += &line;
        }
        self.put("git/karo-events/samples/mem-samples.jsonl", &all);
    }

    // `n` runs of a step on `day`, each begun at a minute that was sampled.
    fn runs(&mut self, day: i64, n: i32, secs: f64, more: &Value) {
        for i in 0..n {
            let from = begins(day) + 600.0 * f64::from(i % 140);
            let mut v = json!({"ev": "Phase", "src": "shop", "step": "knead", "t0": stamp(from), "t1": moment(from + secs), "t": moment(from + secs), "code": 0, "make": "dough", "run": 1000 + i, "sid": "s"});
            for (k, x) in more.as_object().unwrap() {
                v[k] = x.clone();
            }
            self.events.push(v.to_string());
        }
    }

    fn write(&self) {
        self.put(
            "git/karo-events/shop.jsonl",
            &(self.events.join("\n") + "\n"),
        );
    }

    fn asked(
        &self,
        args: &[&str],
        git: &dyn Fn(&[&str]) -> Result<String, String>,
    ) -> karo_gate_core::Reply {
        let place = Place {
            common: self.at("git"),
            tree: self.at("tree"),
            hooks: self.at("hooks"),
            git,
        };
        let args: Vec<String> = args.iter().map(|a| (*a).to_owned()).collect();
        cli(&args, begins(DAY) + 3600.0, &place)
    }

    fn says(&self, args: &[&str]) -> String {
        let reply = self.asked(args, &no_git);
        assert_eq!((reply.code, reply.stderr.as_str()), (0, ""));
        reply.stdout
    }

    fn kept(&self) -> Vec<Row> {
        let text = std::fs::read_to_string(lane_dir(&self.at("git")).join(super::ROWS)).unwrap();
        text.lines()
            .map(|l| serde_json::from_str(l).unwrap())
            .collect()
    }
}

// `at` to the thousandth of a second.
fn moment(at: f64) -> String {
    let millis = ((at - at.floor()) * 1000.0).round();
    if millis > 999.0 {
        return stamp(at.ceil());
    }
    format!("{}.{millis:03}Z", stamp(at.floor()).trim_end_matches('Z'))
}

// Asserts PROCESS_REVIEWED_DAILY.wide_gap_flagged.
// Would catch a field of the settings renamed on one side alone, and a size that is not over the one before it.
#[test]
fn the_tracked_settings_read_whole() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let set = Settings::read(root.ancestors().nth(4).unwrap()).unwrap();
    assert!(set.sizes.windows(2).all(|w| w[0].1 < w[1].1));
    assert!(
        set.above.ended < set.above.raised
            && set.slower.ended < set.slower.raised
            && set.below.ended > 1.0
            && set.grows.values().all(|g| *g > 0.0 && *g < 1.0)
    );
    // F537.T26: nine estimates for one or two crates were counted by nothing
    let tree = root.ancestors().nth(4).unwrap();
    let (all, _) = estimates(tree, &set);
    let uncounted = |e: &&Estimate| e.per.ends_with(" crates") && e.per.contains(" two ");
    let uncounted = all.values().filter(uncounted);
    assert!(uncounted.into_iter().all(|e| e.amount.is_some()));
    // F537.T30: what the amounts count goes side by side, and no power is for a thing that none counts
    let fields = set.events.amounts.values().map(|(field, _)| field);
    let fields: std::collections::BTreeSet<&String> = fields.collect();
    assert!(set.grows.keys().eq(fields));
    // F537.T28: a build's estimate is for a changed crate, and that of a joined lint for a family of them
    // F537.T29: and a suite's for a suite
    for step in [
        "rust:tool-build",
        "lint-fix:lint-joined",
        "make:hooks-test",
        "promotion:hooks-changed",
    ] {
        assert!(all[step].amount.is_some(), "{step}");
    }
}

// Asserts PROCESS_REVIEWED_DAILY.wide_gap_flagged.
// Would catch a tree with no settings read as one with none to hold to, and a cut file told without its name.
#[test]
fn settings_that_do_not_read_are_named() {
    let w = World::new("steps-settings");
    std::fs::remove_file(w.at(&format!("tree/{FILE}"))).unwrap();
    let reply = w.asked(&[], &no_git);
    assert!(
        reply.code == 1 && reply.stderr.contains(FILE),
        "{}",
        reply.stderr
    );
    w.put(&format!("tree/{FILE}"), "{}");
    assert!(w.asked(&[], &no_git).stderr.contains("missing field"));
}

// Asserts PROCESS_REVIEWED_DAILY.wide_gap_flagged.
// Would catch a part that two stars stand around passed over, found before the last one's end, or counted twice with the end of the name.
#[test]
fn a_form_fits_any_words_where_its_star_stands() {
    for (form, name, is) in [
        ("a:b", "a:b", true),
        ("a:b", "a:bc", false),
        ("make:*", "make:bread", true),
        ("* *:shared", "rust x:shared", true),
        ("* *:shared", "rust x:shared:more", false),
        ("* *:shared", "x:shared", false),
        ("é*", "éa", true),
        ("a*b*c*d", "a-b-c-d", true),
        ("a*b*c*d", "a-c-b-d", false),
        ("a*b*b", "ab", false),
        ("ab*b", "ab", false),
    ] {
        assert_eq!(fits(form, name), is, "{form} {name}");
    }
}

// Asserts PROCESS_REVIEWED_DAILY.expected_time_blind.
// Would catch an estimate of a size nobody defined read as some size, and a file that is missing or cut passed over in silence.
#[test]
fn estimates_are_read_by_the_name_of_their_size() {
    let (w, set) = (World::new("steps-estimates"), set());
    let tree = w.at("tree");
    let (none, said) = estimates(&tree, &set);
    assert!(none.is_empty() && said[0].contains("is not there"));
    w.put("tree/conf/guesses.json", "[{");
    assert!(estimates(&tree, &set).1[0].starts_with("conf/guesses.json: "));
    w.put("tree/conf/guesses.json", &json!([{"step": "a:b", "size": "about 1 s", "per": "a loaf"}, {"step": "c:d", "size": "long"}]).to_string());
    let (read, said) = estimates(&tree, &set);
    assert_eq!(
        (read["a:b"].size, read["a:b"].per.as_str(), read.len()),
        (2, "a loaf", 1)
    );
    assert_eq!(
        said,
        ["conf/guesses.json: `c:d` has no size of the settings"]
    );
}

// Asserts PROCESS_REVIEWED_DAILY.wide_gap_flagged.
#[test]
fn a_moment_that_rounds_to_the_next_second_is_that_second() {
    assert_eq!(moment(1.9999), stamp(2.0));
    assert!(moment(1.5).ends_with(".500Z"));
}

// Catches a line's amounts added up in place of the larger taken.
// Asserts PROCESS_REVIEWED_DAILY.wide_gap_flagged.
#[test]
fn the_larger_of_two_lines_amounts_is_kept_and_a_new_one_added() {
    let word = |w: &str| std::sync::Arc::<str>::from(w);
    let mut of = vec![(word("a"), 2.0)];
    super::read::most(&mut of, &[(word("a"), 1.0), (word("b"), 3.0)]);
    assert_eq!(of, [(word("a"), 2.0), (word("b"), 3.0)]);
}

// Catches a flag of a step with no days given figures it does not have, and a row with no day that stops the judging.
// Asserts PROCESS_REVIEWED_DAILY.wide_gap_flagged.
#[test]
fn a_flag_with_no_days_has_no_figures_and_days_that_do_not_read_raise_none() {
    let place = Place {
        common: PathBuf::from("/nowhere"),
        tree: PathBuf::from("/nowhere"),
        hooks: PathBuf::from("/nowhere"),
        git: &no_git,
    };
    let steps = super::Steps {
        set: set(),
        estimates: std::collections::BTreeMap::new(),
        rows: std::collections::BTreeMap::from([("a:b".to_owned(), Vec::new())]),
        told: std::collections::BTreeMap::new(),
        day: 0,
        left: Vec::new(),
    };
    let flag = super::flags::Flag {
        kind: super::flags::Kind::Tail,
        since: 0,
        loss: 1.0,
        past: None,
    };
    let said = super::page::told(&steps, &place, "", "a:b", &flag);
    assert!(said.get("runs").is_none() && said["step"] == "a:b");
    let estimate = super::settings::Estimate {
        size: 2,
        per: String::new(),
        amount: None,
    };
    let row: Row = serde_json::from_value(json!({"day": "never", "step": "a:b", "runs": 1, "judged": 1, "total": 1.0, "median": 1.0, "p90": 1.0, "longest": 1.0, "waited": 0.0})).unwrap();
    let told = super::flags::told(&[row], Some(&estimate), &[], &set());
    assert!(told.flags.is_empty());
}
