// The kinds at high effort, over a `staging` and transcripts written here. NOW is 14:00:00Z on the hour.

use karo_os::iso::utc;
use karo_os::tempdir::TempDir;
use serde_json::{json, Value};
use std::fmt::Write as _;

use super::super::super::secs;
use super::super::super::tests::{put, NOW};
use super::*;

const HOUR_S: u64 = 3600;
const PROJECT: &str = "-karo--worktrees-b1";

// A repository with a branch `staging`, and a home directory with transcripts.
struct World {
    dir: TempDir,
}

impl World {
    fn new(name: &str) -> Self {
        let dir = TempDir::new(name);
        std::fs::create_dir_all(dir.join("repo")).unwrap();
        karo_gate_core::ci::fixtures::held(&dir.join("repo"), &["-b", "staging"]);
        Self { dir }
    }

    // Commits `files` to `staging`, `ago` seconds before NOW; an empty text deletes its file.
    fn commit(&self, ago: u64, files: &[(&str, &str)]) {
        self.commit_at(NOW - ago, files);
    }

    // The same, at the time `at`.
    fn commit_at(&self, at: u64, files: &[(&str, &str)]) {
        let repo = self.dir.join("repo");
        for (path, text) in files {
            if text.is_empty() {
                std::fs::remove_file(repo.join(path)).unwrap();
            } else {
                put(&repo.join(path), text);
            }
        }
        let git = |args: &[&str]| {
            let mut cmd = std::process::Command::new("git");
            cmd.arg("-C").arg(&repo).args(["-c", "user.name=t"]);
            cmd.args(["-c", "user.email=t@example.org"]).args(args);
            cmd.env("GIT_COMMITTER_DATE", format!("@{at} +0000"));
            let done = karo_os::spawn::output(&mut cmd).unwrap();
            assert!(done.status.success(), "{args:?}");
        };
        git(&["add", "-A"]);
        git(&["commit", "-q", "-m", "set"]);
    }

    // The agent `name` with the effort `effort` in its file and `row` in its row, alone in `agent-models.json`.
    fn agent(&self, ago: u64, name: &str, effort: &str, row: &str) {
        let file = format!("---\nname: {name}\neffort: {effort}\n---\neffort: max\n");
        let rows = json!({name: {"effort": row, "why": format!("why {name}")}}).to_string();
        let path = format!(".claude/agents/{name}.md");
        self.commit(
            ago,
            &[(&path, &file), (".settings/agent-models.json", &rows)],
        );
    }

    fn transcript(&self, path: &str, lines: &[Value]) {
        let text: String = lines.iter().fold(String::new(), |mut folded, l| {
            let _ = writeln!(folded, "{l}");
            folded
        });
        put(&self.dir.join("home/.claude/projects").join(path), &text);
    }

    // A helper of the kind `kind` that began `ago` seconds before NOW on `branch`, answering at each of `efforts`.
    fn helper(&self, id: &str, kind: &str, ago: u64, branch: &str, efforts: &[&str]) {
        let path = format!("{PROJECT}/s1/subagents/agent-{id}");
        let mut lines = vec![user(ago, branch)];
        lines.extend(efforts.iter().map(|e| answer("claude-opus-5-6", Some(e))));
        self.transcript(&format!("{path}.jsonl"), &lines);
        self.transcript(&format!("{path}.meta.json"), &[json!({"agentType": kind})]);
    }

    fn cli(&self, since: u64, until: u64) -> Reply {
        let root = self.dir.join("repo").display().to_string();
        let (since, until) = (utc(NOW - since), utc(NOW - until));
        let args = ["--root", &root, "--since", &since, "--until", &until];
        cli(&args.map(str::to_owned), NOW, &self.dir.join("home"))
    }

    // The report of the two hours before NOW, its transcripts all kept.
    fn told(&self) -> String {
        let common = self.dir.join("repo/.git");
        let kinds = set::at(&common, secs(NOW)).unwrap();
        let span = (secs(NOW - 2 * HOUR_S), secs(NOW));
        let (found, _) = runs::all(&[self.dir.join("home/.claude/projects")], span);
        let reads = short_reads::efforts(&common);
        let task = |id: &str| set::task_kind(&common, id, secs(NOW));
        let moved = set::moved(&common, secs(NOW));
        let (out, number) = render((&kinds, &moved), (&found, &reads), &task, span);
        out + &number
    }
}

fn user(ago: u64, branch: &str) -> Value {
    json!({"type": "user", "timestamp": utc(NOW - ago), "gitBranch": branch})
}

// The first row of a session begun `ago` seconds before NOW by `entrypoint`, opening on `words`.
fn started(ago: u64, entrypoint: Option<&str>, words: &str) -> Value {
    let mut row = user(ago, "HEAD");
    row["message"] = json!({"role": "user", "content": words});
    if let Some(by) = entrypoint {
        row["entrypoint"] = by.into();
    }
    row
}

fn answer(model: &str, effort: Option<&str>) -> Value {
    json!({"type": "assistant", "effort": effort, "message": {"model": model}})
}

fn number(out: &str) -> &str {
    out.lines().next_back().unwrap()
}

// Catches a count of what ran alone: a kind set at high that had no run would be missed; and a count of each of its two settings.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn a_kind_set_at_high_counts_once_without_a_run() {
    let w = World::new("high-effort-set");
    w.agent(9000, "judge", "high", "high");
    let out = w.told();
    assert_eq!(number(&out), "NUMBER 1 WORK 0");
    let row = format!(
        "| judge | high | {} | 0 | 0 | 0 | why judge |",
        utc(NOW - 9000)
    );
    assert!(out.contains(&row), "{out}");
}

// Catches a run at high after its kind was moved off it, as a tree with the old file gives, passed over; and a run from before counted.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn a_run_at_high_counts_only_after_the_last_change() {
    let w = World::new("high-effort-ran");
    w.agent(9000, "judge", "high", "high");
    w.agent(3600, "judge", "medium", "medium");
    w.helper("a", "judge", 5000, "HEAD", &["high"]);
    let out = w.told();
    assert_eq!(number(&out), "NUMBER 0 WORK 1");
    let mended = format!(
        "Not counted: judge, 1 runs at high, all before its setting was changed to medium at {}.",
        utc(NOW - 3600)
    );
    assert!(out.contains(&mended), "{out}");
    w.helper("b", "judge", 1000, "HEAD", &["medium", "high", "low"]);
    let out = w.told();
    assert_eq!(number(&out), "NUMBER 1 WORK 2");
    assert!(out.contains(" | 1 | 2 | 2 | why judge |"), "{out}");
    assert!(out.contains("Runs at high: 2 of the 2 that tell their effort, 100.0%. 0 more"));
}

// Catches `session` read as "not high", and an agent with no file of ours, or no name, left out.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn a_kind_on_the_sessions_effort_counts_by_its_runs() {
    let w = World::new("high-effort-session");
    w.commit(
        9000,
        &[(".claude/agents/quiz.md", "---\nname: quiz\n---\n")],
    );
    assert_eq!(number(&w.told()), "NUMBER 0 WORK 0");
    w.helper("a", "quiz", 1000, "HEAD", &["high"]);
    w.helper("b", "Explore", 1000, "HEAD", &["xhigh"]);
    w.helper("c", "", 1000, "HEAD", &["max"]);
    let out = w.told();
    assert_eq!(number(&out), "NUMBER 3 WORK 3");
    assert!(out.contains("| quiz | session |"), "{out}");
    let none = "| Explore | nothing, so session | - | 1 | 1 | 1 | - |";
    assert!(out.contains(none), "{out}");
    assert!(out.contains("| an agent with no name |"), "{out}");
}

// Catches a map kind dropped in silence, and one that ran for other work left out of the figure by standing on the list.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn a_map_kind_is_apart_until_it_runs_for_other_work() {
    let w = World::new("high-effort-maps");
    let task = |kind: &str| format!("---\nid: S1\nkind: {kind}\n---\n");
    w.commit(
        9000,
        &[
            ("specs/open/standalone-tasks/S1.md", &task("docs/map")),
            (
                "specs/closed/standalone-tasks/S2.md",
                &task("local/tooling"),
            ),
        ],
    );
    w.agent(9000, "source-reader", "high", "high");
    w.helper("a", "source-reader", 1000, "task/standalone-S1", &["high"]);
    let out = w.told();
    assert_eq!(number(&out), "NUMBER 0 WORK 1");
    let apart = "## Of the maps and their research, not counted: 1\n";
    assert!(out.contains(apart), "{out}");
    w.helper("b", "source-reader", 1000, "task/standalone-S2", &["low"]);
    assert_eq!(number(&w.told()), "NUMBER 1 WORK 2");
}

// Catches a kind that leaves the figure by being put on the list alone, and one merely deleted, or come back since, taken as moved.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn a_map_kind_with_no_run_is_apart_only_where_it_moved() {
    const MOVED_AT: u64 = 1_798_570_678;
    let w = World::new("high-effort-moved");
    let file = |kind: &str| format!(".claude/agents/{kind}.md");
    let high = "---\neffort: high\n---\n";
    let (moved, gone, back) = (
        file("size-audit"),
        file("source-reader"),
        file("glyph-check"),
    );
    // not on the list, though the same commit takes it away
    let ours = file("fix-check");
    w.commit(
        9000,
        &[(&moved, high), (&gone, high), (&back, high), (&ours, high)],
    );
    let out = w.told();
    assert_eq!(number(&out), "NUMBER 4 WORK 0");
    assert!(out.contains("they have moved to the map project, 3 doubtful and counted.\n"));
    w.commit_at(MOVED_AT - 1, &[(&gone, "")]);
    w.commit_at(MOVED_AT, &[(&moved, ""), (&back, ""), (&ours, "")]);
    w.commit_at(MOVED_AT + 1, &[(&back, high)]);
    let out = w.told();
    assert_eq!(number(&out), "NUMBER 3 WORK 0");
    for said in [
        "## Of the maps and their research, not counted: 1\n",
        "0 not counted since all their runs were for the maps, 1 not counted since they have moved to the map project, 2 doubtful and counted.\n",
        "Doubtful, so counted: source-reader is on the list",
        "Doubtful, so counted: glyph-check is on the list",
    ] {
        assert!(out.contains(said), "{said}\n{out}");
    }
    // a move shows nothing of a setting that stands after it, and a run for other work counts a kind that moved
    let common = w.dir.join("repo/.git");
    assert!(set::moved(&common, set::MOVE).is_empty());
    w.helper("a", "size-audit", 1000, "HEAD", &["low"]);
    let out = w.told();
    assert_eq!(number(&out), "NUMBER 4 WORK 1");
    assert!(out.contains(" 2 doubtful and counted.\n"), "{out}");
}

// Catches a run of any kind in the map project's own folder counted as ours, and one of ours from before the two parted left out.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn the_map_projects_own_runs_are_in_no_figure() {
    let of = |folder: &str, from: f64| Run {
        kind: Some("rule-check".to_owned()),
        from,
        effort: Some("high".to_owned()),
        folder: folder.to_owned(),
        ..Run::default()
    };
    let told = |run: Run| {
        let span = (MAPS_AT.1 - 9.0, MAPS_AT.1 + 9.0);
        render(
            (&Kinds::new(), &BTreeSet::new()),
            (&[run], &[]),
            &str::to_owned,
            span,
        )
    };
    let (out, number) = told(of("-diagram--worktrees-b1", MAPS_AT.1));
    assert_eq!(number, "NUMBER 0 WORK 0\n");
    let said = "; 1 runs of the map project, in its own folder.";
    assert!(out.contains(said), "{out}");
    let before = told(of("-diagram--worktrees-b1", MAPS_AT.1 - 1.0));
    assert_eq!(before.1, "NUMBER 1 WORK 1\n");
    assert_eq!(told(of("-karo", MAPS_AT.1)).1, "NUMBER 1 WORK 1\n");
}

// Catches today's setting read for a moment gone by, and an agent deleted since, or not yet, taken as it is now.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn the_setting_is_that_of_the_end_of_the_stretch() {
    let w = World::new("high-effort-until");
    w.agent(9000, "judge", "high", "high");
    w.commit(
        6000,
        &[(".claude/agents/late.md", "---\neffort: high\n---\n")],
    );
    w.commit(
        3000,
        &[
            (".claude/agents/late.md", ""),
            (".claude/agents/judge.md", "---\neffort: low\n---\n"),
        ],
    );
    let common = w.dir.join("repo/.git");
    let at = |ago: u64| {
        let kinds = set::at(&common, secs(NOW - ago)).unwrap();
        let told = |(kind, set): (&String, &Set)| {
            let since = NOW - utc_ago(set.since);
            format!("{kind} {} {}", set.effort(), NOW - since)
        };
        kinds.iter().map(told).collect::<Vec<_>>()
    };
    assert_eq!(at(7000), ["judge high 9000"]);
    assert_eq!(at(5000), ["judge high 9000", "late high 6000"]);
    // its file is low and its row still high: the higher counts, and both are told
    assert_eq!(at(0), ["judge high 9000"]);
    let both = "| judge | low (its file), high (its row) |";
    assert!(w.told().contains(both));
    let why = set::at(&common, secs(NOW - 9001)).unwrap_err();
    assert!(why.starts_with("`staging` holds no commit"), "{why}");
}

// How many seconds before NOW `at` is.
#[expect(clippy::float_cmp, reason = "exact figures of a fixture")]
fn utc_ago(at: f64) -> u64 {
    (0..=9000).find(|ago| secs(NOW - ago) == at).unwrap()
}

// Catches a builder missed because its own file and row say `session`, the one that starts on Sonnet read by the other's knob, and a knob
// that is new passed over.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn a_builder_is_set_by_its_knobs() {
    let w = World::new("high-effort-builders");
    w.agent(9000, "builder", "session", "session");
    let knob = |d: &str| json!({"default": d, "why": format!("why {d}")});
    let knobs = json!({
        "builder-effort": knob("by-turns"), "sonnet-builder-effort": knob("medium"),
        "test-mends-effort": knob("high"), "new-effort": knob("max"), "builders": knob("7"),
    });
    let set = "[builder-effort]\nstate = \"low\"\nwhy = \"the GM | said\"\n";
    w.commit(
        8000,
        &[
            (".settings/knobs.json", &knobs.to_string()),
            (".settings/switches.toml", set),
        ],
    );
    let session = |model: &str, effort: &str| {
        [
            json!({"type": "agent-setting", "agentSetting": "builder"}),
            user(1000, "HEAD"),
            answer(model, Some(effort)),
        ]
    };
    w.transcript(
        &format!("{PROJECT}/o.jsonl"),
        &session("claude-opus-5-6", "high"),
    );
    w.transcript(
        &format!("{PROJECT}/s.jsonl"),
        &session("claude-sonnet-5-6", "low"),
    );
    let out = w.told();
    assert_eq!(number(&out), "NUMBER 3 WORK 2");
    let since = utc(NOW - 8000);
    for row in [
        format!("| builder | low | {since} | 1 | 1 | 1 | the GM \\| said |"),
        format!("| builder on Sonnet | medium (sonnet-builder-effort), high (test-mends-effort) | {since} | 0 | 0 | 1 | why high |"),
        format!("| new-effort | max | {since} | 0 | 0 | 0 | why max |"),
    ] {
        assert!(out.contains(&row), "{row}\n{out}");
    }
}

// Catches a run that tells no effort taken as not high in silence, the GM's own session counted as a builder, a transcript in two folders
// counted twice, one from outside the stretch, and another project's.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn each_run_of_ours_in_the_stretch_is_counted_once() {
    let w = World::new("high-effort-runs");
    w.agent(9000, "judge", "low", "low");
    w.helper("a", "judge", 1000, "HEAD", &[]);
    w.helper("early", "judge", 7201, "HEAD", &["high"]);
    w.helper("late", "judge", 0, "HEAD", &["high"]);
    let own = [
        json!({"type": "mode"}),
        started(500, Some("cli"), ""),
        answer("claude-opus-5-6", Some("high")),
    ];
    let copy = [
        json!({"type": "agent-setting", "agentSetting": "judge"}),
        user(900, ""),
    ];
    let mut long = copy.to_vec();
    long.extend((0..50).map(|_| answer("claude-opus-5-6", None)));
    long.push(answer("claude-opus-5-6", Some("low")));
    long.push(answer("claude-opus-5-6", Some("low")));
    long.push(answer("claude-opus-5-6", Some("high")));
    w.transcript("-karo/own.jsonl", &own);
    w.transcript("-karo/two.jsonl", &copy);
    w.transcript("-diagram/two.jsonl", &long);
    w.transcript("-karo/undated.jsonl", &own[..1]);
    w.transcript("-julie-medical/x.jsonl", &long);
    let out = w.told();
    assert_eq!(number(&out), "NUMBER 1 WORK 2");
    let held =
        out.contains("Runs at high: 1 of the 1 that tell their effort, 100.0%. 1 more tell none.");
    assert!(held, "{out}");
    let left =
        "Left out: 1 sessions of the GM's own, begun at a terminal, 1 of them at high; 0 runs of the map project";
    assert!(out.contains(left), "{out}");
}

// Catches a figure given over hours whose transcripts are gone, or with no history to tell the settings.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn no_number_stands_where_it_is_not_known() {
    let w = World::new("high-effort-cli");
    let none = w.cli(7200, 0);
    assert_eq!((none.code, none.stdout.as_str()), (1, ""));
    assert!(none
        .stderr
        .starts_with("high-effort: `staging` holds no commit"));
    w.agent(9000, "judge", "high", "high");
    let gone = w.cli(7200, 0);
    assert_eq!(gone.code, 1);
    assert!(gone
        .stderr
        .contains("no transcript is kept, so runs are missing"));
    assert!(!gone.stdout.contains("NUMBER"));
    w.helper("a", "judge", 1000, "HEAD", &["high"]);
    // written now by this machine's clock, long after the stretch
    let gone = w.cli(7200, 0);
    assert!(gone
        .stderr
        .contains("the transcripts still kept reach back to "));
    let file = "home/.claude/projects/-karo--worktrees-b1/s1/subagents/agent-a.jsonl";
    let file = std::fs::File::options()
        .write(true)
        .open(w.dir.join(file))
        .unwrap();
    let at = std::time::UNIX_EPOCH + std::time::Duration::from_secs(NOW - 7200);
    file.set_modified(at).unwrap();
    let out = w.cli(7200, 0);
    assert_eq!((out.code, out.stderr.as_str()), (0, ""));
    assert_eq!(number(&out.stdout), "NUMBER 1 WORK 1");
    let task = "specs/open/standalone-tasks/S1.md";
    w.commit(8000, &[(task, "---\nkind: local/map\n---\n")]);
    w.commit(7900, &[(task, "")]);
    w.agent(7800, "source-reader", "high", "high");
    w.helper("a", "source-reader", 1000, "task/standalone-S1", &["high"]);
    file.set_modified(at).unwrap();
    let out = w.cli(7200, 0);
    assert_eq!(number(&out.stdout), "NUMBER 1 WORK 1");
    let apart = "| source-reader | high |";
    assert!(out
        .stdout
        .split("## Of the maps")
        .nth(1)
        .unwrap()
        .contains(apart));
}

// Catches work at high that leaves the figure by losing its agent's name, two sorts of it told as one and one sort told as two, the same
// at low counted, and the GM's own session counted or passed over in silence.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn a_programs_session_with_no_agent_counts_by_its_first_words() {
    let w = World::new("high-effort-nameless");
    w.agent(9000, "judge", "low", "low");
    let put = |id: &str, by: Option<&str>, words: &str, effort: &str| {
        let rows = [
            started(900, by, words),
            answer("claude-opus-5-6", Some(effort)),
        ];
        w.transcript(&format!("{PROJECT}/{id}.jsonl"), &rows);
    };
    let sdk = Some("sdk-cli");
    put("low", sdk, "Judge the plan", "low");
    put("gm", Some("cli"), "Why is this slow", "high");
    let out = w.told();
    assert_eq!(number(&out), "NUMBER 0 WORK 1");
    let own = "Left out: 1 sessions of the GM's own, begun at a terminal, 1 of them at high;";
    assert!(out.contains(own), "{out}");
    assert!(!out.contains("Why is this slow"), "{out}");
    put("a", sdk, "Read /tmp/S1.md\nand rule | on it", "high");
    put("b", sdk, "Read /tmp/S2.md and rule | on it", "max");
    put("c", sdk, "Judge the plan", "high");
    put("d", None, "Say how", "xhigh");
    let out = w.told();
    assert_eq!(number(&out), "NUMBER 3 WORK 5");
    for said in [
        "| no agent: Read * and rule \\| on it | what each call asks | - | 2 | 2 | 2 | - |",
        "| no agent: Judge the plan | what each call asks | - | 1 | 1 | 2 | - |",
        "| no agent: Say how |",
        "Of these 5 runs, 0 are of agents and builders and 5 are sessions that a program started as no agent, 4 of those at high and 1 that",
    ] {
        assert!(out.contains(said), "{said}\n{out}");
    }
}

// Catches a session whose opening tells nothing left out of the figure, and the words of a list of parts not read.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn a_session_with_no_words_is_told_by_its_branch_or_folder() {
    let w = World::new("high-effort-wordless");
    w.agent(9000, "judge", "low", "low");
    let high = || answer("claude-opus-5-6", Some("high"));
    let parts = json!([{"type": "image"}, {"type": "text", "text": "Look at it"}]);
    let mut listed = user(900, "HEAD");
    listed["message"] = json!({"content": parts});
    w.transcript("-karo/a.jsonl", &[listed, high()]);
    w.transcript("-karo/b.jsonl", &[user(900, "task/standalone-S1"), high()]);
    w.transcript("-karo/c.jsonl", &[user(900, "HEAD"), high()]);
    let out = w.told();
    assert_eq!(number(&out), "NUMBER 3 WORK 3");
    for kind in [
        "Look at it",
        "no agent, on task/standalone-S1",
        "no agent, in -karo",
    ] {
        assert!(out.contains(kind), "{kind}\n{out}");
    }
}

// Catches a short read at high seen nowhere, one that set no effort or is from before it was kept told as "not high", and one of another hour.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn a_short_read_counts_by_the_effort_it_asked_for() {
    let w = World::new("high-effort-reads");
    w.agent(9000, "judge", "low", "low");
    w.helper("a", "judge", 1000, "HEAD", &["low"]);
    let agent = "home/.claude/projects/-karo--worktrees-b1/s1/subagents/agent-a.jsonl";
    let agent = std::fs::File::options()
        .write(true)
        .open(w.dir.join(agent))
        .unwrap();
    let then = std::time::UNIX_EPOCH + std::time::Duration::from_secs(NOW - 7200);
    agent.set_modified(then).unwrap();
    let mut lines = Vec::new();
    let mut add = |ago: u64, reader: &str, effort: Option<Value>| {
        let mut row = json!({"utc": utc(NOW - ago), "reader": reader, "models": {}});
        if let Some(effort) = effort {
            row["effort"] = effort;
        }
        lines.push(row.to_string());
        let file = w.dir.join("repo/.git").join(short_reads::FILE);
        put(&file, &lines.join("\n"));
        w.cli(7200, 0).stdout
    };
    let out = add(9000, "early", Some("high".into()));
    assert_eq!(number(&out), "NUMBER 0 WORK 1");
    let held = out.contains("Short reads: 0, 0 of them asked at high.");
    assert!(held, "{out}");
    assert!(out.contains("not known here: none."), "{out}");
    let _ = add(900, "asks", Some("medium".into()));
    let _ = add(900, "bug-origins", Some(Value::Null));
    let out = add(900, "older", None);
    assert_eq!(number(&out), "NUMBER 0 WORK 4");
    assert!(out.contains("not known here: bug-origins 1."), "{out}");
    assert!(out.contains("so not known: 1."), "{out}");
    let out = add(900, "asks", Some("high".into()));
    assert_eq!(number(&out), "NUMBER 1 WORK 5");
    let row = "| short read: asks | what each call asks | - | 1 | 1 | 2 | - |";
    assert!(out.contains(row), "{out}");
}

// Catches the runs of a session with a configuration folder of its own seen nowhere, and such a folder that cannot be read not told.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn the_runs_under_another_configuration_folder_count() {
    let w = World::new("high-effort-folders");
    w.agent(9000, "judge", "low", "low");
    let (other, gone) = (w.dir.join("other"), w.dir.join("gone"));
    let rows = [
        started(900, Some("sdk-cli"), "Judge the plan"),
        answer("claude-opus-5-6", Some("high")),
    ];
    let text = rows.iter().map(Value::to_string).collect::<Vec<_>>();
    let file = other.join("projects/-karo/a.jsonl");
    put(&file, &text.join("\n"));
    let open = std::fs::File::options().write(true).open(&file).unwrap();
    let then = std::time::UNIX_EPOCH + std::time::Duration::from_secs(NOW - 7200);
    open.set_modified(then).unwrap();
    let kept = json!({other.display().to_string(): {}, gone.display().to_string(): {}});
    put(
        &w.dir.join("repo/.git").join(folders::FOLDERS),
        &kept.to_string(),
    );
    let out = w.cli(7200, 0).stdout;
    assert_eq!(number(&out), "NUMBER 1 WORK 1");
    let said = format!(
        "Not read: the transcripts under {}/projects,",
        gone.display()
    );
    assert!(out.contains(&said), "{out}");
    assert_eq!(out.matches("Not read: ").count(), 1);
}
