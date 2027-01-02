// Tests of the projects worked on as the guards ask them, and of a call named by one name of each.

use std::path::Path;

use karo_os::tempdir::TempDir;
use serde_json::json;

use super::{Named, Worked};
use crate::protocol::{run, Answer, Event, Guard};

// Has this test's guards read a list of `karo`, `shop` and `idle`, the last not worked on, their paths and the folder that holds
// theirs in `top`.
fn world(top: &Path) -> TempDir {
    let dir = TempDir::new("worked-list");
    let top = top.display();
    let mut text = format!("shared = \"{top}/host\"\nfactory = \"karo\"\nother = \"shop\"\n");
    for name in ["karo", "shop", "idle"] {
        text += &format!("[projects.{name}]\npath = \"{top}/{name}\"\nfolder = \"{name}\"\n");
    }
    write(dir.path(), &text);
    karo_text::env::set("KARO_GUARD_TREE", dir.path());
    dir
}

fn write(top: &Path, text: &str) {
    std::fs::create_dir_all(top.join(".settings/project")).unwrap();
    std::fs::write(top.join(".settings/project/projects.toml"), text).unwrap();
}

// Catches a project that is listed and not worked taken for one that is, and a folder beside a project's whose name begins with its own.
// Asserts NO_MACHINE_PATH_IN_CODE.no_machine_constant.
#[test]
fn a_worked_project_alone_is_known_by_both_its_names() {
    let _dir = world(Path::new("/t43"));
    let worked = Worked::here();
    for place in ["/t43/shop/a", "/t43/host/shop/a"] {
        assert_eq!(worked.named(place).as_deref(), Some("/t43/shop/a"));
    }
    for place in [
        "/t43/host/setting/a",
        "/t43/host",
        "/t43/idle",
        "/t43/host/idle/a",
        "/t43/host/shopping/a",
        "/t43/host/shop/../setting/a",
    ] {
        assert_eq!(worked.named(place), None, "{place}");
    }
    for main in ["/t43/shop", "/t43/host/shop"] {
        assert_eq!(worked.names(main), ["/t43/shop", "/t43/host/shop"]);
    }
    assert_eq!(
        worked.names("/t43/shop/a"),
        ["/t43/shop/a", "/t43/host/shop/a"]
    );
    assert_eq!(worked.names("/t43/idle"), ["/t43/idle"]);
}

// Catches a broken list read in silence as one that works nothing, and a fixture that is no tree of the tools' told of a list.
// Asserts MISSING_SETTINGS_RECORD_SAID.never_read_as_unset.
#[test]
fn a_list_that_cannot_be_read_works_nothing_and_says_so() {
    let dir = TempDir::new("worked-broken");
    write(dir.path(), "shared = ");
    let of = || Worked::of(dir.path());
    assert!(of().broken.is_none() && of().named("/shop").is_none());
    std::fs::create_dir(dir.path().join("rust")).unwrap();
    std::fs::write(dir.path().join("rust/Cargo.toml"), "").unwrap();
    assert!(of().broken.is_some_and(|w| w.contains("projects.toml")));
    assert_eq!(of().names("/shop"), ["/shop"]);
    // a test told of no tree has no list
    assert!(Worked::here().list.is_none());
}

// Catches a call left with the name git does not use, before the container's remake (`shop`, its path a link) or after it (`karo`), a
// word that only holds a project's name renamed, and a file's new text touched.
// Asserts NO_MACHINE_PATH_IN_CODE.no_machine_constant.
#[test]
fn a_call_is_judged_by_the_name_git_gives() {
    let dir = TempDir::new("worked-call");
    let top = dir.path().canonicalize().unwrap();
    std::fs::create_dir_all(top.join("host/shop")).unwrap();
    std::os::unix::fs::symlink(top.join("host/shop"), top.join("shop")).unwrap();
    let _dir = world(&top);
    let at = |text: &str| text.replace('@', &top.to_string_lossy());
    for (typed, named) in [
        (
            "rm -rf @/host/karo/.worktrees/b1",
            "rm -rf @/karo/.worktrees/b1",
        ),
        (
            "cd \"@/host/karo\" && ls\nD=@/host/karo",
            "cd \"@/karo\" && ls\nD=@/karo",
        ),
        ("rm @/shop/a @/host/karo/b", "rm @/host/shop/a @/karo/b"),
        ("ls @/karo @/host/shop", "ls @/karo @/host/shop"),
        (
            "ls @/host/karo-old @/host/karo.md x@/host/karo",
            "ls @/host/karo-old @/host/karo.md x@/host/karo",
        ),
        (
            "ls @/idle @/host/idle @/host",
            "ls @/idle @/host/idle @/host",
        ),
    ] {
        let mut input = json!({"cwd": at("@/host/karo/x"), "tool_input": {"command": at(typed), "new_string": at(typed)}});
        let words = Named::of(&mut input);
        assert_eq!(input["cwd"], at("@/karo/x"));
        assert_eq!(input["tool_input"]["command"], at(named));
        assert_eq!(input["tool_input"]["new_string"], at(typed));
        words.typed(&mut input["tool_input"]);
        assert_eq!(input["tool_input"]["command"], at(typed));
    }
}

// Catches a guard that compares paths asked about the folder's name, and a guard's rewrite that changes a line it left alone: a heredoc's
// text, or the name a file tool read the file by.
// Asserts NO_MACHINE_PATH_IN_CODE.no_machine_constant.
#[test]
fn a_guard_reads_one_name_and_the_call_keeps_what_was_typed() {
    let _dir = world(Path::new("/t43"));
    let guard = Guard {
        name: "toy",
        events: &["PreToolUse"],
        matcher: "*",
        decide: |event, _| {
            let mut call = event.input["tool_input"].clone();
            let words = call.to_string();
            if words.contains("/t43/karo/kept") {
                return vec![Answer::Refuse("kept".to_owned())];
            }
            if let Some(text) = call["command"].as_str() {
                call["command"] = text.replace("tac", "cat").into();
            }
            vec![Answer::Rewrite(call)]
        },
    };
    let said = |call: serde_json::Value| {
        let input = json!({"tool_name": "Bash", "tool_input": call});
        let name = "PreToolUse".to_owned();
        run(&mut Event { name, input }, std::slice::from_ref(&guard))
    };
    assert_eq!(said(json!({"command": "rm /t43/host/karo/kept"})).code, 2);
    let back = |call| {
        let reply = said(call).stdout;
        let reply: serde_json::Value = serde_json::from_str(&reply).unwrap();
        reply["hookSpecificOutput"]["updatedInput"].clone()
    };
    let typed = "tac /t43/host/karo/a <<E\nsee /t43/host/karo/b\nE";
    let run = "cat /t43/karo/a <<E\nsee /t43/host/karo/b\nE";
    assert_eq!(back(json!({ "command": typed })), json!({ "command": run }));
    let file = json!({"file_path": "/t43/host/karo/a", "new_string": "b"});
    assert_eq!(back(file.clone()), file);
}

// Catches a call with a word that is no text broken as its names are read.
// Asserts MISSING_SETTINGS_RECORD_SAID.never_read_as_unset.
#[test]
fn a_word_that_is_no_text_is_left_as_it_is() {
    let _dir = world(Path::new("/t06"));
    let mut call = json!({"cwd": 5});
    Named::of(&mut call);
    assert_eq!(call, json!({"cwd": 5}));
}

// Catches a kept build that reads another tree's list than the one its mark names.
// Asserts MISSING_SETTINGS_RECORD_SAID.never_read_as_unset.
#[test]
fn a_kept_build_s_mark_names_its_tree() {
    let dir = world(Path::new("/t06m"));
    karo_text::env::set("KARO_GUARD_TREE", "/nowhere");
    let marked = format!("{}\n", dir.path().display());
    let worked = Worked::served(Some(&marked));
    assert_eq!(
        worked.named("/t06m/shop/a").as_deref(),
        Some("/t06m/shop/a")
    );
}
