// The report's figures, of the made-up log [`SAMPLE`] whose answers are known, and its templates. The words of the tracked templates are asserted
// nowhere: they are free to change with no test run.

use super::*;

fn near(v: &Value, want: f64) -> bool {
    (v.as_f64().unwrap_or(f64::NAN) - want).abs() < 0.01
}

// Would catch a promotion put on the wrong side, a rank read off the wrong end, parts that do not come to the whole, a check's bullets that do not come
// to it, and a column headed by another promotion.
// Asserts TASK_USAGE_LOGGED.ttt_line_clear_alone.
#[test]
fn the_two_kinds_stand_apart_and_their_parts_add_up() {
    let r = &samples()[0];
    assert_eq!(
        (r["count"].as_u64(), r["open"][0]["id"].as_str()),
        (Some(2), Some("check-3"))
    );
    let (clean, bad) = (&r["kinds"][0], &r["kinds"][1]);
    assert_eq!(
        (clean["count"].as_u64(), bad["count"].as_u64()),
        (Some(1), Some(1))
    );
    assert!(near(&clean["rows"][0]["told"][0], 330.0) && near(&bad["rows"][0]["told"][3], 1806.0));
    for k in [clean, bad] {
        let parts: f64 = k["rows"]
            .as_array()
            .into_iter()
            .flatten()
            .skip(1)
            .map(|v| v["sum"].as_f64().unwrap_or(0.0))
            .sum();
        assert!(near(&k["rows"][0]["sum"], parts), "{k}");
    }
    assert_eq!(r["told"].as_array().map(Vec::len), Some(2));
    let each = |v: &Value| v.as_array().cloned().unwrap_or_default();
    let mut checked = 0;
    for part in each(&r["told"]).iter().flat_map(|p| each(&p["parts"])) {
        if !each(&part["steps"]).is_empty() {
            assert!(near(&part["secs"], sum(&part["steps"])), "{part}");
            checked += 1;
        }
    }
    assert_eq!(checked, 7);
    let heads = &r["kinds"][1]["told"];
    assert_eq!(
        (&heads[0], each(heads).len()),
        (&json!({"rank": "p10", "id": "check-2"}), 4)
    );
    assert_eq!(r["told"][0]["ranks"], json!(["p10", "p50", "p90", "max"]));
    // from two minutes before each snapshot: the changes of the first have none before it, and the third's is beside a run that ended
    assert!(near(&r["idle"]["secs"], 240.0), "{}", r["idle"]);
}

// Would catch a wait told as the builder's work, and the checks that the builder ran told twice.
// Asserts TASK_USAGE_LOGGED.ttt_line_clear_alone.
#[test]
fn a_repair_is_told_from_the_red_check_to_develop() {
    let r = &samples()[0];
    let p = &r["told"][1];
    let kinds: Vec<_> = p["parts"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|q| {
            (
                q["kind"].as_str().unwrap_or(""),
                q["secs"].as_f64().unwrap_or(0.0).round(),
            )
        })
        .collect();
    let want = [
        ("setup", 10.0),
        ("check", 0.0),
        ("check", 240.0),
        ("check", 360.0),
        ("wait", 60.0),
        ("builder", 950.0),
        ("check", 0.0),
        ("check", 60.0),
        ("check", 120.0),
        ("move", 6.0),
    ];
    assert_eq!(kinds, want);
    assert!(near(&p["sum"], 1806.0) && p["model_told"] == true && p["turns"] == 2);
    let builder = &p["parts"][5];
    // the time before its first step, which began after the part did, and the two that it is made of; the second ran on into the checks
    assert_eq!(builder["steps"][0]["is"], "start");
    let cut: Vec<_> = [1, 3].map(|n| builder["steps"][n]["cut"] == true).into();
    assert_eq!(cut, [false, true]);
    assert!(near(&builder["steps"][3]["all"], 900.0));
    // another tree's suite of the same minutes is not this one's
    let again = p["parts"][8]["steps"]
        .as_array()
        .map(|s| s.iter().map(|s| s["name"].clone()).collect::<Vec<_>>());
    assert_eq!(
        again,
        Some(vec![json!(""), json!("y.sh"), json!("x.sh"), json!("")])
    );
}

fn sum(of: &Value) -> f64 {
    let each = of.as_array().into_iter().flatten();
    each.map(told::secs).sum()
}

fn at(kind: &str, name: &str, span: (f64, f64), code: i64) -> Step {
    Step {
        span,
        kind: kind.into(),
        name: name.into(),
        code,
        again: false,
        tree: String::new(),
        of: None,
        row: json!({}),
    }
}

// Each bullet's kind, its seconds to the tenth and how many steps it has.
fn shape(of: &Value) -> Vec<(String, f64, u64)> {
    let each = of.as_array().into_iter().flatten();
    let tenth = |s: f64| (s * 10.0).round() / 10.0;
    each.map(|b| {
        let count = b["count"].as_u64().unwrap_or(0);
        (read::text(&b["is"]), tenth(told::secs(b)), count)
    })
    .collect()
}

fn bullet(is: &str, secs: f64, count: u64) -> (String, f64, u64) {
    (is.to_owned(), secs, count)
}

// Would catch two steps of one moment side by side at one level, a step inside another's time told apart from it, short steps one by one, a gap laid
// into its neighbor, and a level that does not add up.
// Asserts TASK_USAGE_LOGGED.ttt_together_stands_together, TASK_USAGE_LOGGED.ttt_line_clear_alone.
#[expect(clippy::float_cmp, reason = "exact figures of a fixture")]
#[test]
fn steps_that_ran_together_stand_under_one_bullet_and_each_level_adds_up() {
    let steps = [
        // the shared cache's span holds the rest, and is none of them
        at("shared-build", "", (0.0, 100.0), 0),
        at("slot-tell", "a", (2.0, 2.2), 1),
        Step {
            row: json!({"compiled": 0}),
            ..at("build", "a", (2.4, 2.9), 0)
        },
        at("slot-tell", "b", (3.0, 3.2), 1),
        at("build", "a", (10.0, 20.0), 0),
        // a compile and a test of it overlap, and a second compile stands inside the test
        at("build", "b", (30.0, 45.0), 0),
        at("test", "a", (40.0, 60.0), 1),
        at("build", "c", (50.0, 55.0), 0),
        // one millisecond is no overlap
        at("suite", "x.sh", (59.999, 70.0), 0),
        at("suite", "y.sh", (69.0, 90.0), 0),
        at("suite", "z.sh", (89.0, 103.0), 0),
    ];
    let each: Vec<&Step> = steps.iter().collect();
    let laid = json!(laid::laid(&each, (0.0, 101.0), ""));
    let want = [
        bullet("gap", 2.0, 1),
        bullet("short", 0.9, 3),
        bullet("gap", 6.8, 1),
        bullet("step", 10.0, 1),
        bullet("gap", 10.0, 1),
        bullet("group", 30.0, 3),
        bullet("group", 41.0, 3),
        bullet("gap", 0.2, 1),
        bullet("gap", 0.1, 1),
    ];
    assert_eq!(shape(&laid), want);
    assert!((sum(&laid) - 101.0).abs() < 1e-6, "{laid}");
    // what the program did before the first step and between a compile and the look at the next is known, and no more is
    let what = [0, 2, 4, 7, 8].map(|n| laid[n]["what"] == "");
    assert_eq!(what, [false, true, true, true, false]);
    // of several kinds each stands by the clock of its own steps, and those by themselves under it in their order
    let mixed = &laid[5];
    assert_eq!(
        (&mixed["kinds"][0], &mixed["failed"]),
        (&json!({"kind": "build", "count": 2}), &json!(1))
    );
    let under = [bullet("kind", 20.0, 2), bullet("step", 20.0, 1)];
    assert_eq!(shape(&mixed["under"]), under);
    assert_eq!(sum(&mixed["under"][0]["under"]), 20.0);
    // of one kind each step stands under it, the longest first, the last one's seconds past the check's end left out
    let names = laid[6]["under"].as_array().map(|all| {
        let each = all.iter().map(|s| (read::text(&s["name"]), told::secs(s)));
        each.map(|(name, secs)| (name, secs.round())).collect()
    });
    let of = |name: &str, secs: f64| (name.to_owned(), secs);
    let want = vec![of("y.sh", 21.0), of("z.sh", 12.0), of("x.sh", 10.0)];
    assert_eq!(names, Some(want));
    // the short ones by their kind, with what they were about
    let short = &laid[1]["under"];
    assert_eq!(
        (&short[0]["names"], &short[1]["count"]),
        (&json!(["a", "b"]), &json!(1))
    );
    assert_eq!(
        (&laid[1]["idle"], &short[1]["idle"]),
        (&json!(1), &json!(1))
    );
    // short ones of one kind need no second level
    let alike = laid::laid(&[&steps[1], &steps[3]], (2.0, 3.2), "");
    assert_eq!(
        (&alike[0]["names"], &alike[0]["under"]),
        (&json!(["a", "b"]), &json!([]))
    );
    // two of one kind that overlapped, among others, are one group of it
    let twice = [
        at("test", "a", (0.0, 9.0), 0),
        at("build", "a", (1.0, 4.0), 0),
        at("build", "b", (2.0, 5.0), 0),
    ];
    let twice = json!(laid::laid(&twice.each_ref(), (0.0, 9.0), ""));
    let under = [bullet("step", 9.0, 1), bullet("group", 4.0, 2)];
    assert_eq!(shape(&twice[0]["under"]), under);
}

// Would catch a check with no step logged told as if nothing were amiss.
// Asserts TASK_USAGE_LOGGED.ttt_line_clear_alone.
#[test]
fn a_check_with_no_step_says_so_once_it_took_long() {
    assert!(laid::laid(&[], (0.0, 3.0), "").is_empty());
    let long = json!(laid::laid(&[], (0.0, 15.0), ""));
    assert_eq!(shape(&long), [bullet("gap", 15.0, 1)]);
}

// Would catch a column of several promotions, one that does not add up, and a part that a promotion had not told as one of no time.
// Asserts TASK_USAGE_LOGGED.ttt_line_clear_alone.
#[test]
fn each_column_is_one_promotion_and_adds_up() {
    let all = read::promotions(SAMPLE.0);
    let two = [&all[0], &all[1]];
    let rows = figures(&two, &two, &took);
    for (n, promotion) in two.iter().enumerate() {
        let column: Vec<f64> = rows.iter().filter_map(|r| r["told"][n].as_f64()).collect();
        assert!((column[0] - promotion.secs()).abs() < 1e-6);
        assert!((column[0] - column[1..].iter().sum::<f64>()).abs() < 1e-6);
    }
    let wait = rows.iter().find(|r| r["kind"] == "wait").unwrap();
    assert_eq!(
        (&wait["told"][0], &wait["count"]),
        (&Value::Null, &json!(1))
    );
}

// Would catch a check laid as late as the log's line of it, which after a red one waits for a look at `develop`.
// Asserts TASK_USAGE_LOGGED.ttt_line_clear_alone.
#[test]
fn a_check_stands_where_it_ran_and_not_where_its_line_was_written() {
    let line = |event: &str, at: &str, more: &str| {
        format!(
            "{{\"utc\":\"2026-12-31T01:{at}Z\",\"event\":\"{event}\",\"id\":\"check-9\"{more}}}\n"
        )
    };
    let ran = ",\"setup_minutes\":0.1,\"code\":2,\"checks\":[{\"target\":\"x\",\"minutes\":2}]";
    let log =
        line("snapshot", "00:00", "") + &line("run", "05:00", ran) + &line("moved", "05:10", "");
    let p = &read::promotions(&log)[0];
    let parts: Vec<_> = told::parts(p)
        .iter()
        .map(|q| (q.kind, q.secs().round()))
        .collect();
    let want = [
        ("setup", 6.0),
        ("check", 120.0),
        ("asked", 174.0),
        ("red", 10.0),
    ];
    assert_eq!(parts, want);
}

// Would catch checks that began at once laid one after another, which puts the steps of one under the other and tells of time nobody waited.
// Asserts TASK_USAGE_LOGGED.ttt_line_clear_alone.
#[test]
fn checks_that_ran_together_are_laid_as_one_as_long_as_the_longest() {
    let checks = json!([
        {"target": "quick", "minutes": 0.5, "code": 0},
        {"target": "rust-changed", "minutes": 1.0, "code": 0, "together": true},
        {"target": "hooks-changed", "minutes": 3.0, "code": 2, "together": true}]);
    let log = [
        json!({"utc": "2026-12-31T01:00:00Z", "event": "snapshot", "id": "check-9"}),
        json!({"utc": "2026-12-31T01:04:00Z", "event": "run", "id": "check-9", "setup_minutes": 0.5, "code": 2, "checks": checks}),
    ];
    let p = &read::promotions(&log.map(|l| l.to_string()).join("\n"))[0];
    let laid: Vec<_> = p.runs[0]
        .checks
        .iter()
        .map(|c| {
            (
                c.name.as_str(),
                c.span.0 - p.from,
                c.span.1 - p.from,
                c.code,
            )
        })
        .collect();
    let both = "hooks-changed and rust-changed";
    assert_eq!(laid, [("quick", 30.0, 60.0, 0), (both, 60.0, 240.0, 2)]);
}

// Would catch a check of `develop`, run in another tree at the same time, told as the promotion's own.
// Asserts TASK_USAGE_LOGGED.ttt_line_clear_alone.
#[test]
fn a_step_of_the_check_of_develop_is_none_of_a_promotion() {
    let r = &samples()[0];
    let suites = &r["told"][0]["parts"][3]["steps"][1]["under"];
    let names = [&suites[0]["name"], &suites[1]["name"], &suites[2]];
    assert_eq!(names, [&json!("y.sh"), &json!("x.sh"), &Value::Null]);
}

// Would catch a suite run again after it was red called needless, one of another promotion counted, and time told as lost that the longest
// step takes anyway.
// Asserts TASK_USAGE_LOGGED.ttt_shows_where_time_goes.
#[test]
fn what_ran_again_and_what_ran_by_itself_are_told() {
    let r = &samples()[0];
    // `x.sh` passed and ran again; `y.sh` was red before
    let again = &r["rerun"];
    assert_eq!(
        (
            &again["count"],
            &again["each"][0]["name"],
            again["each"].as_array().map(Vec::len)
        ),
        (&json!(1), &json!("x.sh"), Some(1))
    );
    assert!(near(&again["secs"], 30.0));
    let of = |id: &str| {
        r["alone"]["each"]
            .as_array()
            .into_iter()
            .flatten()
            .find(|a| a["id"] == id && a["check"] == "hooks-changed")
            .cloned()
    };
    // `y.sh` ran by itself for 150 of its 178 seconds, in a check of 180: 2 could be saved, so it is not told by name
    assert!(of("check-1").is_none(), "{}", r["alone"]);
    let run = |a: f64, b: f64| Step {
        span: (a, b),
        kind: "suite".into(),
        name: "s".into(),
        code: 0,
        again: false,
        tree: "/k/check".into(),
        of: None,
        row: json!({}),
    };
    let p = &read::promotions(SAMPLE.0)[0];
    let at = told::parts(p)
        .iter()
        .find(|q| q.name == "hooks-changed")
        .map_or(0.0, |q| q.span.0);
    let steps = [
        run(at, at + 100.0),
        run(at + 40.0, at + 60.0),
        run(at + 100.0, at + 170.0),
    ];
    let one = idle::lonely(&[p], &steps);
    let one = &one["each"][0];
    // alone 80 s and 70 s; the check cannot take less than its longest step, 100 s of 180
    let held = near(&one["secs"], 150.0) && near(&one["most"], 80.0) && near(&one["saved"], 80.0);
    assert!(held, "{one}");
}

// Would catch checks side by side priced by their sum, one compile told as two, and a step called long beside too few of its
// kind, or beside compiles that had nothing to do.
// Asserts TASK_USAGE_LOGGED.ttt_shows_where_time_goes.
#[test]
fn what_stands_out_is_counted() {
    let r = &samples()[0];
    assert!(near(&r["together"]["saved"], 420.0), "{}", r["together"]);
    let again: Vec<_> = r["twice"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|t| (t["count"].as_f64(), t["secs"].as_f64()))
        .collect();
    assert_eq!(
        again,
        [
            (Some(1.0), Some(40.0)),
            (Some(0.0), Some(0.0)),
            (Some(2.0), Some(9.0))
        ]
    );
    assert_eq!(r["nothing"]["count"], 1);
    let suite = |name: &str, secs: f64| Step {
        span: (0.0, secs),
        kind: "suite".into(),
        name: name.into(),
        code: 0,
        again: false,
        tree: String::new(),
        of: None,
        row: json!({}),
    };
    let mut idle = suite("a", 0.1);
    (idle.kind, idle.row) = ("build".into(), json!({"compiled": 0}));
    let built = Step {
        span: (0.0, 60.0),
        row: json!({"compiled": 1}),
        ..idle.clone()
    };
    let all = [
        suite("a", 10.0),
        suite("a", 12.0),
        suite("a", 90.0),
        suite("b", 1.0),
        suite("b", 90.0),
        idle.clone(),
        idle,
        built,
    ];
    let all: Vec<&Step> = all.iter().collect();
    let out = long(&all);
    assert_eq!(
        (
            out.len(),
            out[0]["middle"].as_f64(),
            out[0]["each"].as_array().map(Vec::len)
        ),
        (1, Some(12.0), Some(1))
    );
}

// Would catch a slowest test read off another crate's line of the attempt's log.
// Asserts TASK_USAGE_LOGGED.ttt_line_clear_alone.
#[test]
fn a_test_step_has_the_slowest_tests_that_its_own_log_names() {
    let log = "rust-checks: test on rust/b: test result: ok\nrust-checks: test on rust/a: test result: ok\nrust-checks: SLOW: past\nrust-checks: SLOW: its slowest tests: t::x 3 s\n";
    let step = |name: &str| Step {
        span: (0.0, 5.0),
        kind: "test".into(),
        name: name.into(),
        code: 0,
        again: false,
        tree: String::new(),
        of: None,
        row: json!({}),
    };
    let (a, b) = (step("rust/a"), step("rust/b"));
    let out = laid::laid(&[&a, &b], (0.0, 5.0), log);
    let slowest = |n: usize| &out[0]["under"][n]["detail"]["slowest"];
    assert_eq!([slowest(0), slowest(1)], [&json!("t::x 3 s"), &json!("")]);
    // its own line goes before the log
    let mut own = step("rust/a");
    own.row = json!({"slowest": [{"name": "t::y", "secs": 2.0}, {"name": "t::z", "secs": 0.5}]});
    let out = laid::laid(&[&own], (0.0, 5.0), log);
    assert_eq!(out[0]["detail"]["slowest"], "t::y 2.000 s, t::z 0.500 s");
}

fn write(dir: &Path, page: &str, text: &str) {
    std::fs::create_dir_all(dir.join(template::DIR)).unwrap();
    std::fs::write(dir.join(template::DIR).join(FORM.page), page).unwrap();
    std::fs::write(dir.join(template::DIR).join(FORM.text), text).unwrap();
}

// Would catch a page lost to a fault in its template, a fault that nobody is told of, and a name escaped in the text or not in the page.
// Asserts REPORT_TO_GM_READS_ALONE.reworded_without_build.
#[test]
fn a_template_that_does_not_read_gives_way_to_the_last_that_did() {
    let tmp = karo_os::tempdir::TempDir::new("promotion-template");
    let (root, kept) = (tmp.path(), tmp.path().join("lane"));
    let values = json!({"a": "<b>", "s": 65.0});
    write(
        root,
        "{{ a }} {{ s|clock }} {{ s|band }}",
        "{{ a }} {{ 0.0|utc }} {{ 0.0|date }}",
    );
    let fill = |name| template::filled(root, &kept, name, &values);
    assert_eq!(
        fill(FORM.page),
        Ok(("&lt;b&gt; 1 min 5 s 4".to_owned(), None))
    );
    assert_eq!(
        fill(FORM.text).unwrap().0,
        "<b> 00:00:00 1970-01-01T00:00:00Z"
    );
    // a sum of nothing is -0
    let none = std::iter::empty::<f64>().sum::<f64>();
    write(root, "x", "{{ s|clock }}");
    let zero = template::filled(root, &kept, FORM.text, &json!({"s": none}));
    assert_eq!(zero.unwrap().0, "0.0 s");
    write(root, "{{ a ", "x");
    let (said, note) = fill(FORM.page).unwrap();
    assert!(
        said.starts_with("&lt;b&gt;")
            && note.is_some_and(|n| n.contains("the last one that did is used"))
    );
    let none = template::filled(root, &tmp.path().join("other"), FORM.page, &values);
    assert!(none.is_err_and(|e| e.contains("none that did is kept")));
}

// The command asked `words`, its second build known to have compiled one crate needlessly.
fn ask(words: &[&str], home: &Path) -> Reply {
    let build = ("s2".to_owned(), "2026-12-31T02:27:01Z".to_owned());
    let again = |_: &Path, _: Option<&Path>, _: (f64, f64)| {
        Ok([(build.clone(), [(1, 40.0), (0, 0.0), (0, 0.0)])].into())
    };
    let words: Vec<String> = words.iter().map(|w| (*w).to_owned()).collect();
    cli(&words, 1_798_761_600, home, &again)
}

// Would catch a misspelt name let by, and a sound pair refused.
#[test]
fn the_check_refuses_a_name_that_there_is_not() {
    let tmp = karo_os::tempdir::TempDir::new("promotion-check");
    let root = tmp.path().display().to_string();
    write(tmp.path(), "{{ count }}", "{{ sum|clock }}");
    assert_eq!(ask(&["--root", &root, "--check"], tmp.path()).code, 0);
    write(tmp.path(), "{{ cuont }}", "{{ sum|clock }}");
    let red = ask(&["--root", &root, "--check"], tmp.path());
    assert!(
        red.code == 1 && red.stderr.contains(FORM.page),
        "{}",
        red.stderr
    );
    assert_eq!(ask(&["--nothing"], tmp.path()).code, 2);
}

// Would catch a page not written, its short text not found by the name printed, more than the first lines printed, and a
// compile not laid beside what is known of it.
// Asserts REPORT_TO_GM_READS_ALONE.text_form_for_models.
#[test]
fn the_command_writes_a_page_and_gives_its_text_by_name() {
    let tmp = karo_os::tempdir::TempDir::new("promotion-run");
    let (root, lane) = (
        tmp.path().display().to_string(),
        tmp.path().join(".git/karo-lane"),
    );
    let git = |words: &[&str]| {
        std::process::Command::new("git")
            .arg("-C")
            .arg(&root)
            .args(words)
            .status()
            .unwrap()
    };
    assert!(git(&["init", "-q"]).success());
    write(
        tmp.path(),
        "page {{ count }}",
        "{% if count %}\nfirst {{ count }}\n\n  {% endif %}\nthe rest {{ twice[0].secs|clock }}",
    );
    let window = [
        "--root",
        &root,
        "--since",
        "2026-12-31T00:00:00Z",
        "--until",
        "2026-12-31T23:00:00Z",
    ];
    assert!(ask(&window, tmp.path()).stderr.contains("the lane's log"));
    std::fs::create_dir_all(&lane).unwrap();
    std::fs::write(lane.join("lane.jsonl"), SAMPLE.0).unwrap();
    std::fs::create_dir_all(tmp.path().join(".git/karo-events")).unwrap();
    std::fs::write(tmp.path().join(".git/karo-events/x.jsonl"), SAMPLE.1).unwrap();
    let done = ask(&window, tmp.path());
    let held = done.stdout.starts_with("first 2\n") && !done.stdout.contains("the rest");
    assert!(held, "{} {}", done.stdout, done.stderr);
    let name = &page::both_forms(&done.stdout, "promotion-report");
    assert_eq!(
        ask(&["--root", &root, "--text", name], tmp.path()).stdout,
        "first 2\n\nthe rest 40.0 s"
    );
    // begun before the stretch: its compile, logged before it too, is told with it
    let late = [&window[..3], &["2026-12-31T02:28:30Z"], &window[4..]].concat();
    let late = ask(&late, tmp.path()).stdout;
    assert!(late.starts_with("first 1\n"), "{late}");
    let name = &page::both_forms(&late, "promotion-report");
    assert_eq!(
        ask(&["--root", &root, "--text", name], tmp.path()).stdout,
        "first 1\n\nthe rest 40.0 s"
    );
    assert_eq!(
        ask(&["--root", &root, "--text", "gone"], tmp.path()).code,
        1
    );
    let turned = [
        "--root",
        &root,
        "--since",
        "2026-12-31T00:00:00Z",
        "--until",
        "2026-12-30T00:00:00Z",
    ];
    assert!(ask(&turned, tmp.path())
        .stderr
        .contains("is not before its end"));
}

// Would catch a promotion timed under a low power cap with nothing that says so, and the samples of another stretch told.
// Asserts DECISION_REMEASURED_AT_TRIGGER.time_judged_with_load.
#[test]
fn the_processor_is_told_over_the_whole_stretch() {
    let tmp = karo_os::tempdir::TempDir::new("promotion-processor");
    let root = tmp.path().display().to_string();
    let git = ["-C", &root, "init", "-q"];
    assert!(std::process::Command::new("git")
        .args(git)
        .status()
        .unwrap()
        .success());
    let text = "{% if processor %}{{ processor.speed }} {{ processor.low }} of {{ processor.hours }}{% for h in processor.each %} {{ h.cap }}{% endfor %}{% else %}none{% endif %}\n\nrest";
    write(tmp.path(), "page", text);
    let lane = tmp.path().join(".git/karo-lane");
    std::fs::create_dir_all(&lane).unwrap();
    std::fs::write(lane.join("lane.jsonl"), SAMPLE.0).unwrap();
    let words = |until| {
        let since = "2026-12-31T00:00:00Z";
        ["--root", &root, "--since", since, "--until", until]
    };
    let said = |until| ask(&words(until), tmp.path()).stdout;
    assert!(said("2026-12-31T23:00:00Z").starts_with("none\n"));
    let samples = tmp.path().join(".git/karo-events/samples");
    std::fs::create_dir_all(&samples).unwrap();
    let line = |n: u32| {
        let (ghz, cap) = [(1.4, 25.0), (0.6, 17.5)][(n / 60) as usize];
        format!("{{\"utc\":\"2026-12-31T{:02}:{:02}:00Z\",\"cpu_ghz\":{ghz},\"cpu_temp_c\":81.0,\"cpu_limit_w\":{cap}}}\n", 1 + n / 60, n % 60)
    };
    let lines: String = (0..120).map(line).collect();
    std::fs::write(samples.join("mem-samples.jsonl"), lines).unwrap();
    assert!(said("2026-12-31T23:00:00Z").starts_with("1.00 GHz 1.0 of 2.0 25.0 W 17.5 W\n"));
    assert!(said("2026-12-31T02:00:00Z").starts_with("1.40 GHz 0.0 of 1.0\n"));
}

// Would catch a promotion that spans the line between two stretches told by neither or by both, one over as the first ends told twice, one never over
// told by each later stretch, and the wait before a promotion lost where the line falls in it.
// Asserts PROCESS_REVIEWED_DAILY.checklist_read_cheaply.
#[test]
fn of_two_stretches_one_has_each_promotion_in_its_figures() {
    let ids = |v: &Value, of: &str| -> Vec<String> {
        let each = v[of].as_array().unwrap().iter();
        each.map(|p| read::text(&p["id"])).collect()
    };
    let none = |_: &[String], _: f64| Vec::new();
    let first = |p: &Promotion| Some(p.from - 120.0);
    let of = |lo: f64, hi: f64| report((SAMPLE.0, &[]), (DAY + lo, DAY + hi), &first, &none);
    let (start, end) = (7200.0, 9006.0); // check-2
    let whole = of(0.0, 86_400.0);
    // the line within check-2, at its end, at its beginning, and in the wait before it
    for (line, before) in [(8000.0, 1), (end, 2), (start, 1), (start - 60.0, 1)] {
        let (one, two) = (of(0.0, line), of(line, 86_400.0));
        let counts = (one["count"].as_u64(), two["count"].as_u64());
        assert_eq!(counts, (Some(before), Some(2 - before)), "{line}");
        for what in ["secs", "count"] {
            let sum = told_of(&one, what) + told_of(&two, what);
            assert!(near(&whole["idle"][what], sum), "{line} {what}");
        }
    }
    assert_eq!(ids(&of(0.0, 8000.0), "open"), ["check-2"]);
    assert_eq!(ids(&of(8000.0, 10_000.0), "told"), ["check-2"]);
    // a stretch wholly within it names it, and one never over is named where it began alone
    assert_eq!(ids(&of(8000.0, 8100.0), "open"), ["check-2"]);
    assert_eq!(ids(&of(20_000.0, 30_000.0), "open"), [""; 0]);
}

fn told_of(v: &Value, what: &str) -> f64 {
    v["idle"][what].as_f64().unwrap()
}

// Would catch a red with no repair told as a builder's work, and a repair whose run is not back yet left out.
#[test]
fn a_red_that_no_builder_mended_is_told_as_such() {
    let own = |event: &str, at: &str, more: &str| {
        format!(
            "{{\"utc\":\"2026-12-31T0{at}Z\",\"event\":\"{event}\",\"id\":\"check-9\"{more}}}\n"
        )
    };
    let log = own("snapshot", "1:00:00", "")
        + &own(
            "run",
            "1:02:00",
            ",\"code\":2,\"checks\":[{\"target\":\"x\",\"minutes\":2}]",
        );
    let green = own(
        "run",
        "1:05:00",
        ",\"code\":0,\"checks\":[{\"target\":\"x\",\"minutes\":1}]",
    ) + &own("moved", "1:05:03", "");
    let kinds = |log: &str| {
        read::promotions(log)
            .iter()
            .flat_map(|p| told::parts(p).iter().map(|q| q.kind).collect::<Vec<_>>())
            .collect::<Vec<_>>()
    };
    assert_eq!(
        kinds(&(log.clone() + &green)),
        ["check", "red", "check", "move"]
    );
    let sent = own(
        "move",
        "1:03:00",
        ",\"move\":\"dispatch\",\"repair\":\"r1\"",
    ) + &own("moved", "1:05:03", "");
    assert_eq!(kinds(&(log + &sent)), ["check", "wait", "builder"]);
}

// Would catch what a build compiled again laid on both lines of a stopped coverage group, which begin at one time, and so counted twice.
// Asserts TASK_USAGE_LOGGED.ttt_nothing_reads_wrong.
#[test]
fn what_a_build_compiled_again_is_laid_on_one_step_alone() {
    let line = || Step {
        span: (0.0, 1.0),
        kind: "build".into(),
        name: String::new(),
        code: 0,
        again: false,
        tree: String::new(),
        of: None,
        row: json!({"sid": "s1", "t0": "2026-12-31T21:07:54Z"}),
    };
    let mut steps = [line(), line()];
    let kinds = [(1, 4.0), (0, 0.0), (0, 0.0)];
    let key = ("s1".to_owned(), "2026-12-31T21:07:54Z".to_owned());
    let found = |_: &Path, _: Option<&Path>, _: (f64, f64)| Ok([(key.clone(), kinds)].into());
    lay_again(&mut steps, (Path::new("/x"), None), (0.0, 1.0), &found).unwrap();
    let told = steps.each_ref().map(|s| s.row["again"][0][0].as_u64());
    assert_eq!(told, [Some(1), None]);
}

// Would catch a line of no time, of no promotion or of another event making or moving a promotion, and a step of another log read as one.
// Asserts TASK_USAGE_LOGGED.ttt_line_clear_alone.
#[test]
fn a_line_that_says_nothing_of_a_promotion_is_passed_over() {
    let log = [
        r#"{"event":"snapshot","id":"check-1","utc":"never"}"#,
        r#"{"event":"run","id":"check-2","utc":"2026-01-01T00:00:00Z"}"#,
        r#"{"event":"snapshot","id":"check-3","utc":"2026-01-01T00:00:00Z","changes":[]}"#,
        r#"{"event":"noise","id":"check-3","utc":"2026-01-01T00:01:00Z"}"#,
    ]
    .join("\n");
    let all = read::promotions(&log);
    assert_eq!((all.len(), all[0].to), (1, None));
    assert!(read::step(r#"{"ev":"x"}"#).is_none());
    assert!(read::step(r#"{"ev":"Phase","make":"x","step":"check-tier"}"#).is_none());
    assert!(committed(Path::new("/no/tree"), &all).is_empty());
}

// Would catch a run taken for a promotion's builder's once the builder was already at work, as a wait.
// Asserts TASK_USAGE_LOGGED.ttt_line_clear_alone.
#[test]
fn a_second_builder_sent_follows_the_first_as_the_builder_s_time() {
    let sent = |at| read::Sent {
        at,
        repair: "r".to_owned(),
        tree: "t".to_owned(),
    };
    let p = Promotion {
        sent: vec![sent(10.0), sent(20.0)],
        to: Some(30.0),
        runs: vec![read::Run {
            span: (25.0, 28.0),
            ..Default::default()
        }],
        ..Default::default()
    };
    let parts = told::parts(&p);
    assert!(parts.iter().any(|p| p.kind == "builder"), "{}", parts.len());
}

// Would catch the names that ran long, or ran again, told in any order but the longest first.
// Asserts TASK_USAGE_LOGGED.ttt_line_clear_alone.
#[test]
fn what_ran_long_and_what_ran_again_stand_longest_first() {
    let mut steps = Vec::new();
    for (name, far) in [("a", 1.0), ("b", 2.0)] {
        for _ in 0..LONG.2 {
            steps.push(at("suite", name, (1.0, 1.5), 0));
        }
        steps.push(at("suite", name, (1.0, 1.0 + far * 100.0 * LONG.1), 0));
    }
    let all: Vec<&Step> = steps.iter().collect();
    let told: Vec<Value> = long(&all).iter().map(|v| v["name"].clone()).collect();
    assert_eq!(told, ["b", "a"]);
    let p = Promotion {
        to: Some(1_000_000.0),
        ..Default::default()
    };
    let p = Promotion {
        id: "check-1".to_owned(),
        runs: vec![read::Run {
            span: (0.0, 1_000_000.0),
            checks: vec![read::Check {
                name: String::new(),
                span: (0.0, 1_000_000.0),
                code: 0,
            }],
            ..Default::default()
        }],
        ..p
    };
    for s in &mut steps {
        s.of = Some("check-1".to_owned());
    }
    let again = idle::rerun(&[&p], &steps);
    assert_eq!(again["each"][0]["name"], "b", "{again}");
}

// Would catch a step before the builder's stretch given a bullet, or one begun before it told as if all of it were in.
// Asserts TASK_USAGE_LOGGED.ttt_line_clear_alone.
#[test]
fn a_repair_s_steps_are_cut_to_the_builder_s_stretch() {
    let r = Repaired {
        steps: vec![
            json!({"name": "before", "from": 0.0, "secs": 1.0}),
            json!({"name": "across", "from": 5.0, "secs": 20.0, "turns": 3}),
        ],
        ..Default::default()
    };
    let told = laid::mended(&r, (10.0, 30.0));
    assert_eq!(told[0]["name"], "across", "{told:?}");
}

// Would catch the first commit of a promotion's changes read as none where git tells its time.
// Asserts TASK_USAGE_LOGGED.ttt_line_clear_alone.
#[test]
fn a_promotion_s_changes_are_dated_by_their_commits() {
    let d = karo_os::tempdir::TempDir::new("ttt-committed");
    let git = |args: &[&str]| {
        karo_gate_core::ci::fixtures::git_at(d.path(), "2026-01-01T00:00:00Z", args)
    };
    git(&["init", "-q"]);
    git(&["commit", "-qm", "one", "--allow-empty"]);
    let p = Promotion {
        id: "check-1".to_owned(),
        changes: vec![git(&["rev-parse", "HEAD"]).trim().to_owned()],
        ..Default::default()
    };
    assert!(committed(d.path(), &[p])["check-1"] > 0.0);
}

// Would catch a promotion with a problem told otherwise to who asks what waited through one than in this report, and the last one, still under way,
// told as over.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn those_with_a_problem_are_told_with_their_stretch() {
    let bad: Vec<Promotion> = read::promotions(SAMPLE.0)
        .into_iter()
        .filter(Promotion::problem)
        .collect();
    let told = with_a_problem(SAMPLE.0);
    assert!(!bad.is_empty() && told.len() == bad.len());
    assert!(bad
        .iter()
        .zip(&told)
        .all(|(p, t)| p.from == t.0 && p.to.is_none_or(|to| to == t.1)));
    let line = |event: &str, id: u8, more: &str| {
        format!("{{\"utc\":\"2026-12-31T01:0{id}:00Z\",\"event\":\"{event}\",\"id\":\"check-{id}\"{more}}}\n")
    };
    let red = ",\"code\":2";
    let log = [1, 2]
        .map(|n| line("snapshot", n, "") + &line("run", n, red))
        .concat();
    let two = with_a_problem(&log);
    assert_eq!(two[0].1, two[1].0);
    assert!(two[1].1.is_infinite());
}
