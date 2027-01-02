// A task's file: what a good one says, each way it can be malformed, and the list no malformed one drops out of.

use super::super::lookup::{feature, At};
use super::*;
use karo_os::tempdir::TempDir;

const GOOD: &str = "---\nid: F498.T06\ntitle: the task's file: one parser\ntype: mechanism\nwaits-on: F498.T04, S118 F123\ntouches: rust/a, rust/b\nkind: mechanism/tooling\ncolor: red\n---\n\nThe rest.\n---\nmore\n";

fn faults(name: &str, text: &str) -> Vec<String> {
    read(name, text).unwrap_err()
}

#[test]
fn a_task_s_file_gives_its_fields_and_the_text_under_them() {
    // Asserts TASK_IS_ITS_OWN_FILE.header_fields_read.
    let task = read("F498.T06.md", GOOD).unwrap();
    assert_eq!(task.id, "F498.T06");
    assert_eq!(task.title, "the task's file: one parser");
    assert_eq!(task.work_type.as_deref(), Some("mechanism"));
    assert_eq!(task.waits_on, ["F498.T04", "S118", "F123"]);
    assert_eq!(task.touches, ["rust/a", "rust/b"]);
    // a field no tool knows is kept, no fault
    let other = |k: &str, v: &str| (k.to_owned(), v.to_owned());
    assert_eq!(
        task.others,
        [other("kind", "mechanism/tooling"), other("color", "red")]
    );
    assert_eq!(task.text, "The rest.\n---\nmore\n");
    // the least a file may say; an empty value is an absent one
    // a late note's own task has a letter after its host's number
    let late = "---\nid: S123a\ntitle: t\nwaits-on: S9a\n---\n";
    assert_eq!(read("S123a.md", late).unwrap().id, "S123a");
    let least = read("S123.md", "---\nid: S123\ntitle: t\ntype:\n---").unwrap();
    assert_eq!((least.work_type, least.text), (None, String::new()));
    // what is written reads back, a field of no value left out
    let made = written(&[("id", "S7"), ("title", "x"), ("type", "")], "Text.\n");
    assert_eq!(made, "---\nid: S7\ntitle: x\n---\n\nText.\n");
    assert_eq!(read("S7.md", &made).unwrap().text, "Text.\n");
}

#[test]
fn each_malformed_file_says_every_fault_it_has() {
    // Asserts TASK_IS_ITS_OWN_FILE.malformed_reported and TASK_IS_ITS_OWN_FILE.header_fields_read.
    for text in ["", "id: S1\n"] {
        assert_eq!(faults("S1.md", text), ["its first line is not `---`"]);
    }
    let endless = format!("---\nid: S1\n{}---\n", "a: b\n".repeat(HEADER_LINES));
    let none = format!("no line `---` ends its header within {HEADER_LINES} lines");
    assert_eq!(faults("S1.md", &endless), [none.as_str()]);
    assert_eq!(faults("S1.md", "---\nid: S1\n"), [none.as_str()]);
    // as many lines as a header may have
    let more = "a: b\n".repeat(HEADER_LINES - 2);
    assert!(read("S1.md", &format!("---\nid: S1\ntitle: t\n{more}---\n")).is_ok());
    assert_eq!(
        faults(
            "S1.md",
            "---\nid: S1\nprose here\n\nNote to all: x\n: y\n---\n"
        ),
        [
            "line 3 is not `key: value`: `prose here`",
            "line 4 is not `key: value`: ``",
            "line 5 is not `key: value`: `Note to all: x`",
            "line 6 is not `key: value`: `: y`",
        ]
    );
    assert_eq!(
        faults("S1.md", "---\ntype: a\ntype: b\n---\n"),
        ["the field `type` is given twice", "no `id`", "no `title`"]
    );
    let id = |id: &str| {
        faults(
            "S1.md",
            &format!("---\nid: {id}\ntitle: t\ntype: Lane\n---\n"),
        )
    };
    assert_eq!(id("S2"), ["`id: S2` is not the file's name, S1"]);
    for bare in ["1", "T118", "F498", "F498.T06.md", "498 T06"] {
        let want = format!("`id: {bare}` names no task: S123, or F498.T06 for a feature's");
        assert_eq!(id(bare), [want]);
    }
    let waits = "---\nid: S1\ntitle: t\ntype: Lane\nwaits-on: 118, T118, S3\n---\n";
    assert_eq!(
        faults("S1.md", waits),
        ["118", "T118"].map(|w| format!("`waits-on` names `{w}`: S118 is a standalone task, F123.T118 a feature's, F123 a feature"))
    );
}

#[test]
fn a_likely_misspelling_names_the_field_it_is_like() {
    // Asserts TASK_IS_ITS_OWN_FILE.header_fields_read.
    for (key, like) in [
        ("titel", "title"),
        ("Title", "title"),
        ("waits_on", "waits-on"),
        ("waits", "waits-on"),
        ("touch", "touches"),
        ("typ", "type"),
        ("ids", "id"),
    ] {
        assert_eq!(misspelled(key, &KNOWN), Some(like), "{key}");
    }
    for fine in ["title", "waits-on", "color", "benefit", "wa"] {
        assert_eq!(misspelled(fine, &KNOWN), None, "{fine}");
    }
}

// A list of each kind, from the tree and from its commit: a malformed file is in it with its fault, beside the good ones.
#[test]
fn a_list_holds_every_task_file_the_malformed_ones_with_their_faults() {
    // Asserts TASK_IS_ITS_OWN_FILE.malformed_reported.
    let d = TempDir::new("task-file-list");
    let put = |rel: &str, text: &str| {
        let path = d.join("specs").join(rel);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    };
    let good = |id: &str| format!("---\nid: {id}\ntitle: t\ntype: Lane\n---\n");
    put("open/features/498-x/spec.md", "# x\n");
    put(
        "open/features/498-x/tasks/01-t02.md",
        "- [ ] T02 a line's\n",
    );
    put("open/features/498-x/tasks/F498.T06.md", &good("F498.T06"));
    put("open/features/498-x/tasks/F497.T01.md", &good("F497.T01"));
    put("open/features/498-x/tasks/S9.md", &good("S9"));
    put(
        "open/features/498-x/tasks/closed/F498.T01.md",
        &good("F498.T01"),
    );
    put("open/features/498-x/tasks/notes.txt", "no task\n");
    put("open/standalone-tasks/123.md", &good("123"));
    put("open/standalone-tasks/F498.T07.md", &good("F498.T07"));
    put("open/standalone-tasks/S2.md", &good("2"));
    put("open/standalone-tasks/S3.md", &good("S3"));
    put("open/standalone-tasks/notes.md", "# Notes\n");
    put("closed/standalone-tasks/S1.md", &good("S1"));
    let who = ["-c", "user.name=t", "-c", "user.email=t@t"];
    let commit = [&who[..], &["commit", "-qm", "x"]].concat();
    for words in [&["init", "-q"][..], &["add", "-A"], &commit] {
        assert!(karo_os::testkit::git::run(&d.to_string_lossy(), words).ok());
    }
    let shown = |listed: Vec<Listed>| -> Vec<String> {
        let each = listed.iter().map(|l| {
            let said = match &l.task {
                Ok(task) => task.title.clone(),
                Err(faults) => faults.join("; "),
            };
            let folder = if l.open { "open" } else { "closed" };
            format!("{} {folder}: {said}", l.id())
        });
        each.collect()
    };
    let nameless = "its name is no task's id: S123.md, or F498.T06.md for a feature's";
    for at in [At::Tree(&d), At::Rev(&d, "HEAD")] {
        let home = feature(at, "498").unwrap();
        assert_eq!(
            shown(listed(at, Some(&home)).unwrap()),
            [
                &format!("01-t02 open: {nameless}"),
                "F497.T01 open: it is none of 498-x, whose folder it stands in",
                "F498.T06 open: t",
                "S9 open: it is none of 498-x, whose folder it stands in",
                "F498.T01 closed: t",
            ]
        );
        assert_eq!(ids(at, Some(&home)).unwrap(), ["F498.T06", "F498.T01"]);
        assert_eq!(ids(at, None).unwrap(), ["S2", "S3", "S1"]);
        assert_eq!(
            shown(listed(at, None).unwrap()),
            [
                &format!("123 open: {nameless}"),
                "F498.T07 open: it is none of the standalone tasks, whose folder it stands in",
                "S2 open: `id: 2` names no task: S123, or F498.T06 for a feature's",
                "S3 open: t",
                &format!("notes open: {nameless}"),
                "S1 closed: t",
            ]
        );
    }
    assert!(listed(At::Rev(&d, "none"), None).is_err());
    assert!(ids(At::Rev(&d, "none"), None).is_err());
    // a file that stands and cannot be read
    let gone = d.join("specs/open/standalone-tasks/S4.md");
    std::os::unix::fs::symlink(d.join("nowhere"), gone).unwrap();
    let unread = shown(listed(At::Tree(&d), None).unwrap());
    assert_eq!(unread[4], "S4 open: it cannot be read");
}

// Would catch: the task files of no feature asked of git, which lists the whole tree for no path and has every text of it read.
#[test]
fn no_feature_asks_git_nothing() {
    let asked = std::rc::Rc::new(std::cell::Cell::new(0));
    let seen = std::rc::Rc::clone(&asked);
    let was = karo_os::spawn::answering(Some(std::rc::Rc::new(
        move |_: &std::process::Command, _: &str| {
            seen.set(seen.get() + 1);
            Some(std::process::Output {
                status: std::process::ExitStatus::default(),
                stdout: Vec::new(),
                stderr: Vec::new(),
            })
        },
    )));
    let at = std::path::Path::new("/");
    assert!(listed_at(at, "main", &[]).is_empty());
    assert_eq!(asked.get(), 0);
    let home = Feature {
        name: "9-x".to_owned(),
        path: "specs/open/features/9-x".to_owned(),
        folder: Folder::Open,
    };
    assert_eq!(listed_at(at, "main", &[home]), [Vec::new()]);
    assert_eq!(asked.get(), 1);
    karo_os::spawn::answering(was);
}

// Would catch: an open task with no type, or one of no known type, passed as good after the move; a finished one refused for it, which
// would keep it from its folder; and any file refused for it before the move.
#[test]
fn an_open_task_of_the_new_layout_with_no_type_is_listed_with_that_fault() {
    // Asserts TASK_IS_ITS_OWN_FILE.type_owed and TASK_IS_ITS_OWN_FILE.malformed_reported.
    let d = TempDir::new("task-file-type");
    let put = |rel: &str, fields: &str| {
        let path = d.join("specs").join(rel);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        let id = rel.rsplit('/').next().unwrap().trim_end_matches(".md");
        std::fs::write(path, format!("---\nid: {id}\ntitle: t\n{fields}---\n")).unwrap();
    };
    let git = |words: &[&str]| {
        let who = ["-c", "user.name=t", "-c", "user.email=t@t"];
        assert!(karo_os::testkit::git::run(&d.to_string_lossy(), &[&who[..], words].concat()).ok());
    };
    let faulty = |listed: Vec<Listed>| -> Vec<String> {
        let all = listed.into_iter();
        all.filter_map(|l| Some(format!("{}: {}", l.id(), l.task.as_ref().err()?.join("; "))))
            .collect()
    };
    let standalone = "open/standalone-tasks";
    put(&format!("{standalone}/S1.md"), "");
    put(&format!("{standalone}/S2.md"), "type: Hook, lane\n");
    put(&format!("{standalone}/S3.md"), "verify: DONE. seen\n");
    put(&format!("{standalone}/S4.md"), "withdrawn: a copy\n");
    put(&format!("{standalone}/S5.md"), "verify: to be run\n");
    put("closed/standalone-tasks/S6.md", "");
    put("open/features/499-y/tasks/F499.T01.md", "type: Other\n");
    put("open/features/499-y/tasks/F499.T02.md", "type: Map\n");
    put("open/features/499-y/tasks/closed/F499.T03.md", "");
    git(&["init", "-q"]);
    git(&["add", "-A"]);
    git(&["commit", "-qm", "x"]);
    let none = work_type::named("").unwrap_err();
    let other = work_type::named("Other").unwrap_err();
    let own = [format!("F499.T01: {other}")];
    for at in [At::Tree(&d), At::Rev(&d, "HEAD")] {
        assert_eq!(
            faulty(listed(at, None).unwrap()),
            [format!("S1: {none}"), format!("S5: {none}")]
        );
        let home = feature(at, "499").unwrap();
        assert_eq!(faulty(listed(at, Some(&home)).unwrap()), own);
    }
    let homes = [feature(At::Tree(&d), "499").unwrap()];
    let both = listed_at(&d, "HEAD", &homes);
    assert_eq!(
        both.into_iter().map(faulty).collect::<Vec<_>>(),
        [own.to_vec()]
    );
}

// Would catch: every standalone task parsed again where a branch moved by one, a file that went from one folder to the other read as it
// stood in the first, its text being the same, and a text git did not give kept as the file's own.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_moved_branch_has_the_moved_task_alone_parsed_again() {
    use crate::features::tasks::listed::LIST_FROM;
    use std::process::{Command, ExitStatus, Output};
    use std::sync::Arc;
    let clone = karo_os::testkit::clone_at("task-file-parsed");
    let root: &Path = &clone;
    let git = |args: &[&str]| {
        let who = ["-c", "user.name=t", "-c", "user.email=t@t"];
        let args = [&who[..], args].concat();
        let done = Command::new("git").arg("-C").arg(root).args(args).output();
        let done = done.unwrap();
        assert!(done.status.success());
        String::from_utf8(done.stdout).unwrap().trim().to_owned()
    };
    let put = |rel: &str, text: &str| {
        let path = root.join(rel);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
        git(&["add", "-A"]);
        git(&["commit", "-qm", rel]);
    };
    let (open, closed) = (
        "specs/open/standalone-tasks",
        "specs/closed/standalone-tasks",
    );
    let text = |i: usize, title: &str| format!("---\nid: S{i}\ntitle: {title}\ntype: Lane\n---\n");
    std::fs::create_dir_all(root.join(open)).unwrap();
    for i in 1..=LIST_FROM + 2 {
        std::fs::write(root.join(format!("{open}/S{i}.md")), text(i, "a task")).unwrap();
    }
    put(&format!("{closed}/S900.md"), &text(900, "a task"));
    let id = || git(&["rev-parse", "HEAD"]);
    let read = |rev: &str| {
        let found = standalone(root, rev).unwrap();
        let as_listed = listed(At::Rev(root, rev), None).unwrap();
        let own: Vec<_> = found.iter().map(|f| f.as_ref().clone()).collect();
        assert_eq!(own, as_listed);
        found
    };
    let anew = |was: &[Arc<Listed>], now: &[Arc<Listed>]| -> Vec<String> {
        let had = |f: &&Arc<Listed>| !was.iter().any(|w| Arc::ptr_eq(w, f));
        now.iter().filter(had).map(|f| f.path.clone()).collect()
    };
    let first = read(&id());
    assert_eq!(anew(&first, &read(&id())), Vec::<String>::new());
    put(&format!("{open}/S7.md"), &text(7, "another title"));
    let second = read(&id());
    assert_eq!(anew(&first, &second), [format!("{open}/S7.md")]);
    std::fs::remove_file(root.join(format!("{open}/S8.md"))).unwrap();
    put(&format!("{closed}/S8.md"), &text(8, "a task"));
    let third = read(&id());
    assert_eq!(anew(&second, &third), [format!("{closed}/S8.md")]);
    // a file whose text git does not give is parsed as one with none, and asked again
    put(&format!("{open}/S9.md"), &text(9, "one more title"));
    let mute = |cmd: &Command, _: &str| {
        let batch = cmd.get_args().any(|a| a == "cat-file");
        batch.then(|| Output {
            status: ExitStatus::default(),
            stdout: Vec::new(),
            stderr: Vec::new(),
        })
    };
    let before = karo_os::spawn::answering(Some(std::rc::Rc::new(mute)));
    let cut = standalone(root, &id());
    karo_os::spawn::answering(before);
    let own = |files: &[Arc<Listed>]| files.iter().find(|f| f.id() == "S9").unwrap().task.is_ok();
    assert!(cut.is_err() || !own(&cut.unwrap()));
    assert!(own(&read(&id())));
    // one filed with no type is held to it here too
    let untyped = format!("{open}/S901.md");
    put(&untyped, "---\nid: S901\ntitle: t\n---\n");
    let found = read(&id());
    assert!(found.iter().any(|f| f.id() == "S901" && f.task.is_err()));
}

// Would catch a header GitHub shows as a YAML error, and a quoted value that a reader gets back with its quotes or changed.
// Asserts TASK_IS_ITS_OWN_FILE.form_refused.
#[test]
fn a_value_yaml_would_refuse_is_written_quoted_and_read_back() {
    let values = [
        ("a: b", "'a: b'"),
        ("ends:", "'ends:'"),
        ("`make x` fails", "'`make x` fails'"),
        ("the GM's: words", "\"the GM's: words\""),
        ("a #2", "'a #2'"),
        ("- a", "'- a'"),
        ("\"a\" or \"b\"", "'\"a\" or \"b\"'"),
        ("a:b, c#d", "a:b, c#d"),
    ];
    for (value, line) in values {
        let file = written(&[("title", value)], "");
        assert_eq!(file, format!("---\ntitle: {line}\n---\n\n"));
        assert_eq!(split(&file).unwrap().0, [("title", value)]);
    }
    let both = written(&[("title", "it's: \"x\"")], "");
    assert_eq!(split(&both).unwrap().0, [("title", "it\u{2019}s: \"x\"")]);
    assert_eq!(unquoted("\"a\" or \"b\""), "\"a\" or \"b\"");
    // a search for the whole line finds it in a file of either day
    assert_eq!(forms("watch: a: b"), ["watch: a: b", "watch: 'a: b'"]);
    assert_eq!(forms("watch: a"), ["watch: a"]);
}

// Would catch: an open task with no type passed as good where many standalone tasks are read by one listing.
#[test]
fn many_standalone_tasks_are_each_held_to_a_type() {
    // Asserts TASK_IS_ITS_OWN_FILE.type_owed and TASK_IS_ITS_OWN_FILE.malformed_reported.
    let d = TempDir::new("task-file-many");
    let home = d.join("specs/open/standalone-tasks");
    std::fs::create_dir_all(&home).unwrap();
    for i in 1..=crate::features::tasks::listed::LIST_FROM {
        let kind = if i == 1 { "" } else { "type: Map\n" };
        let text = format!("---\nid: S{i}\ntitle: t\n{kind}---\n");
        std::fs::write(home.join(format!("S{i}.md")), text).unwrap();
    }
    let git = |words: &[&str]| {
        let who = ["-c", "user.name=t", "-c", "user.email=t@t"];
        assert!(karo_os::testkit::git::run(&d.to_string_lossy(), &[&who[..], words].concat()).ok());
    };
    git(&["init", "-q"]);
    git(&["add", "-A"]);
    git(&["commit", "-qm", "x"]);
    let all = standalone(&d, "HEAD").unwrap();
    let faulty = all.iter().filter(|f| f.task.is_err()).map(|f| f.id());
    assert_eq!(faulty.collect::<Vec<_>>(), ["S1"]);
}
