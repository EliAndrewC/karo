// What the edits of each crate cost (`costly.rs`), and the task that says to weigh a split.

use karo_lane_facts::watch_filing::waiting;
use serde_json::json;

use super::{time, unit, World, T0};
use crate::pace::costly::{summed, Cost, FILE};
use crate::pace::crates::Crates;
use crate::pace::lines::read_compiles;

fn set(w: &World, weighed: &str) {
    let text = format!("{{\"share\": 10, \"days\": 7, \"again-days\": 30, \"again-grown\": 2, \"weighed\": [{weighed}]}}");
    w.file(FILE, &text);
    w.commit("the settings");
}

// One build in which an edit of `text` had `low` and, through it, `top` compiled, an edit of `guard` its own tests, and `serde` nothing of ours.
fn built(w: &World) {
    let mut served = unit("karo_low", "l", "opt 0", 500.0, "dep karo_text");
    served["served"] = json!(true);
    let mut tests = unit("karo_guard", "g", "opt 0", 30.0, "file /x/guard/src/a.rs");
    tests["kind"] = json!("test-lib");
    let units = json!([
        unit("karo_text", "t", "opt 0", 10.0, "file /x/text/src/lib.rs"),
        unit("karo_low", "l", "opt 0", 60.0, "dep karo_text"),
        unit("karo_top", "p", "opt 0", 600.0, "dep karo_low"),
        tests,
        unit("serde", "s", "opt 0", 100.0, "file /x/serde"),
        unit("karo_top", "p", "opt 2", 200.0, "dep karo_gone"),
        served,
    ]);
    w.line(("S9", "b1"), "build", 1, &json!({ "units": units }));
}

// Catches a crate two steps up charged to the one between, a served crate counted, seconds that trace to no edit put on some crate, and a crate that is not ours counted.
// Asserts CRATE_SPLIT_BY_ITS_USERS.costly_crate_named.
#[test]
fn a_compile_is_charged_to_the_crate_whose_edit_it_goes_back_to() {
    let w = World::new("pace-costly-sum");
    built(&w);
    // two libraries that name each other as the reason end the trail
    let round = json!([
        unit("karo_low", "l", "opt 0", 7.0, "dep karo_top"),
        unit("karo_top", "p", "opt 0", 7.0, "dep karo_low")
    ]);
    w.line(("S9", "b1"), "build", 3, &json!({ "units": round }));
    let tree = Crates::at(&w.place.common, "develop").unwrap();
    let now = time(T0);
    let (by, all, untraced) = summed(
        &read_compiles(&w.place.common, (now - 86_400.0, now)),
        &tree,
    );
    let cost = |builds, own, above| Cost { builds, own, above };
    let names: Vec<&str> = by.keys().map(String::as_str).collect();
    assert_eq!(names, ["karo_guard", "karo_text"]);
    assert_eq!(by["karo_text"], cost(1, 10.0, 660.0));
    assert_eq!(by["karo_guard"], cost(1, 30.0, 0.0));
    assert!((all - 914.0).abs() < 0.01 && (untraced - 214.0).abs() < 0.01);
}

// Catches a costly crate filed twice, one filed by a look that is only printed, one under the share named, and a weighing that holds for ever or is not heeded.
// Asserts CRATE_SPLIT_BY_ITS_USERS.costly_crate_named.
#[test]
fn a_crate_past_the_share_is_filed_once_until_someone_has_weighed_it() {
    let w = World::new("pace-costly-file");
    built(&w);
    let now = time(T0);
    let said = |file| crate::pace::costly::report(&w.place, now, file).unwrap();
    set(&w, "");
    let text = said(false);
    let line = "karo_text: 74.44% of our compile minutes, 0 of its own and 11 of the crates above; 1 builds compiled an edit of it, 660 s above it each; 3 crates stand on it - TIME TO WEIGH A SPLIT\nNUMBER 1\n";
    assert!(text.ends_with(line), "{text}");
    assert!(text.contains("1 of 2 crates edited cost 10% or more"));
    assert!(waiting(&w.place.common).is_empty());
    said(true);
    assert!(said(true).contains("its task waits to be filed"));
    let filed = waiting(&w.place.common);
    assert_eq!(filed.len(), 1);
    assert!(filed[0].title.contains("weigh a split of karo_text"));
    // the task as promotion's runner files it
    filed[0].done(&w.place.common);
    w.file(
        "specs/open/standalone-tasks/S7.md",
        &filed[0].text().replace("{T}", "S7"),
    );
    w.commit("S7 filed");
    assert!(said(true).contains("S7 weighs it"));
    assert!(waiting(&w.place.common).is_empty());
    let row = |on: &str, share: f64| {
        format!(
            "{{\"crate\": \"karo_text\", \"task\": \"S8\", \"on\": \"{on}\", \"share\": {share}}}"
        )
    };
    set(&w, &row("2026-12-20", 40.0));
    let text = said(true);
    assert!(text.ends_with("weighed by S8\nNUMBER 0\n"), "{text}");
    // too long ago, and grown past twice
    for (on, share) in [("2026-11-20", 40.0), ("2026-12-20", 30.0)] {
        set(&w, &row(on, share));
        assert!(said(true).ends_with("NUMBER 1\n"), "{on}");
    }
}

// Catches the command read by other words than the recipe's, and a settings file that lacks a number taken for a bar of none.
// Asserts CRATE_SPLIT_BY_ITS_USERS.costly_crate_named.
#[test]
fn the_command_prints_the_report_and_says_what_its_settings_lack() {
    let w = World::new("pace-costly-cli");
    built(&w);
    set(&w, "");
    let (said, code) = w.cli(&["crate-costs", "1"]);
    assert_eq!((code, said.contains("0 minutes of our crates")), (0, true));
    w.file(FILE, "{}");
    let (said, code) = w.cli(&["crate-costs", ""]);
    assert!(said.contains("no number share"), "{said}");
    assert_eq!(code, 1);
    w.file(FILE, "no");
    assert_eq!(w.cli(&["crate-costs", ""]).1, 1);
}
