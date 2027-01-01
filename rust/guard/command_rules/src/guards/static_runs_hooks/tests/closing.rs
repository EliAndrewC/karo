// The closing step through the guard: the order told at a `make decide`, a foreground check refused, and a command that is gone.

use super::*;

// `make closing-checks` is gone (S3375): the guard neither counts a call of it nor refuses one, whatever the task's runs, and no
// message names it. Catches the guard telling a reader to run a target make does not have.
// Asserts STATIC_RUNS_PER_TASK.third_run_refused.
// Asserts STATIC_RUNS_PER_TASK.reached_runs_counted.
#[test]
fn the_command_that_is_gone_is_no_run_and_is_named_by_no_message() {
    karo_os::log::quiet();
    let gone = |id: &str, t: &str| {
        let mut call = ran(id, t, "T06");
        for l in &mut call {
            l["make"] = json!("closing-checks");
        }
        call
    };
    let lines = [
        gone("a", "2026-11-20T10:01:00.000Z"),
        gone("b", "2026-11-20T10:02:00.000Z"),
    ]
    .concat();
    let d = clone("gone", &[("T06", "2026-11-20T10:00:00Z")], &lines);
    assert_eq!(said(&d, "make static"), None);
    let past = clone("gone-past", &[("T06", "2026-11-20T10:00:00Z")], &two_runs());
    let at = |v: Value| {
        let e = Event {
            name: "PreToolUse".to_owned(),
            input: v,
        };
        answer(&e, &Session::from_input(&e.input), Path::new("/"), &none)
    };
    for cmd in ["make closing-checks", "make closing-checks T=T06 F=451"] {
        assert!(at(foreground(&past, cmd)).is_empty(), "{cmd}");
    }
    let both = at(foreground(&past, "make static"));
    assert_eq!(both.len(), 2);
    assert!(!format!("{both:?}").contains("closing-checks"), "{both:?}");
}

// Asserts STATIC_RUNS_PER_TASK.closing_order_told.
#[test]
fn through_the_guard_a_decide_before_a_check_is_told_the_order_and_recorded() {
    karo_os::log::quiet();
    let d = clone("order", &[("T06", "2026-11-20T10:00:00Z")], &[]);
    let path = d.join("rust/guard/src/x.rs").to_string_lossy().into_owned();
    write_log(
        &d,
        &[
            json!({"t": "2026-11-20T10:01:00.000Z", "ev": "PostToolUse", "tool": "Edit", "id": "e1", "by": "a1", "path": path}),
        ],
    );
    let mut e = Event {
        name: "PreToolUse".to_owned(),
        input: input(&d, "make decide F=451 T=T06"),
    };
    e.input["agent_id"] = json!("a1");
    e.input["transcript_path"] = json!(d.join("s.jsonl").to_string_lossy());
    let got = answer(&e, &Session::from_input(&e.input), Path::new("/"), &none);
    let told = matches!(got.as_slice(), [Answer::Notice(n)] if n.contains("rust/guard/src/x.rs"));
    assert!(told);
    // a builder's first-tier run is told in the foreground, because `builder_confine_hooks` rewrites a backgrounded one so
    let first = "`make builder-checks CRATE=\"<the crates you changed>\"` in the foreground";
    let foreground = matches!(got.as_slice(), [Answer::Notice(n)] if n.contains(first) && !n.contains("background: true - under"));
    assert!(foreground, "{got:?}");
    // outside a clone, nothing to read: nothing said
    let mut out = Event {
        name: "PreToolUse".to_owned(),
        input: input(Path::new("/"), "make decide F=451 T=T06"),
    };
    out.input["agent_id"] = json!("a1");
    assert!(answer(
        &out,
        &Session::from_input(&out.input),
        Path::new("/"),
        &none
    )
    .is_empty());
}

// The two rules together: a foreground closing check is refused whatever the count, and past the count both refusals are said at once;
// each rule is escaped only by its own token.
// Asserts STATIC_RUNS_PER_TASK.foreground_closing_refused.
#[test]
fn through_the_guard_a_foreground_closing_check_is_refused_beside_the_count() {
    karo_os::log::quiet();
    let at = |v: Value| {
        let e = Event {
            name: "PreToolUse".to_owned(),
            input: v,
        };
        answer(&e, &Session::from_input(&e.input), Path::new("/"), &none)
    };
    // each refusal's text, in its printed form
    let refusals = |answers: &[Answer]| -> Vec<String> {
        answers
            .iter()
            .filter(|a| matches!(a, Answer::Refuse(_)))
            .map(|a| format!("{a:?}"))
            .collect()
    };
    let one = clone(
        "fg-one",
        &[("T06", "2026-11-20T10:00:00Z")],
        &ran("a", "2026-11-20T10:01:00.000Z", "T06"),
    );
    // under the count: the foreground refusal alone, the background call silent
    let got = refusals(&at(foreground(&one, "make static")));
    assert!(
        matches!(got.as_slice(), [t] if t.contains("run_in_background: true") && t.contains("FOREGROUND_OK"))
    );
    assert!(at(input(&one, "make static")).is_empty());
    // a builder's foreground check is refused as the main session's is
    let mut by_builder = foreground(&one, "make static");
    by_builder["agent_id"] = json!("a1");
    by_builder["transcript_path"] = json!(one.join("s.jsonl").to_string_lossy());
    assert_eq!(refusals(&at(by_builder)).len(), 1);
    assert!(at(foreground(
        &one,
        "FOREGROUND_OK=\"the next edit needs it\" make static"
    ))
    .is_empty());
    let bare = refusals(&at(foreground(&one, "make hooks-test FOREGROUND_OK")));
    assert!(matches!(bare.as_slice(), [t] if t.contains("FOREGROUND_OK with no reason")));
    // past the count: both refusals at once
    let past = clone("fg-past", &[("T06", "2026-11-20T10:00:00Z")], &two_runs());
    let both = refusals(&at(foreground(&past, "make static")));
    assert_eq!(both.len(), 2);
    assert!(
        both[0].contains("has run `make static` 2 times")
            && both[1].contains("run_in_background: true")
    );
    // the count's escape stands the count aside, not the foreground rule
    let counted = refusals(&at(foreground(
        &past,
        "STATIC_OK=\"the closing run of the task\" make static",
    )));
    assert!(matches!(counted.as_slice(), [t] if t.contains("run_in_background: true")));
    // the foreground rule's escape stands only it aside
    let fg_ok = refusals(&at(foreground(
        &past,
        "FOREGROUND_OK=\"the next edit needs it\" make static",
    )));
    assert!(matches!(fg_ok.as_slice(), [t] if t.contains("has run `make static` 2 times")));
}
