// The runs that `make closing-checks` makes, and the refusals of a closing check's form through the guard.

use super::*;

// A start of `make closing-checks T=<task>` at `t`: its `PreToolUse` line, which marks its own `T=` (`own_t`), and the backgrounded
// call's `PostToolUse`, which comes back at once whatever the run does after.
fn started(id: &str, t: &str, task: &str) -> [Value; 2] {
    [
        json!({"t": t, "ev": "PreToolUse", "tool": "Bash", "id": id, "make": "closing-checks", "task": task, "own_t": true}),
        json!({"t": t, "ev": "PostToolUse", "tool": "Bash", "id": id, "make": "closing-checks", "task": task, "bg": "b1"}),
    ]
}

// The line `closing-checks.sh` writes as it launches `make static`, built by the one Phase writer, filed under `task`.
pub(super) fn reached(t: &str, task: &str) -> Value {
    let at = std::time::UNIX_EPOCH;
    let mut row = event_log_hooks::phase_row(
        super::super::REACHED.0,
        super::super::REACHED.1,
        (at, at),
        0,
        "closing-checks",
        Path::new("/c"),
    );
    row.insert("t".into(), json!(t));
    row.insert("task".into(), json!(task));
    Value::Object(row)
}

// A run of `make closing-checks` by `task` at `t` that reached `make static`: its start and the line its launch wrote.
fn closing(id: &str, t: &str, task: &str) -> [Value; 3] {
    let [pre, post] = started(id, t, task);
    [pre, post, reached(t, task)]
}

// Asserts STATIC_RUNS_PER_TASK.reached_runs_counted.
#[test]
fn a_closing_checks_start_that_never_reached_static_is_no_run() {
    // two starts that died before `make static`, as at the disk floor, then one that ran
    let dead = [
        started("a", "2026-11-20T10:01:00.000Z", "T06"),
        started("b", "2026-11-20T10:02:00.000Z", "T06"),
    ]
    .concat();
    let d = clone("dead-starts", &[("T06", "2026-11-20T10:00:00Z")], &dead);
    assert_eq!(said(&d, "make closing-checks T=T06"), None);
    // the line of another task's launch, or another phase's line, is no run of this task
    let mut lines = dead.clone();
    lines.push(reached("2026-11-20T10:03:00.000Z", "T07"));
    let mut other = reached("2026-11-20T10:03:00.000Z", "T06");
    other["step"] = json!("quick");
    lines.push(other);
    lines.extend(closing("c", "2026-11-20T10:04:00.000Z", "T06"));
    write_log(&d, &lines);
    assert_eq!(said(&d, "make closing-checks T=T06"), None);
    // a second run that reached static: refused, two runs
    lines.extend(closing("e", "2026-11-20T10:05:00.000Z", "T06"));
    write_log(&d, &lines);
    assert_eq!(said(&d, "make closing-checks T=T06"), Some(refused()));
    // a launch before the task's last landing is no run since it
    lines.push(end("2026-11-20T10:06:00.000Z", &["T06"], true, 0));
    write_log(&d, &lines);
    assert_eq!(said(&d, "make closing-checks T=T06"), None);
}

// Asserts STATIC_RUNS_PER_TASK.bare_closing_refused.
#[test]
fn a_closing_run_with_no_t_of_its_own_is_counted_by_its_call_under_its_task() {
    // no `own_t`: the script of a run with no `T=` writes no launch line, so its call is counted
    let bare = |id: &str, t: &str, task: &str| {
        let [mut pre, post] = started(id, t, task);
        pre.as_object_mut().unwrap().remove("own_t");
        [pre, post]
    };
    let lines = [
        bare("a", "2026-11-20T10:01:00.000Z", "T06"),
        bare("b", "2026-11-20T10:02:00.000Z", "T07"),
    ]
    .concat();
    let d = clone("bare", &[("T06", "2026-11-20T10:00:00Z")], &lines);
    assert_eq!(said(&d, "make static"), None);
    let mut more = lines.clone();
    more.extend(bare("c", "2026-11-20T10:03:00.000Z", "T06"));
    write_log(&d, &more);
    assert_eq!(said(&d, "make static"), Some(refused()));
    // a call running another target first, its own `T=` marked: counted by its launch line alone, none here
    let mut several = started("e", "2026-11-20T10:04:00.000Z", "T06");
    several[0]["makes"] = json!(["rust-test", "closing-checks"]);
    several[0]["make"] = json!("rust-test");
    let d2 = clone(
        "several",
        &[("T06", "2026-11-20T10:00:00Z")],
        &[lines[..2].to_vec(), several.to_vec()].concat(),
    );
    assert_eq!(said(&d2, "make static"), None);
}

// Asserts STATIC_RUNS_PER_TASK.reached_runs_counted.
#[test]
fn a_closing_checks_run_is_a_static_run_and_a_call_of_it_is_counted() {
    let lines = [
        closing("a", "2026-11-20T10:01:00.000Z", "T06").to_vec(),
        ran("b", "2026-11-20T10:02:00.000Z", "T06").to_vec(),
    ]
    .concat();
    let d = clone("closing", &[("T06", "2026-11-20T10:00:00Z")], &lines);
    assert_eq!(said(&d, "make static"), Some(refused()));
    assert_eq!(said(&d, "make closing-checks"), Some(refused()));
    assert_eq!(
        said(&d, "make rust-test CRATE=rust/guard && make closing-checks"),
        Some(refused())
    );
    let one = clone(
        "closing-one",
        &[("T06", "2026-11-20T10:00:00Z")],
        &closing("a", "2026-11-20T10:01:00.000Z", "T06"),
    );
    assert_eq!(said(&one, "make closing-checks"), None);
    assert_eq!(said(&one, "echo make closing-checks"), None);
    // the closing run it names is the task's own: with no `T=` it would judge the whole clone
    assert!(
        refusal(F, "T06", 2, &[]).contains("`make closing-checks T=T06 F=451` in the background")
    );
}

// Asserts STATIC_RUNS_PER_TASK.closing_order_told.
#[test]
fn through_the_guard_a_decide_before_the_closing_checks_is_told_the_order_and_recorded() {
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

// A `make closing-checks` with no `T=` of its own is refused, naming the caller's own closing run: such a call is counted by its call,
// whose end line comes back at its launch, so a start that died before `make static` would cost a run. A call naming its own `T=` (a
// bundle's too), another target, a mention and a `T=` in a heredoc's body are judged as the count's tests say.
// Asserts STATIC_RUNS_PER_TASK.bare_closing_refused.
#[test]
fn through_the_guard_a_bare_closing_run_is_refused_with_its_own_t_form() {
    karo_os::log::quiet();
    let d = clone("bare", &[("T06", "2026-11-20T10:00:00Z")], &[]);
    let at = |cmd: &str| {
        let e = Event {
            name: "PreToolUse".to_owned(),
            input: input(&d, cmd),
        };
        answer(&e, &Session::from_input(&e.input), Path::new("/"), &none)
    };
    let refused = |cmd: &str| {
        let got = at(cmd);
        matches!(got.as_slice(), [Answer::Refuse(t)] if t.contains("no `T=` of its own") && t.contains("`make closing-checks T=T06 F=451`"))
    };
    for bare in [
        "make closing-checks",
        "make rust-test CRATE=rust/guard && make closing-checks HOOKS_ALL=1",
        "cat > notes <<'EOF'\nT=T06\nEOF\nmake closing-checks",
    ] {
        assert!(refused(bare), "{bare}: {:?}", at(bare));
    }
    // its own escape: with a reason it stands aside, with none it is the escape's refusal
    let short = at("make closing-checks CLOSING_BARE_OK");
    assert!(matches!(short.as_slice(), [Answer::Refuse(t)] if t.contains("CLOSING_BARE_OK")));
    assert!(
        refused("make closing-checks")
            && at("make closing-checks")
                .iter()
                .all(|a| format!("{a:?}").contains("CLOSING_BARE_OK="))
    );
    for judged in [
        "CLOSING_BARE_OK=\"its task is misread here\" make closing-checks",
        "make closing-checks T=T06",
        "make closing-checks T=\"T06,T07\" F=451",
        "make static",
        "make -C /t -n closing-checks",
        "echo make closing-checks",
    ] {
        assert!(at(judged).is_empty(), "{judged}: {:?}", at(judged));
    }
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
    // a builder's foreground check in a tree past the review tier `builder` (the default): nothing runs beside it, so not refused
    let mut by_builder = foreground(&one, "make static");
    by_builder["agent_id"] = json!("a1");
    by_builder["transcript_path"] = json!(one.join("s.jsonl").to_string_lossy());
    assert!(at(by_builder).is_empty());
    assert!(at(foreground(
        &one,
        "FOREGROUND_OK=\"the next edit needs it\" make static"
    ))
    .is_empty());
    let bare = refusals(&at(foreground(&one, "make hooks-test FOREGROUND_OK")));
    assert!(matches!(bare.as_slice(), [t] if t.contains("FOREGROUND_OK with no reason")));
    // past the count: both refusals at once
    let past = clone("fg-past", &[("T06", "2026-11-20T10:00:00Z")], &two_runs());
    let both = refusals(&at(foreground(&past, "make closing-checks T=T06")));
    assert_eq!(both.len(), 2);
    // both name the caller's own closing run, its task and feature read from the call's filing in the clone
    let run = "make closing-checks T=T06 F=451";
    assert!(both.iter().all(|r| r.contains(run)), "{both:?}");
    assert!(
        both[0].contains("has run `make static` 2 times")
            && both[1].contains("run_in_background: true")
    );
    // the count's escape stands the count aside, not the foreground rule
    let counted = refusals(&at(foreground(
        &past,
        "STATIC_OK=\"the closing run of the task\" make closing-checks T=T06",
    )));
    assert!(matches!(counted.as_slice(), [t] if t.contains("run_in_background: true")));
    // the foreground rule's escape stands only it aside
    let fg_ok = refusals(&at(foreground(
        &past,
        "FOREGROUND_OK=\"the next edit needs it\" make static",
    )));
    assert!(matches!(fg_ok.as_slice(), [t] if t.contains("has run `make static` 2 times")));
}
