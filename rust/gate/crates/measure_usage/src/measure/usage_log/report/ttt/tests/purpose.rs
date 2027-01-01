// The words a command or a step is told in: what it was for, never its own text or its program.

use super::*;

// The purpose told of a command that gives none.
const UNSAID: &str = "running a program, what for is not said";

// Catches a command taken for another's work: a target named in a text it hands over, a check taken for a read.
// Asserts TASK_USAGE_LOGGED.ttt_told_one_way.
#[test]
fn what_a_call_was_for_is_read_from_its_command() {
    for (tool, command, want) in [
        ("Bash", "timeout 170 make builder-done T=S1", Kind::HandIn),
        ("Bash", "cd /b && make -s rust-test CRATE=x", Kind::Check),
        ("Bash", "make decide T=S1", Kind::Plan),
        ("Bash", "sed -i s/a/b/ src/a.rs", Kind::Write),
        ("Bash", "sed -i s/a/b/ specs/a.md", Kind::Plan),
        (
            "Bash",
            "cat > /karo/.git/karo-reports/a.md <<'E'\nmake builder-done\nE",
            Kind::Report,
        ),
        ("Bash", "tail --pid=3 -f /dev/null", Kind::Wait),
        ("Bash", "timeout 100 tail -f /dev/null; cat a", Kind::Wait),
        ("Bash", "make figures", Kind::Own),
        ("Bash", "grep -n x src/a.rs", Kind::Read),
        ("Bash", "make plan-section T=S1", Kind::Read),
        ("Bash", "cat <<<x", Kind::Read),
        ("Grep", "", Kind::Read),
        ("SendMessage", "", Kind::Review),
    ] {
        assert_eq!(calls::kind(&call(tool, command)), want, "{command}");
    }
    assert_eq!(
        calls::targets("make a; make b; make a && make $(x)"),
        ["a", "b"]
    );
    // THE FAULT OF 2026-12-30 (S3108): a check told as `make of`, from the words of a file that its command wrote
    for (command, want) in [
        (
            "printf 'the variables a make of the lane never inherits'; A=1 timeout 170 make x",
            vec!["x"],
        ),
        (
            "MSG=\"make of it\" make y; bash -c 'make z'",
            vec!["y", "z"],
        ),
        (
            "if make c; then time make d; fi; echo \"make no\"",
            vec!["c", "d"],
        ),
    ] {
        assert_eq!(calls::targets(command), want, "{command}");
    }
    assert_eq!(
        calls::runs("(make x; true) > log; r(){ A=1 ./go; }"),
        ["make x", "A=1 ./go"]
    );
    // what stands in quotes parts nothing, and a longer letter stands whole
    assert_eq!(
        calls::parts("a '\u{5c71};b' c|d \"e\n&\"&\u{5c71}"),
        ["a '\u{5c71};b' c", "d \"e\n&\"", "\u{5c71}"]
    );
    assert_eq!(
        calls::told(&call("Bash", "make a && make b")),
        "running `make a` and running `make b`"
    );
    let long = calls::told(&call("Bash", &format!("cd /b\npython3 {}", "x".repeat(80))));
    assert_eq!(long, format!("running `python3 {}...`", "x".repeat(52)));
}

// Catches a wait for a slot told as a compile, the cache's span told over a compile inside it, and a hand-in's step named as a check's.
// Asserts TASK_USAGE_LOGGED.ttt_told_one_way.
#[test]
fn a_step_has_its_own_name_and_an_unknown_one_says_so() {
    assert_eq!(
        name("base", "builder-checks"),
        "finding the commit to compare the change against"
    );
    assert_eq!(
        name("base", "builder-done"),
        "applying the change to the newest staging code"
    );
    assert_eq!(
        name("tick:root", "builder-done"),
        "closing the task: its file checked, moved to the finished ones and put in the lists"
    );
    assert_eq!(
        (name("new", "x"), waits("new", "x")),
        (
            "running `make x`, its part `new`".to_owned(),
            Waits::Unknown
        )
    );
    assert_eq!(
        steps::step("{\"ev\": \"Stop\", \"step\": \"build\"}").map(|s| s.0),
        None
    );
}

// Catches a short stretch lost with its seconds, one joined over the order, and a name that holds a command.
// Asserts TASK_USAGE_LOGGED.ttt_told_one_way.
#[test]
fn a_row_is_said_in_plain_words() {
    for (row, want) in [
        (
            "our own tool run by hand, its part `ties`",
            "running the project's tool by hand",
        ),
        ("compiling", "compiling"),
    ] {
        assert_eq!(short::plain(row), want, "{row}");
    }
    assert_eq!(
        name("ties", ""),
        "our own tool run by hand, its part `ties`"
    );
    assert_eq!(
        [0.4, 120.0, 115.0, 3700.0].map(short::brief),
        ["0s", "2m", "1m 55s", "1h 1m"]
    );
    let long = "x".repeat(61);
    for (lacking, want) in [
        (json!(["a", "b", "c", "d"]), "a; b; c and 1 more".to_owned()),
        (json!(["a", long]), format!("a; {}...", "x".repeat(60))),
    ] {
        let said = words::Files::default().report("top", json!({"lacking": lacking}));
        assert!(
            said.contains(&format!("(`make usage-fill`): {want}.")),
            "{said}"
        );
    }
}

// THE FAULT OF 2026-12-30 (S3059): 6 min of S2749 told as "running a script of its own", and "running the project's owed".
// Catches a command told by a name that does not say what it was for, a script's own text not looked at, and a comment read as a `make`.
// Asserts TASK_USAGE_LOGGED.ttt_told_one_way.
#[test]
fn a_command_is_told_by_what_it_was_for() {
    let wrote = [
        "cat > /tmp/b.sh <<'E'\nvalgrind $S/x\nE\nls",
        "cd /tmp; cat > c.py <<E; ls\nfor l in open(f): '\"tool_use\"' in l\nE\n",
        "cat > /tmp/cut.txt",
        "cat > /tmp/d.py <<'E'\nnever ended",
    ];
    let wrote = wrote.map(|c| call("Bash", c));
    let scripts = calls::scripts(&wrote);
    let root = TempDir::new("ttt-helps");
    let text = "# a: ## [x] no\nA = b:c\nodd-tool: dep ## [project] {internal} THE odd thing, told (S1)   [A=1]\n\t@x: ## [y] z\nplain: ## [tests] all\n";
    put(&root.join("scripts/make/a.mk"), text);
    let helps = helps(&root);
    assert_eq!(helps.len(), 2);
    assert_eq!(helps["plain"], "all");
    for (command, want) in [
        ("cargo build -p x", "compiling a trial copy of the code"),
        ("timeout 170 bash tests/hooks/x", "running tests by hand"),
        (
            "timeout 9 scripts/gates/karo-gate.sh x",
            "running the project's tool by hand",
        ),
        ("bash /tmp/b.sh", "running a script of its own (`b.sh`)"),
        (
            "python3 -I /tmp/c.py",
            "running a script of its own (`c.py`)",
        ),
        ("python3 /tmp/d.py", "running a script of its own (`d.py`)"),
        (
            "python3 - <<'E'\nprint(open(p).read())\nE",
            "reading figures out of files with a script",
        ),
        ("make help; ./x", "looking up what a project command does"),
        (
            "make owed",
            "looking up which reviews and checks are still to be done",
        ),
        (
            "make odd-tool && make help",
            "'make odd-tool' (the odd thing)",
        ),
        (
            "bash /tmp/b.sh # which no make target builds\n# make help",
            "running a script of its own (`b.sh`)",
        ),
        ("make unknown", "'make unknown'"),
        ("A=1 timeout 9 bash /x/go.sh", "running a script (`go.sh`)"),
        ("timeout 9 patch -p1", "changing files by a command"),
        ("timeout 9 ./trial.sh cold", "running a script (`trial.sh`)"),
        ("ls a", "reading and searching files"),
        (
            "bash /tmp/b.sh; python3 -c \"open(p)\"",
            "running a script of its own (`b.sh`)",
        ),
    ] {
        assert_eq!(
            short::called(&call("Bash", command), (&scripts, &helps)),
            want
        );
    }
    let named = "B=$(ls -t x | head -1); for k in a b; do $B split; done";
    assert_eq!(calls::beside_make(named).unwrap(), "$B split");
    assert_eq!(calls::beside_make("ls; timeout 9 make x | tail -1"), None);
}

// THE GM'S SEVEN POINTS OF 2026-12-30 (S3061): "six whole minutes just described as running a script of its own is not helpful, and is in
// fact deeply confusing". Catches a command whose purpose stands beside it told by its program, and words no reader could follow alone.
// Asserts TASK_USAGE_LOGGED.ttt_told_one_way.
#[test]
fn a_command_s_purpose_is_read_from_the_nearest_words() {
    let wrote = [
        "cat > /tmp/pull.py <<'E'\n# every `make decide` call, its output\nopen('/tmp/calls.json', 'w')\nE",
        "cat > /tmp/old.sh <<'E'\ntime $S/t-old/x; time $S/t-new/x\nE",
    ];
    let wrote = wrote.map(|c| call("Bash", c));
    let (scripts, helps) = (calls::scripts(&wrote), Helps::new());
    let of = |description: &str, said: &str, command: &str| {
        let one = Call {
            description: description.to_owned(),
            said: said.to_owned(),
            ..call("Bash", command)
        };
        why::why(&one, (&scripts, &helps))
    };
    assert_eq!(
        of("Timing the old tool.", "I'm lost in it", "x"),
        "timing the old tool"
    );
    for (said, want) in [
        (
            "It is faster. I\u{2019}m profiling again to see what remains.",
            "profiling again to see what remains",
        ),
        (
            "I'll split each pattern at its `*` once, when read.",
            UNSAID,
        ),
        ("Now I'll time the old one, then more", "timing the old one"),
        ("Next I will read the log; see", "reading the log"),
        // THE FAULT OF 2026-12-30 (S3083): this sentence named a wait of 229 s
        ("Restoring them comes first", UNSAID),
        (
            "I will now set out every last one of the many old figures there are here",
            UNSAID,
        ),
        // none a reader could follow alone, or that names no work
        ("I'm fixing both and rerunning", UNSAID),
        ("Calling the logger on that copy", UNSAID),
        (
            "Nothing is red. Done. I'm waiting for a build. 7 of 9 ran",
            UNSAID,
        ),
    ] {
        assert_eq!(of("", said, "x"), want, "{said}");
    }
    the_command_says_its_purpose(&of);
}

// What each command's own words give as its purpose, asked through `of`.
// ONE STEP: one table of commands and the purpose each is read as, asked in one loop
fn the_command_says_its_purpose(of: &dyn Fn(&str, &str, &str) -> String) {
    for (command, want) in [
        ("# old and new sides, on this tree\n./x", UNSAID),
        (
            "# S1: timing the two sides. More\n./x",
            "timing the two sides",
        ),
        (
            "# time both sides by turns, the old one first and then the new one after it\n./x",
            "timing both sides by turns, the old one first",
        ),
        (
            "python3 - <<'E'\n# count the refusals by cause\nE",
            "counting the refusals by cause",
        ),
        (
            "python3 /tmp/pull.py",
            "running its own script `pull.py`: every 'make decide' call, its output",
        ),
        (
            "sed s/a/b/ /tmp/old.sh > /tmp/o2.sh; bash /tmp/o2.sh",
            "running a script of its own (`o2.sh`)",
        ),
        (
            "python3 - <<'E'\nimport time\ntime = 3\nE",
            "working out figures with a script",
        ),
        (
            "cargo mutants x",
            "putting faults in, to see the tests catch them",
        ),
        (
            "time ./x; make how-sure",
            "timing how long the program takes",
        ),
        ("time make how-sure", "timing 'make how-sure'"),
        (
            "python3 - <<'E'\nresource.getrusage(before, after)\nE",
            "timing the old version against the new",
        ),
        (
            "make settled; make crate-users",
            "looking things up in the project's records",
        ),
        ("bash /tmp/old.sh", "running a script of its own (`old.sh`)"),
        ("cargo test -p x", "running tests by hand"),
        // a guard's escape is no purpose, in either form (the plan review of S3061)
        (
            "# NO_BRANCH_OK=\"a scratch clone's own develop\"\ncargo test",
            "running tests by hand",
        ),
        (
            "# SHELL_CHECK_OK: a scratch clone of mine\ncargo test",
            "running tests by hand",
        ),
        (
            "cargo build; time ./x",
            "compiling a trial copy of the code",
        ),
        ("(time timeout 170 make ttt)", "timing 'make ttt'"),
        (
            "OWN_BUILD=1 make ttt",
            "trying its changed 'make ttt' on the real project",
        ),
        (
            "./x > a; cmp old.txt new.txt",
            "comparing the old version's output with the new one's",
        ),
        ("find . -name x", "searching the files"),
        ("((n+1))", UNSAID),
    ] {
        assert_eq!(of("", "", command), want, "{command}");
    }
    assert_eq!(why::cut("one two three", 9), "one two...");
    assert!(
        !calls::writes("cd /tmp; cat > a.py <<'E'\nE")
            && calls::writes("cd /k; cat > a.py <<'E'\nE")
    );
    assert_eq!(
        ["standalone S1", "532 T48,T49", "odd"].map(called),
        ["S1", "F532.T48,T49", "odd"]
    );
}

// Catches a check told by a number, an edit told by the bare words for any edit, tests told as code, and a wait told as only waiting.
// Asserts TASK_USAGE_LOGGED.ttt_told_one_way.
#[test]
fn each_step_says_what_it_did_or_why_it_was_made() {
    let (test, wait) = (
        "make rust-test CRATE=\"rust/a rust/b rust/c\"",
        "make wait-reply FORM=plan-review",
    );
    let got = steps_of(
        &[
            ("Edit|src/a.rs", "", false),
            (test, "x: 18 ran", false),
            ("Edit|src/a/tests.rs", "", false),
            (test, "error: could not compile `x`", true),
            ("Edit|src/a.rs", "", false),
            (test, "rust-checks: test FAILED on rust/a", true),
            ("Edit|src/a/tests.rs", "", false),
            (
                test,
                "builder-checks: stopped before compiling - no test has run",
                true,
            ),
            ("Edit|src/a.rs", "", false),
            (test, "no test picked, and nothing built", false),
            ("Edit|src/a.rs", "", false),
            (
                "python3 - <<'E'\nopen('src/b.rs','w'); open('src/c.rs').write(x); d.mk\nE\ngo",
                "",
                false,
            ),
            (test, "kept output", false),
            ("Edit|docs/a.md", "", false),
            (wait, "BLOCKED", false),
            ("Edit|src/a.rs", "", false),
            ("make guard-messages", "fine", false),
            ("make guard-messages; ./go.sh", "", false),
            ("make rust-test; ./go.sh", "said nothing", false),
            ("make guard-messages SUITE=x", "fine", false),
        ],
        &[
            (18, "test", 0),
            (3, "build", 101),
            (5, "test", 101),
            (9, "check:md-size", 0),
        ],
    );
    let want = [
        "first version of the change",
        "running 18 tests",
        "adding tests",
        "compiling the code (it did not compile)",
        "fixing what did not compile",
        "compiling and running the tests (some failed)",
        "fixing what the tests found",
        "running the project's checks; stopped before compiling, by what is not shown",
        "fixing what the checks found",
        "compiling the code (no test covers the change, so none ran)",
        "more of the change",
        "changing files by a script",
        "running the project's checks (this code was tested before, so no test ran)",
        "writing up the change in the task's documents",
        "waiting for the plan review",
        "changes after the plan review",
        "looking which of the guards' messages need a review",
        "looking which of the guards' messages need a review",
        "running a script (`go.sh`)",
        "compiling and running the tests",
        "running a script (`go.sh`)",
        "running the project's checks",
    ];
    assert_eq!(got, want);
}

// THE GM, 2026-12-30 (S3108): "would the meaning of this item be clear to someone" who does not know our processes.
// Catches a row of the page that shows a command's own line and no purpose, and a make's own words lost to it.
// Asserts TASK_USAGE_LOGGED.ttt_told_one_way, TASK_USAGE_LOGGED.ttt_line_clear_alone.
#[test]
fn a_command_on_the_page_says_its_purpose_and_then_what_ran() {
    let page = |command: &str| calls::on_page(&call("Bash", command), "timing it");
    assert_eq!(
        page("timeout 170 python3 -I /tmp/a-turns2.py x > /tmp/o.txt"),
        "timing it (`a-turns2.py`)"
    );
    assert_eq!(
        page("timeout 60 /usr/bin/valgrind --tool=callgrind x"),
        "timing it (`valgrind`)"
    );
    assert_eq!(
        page("python3 - <<'E'\nprint(1)\nE"),
        "timing it (`python3`)"
    );
    assert_eq!(
        page("timeout 9 which valgrind perf"),
        "looking which programs are installed (`which`)"
    );
    assert_eq!(
        page("which valgrind; python3 -c x"),
        "timing it (`python3`)"
    );
    assert_eq!(page("bash -c $B"), "timing it");
    // the words that an edit puts in are not what it is for
    let edits = ["perl -0pi -e 's/a/cargo test/' x.rs", "sed -i 's/a/b/' x"];
    assert!(edits.iter().all(|e| calls::changes_files(e)));
    // a script's file has one name each time that it runs
    assert!(!calls::changes_files("timeout 9 perl /tmp/more.pl"));
    assert!(!calls::changes_files("sed -n 1,9p x") && !calls::changes_files("'"));
    assert_eq!(
        page("make rust-test CRATE=a"),
        "running tests (`make rust-test`)"
    );
}
