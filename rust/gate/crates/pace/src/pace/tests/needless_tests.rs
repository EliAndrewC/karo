// The minutes a task compiled for nothing: what is in the number, what is told apart, and crates renamed since.

use super::super::crates::Crates;
use super::super::needless;
use super::super::own_tool::{whose, Whose};
use super::*;

const SINCE: &str = "2026-12-26T07:00:00Z";

fn said(w: &World) -> String {
    needless::cli(&w.place.common, (SINCE, T0), time("2026-12-28T00:00:00Z")).unwrap()
}

fn holds(text: &str, all: &[&str]) {
    for has in all {
        assert!(text.contains(has), "{has}\n{text}");
    }
}

// `text` as S9 compiled it in the minute 0, so that whoever compiles it from there on had no need to.
fn known(w: &World) {
    let old = unit("karo_text", "a", "opt 0", 60.0, "none");
    w.line(("S9", "b1"), "build", 0, &json!({"units": [old]}));
}

// An outside library, whose line holds cargo's hash and no text.
fn outside(name: &str, hash: &str, secs: f64) -> Value {
    json!({"crate": name, "kind": format!("lib-{name}"), "profile": "opt 2", "unit": hash, "secs": secs})
}

// Catches an outside library compiled again for nothing left out of the number; and in it: one never compiled before, one at a new version, and a
// crate of ours that no manifest names, whose text may be new though cargo's hash is the old one.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn an_outside_library_compiled_again_counts_and_a_first_time_or_new_version_does_not() {
    let w = World::new("pace-needless-outside");
    let lost = |text: &str| {
        let mut ours = unit("old_name", text, "opt 2", 60.0, "none");
        ours["unit"] = json!("h9");
        ours
    };
    let first = [
        outside("serde", "h1", 30.0),
        outside("quote", "h2", 30.0),
        lost("a"),
    ];
    w.line(("S9", "b1"), "build", 0, &json!({"units": first}));
    done(&w, "S1", "docs/one.md");
    let units = [
        outside("serde", "h1", 30.0),
        outside("quote", "h3", 12.0),
        outside("syn", "h4", 12.0),
        lost("a"),
    ];
    w.line(("S1", "b2"), "build", 10, &json!({"units": units}));
    let out = said(&w);
    holds(
        &out,
        &[
            "0.5 min: standalone S1: libraries 0.0 s, 0.0 of them compiled before just so; outside libraries 30.0 s; 0 tools built, 0.0 min",
            "The outside libraries' seconds, by crate (1):\n- serde: 30 s in 1 tasks",
            "- 3 crates compiled, 1.4 min of no manifest of ours, or outside libraries compiled for the first time: old_name, quote, syn",
            "libraries 0.50 min, 0.50 of them outside ones, tools 0.00 min",
        ],
    );
    assert!(out.ends_with("\nNUMBER 0.50 WORK 1\n"), "{out}");
}

fn done(w: &World, id: &str, file: &str) {
    w.file(file, &format!("// {id}\n"));
    w.commit(&format!("{id}: its work"));
    w.finished("standalone", id, "2026-12-26T07:50:00Z", 20);
}

// Catches a needless crate or tool left out of the number, and in it: a crate the task changed or that stands on one, one that the cache served, a
// tool built for a reason, a tool of the task's own, and a task that compiled nothing.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn the_number_is_what_was_compiled_for_nothing_over_the_tasks_that_compiled() {
    let w = World::new("pace-needless");
    known(&w);
    done(&w, "S1", "rust/gate/low/src/lib.rs");
    done(&w, "S2", "docs/one.md");
    done(&w, "S3", "rust/guard/src/lib.rs");
    let mut served = unit("karo_text", "a", "opt 0", 500.0, "none");
    served["served"] = json!(true);
    let units = json!([
        unit("karo_text", "a", "opt 0", 120.0, "DeclaredFeaturesChanged"),
        unit("karo_low", "1", "opt 0", 10.0, "file"),
        unit("karo_top", "t", "opt 0", 10.0, "dep karo_low"),
        unit("serde", "s", "opt 0", 30.0, "none"),
        served,
    ]);
    w.line(("S1", "b2"), "build", 10, &json!({"units": units}));
    let tool = |at: u32, name: &str, fields: Value| {
        let mut more = fields;
        more["name"] = json!(name);
        w.line(("S1", "b2"), "tool-build", at, &more);
    };
    let other = "newer: rust/guard/src/lib.rs";
    tool(
        12,
        "karo-guard",
        json!({"rebuilt": ["karo_guard"], "wide": other}),
    );
    tool(
        14,
        "karo-guard",
        json!({"rebuilt": ["karo_guard"], "kept_why": "own build asked (tool unchanged, built for: a timing)"}),
    );
    // `low` is one of its crates
    tool(16, "karo-gate", json!({"rebuilt": ["karo_low"]}));
    tool(18, "karo-gate", json!({"rebuilt": []}));
    // the launcher's own word stands
    tool(
        20,
        "karo-gate",
        json!({"rebuilt": ["karo_low"], "kept_why": "own build asked (tool unchanged)"}),
    );
    // a tool alone is work too
    w.line(
        ("S3", "b3"),
        "tool-build",
        22,
        &json!({"name": "karo-guard", "rebuilt": ["karo_guard"]}),
    );
    let out = said(&w);
    holds(
        &out,
        &[
            "3 tasks finished from 2026-12-26T07:00:00Z to 2026-12-26T08:00:00Z",
            "4.0 min: standalone S1: libraries 120.0 s, 120.0 of them compiled before just so; outside libraries 0.0 s; 2 tools built, 2.0 min",
            "- karo_text: 120 s in 1 tasks; cargo's reasons: DeclaredFeaturesChanged 1",
            "- karo-guard: 1 builds, 1.0 min; newer: rust/guard/src/lib.rs",
            "- karo-gate: 1 builds, 1.0 min; own build asked (tool unchanged)",
            "- 1 tools built, 1.0 min for a reason given, and 2 tools built, 2.0 min that the change needed",
            "- 1 crates compiled, 0.5 min of no manifest of ours, or outside libraries compiled for the first time: serde",
            "- of 0 finished tasks with no commit",
            // what S9 built, which finished nothing here
            "of no task finished in these hours: 1 crates compiled, 1.0 min, and 0 tools built, 0.0 min",
            "over all 3 finished that could be judged: 1.33 min, libraries 0.67 and tools 0.67",
        ],
    );
    assert!(out.ends_with("\nNUMBER 2.00 WORK 2\n"), "{out}");
}

// Catches a build that nobody can judge left unnamed, or put into the number.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn a_build_over_a_crate_of_several_programs_is_named_apart() {
    let w = World::new("pace-needless-several");
    for area in ["lane", "measure"] {
        let on = "karo_low = \"1\"\n";
        manifest(
            &w,
            &format!("gate/programs/{area}"),
            &format!("karo_program_{area}"),
            on,
        );
    }
    w.commit("the programs");
    done(&w, "S1", "rust/gate/low/src/lib.rs");
    for (at, make) in [(10, "split-count"), (12, ""), (14, "split-count")] {
        let more = json!({"name": "karo-gate-lane", "rebuilt": ["karo_low"], "make": make});
        w.line(("S1", "b2"), "tool-build", at, &more);
    }
    let out = said(&w);
    let told = "- 3 tools built, 3.0 min over a changed crate that several programs hold, which the command run may be named for: karo-gate-lane for standalone S1 1, karo-gate-lane for standalone S1 by make split-count 2\n";
    holds(&out, &[told]);
    assert!(out.ends_with("\nNUMBER 0.00 WORK 1\n"), "{out}");
}

// Catches a task known only by the commit that filed it, whose own crates then all read as needless, in the number (S1931's 6,220 s).
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn a_task_with_no_commit_of_its_work_is_told_apart() {
    let w = World::new("pace-needless-lost");
    known(&w);
    w.file("specs/open/S1.md", "asked\n");
    w.commit("S1 filed");
    w.finished("standalone", "S1", "2026-12-26T07:50:00Z", 20);
    // one that compiled nothing is not named
    w.finished("standalone", "S4", "2026-12-26T07:50:00Z", 20);
    let units = [unit("karo_text", "a", "opt 0", 120.0, "none")];
    w.line(("S1", "b2"), "build", 10, &json!({"units": units}));
    w.line(
        ("S1", "b2"),
        "tool-build",
        12,
        &json!({"rebuilt": ["karo_guard"]}),
    );
    let out = said(&w);
    holds(
        &out,
        &["- of 1 finished tasks with no commit of their work: 1 crates compiled, 2.0 min, and 1 tools built, 1.0 min standalone S1\n"],
    );
    assert!(out.ends_with("\nNUMBER 0.00 WORK 0\n"), "{out}");
}

// Catches hours with no finished task, or no stretch of time, or a log that is gone, told as a number.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn hours_with_nothing_have_no_work_and_a_lost_log_gives_no_number() {
    let w = World::new("pace-needless-none");
    let (out, code) = w.cli(&["needless", SINCE, T0]);
    assert!(
        out.ends_with("\nNUMBER 0.00 WORK 0\n") && code == 0,
        "{out}"
    );
    let (out, code) = w.cli(&["needless", T0, SINCE]);
    assert!(out.contains("is no stretch of time") && code == 1, "{out}");
    let events = w.place.common.join("karo-events");
    std::fs::remove_file(events.join("standalone-tasks.jsonl")).unwrap();
    let (out, _) = w.cli(&["needless", SINCE, T0]);
    assert!(out.contains("karo-events/*.jsonl cannot be read"), "{out}");
    std::fs::remove_file(events.join("usage/usage.jsonl")).unwrap();
    let (out, _) = w.cli(&["needless", SINCE, T0]);
    assert!(out.contains("usage.jsonl cannot be read"), "{out}");
}

fn manifest(w: &World, dir: &str, name: &str, on: &str) {
    let text = format!("[package]\nname = \"{name}\"\n\n[dependencies]\n{on}\n");
    w.file(&format!("rust/{dir}/Cargo.toml"), &text);
}

// A world whose crate `text` was `old_text` and had its name changed at 06:00, as all of them were on 2026-12-29.
fn renamed(tag: &str) -> World {
    let w = World::new(tag);
    manifest(&w, "shared/text", "old_text", "");
    manifest(
        &w,
        "guard",
        "karo_guard",
        "old_text = \"1\"\nserde = \"1\"\n",
    );
    w.lands(
        "rust/shared/text/src/main.rs",
        "S7: before",
        "2026-12-24T05:00:00Z",
    );
    manifest(&w, "shared/text", "karo_text", "");
    manifest(&w, "guard", "karo_guard", "karo_text = \"1\"\n");
    w.lands(
        "rust/shared/text/src/lib.rs",
        "S8: renamed",
        "2026-12-26T06:00:00Z",
    );
    w
}

// S1 compiled for nothing what S9 had, by its old name.
fn built_before_a_renaming(tag: &str) -> World {
    let w = renamed(tag);
    let old = || unit("old_text", "a", "opt 0", 60.0, "none");
    w.line(("S9", "b1"), "build", 0, &json!({"units": [old()]}));
    done(&w, "S1", "rust/gate/low/src/lib.rs");
    w.line(("S1", "b2"), "build", 10, &json!({"units": [old()]}));
    w
}

// Catches the crates read as they are named now: then no build before a renaming is of a crate of ours, and its hours show nothing (make pace gave 0.0
// for the hours the GM complained of).
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn a_crate_renamed_since_is_known_under_the_name_it_was_built_by() {
    let w = built_before_a_renaming("pace-renamed");
    let out = said(&w);
    assert!(out.ends_with("\nNUMBER 1.00 WORK 1\n"), "{out}");
}

// Catches `make pace` left to read the crates by another way than the number of the complaint does.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn the_look_knows_a_crate_renamed_since_too() {
    let w = built_before_a_renaming("pace-renamed-look");
    assert_eq!(figures(&w.look(T0))[MOVED], 60.0);
}

// Catches a renamed crate's file laid to one of its two names alone, and a crate that stood on the old name thought free of it.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn a_renamed_crate_s_file_is_of_both_names_and_what_stood_on_it_stands_on_both() {
    let w = renamed("pace-renamed-own");
    let over = |from: &str| {
        let hours = (time(from), time("2026-12-26T07:00:00Z"));
        Crates::over(&w.place.common, "develop", hours).unwrap()
    };
    let all = over("2026-12-25T06:00:00Z");
    let own = |all: &Crates, file: &str| {
        all.changed(&[file.to_owned()])
            .into_iter()
            .collect::<Vec<_>>()
    };
    assert_eq!(
        own(&all, "rust/shared/text/src/a.rs"),
        ["karo_text", "old_text"]
    );
    assert_eq!(own(&all, "rust/guard/src/a.rs"), ["karo_guard"]);
    let below: Vec<&str> = all.below("karo_guard", false).into_iter().collect();
    // what it dropped beside, and still is no name gone, is not below it
    assert_eq!(below, ["karo_text", "old_text"]);
    assert!(all.ours("old_text") && all.has_program("old_text"));
    // nothing was renamed in hours that begin after it
    let all = over("2026-12-26T06:30:00Z");
    assert!(!all.ours("old_text") && all.ours("karo_text"));
}

// Catches a tool called the task's own work over a library it is only built from, a test or a page, or called needless over its own code; and a gate
// crate that several programs hold taken for either.
// Asserts TOOL_BUILD_SHARED_BY_CONTENT.unchanged_tool_not_built.
#[test]
fn a_tool_is_the_task_s_where_its_own_code_changed_and_no_library_below() {
    let w = World::new("pace-own-tool");
    let crates = "gate/crates";
    for (dir, name, on) in [
        (&*format!("{crates}/core"), "karo_core", ""),
        (
            &format!("{crates}/both"),
            "karo_both",
            "karo_core = \"1\"\n",
        ),
        (
            &format!("{crates}/lane_watch"),
            "karo_lane_watch",
            "karo_core = \"1\"\n",
        ),
        (&format!("{crates}/lane_flow"), "karo_lane_flow", ""),
        (&format!("{crates}/timed"), "karo_timed", ""),
        (
            &format!("{crates}/rustc"),
            "karo_rustc",
            "karo_memory = \"1\"\n",
        ),
        (&format!("{crates}/memory"), "karo_memory", ""),
        (
            "gate/programs/common",
            "karo_program",
            "karo_core = \"1\"\n",
        ),
        (
            "gate/programs/lane",
            "karo_program_lane",
            "karo_program = \"1\"\nkaro_both = \"1\"\nkaro_lane_flow = \"1\"\nkaro_timed = \"1\"\n",
        ),
        (
            "gate/programs/measure",
            "karo_program_measure",
            "karo_program = \"1\"\nkaro_both = \"1\"\nkaro_lane_flow = \"1\"\n",
        ),
        ("guard/shared/lane", "karo_lane", ""),
        (
            "maps/guards",
            "karo_maps_guards",
            "karo_lane = \"1\"\nkaro_maps_shared = \"1\"\n",
        ),
        ("maps/shared", "karo_maps_shared", ""),
    ] {
        manifest(&w, dir, name, on);
    }
    w.commit("programs");
    let tree = Crates::at(&w.place.common, "develop").unwrap();
    let of = |tool: &str, file: &str| whose(tool, &[format!("rust/{file}")], &tree);
    for (tool, file, is) in [
        ("karo-guard", "guard/src/a.rs", Whose::Its),
        ("karo-guard", "guard/src/a/tests.rs", Whose::None),
        ("karo-guard", "guard/CLAUDE.md", Whose::None),
        ("karo-guard", "guard/shared/lane/src/a.rs", Whose::None),
        ("l7r-gate-lane", "gate/programs/lane/src/a.rs", Whose::Its),
        // by its name alone, and by being no other program's
        (
            "karo-gate-lane",
            "gate/crates/lane_watch/src/a.rs",
            Whose::Its,
        ),
        ("karo-gate-lane", "gate/crates/timed/src/a.rs", Whose::Its),
        (
            "karo-gate-measure",
            "gate/crates/timed/src/a.rs",
            Whose::None,
        ),
        (
            "karo-gate-lane",
            "gate/crates/both/src/a.rs",
            Whose::Several,
        ),
        // held by both, and the lane's by its name
        (
            "karo-gate-lane",
            "gate/crates/lane_flow/src/a.rs",
            Whose::Its,
        ),
        (
            "karo-gate-measure",
            "gate/crates/lane_flow/src/a.rs",
            Whose::None,
        ),
        (
            "karo-gate-lane",
            "gate/programs/common/src/a.rs",
            Whose::Several,
        ),
        ("karo-gate-lane", "gate/crates/core/src/a.rs", Whose::None),
        ("karo-gate", "gate/crates/both/src/a.rs", Whose::Its),
        ("karo-gate", "guard/src/a.rs", Whose::None),
        ("karo-rust", "gate/crates/memory/src/a.rs", Whose::Its),
        ("karo-rust", "gate/crates/both/src/a.rs", Whose::None),
        ("karo-maps-guards", "maps/guards/src/a.rs", Whose::Its),
        ("karo-maps-guards", "maps/shared/src/a.rs", Whose::Its),
        (
            "karo-maps-guards",
            "guard/shared/lane/src/a.rs",
            Whose::None,
        ),
    ] {
        assert_eq!(of(tool, file), is, "{tool} {file}");
    }
}
