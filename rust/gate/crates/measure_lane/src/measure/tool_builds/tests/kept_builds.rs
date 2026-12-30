// The kept builds read from their log and the transcripts, and each leftover build classed by them.

use super::*;

// Catches a run of an older commit's kept build left uncounted: the launcher names that commit before the comma (499 T78).
#[test]
fn a_kept_build_of_an_older_commit_is_counted() {
    let older = " (of an older commit than this tree's abcdef0123, its own crates the same)";
    let text = [
        ("karo-rust is", "T66", "10:02"),
        ("this command runs", "T65", "10:03"),
    ]
    .map(|(what, rule, at)| {
        let said = format!("karo-gate: {what} develop's kept build, 0123456789{older}, without this tree's edits of the crates it builds on (489 {rule})");
        serde_json::json!({"timestamp": format!("2026-12-20T{at}:00Z"), "message": {"content": [{"type": "tool_result", "tool_use_id": "u1", "content": said}]}}).to_string()
    })
    .join("\n");
    let got: Vec<(String, String)> = kept::runs("a.jsonl", &text, window())
        .into_iter()
        .map(|r| (r.rule, r.sha))
        .collect();
    let sha = "0123456789".to_owned();
    assert_eq!(
        got,
        [("T66".to_owned(), sha.clone()), ("T65".to_owned(), sha)]
    );
}

// The tools' build log: a start then a kept develop build (a, begun 10:00:00), a kept staging build with no start line (s), a's line
// again (counted once), a build begun at 10:10:00 then kept (late), a start with no stamp, and lines of other kinds.
const BUILD_LOG: &str =
    "l7r-tools: building develop's aaaa from /d (2026-12-20T10:00:00Z) with cargo c
l7r-tools: develop's aaaa is the tools' build
l7r-tools: staging's ssss is kept for the trees that stand there
l7r-tools: develop's aaaa is the tools' build
l7r-tools: building develop's late from /d (2026-12-20T10:10:00Z) with cargo c
l7r-tools: develop's late is the tools' build
l7r-tools: building develop's odd from /d with cargo c
l7r-tools: waiting on a compiler token
other line
";

#[test]
fn the_kept_builds_are_read_with_their_starts() {
    let k = leftover::kept(BUILD_LOG);
    assert_eq!(
        k,
        [
            Kept {
                sha: "aaaa".to_owned(),
                begun: Some(t("2026-12-20T10:00:00Z"))
            },
            Kept {
                sha: "ssss".to_owned(),
                begun: None
            },
            Kept {
                sha: "late".to_owned(),
                begun: Some(t("2026-12-20T10:10:00Z"))
            },
        ]
    );
}

// Each commit's entries: by name, `none` knowing no commit.
struct Entries(HashMap<&'static str, &'static str>);

impl Trees for Entries {
    fn entries(&self, sha: &str, _: &[String]) -> Option<String> {
        self.0.get(sha).map(|e| (*e).to_owned())
    }
}

#[test]
fn a_leftover_is_classed_by_the_kept_builds_that_held_its_head() {
    let at10 = t("2026-12-20T10:05:00Z");
    let trees = Entries(HashMap::from([
        ("h1", "x"),
        ("h2", "y"),
        ("h3", "z"),
        ("h4", "w"),
        ("aaaa", "x"),
        ("ssss", "w"),
        ("late", "y"),
    ]));
    let kept = leftover::kept(BUILD_LOG);
    let p: Vec<String> = Vec::new();
    assert_eq!(
        leftover::why(&row('E', None, at10), &kept, &p, &trees),
        (leftover::NO_HEAD, None)
    );
    assert_eq!(
        leftover::why(&row('E', Some("gone"), at10), &kept, &p, &trees),
        (leftover::NO_HEAD, None)
    );
    assert_eq!(
        leftover::why(&row('E', Some("h3"), at10), &kept, &p, &trees),
        (leftover::NEVER, None)
    );
    assert_eq!(
        leftover::why(&row('E', Some("h1"), at10), &kept, &p, &trees),
        (leftover::STOOD, None)
    );
    assert_eq!(
        leftover::why(&row('E', Some("h4"), at10), &kept, &p, &trees),
        (leftover::STOOD, None)
    );
    assert_eq!(
        leftover::why(&row('D', Some("h2"), at10), &kept, &p, &trees),
        (leftover::LATER, Some(300.0))
    );
    let (r1, r2, r3) = (
        row('D', Some("h2"), at10),
        row('E', Some("h3"), at10),
        row('E', Some("h2"), at10 + 100.0),
    );
    let table = leftover::table(&[
        (&r1, leftover::LATER, Some(300.0)),
        (&r2, leftover::NEVER, None),
        (&r3, leftover::LATER, Some(200.0)),
    ]);
    holds(
        &table,
        "HEAD's kept build began after the build began       1     50      2    1     50      2",
    );
    holds(
        &table,
        "no kept build ever held HEAD's tool sources         0      0      0    1     50      2",
    );
    holds(
        &table,
        "HEAD's kept build began 200 to 300 s after the build began",
    );
    assert!(!leftover::table(&[(&r2, leftover::NEVER, None)]).contains("s after the build began"));
}

// HEAD's tool sources held by a build begun at 09:00 and none since: with 8 others begun between it and the build (10:05) it was
// pruned; with 7 it stood.
#[test]
fn a_kept_build_with_eight_newer_before_the_build_was_pruned() {
    let log = |others: usize| {
        let mut l = "l7r-tools: building develop's old from /d (2026-12-20T09:00:00Z) with c\nl7r-tools: develop's old is the tools' build\n".to_owned();
        for i in 0..others {
            let _ = write!(l, "l7r-tools: building develop's n{i} from /d (2026-12-20T09:{:02}:00Z) with c\nl7r-tools: develop's n{i} is the tools' build\n", i + 1);
        }
        leftover::kept(&l)
    };
    let trees = Entries(HashMap::from([("h1", "x"), ("old", "x")]));
    let r = row('E', Some("h1"), t("2026-12-20T10:05:00Z"));
    assert_eq!(
        leftover::why(&r, &log(8), &[], &trees),
        (leftover::PRUNED, None)
    );
    assert_eq!(
        leftover::why(&r, &log(7), &[], &trees),
        (leftover::STOOD, None)
    );
}

#[test]
fn a_command_s_paths_are_its_crates_what_they_build_on_and_the_workspace() {
    let root = crate::checks::scratch("tool-builds-paths");
    let put = |rel: &str, text: &str| {
        std::fs::create_dir_all(root.join(rel)).unwrap();
        std::fs::write(root.join(rel).join("Cargo.toml"), text).unwrap();
    };
    put(
        "rust/gate/crates/rustc",
        "[dependencies]\nkaro_gate_core = { path = \"../core\" }\n",
    );
    put(
        "rust/gate/crates/core",
        "[dependencies]\nkaro_base = { path = \"../../../guard/shared/base\" }\n",
    );
    let e = leftover::paths(&root, &row('E', None, 0.0));
    assert_eq!(
        e,
        [
            ".cargo/config.toml",
            "rust/Cargo.lock",
            "rust/Cargo.toml",
            "rust/gate/crates/comments",
            "rust/gate/crates/core",
            "rust/gate/crates/memory",
            "rust/gate/crates/rustc",
            "rust/gate/crates/rustc_base",
            "rust/gate/crates/tree",
            "rust/guard/shared/base",
        ]
    );
    let d = leftover::paths(&root, &row('D', None, 0.0));
    for want in [
        "rust/gate/src",
        "rust/gate/Cargo.toml",
        "rust/gate/crates/plan",
    ] {
        assert!(d.contains(&want.to_owned()), "{want}: {d:?}");
    }
}

// Catches a standalone task's kept-build runs counted under no task.
#[test]
fn a_standalone_task_s_run_carries_its_task() {
    let text = transcript().replace("BUILDER-BRIEF 499 T7", "BUILDER-BRIEF standalone S2,S3a");
    let found = super::kept::runs("a", &text, (0.0, 1e12));
    let all = found
        .iter()
        .all(|r| r.task.as_deref() == Some("standalone S2,S3a"));
    assert!(all && !found.is_empty(), "{found:?}");
}

// A builder's transcript: its brief, a make call whose result carries the `T66` line twice (counted once), a second call (no make)
// carrying the `T65` line as a block list, a result before the window, a line that is no JSON and a message of no content.
fn transcript() -> String {
    // the setting is named to a task that changed the tool, and to no other
    let line = |rule: &str| {
        let own = "; KARO_GATE_OWN_BUILD=1 builds and runs the tree's own";
        let own = if rule == "T66" { own } else { "" };
        format!("karo-gate: karo-rust is develop's kept build, 0123456789, without this tree's edits of a, b{own} (489 {rule})")
    };
    let t66 = line("T66");
    [
        r#"{"timestamp":"2026-12-20T10:00:00Z","message":{"content":"BUILDER-BRIEF 499 T7 KIND=fix"}}"#.to_owned(),
        r#"{"timestamp":"2026-12-20T10:00:01Z","message":{"content":[{"type":"text","text":"BUILDER-BRIEF 1 T1"}]}}"#.to_owned(),
        r#"{"timestamp":"2026-12-20T10:01:00Z","message":{"content":[{"type":"tool_use","id":"u1","input":{"command":"cd /x && make -C /x rust-test CRATE=y"}},{"type":"tool_use","id":"u2","input":{"command":"ls"}}]}}"#.to_owned(),
        serde_json::json!({"timestamp": "2026-12-20T10:02:00Z", "message": {"content": [{"type": "tool_result", "tool_use_id": "u1", "content": format!("{t66}\n{t66}")}]}}).to_string(),
        serde_json::json!({"timestamp": "2026-12-20T10:03:00Z", "message": {"content": [{"type": "tool_result", "tool_use_id": "u2", "content": [{"type": "text", "text": line("T65")}]}]}}).to_string(),
        serde_json::json!({"timestamp": "2026-12-20T08:00:00Z", "message": {"content": [{"type": "tool_result", "tool_use_id": "u1", "content": t66}]}}).to_string(),
        serde_json::json!({"timestamp": "2026-12-20T10:04:00Z", "message": {"content": [{"type": "tool_result", "tool_use_id": "u1", "content": 5}]}}).to_string(),
        serde_json::json!({"timestamp": "2026-12-20T10:04:30Z", "message": {"content": [{"type": "tool_result", "tool_use_id": "u1", "content": "karo-guard: a kept build, 0123456789, without what this tree or its base changes in the guard (its crates' own tests try the change)"}]}}).to_string(),
        serde_json::json!({"timestamp": "2026-12-20T10:04:40Z", "message": {"content": [{"type": "tool_result", "tool_use_id": "u2", "content": "karo-gate: karo-gate is a kept build, 0123456789, without what this tree or its base changes in that program"}]}}).to_string(),
        r#"{"timestamp":"2026-12-20T10:05:00Z","message":{}}"#.to_owned(),
        "not json".to_owned(),
    ]
    .join("\n")
}

#[test]
fn each_kept_build_run_is_read_with_its_task_and_make() {
    let runs = kept::runs("a.jsonl", &transcript(), window());
    let got: Vec<(&str, &str, &str)> = runs
        .iter()
        .map(|r| (r.rule.as_str(), r.make.as_str(), r.t.as_str()))
        .collect();
    assert_eq!(
        got,
        [
            ("T66", "rust-test", "2026-12-20T10:02:00Z"),
            ("T65", "?", "2026-12-20T10:03:00Z"),
            ("any", "rust-test", "2026-12-20T10:04:30Z"),
            ("any", "?", "2026-12-20T10:04:40Z")
        ]
    );
    assert_eq!(runs[0].task.as_deref(), Some("499 T7"));
    assert_eq!(runs[0].sha, "0123456789");
    let mut more = runs.clone();
    more.push(kept::Run {
        task: None,
        ..runs[0].clone()
    });
    let table = kept::table(&more);
    holds(
        &table,
        "5 tool results carrying the kept build's line in the window",
    );
    holds(&table, "  T66 make rust-test               2");
    holds(
        &table,
        "episodes (task, rule, kept build): 4 (T65 1, T66 2, any 1)",
    );
    holds(&table, "tasks: 2");
    holds(&table, "  (no brief) 1");
}

#[test]
fn the_transcripts_are_walked_for_those_that_carry_the_line() {
    let dir = crate::checks::scratch("tool-builds-transcripts");
    std::fs::create_dir_all(dir.join("p/subagents")).unwrap();
    std::fs::write(dir.join("p/subagents/a.jsonl"), transcript()).unwrap();
    std::fs::write(dir.join("p/b.jsonl"), "no line here").unwrap();
    std::fs::write(dir.join("p/c.txt"), transcript()).unwrap();
    // a copy in the folder of the project's other name is read once
    std::fs::create_dir_all(dir.join("q/subagents")).unwrap();
    std::fs::write(dir.join("q/subagents/a.jsonl"), transcript()).unwrap();
    assert_eq!(kept::transcripts(&dir, 0.0).len(), 2);
    assert!(kept::transcripts(&dir, 9.0e9).is_empty());
    let runs = kept::read(&dir, window());
    // the runs that took a kept build, never a build: the fixture's four lines, one a rule and stamp
    assert_eq!(runs.len(), 4);
    assert_eq!(runs[0].file, "a.jsonl");
}
