// The report's figures, of the made-up log [`SAMPLE`] whose answers are known, and its templates. The words of the tracked templates are asserted
// nowhere: they are free to change with no test run.

use super::*;

fn near(v: &Value, want: f64) -> bool {
    (v.as_f64().unwrap_or(f64::NAN) - want).abs() < 0.01
}

// Would catch a promotion put on the wrong side, a rank read off the wrong end, and parts that do not come to the whole.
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
    assert!(near(&clean["rows"][0]["p10"], 330.0) && near(&bad["rows"][0]["max"], 1806.0));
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
    assert_eq!(r["told"][0]["ranks"], json!(["p10", "p50", "p90", "max"]));
    // from two minutes before each snapshot: the changes of the first have none before it, and the third's is beside a run that ended
    assert!(near(&r["idle"]["secs"], 240.0), "{}", r["idle"]);
}

// Would catch a wait told as the builder's work, and the checks that the builder ran told twice.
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
    assert_eq!(builder["model"].as_array().map(Vec::len), Some(1));
    // another tree's suite of the same minutes is not this one's
    let again = p["parts"][8]["steps"]
        .as_array()
        .map(|s| s.iter().map(|s| s["name"].clone()).collect::<Vec<_>>());
    assert_eq!(again, Some(vec![json!("y.sh"), json!("x.sh")]));
}

// Would catch a stretch of silence passed over, one under the limit named, small steps listed one by one, and a span that
// holds the others told as a step beside them.
#[test]
fn a_check_names_its_steps_and_what_none_covers() {
    let r = &samples()[0];
    let rust = &r["told"][0]["parts"][2];
    assert_eq!(
        (&rust["steps"][0]["count"], &rust["steps"][0]["names"]),
        (&json!(2), &json!(["rust/a", "rust/b"]))
    );
    assert_eq!(rust["steps"][1]["units"][0]["crate"], "a");
    assert_eq!(rust["bare"].as_array().map(Vec::len), Some(0));
    // the cache's own span holds the test, and neither ran beside the other
    let beside: Vec<_> = rust["steps"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|s| (s["over"] == true, s["beside"].as_array().map(Vec::len)))
        .collect();
    assert_eq!(beside.iter().filter(|b| b.0).count(), 2);
    assert!(beside.iter().all(|b| b.1 == Some(0)), "{beside:?}");
    let waited = &r["told"][1]["parts"][2]["bare"];
    assert!(near(&waited[1]["secs"], 190.0), "{waited}");
    assert_eq!(
        (&waited[0]["after"], waited[1]["after"]["kind"].as_str()),
        (&Value::Null, Some("slot-wait"))
    );
}

// Would catch a check of `develop`, run in another tree at the same time, told as the promotion's own.
#[test]
fn a_step_of_the_check_of_develop_is_none_of_a_promotion() {
    let r = &samples()[0];
    let suites = r["told"][0]["parts"][3]["steps"]
        .as_array()
        .map(|s| s.iter().map(|s| s["name"].clone()).collect::<Vec<_>>());
    assert_eq!(suites, Some(vec![json!("x.sh"), json!("y.sh")]));
}

// Would catch a suite run again after it was red called needless, one of another promotion counted, and time told as lost that the longest
// step takes anyway.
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
        row: json!({}),
    };
    let (a, b) = (step("rust/a"), step("rust/b"));
    let out = told::listed(&[&a, &b], log);
    assert_eq!(
        (out[0]["slowest"].as_str(), out[1]["slowest"].as_str()),
        (Some("t::x 3 s"), Some(""))
    );
}

fn write(dir: &Path, page: &str, text: &str) {
    std::fs::create_dir_all(dir.join(template::DIR)).unwrap();
    std::fs::write(dir.join(template::DIR).join(template::PAGE), page).unwrap();
    std::fs::write(dir.join(template::DIR).join(template::TEXT), text).unwrap();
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
        fill(template::PAGE),
        Ok(("&lt;b&gt; 1 min 5 s 4".to_owned(), None))
    );
    assert_eq!(
        fill(template::TEXT).unwrap().0,
        "<b> 00:00:00 1970-01-01T00:00:00Z"
    );
    write(root, "{{ a ", "x");
    let (said, note) = fill(template::PAGE).unwrap();
    assert!(
        said.starts_with("&lt;b&gt;")
            && note.is_some_and(|n| n.contains("the last one that did is used"))
    );
    let none = template::filled(root, &tmp.path().join("other"), template::PAGE, &values);
    assert!(none.is_err_and(|e| e.contains("none that did is kept")));
}

// The command asked `words`, its second build known to have compiled one crate needlessly.
fn ask(words: &[&str], home: &Path) -> Reply {
    let build = ("s2".to_owned(), "2026-12-31T02:27:01Z".to_owned());
    let again =
        |_: &Path, _: (f64, f64)| Ok([(build.clone(), [(1, 40.0), (0, 0.0), (0, 0.0)])].into());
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
        red.code == 1 && red.stderr.contains(template::PAGE),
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
