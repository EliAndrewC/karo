// The pages with a YAML error, over headers written here and a `develop` of a few commits.

use karo_os::iso::utc;
use karo_os::tempdir::TempDir;

use super::super::super::tests::{put, NOW};
use super::*;

fn page(fields: &str) -> String {
    format!("---\nid: S1\n{fields}---\n\n- a: b: c\n")
}

fn fields_of(text: &str) -> Vec<String> {
    fault(text).map(|f| f.fields).unwrap_or_default()
}

// Catches a colon counted that YAML takes, one passed over that it refuses, and any field but the title left out.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn what_yaml_refuses_counts_and_nothing_else() {
    for good in [
        "title: a plain one\n",
        "title: \"make: a target\"\n",
        "title: make:a target at 12:30\n",
        "title: a\nrule: 'serves A.one: it does'\n",
    ] {
        assert_eq!(fault(&page(good)), None, "{good}");
    }
    for (bad, fields) in [
        ("title: make: a target\n", vec!["title"]),
        ("title: a\nrule: serves A.one: it does\n", vec!["rule"]),
        ("title: a: b\nrule: c: d\n", vec!["title", "rule"]),
        ("title: `make x` fails\n", vec!["title"]),
        ("title: \"make x\" fails\n", vec!["title"]),
        ("title: a\n- b: c\n", vec!["title"]),
    ] {
        assert_eq!(fields_of(&page(bad)), fields, "{bad}");
    }
    let why = fault(&page("title: a: b\n")).unwrap().why;
    assert_eq!(why, "mapping values are not allowed in this context");
    let why = fault(&page("title: 'a\n")).unwrap().why;
    assert!(why.starts_with("while scanning a quoted scalar, "), "{why}");
}

// Catches the figure bettered by taking the header, its id or its title away.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn a_page_without_its_header_counts() {
    for none in ["", "# S1 a task\n", "---\nid: S1\ntitle: a\n"] {
        assert_eq!(fault(none).unwrap().why, "it has no header", "{none}");
    }
    assert_eq!(fields_of("---\ntitle: a\n---\n"), ["id"]);
    assert_eq!(fields_of(&page("title:\n")), ["title"]);
    for empty in ["---\n---\n", "---\n- a\n---\n"] {
        assert_eq!(fields_of(empty), ["id", "title"], "{empty}");
    }
    // a line of no field, and a key that is no word
    assert_eq!(fields_of("---\n- a\nid: S1\n---\n"), [NO_FIELD]);
    assert_eq!(fault(&page("title: a\n? [b]\n: c\n")), None);
}

// Catches another page of `specs/` taken for a task's.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn a_task_s_file_is_known_by_its_name() {
    let of = |name: &str| task_of(&format!("specs/open/x/{name}")).map(str::to_owned);
    for own in ["S12", "S12a", "F498.T06", "F498.T06a"] {
        assert_eq!(of(&format!("{own}.md")).as_deref(), Some(own));
    }
    for other in
        "plan.md T06.md S12.json F498.md F.T06.md Fa.T06.md F498.S6.md F498.x.md".split(' ')
    {
        assert_eq!(of(other), None, "{other}");
    }
}

struct World {
    dir: TempDir,
}

impl World {
    fn new(name: &str) -> Self {
        let dir = TempDir::new(name);
        karo_gate_core::ci::fixtures::held(dir.path(), &["-b", "develop"]);
        Self { dir }
    }

    // Commits to `develop`, `ago` seconds before NOW, the files `new` and the loss of `gone`, each from `specs/`.
    fn commit(&self, ago: u64, new: &[(&str, &str)], gone: &[&str]) {
        let specs = self.dir.join("specs");
        for path in gone {
            std::fs::remove_file(specs.join(path)).unwrap();
        }
        for (path, text) in new {
            put(&specs.join(path), text);
        }
        for args in [vec!["add", "-A"], vec!["commit", "-q", "-m", "x"]] {
            let mut cmd = std::process::Command::new("git");
            cmd.arg("-C").arg(self.dir.path());
            cmd.args(["-c", "user.name=t", "-c", "user.email=t@example.org"]);
            cmd.args(args);
            cmd.env("GIT_COMMITTER_DATE", format!("@{} +0000", NOW - ago));
            assert!(karo_os::spawn::output(&mut cmd).unwrap().status.success());
        }
    }

    fn cli(&self, since: u64, until: u64) -> Reply {
        let root = self.dir.path().display().to_string();
        let (since, until) = (utc(NOW - since), utc(NOW - until));
        let args = ["--root", &root, "--since", &since, "--until", &until];
        cli(&args.map(str::to_owned), NOW)
    }
}

// The file of the task `id` with the title `title`, and `more` lines in its header.
fn task(id: &str, title: &str, more: &str) -> String {
    format!("---\nid: {id}\ntitle: {title}\ntype: Lane\n{more}---\n\nthe task\n")
}

const TICK: &str = "verify: DONE. it runs\n";

// Catches a page read as it is now and not as it was at UNTIL, a task finished before the stretch counted, its stub put back or not,
// that task left out of all the closed pages, and a task filed in the stretch passed over.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn the_finished_tasks_of_a_stretch_are_read_at_its_end() {
    let w = World::new("yaml-errors");
    let open = |id: &str| format!("open/standalone-tasks/{id}.md");
    let closed = |id: &str| format!("closed/standalone-tasks/{id}.md");
    let bad = "make: it";
    w.commit(
        9000,
        &[
            (&open("S1"), &task("S1", bad, "")),
            (&open("S2"), &task("S2", "well", "")),
            (&open("S4"), &task("S4", bad, "")),
        ],
        &[],
    );
    let s4 = task("S4", bad, TICK);
    // its stub stands open for a while after it is finished
    w.commit(8000, &[(&closed("S4"), &s4)], &[]);
    w.commit(
        6000,
        &[
            (&closed("S1"), &task("S1", bad, TICK)),
            (&closed("S2"), &task("S2", "well", TICK)),
            (&open("S5"), &task("S5", bad, "")),
            (&open("S6"), &task("S6", "well", "")),
            (&closed("S7"), &task("S7", "filed and closed at once", TICK)),
        ],
        &[&open("S1"), &open("S2"), &open("S4")],
    );
    // mended after the stretch: the page showed the error at its end
    w.commit(1000, &[(&closed("S1"), &task("S1", "well", TICK))], &[]);
    let said = w.cli(7200, 3600);
    assert_eq!((said.code, said.stderr.as_str()), (0, ""));
    for line in [
        "\nS1: title: mapping values are not allowed in this context\n",
        "\nFinished: 1 of 3 with the error, 33.3%; the tasks with it by field: title 1; in the title alone 1\n",
        "\nFiled in the stretch, in no figure: 1 of 3 with the error, 33.3%",
        "\nOf those filed, still open at its end: 1 of 2 with the error, 50.0%",
        "\nOf the finished, marked withdrawn: none, so no percent\n",
        "\nAll closed pages at its end, older ones too, in no figure: 2 of 4 with the error, 50.0%",
        "\nNOT KNOWN, finished with no file of its own: 0 \n",
        "\nNUMBER 33.3 WORK 3\n",
    ] {
        assert!(said.stdout.contains(line), "{line}{}", said.stdout);
    }
    let now = w.cli(7200, 0).stdout;
    let held = now.contains("\nFinished: 0 of 3 with the error, 0.0%\n");
    assert!(held, "{now}");
}

// Catches a page with the error taken out of the figure by a `withdrawn` line, true or not, and a sound one that raises it.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn a_page_marked_withdrawn_counts_like_any_other() {
    let w = World::new("yaml-errors-withdrawn");
    let closed = |id: &str| format!("closed/standalone-tasks/{id}.md");
    let one = ("open/standalone-tasks/S9.md", &*task("S9", "a", ""));
    w.commit(9000, &[one], &[]);
    let (bad, gone) = ("make: it", "withdrawn: 2026-12-30: no need\n");
    w.commit(
        3000,
        &[
            (&closed("S1"), &task("S1", bad, "withdrawn: no\n")),
            (&closed("S2"), &task("S2", bad, gone)),
            (
                &closed("S3"),
                &task("S3", "well", "withdrawn: '2026-12-30: no need'\n"),
            ),
            (&closed("S4"), &task("S4", "well", TICK)),
        ],
        &[],
    );
    let out = w.cli(7200, 0).stdout;
    for line in [
        "\nS1: title: ",
        "\nS2: title, withdrawn: ",
        "\nOf the finished, marked withdrawn: 2 of 3 with the error, 66.7%",
        "\nNUMBER 50.0 WORK 4\n",
    ] {
        assert!(out.contains(line), "{line}{out}");
    }
}

// Catches a percent made of no tasks, and a stretch before `develop` began told as a good one.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn no_task_finished_gives_no_percent() {
    let w = World::new("yaml-errors-none");
    let one = ("open/standalone-tasks/S1.md", &*task("S1", "a", ""));
    w.commit(5000, &[one], &[]);
    let out = w.cli(3600, 0).stdout;
    assert!(out.contains("\nFinished: none, so no percent\n"), "{out}");
    assert!(out.ends_with("\nNUMBER 0.0 WORK 0\n"), "{out}");
    let early = w.cli(7200, 6000);
    assert_eq!((early.code, early.stdout.as_str()), (1, ""));
    assert!(early.stderr.contains("`develop` has no commit before "));
}

// Catches a feature's withdrawn task told when its feature closes and not when it was withdrawn itself.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn a_feature_s_task_is_closed_before_its_feature() {
    let w = World::new("yaml-errors-feature");
    let at = |home: &str| format!("{home}/F498.T01.md");
    let (open, done) = (
        "open/features/498-x/tasks",
        "open/features/498-x/tasks/closed",
    );
    w.commit(9000, &[(&at(open), &task("F498.T01", "a", ""))], &[]);
    let text = task("F498.T01", "a", "withdrawn: no need\n");
    w.commit(6000, &[(&at(done), &text)], &[&at(open)]);
    let moved = at("closed/features/498-x/tasks/closed");
    w.commit(3000, &[(&moved, &text)], &[&at(done)]);
    let told = |since, until| {
        let out = w.cli(since, until).stdout;
        out.contains("\nOf the finished, marked withdrawn: 0 of 1 with the error, 0.0%")
    };
    assert!(told(7200, 3600));
    assert!(!told(3600, 0));
}

// A feature's finished task is found by its feature's number; one with no file is not known. Catches either told as a good page.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn a_finished_task_with_no_file_is_not_known() {
    let w = World::new("yaml-errors-unknown");
    let list = "open/features/498-x/tasks.md";
    let own = "open/features/498-x/tasks/F498.T01.md";
    let t1 = task("F498.T01", "a: b", "");
    w.commit(
        9000,
        &[(list, "- [ ] T01 a\n- [ ] T02 b\n"), (own, &t1)],
        &[],
    );
    w.commit(3000, &[(list, "- [x] T01 a\n- [x] T02 b\n")], &[]);
    let said = w.cli(7200, 0);
    let (out, why) = (said.stdout, said.stderr);
    assert!(out.contains("\nF498.T01: title: "), "{out}");
    assert!(out.contains("no file of its own: 1 F498.T02\n"), "{out}");
    assert!(!out.contains("NUMBER"), "{out}");
    assert!(why.contains("1 of 2 finished tasks have no file"), "{why}");
    assert_eq!(said.code, 1);
}

// Catches a page that git gave no text of read as a sound one, and a stretch before `develop` began read for files.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn what_git_does_not_give_is_told() {
    assert!(files(Path::new("/nowhere"), "").unwrap().is_empty());
    let why = given(Some(&None), "a.md").unwrap_err();
    assert!(why.starts_with("git gave no text of "), "{why}");
    assert_eq!(given(Some(&Some("x".to_owned())), "a.md"), Ok("x"));
}
