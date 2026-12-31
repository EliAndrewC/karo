// What a script is called: by what it is, and never by words inside its text.

use super::super::script;
use super::*;

// The commands of the builder of S3156 (2026-12-30, its transcript of worktrees-light2), cut to the lines that named them wrongly.
const OF: &str = "/karo/.worktrees/light2/docs/process/TOOL_CALLS_BATCHED/measurements/2026-12-30/s3141-joined-turns";
const HEADS: &str = "cat > /tmp/s3156-w/heads.py <<'E'\nimport json,glob,os\nfor f in sorted(glob.glob(os.path.expanduser('~/.claude/projects/-karo--worktrees-b[0-9]*/*.jsonl'))):\n    print(open(f).read().find('THE TASK'))\nE\npython3 -I /tmp/s3156-w/heads.py";
const FIRST: &str = r"cat > /tmp/s3156-w/first.py <<'E'
# S3156: does the first turn of a builder already look for the code, by whether its prompt says the task's title? Read-only.
# usage: first.py <ISO since> [ISO until] [full]   finished builders of the pool trees
import json,re,sys,glob,os
OPENING=re.compile(r'docs/instructions/|make plan-section|specs/(open|closed)/|/tmp/|git (log|status)')
def edits(c): return 'old' in c or 'new' in c
for f in glob.glob(os.path.expanduser('~/.claude/projects/-karo--worktrees-*[0-9]/*.jsonl')): pass
E
cd /tmp/s3156-w; python3 -I first.py 2026-12-30T04:50; python3 -I first.py 2026-12-30T04:50 9 full > full.txt";
const MENDED: &str = "cd /tmp/s3156-w; sed -i 's/make builder-done/make builder-done T=/' first.py\ndate -u; python3 -I first.py 2026-12-30T04:50 > new.txt; diff old.txt new.txt";
const NAMED: &str = "running its own script `first.py`: does the first turn of a builder already look for the code, by whether its prompt says the task's title";

// THE FAULT OF 2026-12-31 (S3222): `16.2 s: reading the plan (first.py)` of a script that went through the transcripts, from a pattern in its
// text; and the same script called three things in one task. Catches a script named by a word of its text or of its command, and one with two names.
// Asserts TASK_USAGE_LOGGED.ttt_line_clear_alone, TASK_USAGE_LOGGED.ttt_told_one_way.
#[test]
fn a_script_is_told_as_the_script_it_is_and_by_one_name() {
    let pairs = format!("D={OF}; time python3 -I $D/pairs.py 2026-12-30T04:50 >old.txt; sed s/a/b/ $D/pairs.py > new.py; cat old.txt new.txt");
    let kept = "M=docs/process/TOOL_CALLS_BATCHED; cp /tmp/s3156-w/first.py $M/first.py; python3 -I $M/first.py 9 full | grep -c x";
    let calls =
        [HEADS, FIRST, MENDED, kept, &pairs, "bash odd/count.sh"].map(|c| at(0.0, 19.0, "Bash", c));
    let root = TempDir::new("ttt-scripts");
    let saved =
        "docs/process/TOOL_CALLS_BATCHED/measurements/2026-12-30/s3141-joined-turns/pairs.py";
    put(&root.join(saved), "#!/usr/bin/python3\n# S3141: the turns of finished builders that use nothing the turn before first showed. Read-only.\n");
    let files = [saved, "docs/b/pairs.py", "a/count.sh", "b/count.sh"].map(str::to_owned);
    let mut scripts = calls::scripts(&calls);
    scripts.saved = script::saved(&root, &files, &calls);
    // two of one name, and no folder of theirs in the command: which it was is not known
    assert_eq!(scripts.saved.len(), 1);
    let page = calls.each_ref().map(|c| {
        let why = why::why(c, (&scripts, &Helps::new()));
        calls::on_page(c, &why)
    });
    assert_eq!(
        page,
        [
            "running a script of its own (`heads.py`)",
            NAMED,
            NAMED,
            NAMED,
            "running the project's script `pairs.py`: the turns of finished builders that use nothing the turn before first showed",
            "running a script (`count.sh`)",
        ]
    );
    // an edit's command that runs it again is named by each, a quick one too
    let again = at(0.0, 4.2, "Bash", &MENDED.replace("cd /tmp", "true /tmp"));
    let why = why::why(&again, (&scripts, &Helps::new()));
    assert_eq!(
        calls::on_page(&again, &why),
        format!("saving the edits, and {NAMED}")
    );
    // what no words tell is not added
    assert_eq!(calls::on_page(&again, calls::unsaid()), "saving the edits");
    // the list of the turns has the same name, and a described command its own words
    let mut two = [calls[1].clone(), calls[1].clone()];
    two[0].id = "a".to_owned();
    two[1].id = "b".to_owned();
    two[1].description = "counting".to_owned();
    let names = script::names(&two, &scripts);
    assert_eq!(names.len(), 1);
    assert_eq!(names["a"], "running its own script `first.py`");
    // a row under the script's name keeps its whole command
    let agent = Agent {
        head: Head::Other,
        kind: String::new(),
        sid: String::new(),
        turns: vec![Turn {
            to: 19.0,
            ..Turn::default()
        }],
        calls: vec![calls[1].clone()],
    };
    let told = story::stretches(&agent, &[], &[], (&scripts, &Helps::new()));
    let name = whole::kept("`first.py`", FIRST);
    assert_eq!(told[0].shown(NAMED), NAMED.replace("`first.py`", &name));
    // beside other steps in one title there is room for its name alone
    assert_eq!(script::brief(NAMED), "running its own script `first.py`");
    assert_eq!(script::brief("reading the plan"), "reading the plan");
}

// Found by the plan review of S3222. Catches a script that the `Write` tool wrote told as one with no comment, and a command of several scripts
// told by the first alone, whose time is then read as all of the command's.
// Asserts TASK_USAGE_LOGGED.ttt_line_clear_alone.
#[test]
fn a_script_written_by_the_tool_has_its_comment_and_each_of_several_its_name() {
    let mut wrote = call("Write", "/tmp/w/b.py");
    wrote.wrote = "# S1: counts the tasks; by their kind. Read-only.\n".to_owned();
    let calls = [HEADS, FIRST].map(|c| call("Bash", c));
    let calls = [&calls[..], &[wrote]].concat();
    let scripts = calls::scripts(&calls);
    let told = |command: &str| {
        let one = call("Bash", command);
        calls::on_page(&one, &why::why(&one, (&scripts, &Helps::new())))
    };
    let b = "running its own script `b.py`: counts the tasks, by their kind";
    assert_eq!(told("python3 /tmp/w/b.py; python3 /tmp/w/b.py 9"), b);
    let two = told("cd /tmp/w; python3 heads.py; python3 b.py");
    let heads = "running a script of its own (`heads.py`)";
    assert_eq!(two, format!("{heads}; then {b}"));
    let title = format!("{heads}; then running its own script `b.py`");
    assert_eq!(script::brief(&two), title);
    // what else the command did stands beside a script's whole name
    let made = told("python3 /tmp/w/b.py; make task-list");
    assert!(made.starts_with(&format!("{b}; then ")), "{made}");
}

// Catches a comment that is no header, and a program in a command told by the words of its texts.
// Asserts TASK_USAGE_LOGGED.ttt_line_clear_alone.
#[test]
fn a_header_is_a_comment_and_a_program_s_texts_name_nothing() {
    for (text, want) in [
        (
            "#!/bin/bash\n# X_OK=\"a guard's escape\"\n# time both sides. More",
            Some("timing both sides"),
        ),
        (
            "\"\"\"The refusals by cause.\"\"\"",
            Some("the refusals by cause"),
        ),
        (
            "# the notes, counted per list: count.py <root> [<list>]",
            Some("the notes, counted per list"),
        ),
        ("import re\n# name to text with its comment\n", None),
        ("# PROCESS: A.b\n# usage: x y z\n# a note\nx = 1", None),
    ] {
        assert_eq!(script::header(text).as_deref(), want, "{text}");
    }
    for (program, want) in [
        (
            "\"\"\"cargo build\"\"\"\nfor l in open('/karo/.git/karo-events/a'): 'git log' in l",
            "reading figures out of files with a script",
        ),
        (
            "p='/karo/specs/a.md'; open(p,'w').write('cargo test')",
            "changing files by a script",
        ),
        (
            "print('make plan-section', \"git log\")",
            "working out figures with a script",
        ),
    ] {
        let one = call("Bash", &format!("python3 - <<'E'\n{program}\nE"));
        let got = why::why(&one, (&Scripts::new(), &Helps::new()));
        assert_eq!(got, want, "{program}");
    }
}

// Catches a measurement whose scripts read as a detour, a tool that measures told as a measurement, and a page that does not say whose time
// `the model` is.
// Asserts TASK_USAGE_LOGGED.ttt_line_clear_alone.
#[test]
fn the_page_says_what_the_model_s_time_is_and_which_task_is_a_measurement() {
    let itself = "This task is itself a measurement";
    let of = |kind: &str| {
        let w = known();
        let text = format!("---\nid: F494.T1\ntitle: a count\ntype: Measurement\nkind: {kind}\n---\nkind: docs/x\n");
        let root = w.dir.join("root");
        put_in(&root, "specs/closed/F494.T1.md", &text);
        git(&root, &utc(NOW - 500), &["add", "-A"]);
        git(&root, &utc(NOW - 500), &["commit", "-q", "-m", "x"]);
        w.full(&some_sizes)
    };
    let full = of("docs/tooling");
    let model = "A line that opens with `the model` is Claude thinking and writing";
    assert_eq!(full.matches(model).count(), 1);
    let (_, after) = full.split_once("> a count\n").unwrap();
    assert!(after.trim_start().starts_with(itself), "{after}");
    assert!(!of("local/tooling").contains(itself));
}
