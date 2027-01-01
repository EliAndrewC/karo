use serde_json::{json, Value};

use super::super::day::{begins, name};
use super::{limits, no_git, stamp, World, DAY, FILE};

// The flags that `text` lists.
fn flags(text: &str) -> Vec<Value> {
    let lines = text.lines().filter_map(|l| l.strip_prefix("FLAG "));
    lines.map(|l| serde_json::from_str(l).unwrap()).collect()
}

// One step that got slower on a known day, one with a slow tenth, one far above its estimate, one below it, and one with no estimate.
fn world(tag: &str) -> World {
    let mut w = World::new(tag);
    let own = |make: &str| json!({"make": make, "clone": "/shop/a"});
    for d in DAY - 9..DAY {
        w.runs(d, 50, if d >= DAY - 3 { 3.0 } else { 1.0 }, &own("rise"));
        w.runs(d, 90, 1.0, &own("tenth"));
        w.runs(d, 10, 30.0, &json!({"make": "tenth", "clone": "/shop/b"}));
        w.runs(
            d,
            9,
            4.0,
            &json!({"make": "slow", "loaves": ["a", "b"], "fallback": true}),
        );
        w.runs(d, 9, 0.05, &own("quick"));
    }
    // gone for longer than a flag is kept
    for d in [DAY - 12, DAY - 11] {
        w.runs(d, 9, 90.0, &own("gone"));
    }
    w.write();
    let row = |step: &str, size: &str, per: &str| json!({"step": step, "size": size, "per": per});
    let all = [
        row("rise:knead", "about 1 s", "run"),
        row("slow:knead", "under 0.1 s", "a loaf"),
        row("quick:knead", "about 1 s", ""),
        row("gone:knead", "about 1 s", "run"),
        row("tenth:knead", "about 1 s", "run"),
    ];
    w.put("tree/conf/guesses.json", &json!(all[..4]).to_string());
    w
}

#[expect(clippy::unnecessary_wraps, reason = "the signature its caller takes")]
fn git(words: &[&str]) -> Result<String, String> {
    Ok(if words[0] == "grep" {
        assert_eq!(words.last(), Some(&"todo"));
        "main:todo/B1.md:  step-times rise:kneading\nmain:todo/B2.md:by make step-times STEP=slow:knead.\nmain:todo/B3.md:a step-times rise:knead, and more".to_owned()
    } else {
        assert!(
            words.contains(&"--since=2026-02-27T00:00:00Z")
                && words.contains(&"--until=2026-02-28T00:00:00Z")
        );
        "a1 sweep the floor\na2 knead it twice".to_owned()
    })
}

// Asserts PROCESS_REVIEWED_DAILY.wide_gap_flagged.
// Would catch a slower step named without its day, a slow tenth without its runs, and a task that stands for a flag not told beside it.
#[test]
fn what_stands_out_is_told_with_its_loss_the_most_first() {
    let w = world("steps-forms");
    let reply = w.asked(&["TEXT=1"], &git);
    let all = flags(&reply.stdout);
    let of: Vec<_> = all
        .iter()
        .map(|f| {
            (
                f["step"].as_str().unwrap(),
                f["flag"].as_str().unwrap(),
                f["loss_s"].as_f64().unwrap(),
            )
        })
        .collect();
    // for one loaf of two the slow step took 2 s for the 0.1 of its size's top
    assert_eq!(
        of,
        [
            ("tenth:knead", "tail", 290.0),
            ("rise:knead", "slower", 100.0),
            ("slow:knead", "above", 34.2),
            ("quick:knead", "below", 0.0)
        ]
    );
    let (tail, rise, slow) = (&all[0], &all[1], &all[2]);
    assert_eq!(
        (
            &rise["since"],
            &rise["past"],
            &rise["figure"],
            &rise["task"]
        ),
        (&json!("2026-02-27"), &json!(1.0), &json!(3.0), &json!("B3"))
    );
    assert_eq!(
        rise["landed"],
        json!({"in_all": 2, "naming_it": ["a2 knead it twice"]})
    );
    assert_eq!(
        (&tail["slow"], &tail["slow_of"], &tail["by"]),
        (
            &json!(30),
            &json!(300),
            &json!("make step-times STEP=tenth:knead OF=tail")
        )
    );
    assert_eq!(
        tail["common"][0],
        "clone /shop/b: 10 of the 10 slow, 10 of all 100"
    );
    assert!(tail["slowest"][0]
        .as_str()
        .unwrap()
        .starts_with("30.0 s to 2026-02-27T"));
    assert_eq!(
        (
            &slow["should"],
            &slow["figure_for_one"],
            &slow["waited"],
            &slow["task"]
        ),
        (
            &json!("under 0.1 s, for a loaf"),
            &json!(2.0),
            &json!(false),
            &json!("B2")
        )
    );
    assert!(
        reply
            .stdout
            .contains("\nUNESTIMATED tenth:knead\nTOTAL 576\nFLIPPED 0\nLITTLE 0\nUNJUDGED 0\n"),
        "{}",
        reply.stdout
    );
}

// Asserts PROCESS_REVIEWED_DAILY.expected_time_blind.
// Would catch steps with no estimate listed by name, so that the review asks of the costly ones last.
#[test]
fn the_steps_with_no_estimate_come_with_the_most_time_first() {
    let mut w = World::unsampled("steps-none");
    for (make, secs) in [("a", 1.0), ("b", 3.0), ("c", 2.0)] {
        w.runs(DAY - 1, 1, secs, &json!({"make": make}));
    }
    w.write();
    w.put("tree/conf/guesses.json", "[]");
    let said = w.asked(&["TEXT=1"], &no_git).stdout;
    let of: Vec<_> = said
        .lines()
        .filter_map(|l| l.strip_prefix("UNESTIMATED "))
        .collect();
    assert_eq!(of, ["b:knead", "c:knead", "a:knead"]);
}

// Asserts PROCESS_REVIEWED_DAILY.expected_time_blind.
// Would catch a guard of little time that is never asked for, one asked for once an event, and one with an estimate asked for again.
#[test]
fn every_guard_with_no_estimate_is_asked_for_first_and_once() {
    let mut w = World::unsampled("steps-guards");
    w.runs(DAY - 1, 1, 500.0, &json!({"make": "a"}));
    w.write();
    w.put(
        "tree/conf/guesses.json",
        r#"[{"step": "hook:gate-hooks", "size": "under 0.1 s", "per": "a call"}]"#,
    );
    let at = std::time::UNIX_EPOCH + std::time::Duration::from_secs_f64(begins(DAY - 1));
    let all = [("bell-hooks", 0.001, 0.0), ("gate-hooks", 0.001, 0.0)];
    for event in ["PreToolUse", "PostToolUse"] {
        karo_os::guard_times::add(&w.at("hooks"), event, &all, at);
    }
    let said = w.asked(&["TEXT=1"], &no_git).stdout;
    let of: Vec<_> = said
        .lines()
        .filter_map(|l| l.strip_prefix("UNESTIMATED "))
        .collect();
    assert_eq!(of, ["hook:bell-hooks", "a:knead"]);
}

// Asserts PROCESS_REVIEWED_DAILY.wide_gap_flagged.
// Would catch a table that adds the time somebody waited to the time nobody did, and one that fails with git.
#[test]
fn the_table_tells_the_same_for_a_person() {
    let w = world("steps-table");
    let said = w.says(&["TEXT=", "STEP="]);
    assert!(said.starts_with("Steps that stand out, by the days to 2026-03-01: 4 flags."));
    assert!(said.contains("| rise:knead | slower | 2026-02-27 | 3.0 | about 1 s | 1.0 | 50 | 3.0 | 100.0 | true | - |"), "{said}");
    assert!(
        said.contains("- tenth:knead: 30 of 300 runs were slow; ")
            && said.contains("- rise:knead: landed on 2026-02-27: \"not known: git log of ")
    );
    assert!(
        said.contains("where somebody waited: 390 s, where nobody did: 34 s"),
        "{said}"
    );
    std::fs::remove_file(w.at("tree/conf/guesses.json")).unwrap();
    assert!(w
        .says(&[])
        .contains("Left out: conf/guesses.json is not there"));
}

// Asserts PROCESS_REVIEWED_DAILY.wide_gap_flagged.
// Would catch an answer that nothing is owed read by nobody.
#[test]
fn a_step_found_rightly_slower_is_let_be() {
    let w = world("steps-answer");
    let row = |day: i64| json!({"run": stamp(begins(day)), "nothing": ["rise:knead"]});
    w.put(
        "git/karo-lane/said.jsonl",
        &format!("{}\n{}\ncut\n", row(DAY), row(DAY - 5)),
    );
    assert!(!w.says(&["TEXT=1"]).contains("\"slower\""));
    let moved = w.says(&["DAYS=3"]);
    assert!(
        moved.contains("2026-02-28 raised slower rise:knead\n2026-03-02 ended slower rise:knead\n"),
        "{moved}"
    );
    assert!(moved.ends_with("FLIPPED 0\n") && !moved.contains("quick:knead"));
}

// Asserts PROCESS_REVIEWED_DAILY.wide_gap_flagged.
// Would catch the figure of a slow tail told by the median, which no mend of it moves, and a wrong name answered with nothing.
#[test]
fn one_step_s_figure_is_a_number_with_how_far_it_varies() {
    let mut w = World::new("steps-one");
    for (d, n) in [(DAY - 3, 1), (DAY - 2, 3), (DAY - 1, 2)] {
        w.runs(d, 20, 1.0, &json!({}));
        w.runs(d, n, 11.0, &json!({}));
    }
    w.runs(DAY - 1, 5, 1.0, &json!({"step": "rest"}));
    w.write();
    // one day has nothing to vary from
    assert!(w
        .says(&["STEP=dough:rest"])
        .ends_with("NUMBER 1 VARIES 0\n"));
    assert!(w
        .says(&["STEP=dough:knead"])
        .ends_with("NUMBER 1 VARIES 0\n"));
    assert!(w
        .says(&["STEP=dough:knead", "OF=tail"])
        .ends_with("NUMBER 20 VARIES 0\n"));
    let reply = w.asked(&["STEP=knead"], &no_git);
    assert_eq!(
        (reply.code, reply.stderr.as_str()),
        (1, "step-times: no step `knead`; near it: dough:knead\n")
    );
    for args in [
        ["BAKE=1"],
        ["TEXT"],
        ["DAYS=few"],
        ["AGAIN=soon"],
        ["OF=all"],
    ] {
        assert_eq!(w.asked(&args, &no_git).code, 2, "{args:?}");
    }
}

// Asserts PROCESS_REVIEWED_DAILY.wide_gap_flagged.
// Would catch a clone with no logs told as one where nothing is slow, and a file that cannot be written passed over.
#[test]
fn what_cannot_be_read_or_kept_is_said() {
    let w = World::new("steps-none");
    std::fs::remove_dir_all(w.at("git")).unwrap();
    assert!(w
        .says(&["TEXT=1"])
        .contains("LEFT no event logs stand there"));
    assert_eq!(name(DAY), "2026-03-02");
    std::fs::create_dir_all(w.at("git/karo-lane/step-times.new")).unwrap();
    assert!(w.asked(&[], &no_git).stderr.contains("step-times.jsonl: "));
    std::fs::remove_dir_all(w.at("git")).unwrap();
    w.put("git", "a file");
    assert!(w.asked(&[], &no_git).stderr.starts_with("step-times: "));
}

// Asserts PROCESS_REVIEWED_DAILY.run_after_a_days_tasks.
// Would catch a daily run with no flags while the tree's settings lack a field that develop's program needs, develop's settings read where the tree's
// own do, and a file that neither can give passed over.
#[test]
fn settings_ahead_of_the_program_give_way_to_develops() {
    let w = World::unsampled("steps-ahead");
    let develops = |words: &[&str]| match words {
        ["show", "develop:.settings/step-times.json"] => Ok(limits().to_string()),
        _ => no_git(words),
    };
    let instead = "the settings on develop were read instead";
    let own = w.asked(&["TEXT=1"], &develops);
    assert_eq!(own.code, 0);
    assert!(!own.stdout.contains(instead));
    let mut ahead = limits();
    ahead["tail"].as_object_mut().unwrap().remove("runs");
    w.put(&format!("tree/{FILE}"), &ahead.to_string());
    let said = w.asked(&["TEXT=1"], &develops);
    assert_eq!((said.code, said.stderr.as_str()), (0, ""));
    assert!(said.stdout.contains("missing field `runs`"));
    assert!(said.stdout.contains(instead));
    // all else as with the tree's own
    let rest = said.stdout.lines().filter(|l| !l.contains(instead));
    assert!(rest.eq(own.stdout.lines()));
    for git in [&no_git as &dyn Fn(&[&str]) -> _, &|_| Ok("{}".to_owned())] {
        let none = w.asked(&["TEXT=1"], git);
        assert_eq!(none.code, 1);
        assert!(none.stderr.contains("missing field `runs`"));
    }
}
