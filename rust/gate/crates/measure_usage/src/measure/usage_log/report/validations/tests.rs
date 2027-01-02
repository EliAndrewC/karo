// The report's figures, of the made-up logs whose answers are known. No word of the tracked templates is asserted: they change with no test run.

use std::collections::BTreeMap;
use std::sync::LazyLock;

use super::super::super::super::events::ts;
use super::*;

// Made once for all the tests that read them.
static SAMPLES: LazyLock<Vec<Value>> = LazyLock::new(samples);

fn near(v: &Value, want: f64) -> bool {
    (v.as_f64().unwrap_or(f64::NAN) - want).abs() < 0.01
}

// The seconds that each stage of the `n`th told held it up, those of none left out.
#[expect(
    clippy::cast_possible_truncation,
    reason = "whole seconds of a fixture"
)]
fn held(r: &Value, n: usize) -> BTreeMap<String, i64> {
    let rows = r["told"][n]["stages"].as_array().into_iter().flatten();
    let each = rows.map(|s| {
        (
            s["name"].as_str().unwrap_or("").to_owned(),
            s["held"].as_f64().unwrap_or(0.0),
        )
    });
    each.filter(|s| s.1 > 0.0)
        .map(|(k, s)| (k, s.round() as i64))
        .collect()
}

fn stage(r: &Value, n: usize, name: &str) -> Value {
    let mut rows = r["told"][n]["stages"].as_array().into_iter().flatten();
    rows.find(|s| s["name"] == name)
        .cloned()
        .unwrap_or_default()
}

fn want(of: &[(&str, i64)]) -> BTreeMap<String, i64> {
    of.iter().map(|(k, s)| ((*k).to_owned(), *s)).collect()
}

// Would catch a stage's time put down to one that ended earlier beside it, a wait or a silence lost, a repair's time told as a check's,
// another tree's suite taken in, and times that do not come to the whole.
#[test]
fn the_time_goes_to_the_stage_that_it_waited_for() {
    let r = &SAMPLES[0];
    assert_eq!(
        (&r["count"], &r["open"][0]["id"]),
        (&json!(2), &json!("lane-4"))
    );
    let clean = [
        ("forming", 60),
        ("tools", 60),
        ("lint", 360),
        ("suites", 120),
        ("bare", 40),
        ("push", 25),
    ];
    assert_eq!(held(r, 0), want(&clean));
    let mended = [
        ("forming", 60),
        ("lint", 540),
        ("repair", 600),
        ("again", 300),
        ("push", 10),
    ];
    assert_eq!(held(r, 1), want(&mended));
    for (n, k) in [(0, &r["kinds"][0]), (1, &r["kinds"][1])] {
        let rows = k["rows"].as_array().cloned().unwrap_or_default();
        let parts: f64 = rows[1..].iter().filter_map(|v| v["sum"].as_f64()).sum();
        let held_2 = near(&rows[0]["sum"], parts) && near(&r["told"][n]["secs"], parts);
        assert!(held_2, "{k}");
        // each column is one validation, and adds up to it
        let column = |v: &Value| v["told"][0].as_f64().unwrap_or(0.0);
        let own: f64 = rows[1..].iter().map(column).sum();
        assert!(k["told"][0]["id"] == r["told"][n]["id"] && near(&rows[0]["told"][0], own));
    }
}

// Would catch a stage that ran beside another not told so, a wait given to no stage, and one that never ran told as 0 seconds of work.
#[test]
fn a_stage_tells_what_ran_beside_it_and_what_it_waited_for() {
    let r = &SAMPLES[1];
    assert_eq!(
        (&r["of"], &r["told"][0]["reached"]),
        (&json!("batch"), &json!(true))
    );
    let lint = stage(r, 0, "lint");
    assert_eq!(
        (&lint["waits"]["count"], &lint["after"]["kind"]),
        (&json!(1), &json!("tool-build"))
    );
    assert!(near(&lint["waits"]["secs"], 30.0) && near(&lint["secs"], 360.0));
    let held = lint["beside"][0]["name"] == "coverage" && near(&lint["beside"][0]["secs"], 120.0);
    assert!(held, "{lint}");
    assert_eq!(stage(r, 0, "fixes")["ran"], false);
    assert_eq!(
        r["told"][0]["lacks"]["stages"],
        json!(["fixes", "tests", "repair", "again"])
    );
}

// Would catch a red step done again on the same content told as new or as unknown, and another builder's step in the same tree counted.
#[test]
fn a_leg_tells_what_it_did_again_on_the_same_content() {
    let r = &SAMPLES[2];
    assert_eq!((&r["count"], &r["notes"]), (&json!(2), &json!(["made up"])));
    assert_eq!(
        held(r, 0),
        want(&[("fixes", 300), ("lint", 540), ("bare", 60), ("push", 30)])
    );
    assert_eq!(
        held(r, 1),
        want(&[("lint", 420), ("coverage", 60), ("others", 60)])
    );
    let again = &r["redone"];
    assert_eq!(
        (&again["count"], &again["red"], &again["unknown"]),
        (&json!(2), &json!(1), &json!(0))
    );
    assert!(near(&again["secs"], 480.0) && near(&again["red_secs"], 420.0));
    assert_eq!(stage(r, 1, "lint")["again"]["count"], 1);
    let lacks = &r["told"][1]["lacks"];
    assert_eq!((&lacks["content"], &lacks["steps"]), (&json!(1), &json!(3)));
    assert_eq!(r["told"][0]["lacks"]["trees"], json!(["/k/b1", "/k/clone"]));
}

// Would catch a step told as run before since another batch had run it, and the cases of two hook suites told as one's done twice.
#[test]
fn only_a_step_of_the_same_batch_may_have_run_before() {
    // these lines name no content: whether its lint after the repair is the same work is not known, lane-1's is another's
    assert_eq!(SAMPLES[0]["redone"]["unknown"], 1);
    let line = |a: u32, b: u32| {
        format!("{{\"ev\":\"Phase\",\"step\":\"guard-cases\",\"src\":\"rust\",\"name\":\"karo_guard\",\"make\":\"land\",\"clone\":\"/k/land\",\"t0\":\"2026-12-31T01:0{a}:00Z\",\"t1\":\"2026-12-31T01:0{b}:00Z\"}}")
    };
    let text = LANE_STEPS.to_owned() + &[line(8, 9), line(9, 9)].join("\n");
    let mut steps = read::steps_of(&text, &read::batches(LANE));
    assert_eq!(steps.iter().filter(|s| s.kind == "guard-cases").count(), 2);
    assert_eq!(stages::mark_again(&mut steps, true)["unknown"], 1);
}

// Would catch what a leg did again after an edit elsewhere told as nothing done again.
#[test]
fn a_step_run_before_on_another_content_is_told_apart() {
    let edited = LEGS.replace(
        "\"tree\":\"/k/clone\",\"content\":\"A\"",
        "\"tree\":\"/k/clone\",\"content\":\"B\"",
    );
    let run = read::practice_of(&edited, &mut |see| see(LEG_STEPS)).unwrap();
    let r = practice(run, "x", &|_, _| Ok(())).unwrap();
    let again = &r["redone"];
    assert_eq!(
        (&again["count"], &again["unknown"], &again["edited"]),
        (&json!(0), &json!(0), &json!(2))
    );
    assert!(
        near(&again["edited_secs"], 480.0) && near(&stage(&r, 1, "lint")["edited"]["secs"], 420.0)
    );
    let refused = |_: &mut [Step], _: (f64, f64)| Err("no logs".to_owned());
    let run = read::practice_of(LEGS, &mut |see| see(LEG_STEPS)).unwrap();
    assert_eq!(practice(run, "x", &refused), Err("no logs".to_owned()));
}

// The made-up batches' report where lane-2's red run names `red` and its green one `green`: its steps done again on the same content, those
// of which that is not known, and those after an edit.
fn redone(red: &str, green: &str) -> [Value; 3] {
    let lane = LANE.replace(
        "\"n\":1,\"code\":2,\"minutes\":9,",
        &format!("\"n\":1,\"code\":2,\"minutes\":9,{red}"),
    );
    let lane = lane.replace("\"n\":2,", &format!("\"n\":2,{green}"));
    let all = read::batches(&lane);
    let mut steps = read::steps_of(LANE_STEPS, &all);
    let again = stages::mark_again(&mut steps, true);
    ["count", "unknown", "edited"].map(|k| again[k].clone())
}

// Would catch a batch's step told as not known though the log names what both of its runs ran on, one after an edit left out of every
// figure, and an older red line's content not read.
// Asserts REPORT_TO_GM_READS_ALONE.nothing_reads_wrong.
#[test]
fn a_batch_tells_what_it_did_again_on_the_same_content() {
    let (a, b) = ("\"ran_on\":\"A\",", "\"ran_on\":\"B\",");
    let old = "\"content\":\"A\",";
    assert_eq!(redone(a, a), [json!(1), json!(0), json!(0)]);
    assert_eq!(redone(old, a), [json!(1), json!(0), json!(0)]);
    assert_eq!(redone(a, b), [json!(0), json!(0), json!(1)]);
    assert_eq!(redone(old, ""), [json!(0), json!(1), json!(0)]);
}

// Would catch a batch that ended with nothing on `main` left out of every figure, or counted among those that reached it.
#[test]
fn a_batch_that_did_not_reach_main_has_a_table_of_its_own() {
    let r = &SAMPLES[0];
    assert_eq!(
        (&r["off"]["count"], r["open"].as_array().map(Vec::len)),
        (&json!(1), Some(1))
    );
    assert!(near(&r["off"]["sum"], 540.0));
    let kinds: Vec<_> = r["kinds"].as_array().into_iter().flatten().collect();
    let told: Vec<_> = kinds
        .iter()
        .map(|k| (&k["reached"], &k["problem"], &k["count"]))
        .collect();
    let (yes, no, one) = (&json!(true), &json!(false), &json!(1));
    assert_eq!(told, [(yes, no, one), (yes, yes, one), (no, yes, one)]);
    assert_eq!(
        (&r["told"][2]["id"], &r["told"][2]["reached"]),
        (&json!("lane-3"), no)
    );
    let parts: i64 = held(r, 2).values().sum();
    assert_eq!(parts, 540);
}

// Would catch crates compiled again told as none where the logs name no crate that was compiled.
#[test]
fn builds_whose_crates_are_not_logged_are_told_so() {
    let named = |more: &str| {
        let line = format!("{{\"ev\":\"Phase\",\"step\":\"build\",\"src\":\"rust\",\"make\":\"land\",\"clone\":\"/k/land\",\"t0\":\"2026-12-31T01:03:00Z\",\"t1\":\"2026-12-31T01:04:00Z\"{more}}}");
        let all = read::batches(LANE);
        let steps = read::steps_of(&line, &all);
        stands_out(&[&all[0].own], &steps)["crates_named"].clone()
    };
    assert_eq!(
        (named(""), named(",\"units\":[]")),
        (json!(false), json!(true))
    );
    assert_eq!(SAMPLES[0]["crates_named"], true);
}

// Would catch a stage that ran beside a longer one told by the little that it held up alone.
#[test]
fn each_stage_is_ranked_by_how_long_it_ran_too() {
    let clean = &SAMPLES[0]["kinds"][0];
    let of = |rows: &str, kind: &str| {
        let mut rows = clean[rows].as_array().into_iter().flatten();
        rows.find(|v| v["kind"] == kind)
            .cloned()
            .unwrap_or_default()
    };
    assert!(of("rows", "coverage").is_null());
    assert!(near(&of("ran", "coverage")["p50"], 120.0), "{clean}");
    assert!(near(&of("ran", "lint")["max"], 360.0) && of("ran", "tests").is_null());
}

// Would catch a step told for the wrong stage, by each thing that tells it, and a wait for the tools' build told as lint's.
#[test]
fn a_step_is_of_the_stage_that_it_was_run_for() {
    let of = |src: &str, kind: &str, name: &str, make: &str| {
        let row = json!({"ev": "Phase", "src": src, "step": kind, "name": name, "make": make,
            "t0": "2026-12-31T01:00:00Z", "t1": "2026-12-31T01:01:00Z"});
        let s = super::super::promotions::read::logged(row, false).unwrap();
        (stages::stage(&s), stages::holds(&s))
    };
    assert_eq!(of("rust", "slot-wait", "", "lint-fix"), ("fixes", false));
    assert_eq!(of("rust", "build", "a", "land"), ("tests", false));
    assert_eq!(of("rust", "slot-wait", "", "hooks-test"), ("suites", false));
    assert_eq!(of("gate", "hooks-test", "", "land"), ("suites", true));
    assert_eq!(of("gate", "reference", "", "land"), ("others", false));
    assert_eq!(of("preflight", "preflight", "", "land"), ("others", true));
    let line = |a: u32, b: u32, more: &str| {
        format!("{{\"ev\":\"Phase\",\"step\":\"slot-wait\",\"src\":\"rust\",\"make\":\"land\",\"clone\":\"/k/land\",\"t0\":\"2026-12-31T01:0{a}:00Z\",\"t1\":\"2026-12-31T01:0{b}:00Z\"{more}}}")
    };
    // while lint and coverage ran, the log cannot say whose the wait was
    let text = [line(5, 6, ",\"wide\":\"x\""), line(2, 3, "")].join("\n");
    let steps = read::steps_of(&(LANE_STEPS.to_owned() + &text), &read::batches(LANE));
    let last: Vec<&Value> = steps
        .iter()
        .rev()
        .take(2)
        .map(|s| &s.row["stage"])
        .collect();
    assert_eq!(last, ["others", "tools"]);
}

// Would catch a line that cannot be read passed over, so that a leg looks shorter than it was.
#[test]
fn a_practice_run_that_does_not_read_says_which_line() {
    let ask = |lines: &str| {
        read::practice_of(lines, &mut |_| ())
            .err()
            .unwrap_or_default()
    };
    assert!(ask("{\"note\":\"x\"}\n{").contains("line 2"));
    assert!(ask("{\"leg\":1,\"step\":\"a\",\"t0\":\"soon\"}").contains("is no time"));
    assert!(ask("\n").contains("has no step"));
}

fn ask(words: &[&str], home: &Path) -> Reply {
    let words: Vec<String> = words.iter().map(|w| (*w).to_owned()).collect();
    // a crate compiled needlessly by leg 1's fixes, told where the practice run's own folder is asked with the shared logs
    let build = ("s".to_owned(), "2026-12-31T01:00:00Z".to_owned());
    let again = |common: &Path, at: Option<&Path>, _: (f64, f64)| {
        let own =
            common.ends_with(".git") && at.is_some_and(|at| at.ends_with("karo-practice-runs/p1"));
        Ok(own
            .then(|| (build.clone(), [(1, 40.0), (0, 0.0), (0, 0.0)]))
            .into_iter()
            .collect())
    };
    cli(&words, 1_798_761_600, home, &again)
}

// Would catch a run not found by its name, a path taken for one, and a page of one report kept under the other's name.
#[test]
fn the_command_tells_a_batch_a_practice_run_and_a_stretch() {
    let tmp = karo_os::tempdir::TempDir::new("validation-run");
    let (home, root) = (tmp.path(), tmp.path().display().to_string());
    let git = |words: &[&str]| std::process::Command::new("git").args(words).status();
    assert!(git(&["init", "-q", &root]).unwrap().success());
    let put = |at: &str, text: &str| {
        let at = home.join(at);
        std::fs::create_dir_all(at.parent().unwrap()).unwrap();
        std::fs::write(at, text).unwrap();
    };
    put(".settings/validation-report.html.jinja", "{{ count }}");
    put(
        ".settings/report-parts.txt.jinja",
        "{% macro m(n) %}{{ n }} told{% endmacro %}",
    );
    let text = "{% from \"report-parts.txt.jinja\" import m %}\n{{ of }} {{ m(count) }}\n\nmore {{ twice[0].secs }}";
    put(".settings/validation-report.txt.jinja", text);
    put(".git/karo-lane/lane.jsonl", LANE);
    put(".git/karo-events/x.jsonl", LANE_STEPS);
    put(".git/karo-practice-runs/p1/steps.jsonl", LEGS);
    put(".git/karo-practice-runs/p1/karo-events/x.jsonl", LEG_STEPS);
    put(".git/karo-practice-runs/p2/notes", "");
    let run = |name: &str| ask(&["--root", &root, "--run", name], home);
    let p1 = run("p1");
    let held = p1.stdout.starts_with("practice 2 told\n");
    assert!(held, "{}{}", p1.stdout, p1.stderr);
    assert!(p1
        .stdout
        .contains("make validation-report TEXT=validation-report.p1"));
    assert!(run("lane-2").stdout.starts_with("batch 1 told\n"));
    let span = [
        "--root",
        &root,
        "--since",
        "2026-12-31T00:00:00Z",
        "--until",
        "2026-12-31T23:00:00Z",
    ];
    assert!(ask(&span, home).stdout.starts_with("window 2 told\n"));
    let kept = ask(&["--root", &root, "--text", "validation-report.p1"], home);
    assert_eq!(kept.stdout, "practice 2 told\n\nmore 40.0");
    assert!(run("lane-9").stderr.contains("no validation is called"));
    assert!(run("../x").stderr.contains("no path") && run("p2").stderr.contains("steps.jsonl"));
    assert_eq!(ask(&["--root", &root, "--check"], home).code, 0);
    put(
        ".settings/report-parts.txt.jinja",
        "{% macro n() %}{% endmacro %}",
    );
    assert_eq!(ask(&["--root", &root, "--check"], home).code, 1);
    // the shared parts that last read stand in too
    assert!(run("p1").stdout.starts_with("practice 2 told\n"));
    assert_eq!(ask(&["--nothing"], home).code, 2);
}

// THE FAULT OF 2026-12-31 (534 T12): a validation left open for three days, which the page says is in no figure, had its steps counted as done
// again, and every log of those days was read for them.
#[test]
fn a_validation_not_over_by_the_end_counts_no_step_as_done_again() {
    let run = "{\"utc\":\"2026-12-31T04:30:00Z\",\"event\":\"run\",\"batch\":\"lane-4\",\"n\":1,\"code\":0,\"minutes\":29}\n";
    let end = "{\"utc\":\"2026-12-31T05:00:00Z\",\"event\":\"landed\",\"batch\":\"lane-4\",\"landed\":[\"e\"]}\n";
    let all = read::batches(&format!("{LANE}{run}{end}"));
    let line = |a: u32| {
        format!("{{\"ev\":\"Phase\",\"step\":\"lint\",\"src\":\"rust\",\"name\":\"a\",\"clone\":\"/k/land\",\"t0\":\"2026-12-31T04:{a}:00Z\",\"t1\":\"2026-12-31T04:{a}:30Z\"}}\n")
    };
    let unknown = |hi: &str| {
        let mut steps = read::steps_of(&(line(10) + &line(20)), &all);
        assert_eq!(steps.len(), 2);
        let what = Told {
            of: "window",
            name: "",
            notes: &[],
        };
        let span = (all[0].own.from, ts(hi).unwrap());
        report(&what, &all, &mut steps, span, &nobody)["redone"]["unknown"].clone()
    };
    assert_eq!(unknown("2026-12-31T06:00:00Z"), 1);
    assert_eq!(unknown("2026-12-31T04:45:00Z"), 0);
}

// Would catch a practice run told by its own name alone, so that a stretch it ended in says nothing ran; one told by two stretches or by one it did not
// end in; one that cannot be read passed over in silence; and a batch over midnight told by neither of two stretches.
#[test]
fn a_stretch_tells_what_ended_in_it() {
    let tmp = karo_os::tempdir::TempDir::new("validation-stretch");
    let (home, root) = (tmp.path(), tmp.path().display().to_string());
    let git = |words: &[&str]| std::process::Command::new("git").args(words).status();
    assert!(git(&["init", "-q", &root]).unwrap().success());
    let put = |at: &str, text: &str| {
        let at = home.join(at);
        std::fs::create_dir_all(at.parent().unwrap()).unwrap();
        std::fs::write(at, text).unwrap();
    };
    put(".settings/validation-report.html.jinja", "{{ count }}");
    put(".settings/report-parts.txt.jinja", "");
    let text = "{{ of }} {{ count }}{% for r in practices %} {{ r.name }} {{ r.unread or r.page }}{% endfor %}\n\n{% for r in practices %}<{{ r.text }}>{% endfor %}";
    put(".settings/validation-report.txt.jinja", text);
    put(".git/karo-lane/lane.jsonl", LANE);
    put(".git/karo-events/x.jsonl", LANE_STEPS);
    put(".git/karo-practice-runs/p1/steps.jsonl", LEGS);
    put(".git/karo-practice-runs/under-way/notes", "");
    let span = |since: &str, until: &str| {
        let day = |at: &str| format!("2026-12-31T{at}:00Z");
        let (since, until) = (day(since), day(until));
        let said = ask(
            &["--root", &root, "--since", &since, "--until", &until],
            home,
        );
        assert_eq!(said.code, 0, "{}", said.stderr);
        said.stdout
    };
    let whole = span("00:00", "23:00");
    assert!(whole.starts_with("window 2 p1 validation-report.p1\n"));
    let name = super::super::ttt::page::both_forms(&whole, "validation-report");
    let kept = ask(&["--root", &root, "--text", &name], home).stdout;
    assert!(kept.contains("<practice 2"), "{kept}");
    // leg 2 ends at 02:09
    assert!(!span("00:00", "02:08").contains(" p1 "));
    assert!(span("02:08", "02:09").contains(" p1 "));
    assert!(!span("02:09", "23:00").contains(" p1 "));
    let counts = |since: &str, until: &str| {
        let said = span(since, until);
        said.split(' ')
            .nth(1)
            .and_then(|n| n.trim_end().split('\n').next()?.parse::<u32>().ok())
    };
    for cut in ["01:05", "02:20"] {
        let both = (counts("00:00", cut), counts(cut, "23:00"));
        assert_eq!(both.0.zip(both.1).map(|(a, b)| a + b), Some(2), "{cut}");
    }
    put(".git/karo-practice-runs/torn/steps.jsonl", "{");
    assert!(span("04:00", "05:00").contains(" torn steps.jsonl, line 1"));
}

// Would catch a validation timed under a low power cap with nothing that says so, the samples of other hours told for it, one still under way told as
// having no sample, and a practice run told with none since its own folder holds none.
// Asserts DECISION_REMEASURED_AT_TRIGGER.time_judged_with_load.
#[test]
fn the_processor_is_told_over_what_the_report_covers() {
    let tmp = karo_os::tempdir::TempDir::new("validation-processor");
    let (home, root) = (tmp.path(), tmp.path().display().to_string());
    let git = |words: &[&str]| std::process::Command::new("git").args(words).status();
    assert!(git(&["init", "-q", &root]).unwrap().success());
    let put = |at: &str, text: &str| {
        let at = home.join(at);
        std::fs::create_dir_all(at.parent().unwrap()).unwrap();
        std::fs::write(at, text).unwrap();
    };
    put(".settings/validation-report.html.jinja", "page");
    put(".settings/report-parts.txt.jinja", "");
    let text = "{% if processor %}{{ processor.hours }} h {{ processor.cap }}{% for h in processor.each %}, {{ h.speed }}{% endfor %}{% else %}none{% endif %}\n\n{% for r in practices %}<{{ r.text }}>{% endfor %}";
    put(".settings/validation-report.txt.jinja", text);
    put(".git/karo-lane/lane.jsonl", LANE);
    put(".git/karo-practice-runs/p1/steps.jsonl", LEGS);
    let run = |name: &str| ask(&["--root", &root, "--run", name], home).stdout;
    let first = |said: String| said.lines().next().unwrap_or_default().to_owned();
    assert_eq!(first(run("lane-1")), "none");
    // from 04:00 on the cap is low
    let line = |n: u32| {
        let (ghz, cap) = if n < 240 { (1.4, 25.0) } else { (0.6, 17.5) };
        format!("{{\"utc\":\"2026-12-31T{:02}:{:02}:00Z\",\"cpu_ghz\":{ghz},\"cpu_temp_c\":81.0,\"cpu_limit_w\":{cap}}}\n", n / 60, n % 60)
    };
    let lines: String = (0..1_440).map(line).collect();
    put(".git/karo-events/samples/mem-samples.jsonl", &lines);
    assert_eq!(first(run("lane-1")), "0.2 h 25.0 W");
    assert_eq!(first(run("lane-4")), "20.0 h 17.5 W");
    assert_eq!(first(run("p1")), "1.1 h 25.0 W");
    let (since, until) = ("2026-12-31T02:00:00Z", "2026-12-31T06:00:00Z");
    let span = ["--root", &root, "--since", since, "--until", until];
    let said = ask(&span, home).stdout;
    assert_eq!(first(said.clone()), "4.0 h 21.2 W, 1.40 GHz, 0.60 GHz");
    let name = super::super::ttt::page::both_forms(&said, "validation-report");
    let kept = ask(&["--root", &root, "--text", &name], home).stdout;
    assert!(kept.contains("<1.1 h 25.0 W"), "{kept}");
}

// Catches the weeks of a stretch made with no look at what git has of a batch, or at the log of a run beside its review.
// Asserts CHECK_RUN_AT_LATEST_STAGE.dependents_at_validation.
#[test]
fn the_weeks_of_a_stretch_read_the_kept_logs_and_ask_git() {
    // the made-up logs' batches are read from no git
    assert_eq!(unread(&[], ""), None);
    let tmp = karo_os::tempdir::TempDir::new("validation-weeks");
    let lane = [
        r#"{"utc":"2026-12-30T00:00:00Z","event":"batch","batch":"a","changes":["c"]}"#,
        r#"{"utc":"2026-12-30T00:10:00Z","event":"beside","batch":"a","done":1,"attempt":"x/one.log"}"#,
    ]
    .join("\n");
    let put = |at: &str, text: &str| {
        let at = tmp.join(at);
        std::fs::create_dir_all(at.parent().unwrap()).unwrap();
        std::fs::write(at, text).unwrap();
    };
    put("karo-lane/lane.jsonl", &lane);
    put(
        "karo-lane/attempts/one.log",
        "the coverage run's TESTS failed on mid\ncover FAILED on rust/mid\n",
    );
    let to = ts("2026-12-31T00:00:00Z").unwrap();
    let again = |_: &Path, _: Option<&Path>, _: (f64, f64)| Ok(Default::default());
    let home = tmp.path();
    let out = batches(home, (home, home), ("", (to - 86_400.0 * 2.0, to)), &again).unwrap();
    assert_eq!(out["weeks"][0]["faults"]["unread"], 1, "{}", out["weeks"]);
}
