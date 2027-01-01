// The short form that a model reads by default, a step of one piece, and a page that stands (S3231).

use super::super::told::{one_piece, short_clock};
use super::*;

fn cli_of(w: &World, args: &[&str]) -> Reply {
    w.ask(args, &some_sizes)
}

// A report of one task whose first step holds `parts`, bullets of seconds and words.
fn with_parts(parts: &[(f64, &str)]) -> String {
    let each = parts.iter().map(|(secs, said)| {
        let clock = short_clock(*secs);
        format!("  * {clock}: {said}{}\n", whole::took(*secs))
    });
    let secs = whole::took(9.0);
    format!(
        "## 9.0 s: S1 (x)\n\n{}\n\n* **9.0 s: a step** (1 turn){secs}\n{}",
        words::said("heads", "happened"),
        each.collect::<String>()
    )
}

// THE GM, 2026-12-31: "any time a series of bullet points are all individually under one second, then they get combined into a single bullet point with
// contents like `<time> s: <count> misc actions`".
// Catches a row of short steps told one by one, their times rounded before they are added, one alone or of a second joined, and one that failed
// hidden in a row.
// Asserts TASK_USAGE_LOGGED.ttt_text_short_unless_asked.
#[test]
fn short_steps_in_a_row_are_one_line() {
    let of = |parts: &[(f64, &str)]| {
        let said = text::form(&with_parts(parts), "x", ("S1.1", false)).unwrap();
        let (steps, _) = said.split_once("\nLeft out: ").unwrap();
        steps.split_once('\n').unwrap().1.to_owned()
    };
    let mut gm = vec![(4.8, "writing the edits")];
    gm.extend([(0.064, "x"); 17]);
    assert_eq!(
        of(&gm),
        " - 4.8s writing the edits\n - 1.1s 17 misc actions"
    );
    assert_eq!(of(&[(0.02, "a"), (0.02, "b")]), " - <0.1s 2 misc actions");
    assert_eq!(
        of(&[(0.9, "a"), (1.0, "b"), (0.3, "c")]),
        " - 0.9s a\n - 1.0s b\n - 0.3s c"
    );
    let failed = "running the tests (some failed)";
    assert_eq!(
        of(&[(0.5, "a"), (0.5, "b"), (0.4, failed), (0.3, "c")]),
        " - 1.0s 2 misc actions\n - 0.4s running the tests (some failed)\n - 0.3s c"
    );
}

// Catches a wording of a failure that a joined line would hide, a note under a step among them, and the edits that mend one taken for it.
// Asserts TASK_USAGE_LOGGED.ttt_text_short_unless_asked.
#[test]
fn no_failure_is_joined_however_it_is_worded() {
    let of = |said: &str| {
        let report = with_parts(&[(0.3, "a"), (0.2, said), (0.1, "b")]);
        text::form(&report, "x", ("S1.1", false)).unwrap()
    };
    for said in [
        "compiling the code (it found faults)",
        "compiling the code (it did not compile)",
        "compiling and running 9 tests (some did not compile)",
        "running the project's checks (the tests did not compile)",
        "running 9 tests (some failed)",
        "bringing the work onto staging (it conflicts with others' changes)",
        "running the project's checks; stopped: a guard refused the command",
        "running the project's checks; stopped before compiling, by what is not shown",
        "running the project's checks; its command ended in an error",
        "make x: no test ran, as the code or its tests did not compile",
        "make x: no test ran, a check before the tests found a fault",
        "make x came back red after 0.2 s: no",
        "make x never ran, the guard y refused it: no",
        "make x was cut off at its time limit after 0.2 s; its check went on",
    ] {
        let got = of(said);
        assert!(got.contains(said) && !got.contains("misc"), "{said}: {got}");
    }
    for said in [
        "fixing what did not compile",
        "starting or stopping the shared compile cache",
        "looking up what was run and refused before",
    ] {
        assert!(of(said).contains(" - 0.6s 3 misc actions\n"), "{said}");
    }
}

// Catches the sum of steps that overlapped told as if it were the clock's.
// Asserts TASK_USAGE_LOGGED.ttt_text_short_unless_asked.
#[test]
fn short_steps_side_by_side_say_that_their_times_are_added_up() {
    let took = whole::took(1.1);
    let mut report = with_parts(&[]) + &format!("  * 1.1 s, side by side:{took}\n");
    for _ in 0..2 {
        report += &format!("    * 0.9 s: a{}\n", whole::took(0.9));
    }
    let said = text::form(&report, "x", ("S1.1", false)).unwrap();
    let want = " - 1.1s, side by side:\n  - 1.8s 2 misc actions, their times added up\n";
    assert!(said.contains(want), "{said}");
}

// Catches a short step joined apart from its parts, a failure under one hidden, the steps' numbers and counts lost, and a joined step that cannot be
// asked for by its number.
// Asserts TASK_USAGE_LOGGED.ttt_text_short_unless_asked.
#[test]
fn joined_steps_keep_their_numbers_and_counts() {
    let step = |secs: f64, began: &str, under: &str| {
        let took = whole::took(secs);
        format!("* **{secs} s: a step** ({began}){took}\n{under}")
    };
    let part = |deep: &str| format!("{deep}* 0.2 s: a part{}\n", whole::took(0.2));
    let red = "  * `make x` came back red after 0.1 s: no\n";
    let report = [
        format!(
            "## 9.0 s: S1 (x)\n\n{}\n\n",
            words::said("heads", "happened")
        ),
        step(0.4, "1 turn, 1 compile", &(part("  ") + &part("    "))),
        step(0.3, "2 turns, 1 test run", ""),
        step(0.2, "1 turn", red),
        step(0.6, "1 turn, 1 compile that failed", ""),
        step(0.6, "1 turn", ""),
    ]
    .concat();
    let of = |asked: &str| {
        let said = text::form(&report, "x", (asked, false)).unwrap();
        said.split_once("Left out: ").unwrap().0.to_owned()
    };
    let steps = "1-2. 0.7s 3t 1c 1r: 2 misc actions\n3. 0.2s 1t: a step\n";
    let last = "4. 0.6s 1t 1c 1f: a step\n5. 0.6s 1t: a step\n";
    let first = of("");
    assert!(first.ends_with(&format!("{steps}{last}")), "{first}");
    let red = " - make x came back red after 0.1 s: no\n";
    let task = of("S1");
    assert!(task.ends_with(&format!("{steps}{red}{last}")), "{task}");
    let one = "1. 0.4s 1t 1c: a step\n - 0.2s a part\n  - 0.2s a part\n";
    assert_eq!(of("S1.1"), one);
}

// THE GM, 2026-12-31: "your restricted report should absolutely not include the full text of the commands".
// Catches a command's text, a list of what could have gone together, the machine's figures over all the tasks or a table of ranks in the short form,
// one of them missing from the full form, and a short form that does not say how to get the rest.
// Asserts TASK_USAGE_LOGGED.ttt_text_short_unless_asked.
#[test]
fn the_short_form_leaves_out_what_is_seldom_needed() {
    let ranked = "| each task | 10th percentile | middle |\n|---|---|---|\n| turns | 71 | 72 |\n";
    let table = format!("{} And more.\n\n{ranked}\n", words::said("heads", "ranked"));
    let report = table + &known().marked(&some_sizes);
    let of = |asked: &str, full: bool| text::form(&report, "x", (asked, full)).unwrap();
    let (short, full) = (of("", false), of("", true));
    for one in [
        words::said("heads", "ranked"),
        "| 71 | 72",
        words::said("heads", "busy"),
        words::said("heads", "turns"),
        words::said("heads", "alone"),
        "it could have gone with the turn before",
    ] {
        assert!(!short.contains(one) && full.contains(one), "{one}\n{short}");
    }
    for one in ["\nAnd more.\n", "\nTime that no step logged, "] {
        assert!(short.contains(one), "{one}\n{short}");
    }
    let rest = " All of it: make ttt TEXT=x FULL=1\n";
    assert!(short.ends_with(rest), "{short}");
    let (short, full) = (of("F494.T1", false), of("F494.T1", true));
    let command = "| builder-checks: kept output";
    assert!(full.contains(command) && !short.contains(command), "{full}");
    let rest = " All of it: make ttt TEXT=x STEP=F494.T1 FULL=1\n";
    assert!(short.ends_with(rest) && !full.contains("Left out: "));
    let long = whole::first("perl -e 'print 1'", 9);
    let cut = with_parts(&[(2.0, &long)]);
    let of = |full: bool| text::form(&cut, "x", ("S1", full)).unwrap();
    assert!(of(true).contains("print 1") && !of(false).contains("print 1"));
}

// THE GM, 2026-12-31: "if we actually genuinely do not have multiple different pieces to a thing, then it just doesn't get sub-bullets at all".
// Catches a step told again under itself, what the line under it alone said lost, and one with several pieces, or a group, told as one.
// Asserts TASK_USAGE_LOGGED.ttt_one_piece_one_line.
#[test]
fn a_step_of_one_piece_has_no_line_under_it() {
    let line = |secs: f64, said: &str| format!("  * 15.0 s{said}{}\n", whole::took(secs));
    let of = |title: &str, piece: &str| {
        let under = line(15.0, &format!(": {piece}"));
        one_piece(title, 15.0, &under).unwrap()
    };
    let ran = format!("running it ({})", whole::kept("`x.py`", "python3 x.py 1"));
    let more = format!("more: {ran}");
    for (title, piece, want) in [
        (
            "writing a script of its own",
            "the model writing the edits",
            "writing a script of its own, the model's own time",
        ),
        (
            "telling the session",
            "the model telling the session",
            "telling the session, the model's own time",
        ),
        ("running it (`x.py`)", &ran, &ran),
        ("running it", &ran, &ran),
        ("more", &ran, &more),
        ("more", "the model reading", "more: the model reading"),
    ] {
        assert_eq!(of(title, piece), want);
    }
    for under in [
        String::new(),
        line(15.0, ": a") + &line(15.0, ": b"),
        line(15.0, ", side by side:"),
        line(9.0, ": a"),
        "  * `make x`: 1 test ran\n".to_owned(),
    ] {
        assert_eq!(one_piece("a step", 15.0, &under), None, "{under}");
    }
}

// THE GM, 2026-12-31, of the page: "I don't want you to make any changes there".
// Catches a line of the page changed by what the text form alone needs, and a step or a list missing from it.
// Asserts TASK_USAGE_LOGGED.ttt_page_for_the_gm.
#[test]
fn the_page_holds_every_step_and_none_of_the_text_form_s_marks() {
    let look = look::Look::default();
    for w in [known(), two_builders()] {
        let full = w.marked(&some_sizes);
        let bare = whole::untimed(&full);
        let marks = ['\u{E004}', '\u{E005}'];
        assert!(full.contains(marks) && !bare.contains(marks));
        let page = page::html(&full, &look);
        assert_eq!(page, page::html(&bare, &look));
        let bullets = full.lines().filter(|l| l.trim_start().starts_with("* "));
        assert_eq!(page.matches("<li>").count(), bullets.count());
        for held in [words::said("heads", "busy"), words::said("heads", "turns")] {
            assert!(page.contains(held), "{held}");
        }
        assert!(!page.contains("misc actions"));
    }
}

// THE FAULT OF 2026-12-31T05:21Z: a builder's run of the same times wrote over the page that the GM was reading, which told other tasks then.
// Catches a page that stands written over, the same report given a second page, a second page whose text form is the first's, and the page given
// taken away as old.
// Asserts TASK_USAGE_LOGGED.ttt_page_never_written_over, REPORT_TO_GM_READS_ALONE.text_form_for_models.
#[test]
fn a_page_that_stands_is_never_written_over() {
    let tmp = TempDir::new("page-stands");
    let dir = tmp.path().join("pages");
    let given = |text: &str| {
        let forms = page::Forms {
            page: &format!("<p>{text}"),
            text,
        };
        page::put(&dir, ("ttt", "x"), &forms).unwrap()
    };
    let (at, name) = given("one");
    assert_eq!((&at, &name[..]), (&dir.join("ttt.x.html"), "ttt.x"));
    let long_ago = std::time::SystemTime::now() - std::time::Duration::from_secs(30 * 86_400);
    let file = std::fs::File::options().write(true).open(&at).unwrap();
    file.set_modified(long_ago).unwrap();
    assert_eq!(given("one"), (at.clone(), name.clone()));
    assert!(at.exists(), "the page given is taken away as old");
    file.set_modified(std::time::SystemTime::now()).unwrap();
    let second = (dir.join("ttt.x-2.html"), "ttt.x-2".to_owned());
    assert_eq!(given("two"), second);
    assert_eq!(given("two"), second);
    let text = |at| std::fs::read_to_string(at).unwrap();
    assert_eq!(
        (text(&at), text(&second.0)),
        ("<p>one".into(), "<p>two".into())
    );
    let form = |name: &str| page::kept(std::slice::from_ref(&dir), name).1.unwrap();
    assert_eq!((form(&name), form(&second.1)), ("one".into(), "two".into()));
}

// Catches a builder's page written where the GM's stand, one report given two pages by the command, and a page of the GM's that a builder's tree cannot
// read.
// Asserts TASK_USAGE_LOGGED.ttt_page_never_written_over, REPORT_TO_GM_READS_ALONE.text_form_for_models.
#[test]
fn a_builder_s_page_stands_in_its_scratch_and_the_gm_s_is_read_there_too() {
    let w = known();
    let tree =
        json!({"tree": w.dir.join("root"), "feature": "standalone", "tasks": ["S9"], "since": ""});
    let pool = json!({"trees": [tree]});
    put(&w.common().join("builder-pool.json"), &pool.to_string());
    let asked = || {
        let said = cli_of(&w, &[]).stdout;
        let at = said.trim_end().rsplit("file://").next().unwrap().to_owned();
        (PathBuf::from(at), page::both_forms(&said, "ttt"))
    };
    let (at, name) = asked();
    let scratch = "/standalone-s9-ttt/karo-ttt-pages";
    assert!(
        at.parent().unwrap().ends_with(&scratch[1..]),
        "{}",
        at.display()
    );
    assert_eq!(asked(), (at.clone(), name.clone()));
    let gm_s = w.common().join("karo-ttt-pages");
    assert!(!gm_s.exists());
    std::fs::create_dir(&gm_s).unwrap();
    for end in [".html", "-source.txt"] {
        let file = format!("{name}{end}");
        std::fs::rename(at.with_file_name(&file), gm_s.join(&file)).unwrap();
    }
    let form = cli_of(&w, &["--text", &name]).stdout;
    assert!(form.contains("F494.T1 ("), "{form}");
    let gone = cli_of(
        &w,
        &["--text", "ttt.2026-12-30T072000Z-to-2026-12-30T075000Z-2"],
    )
    .stderr;
    let want = "UNTIL=2026-12-30T07:50:00Z writes one";
    assert!(gone.contains(want), "{gone}");
}

// Catches a report whose page is written with no text form for a model.
// Asserts REPORT_TO_GM_READS_ALONE.text_form_for_models.
#[test]
fn a_page_with_no_text_form_is_not_written() {
    let tmp = karo_os::tempdir::TempDir::new("one-form");
    let dir = tmp.path().join("pages");
    let forms = |text| page::Forms { page: "<p>x", text };
    let of = ("usage-report", "today");
    let none = page::put(&dir, of, &forms(" \n")).unwrap_err();
    assert!(none.contains("make usage-report gave no text form") && !dir.exists());
    let (_, name) = page::put(&dir, of, &forms("x")).unwrap();
    assert_eq!(name, "usage-report.today");
}
