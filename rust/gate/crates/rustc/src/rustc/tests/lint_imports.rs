// The unused imports `lint --fix` takes out itself (`lint/imports.rs`): only what every build setup that compiles the file calls unused.
// The messages are cargo's own shape, as `cargo clippy --message-format=json` wrote them for a library and its tests on 2026-12-30.

use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use super::fakes::{errs, says, world_of, Call};
use super::{calls, dispatch, two_crates, Ran};

const LIB: &str = "use std::collections::{BTreeMap, BTreeSet};\nuse std::rc::Rc;\n\nfn f() {}\n";

fn lib(root: &Path) -> PathBuf {
    root.join("rust/a/src/lib.rs")
}

fn fix(world: &crate::rustc::World) -> crate::Reply {
    dispatch(
        world,
        &["lint", "--fix", "--crate", "rust/a"].map(str::to_owned),
    )
}

// A compiled unit `name` that read `files`, its dep-info written under `root` as rustc writes it.
fn unit(root: &Path, name: &str, files: &[&str]) -> Value {
    let phony: String = files.iter().map(|f| format!("{f}:\n")).collect();
    let made = root.join(format!("lib{name}.rmeta"));
    let told = format!("{}: {}\n\n{phony}", made.display(), files.join(" "));
    std::fs::write(root.join(format!("{name}.d")), told).unwrap();
    json!({"reason": "compiler-artifact", "filenames": [made]})
}

// The diagnostic of the names at `names` in `file`, whose suggestion takes out `cuts`.
fn unused(file: &str, names: &[(usize, usize)], cuts: &[(usize, usize)]) -> Value {
    let span = |(from, to): &(usize, usize)| json!({"file_name": file, "byte_start": from, "byte_end": to, "expansion": null});
    let of = |all: &[(usize, usize)]| all.iter().map(span).collect::<Vec<_>>();
    json!({"reason": "compiler-message", "message": {
        "code": {"code": "unused_imports"},
        "spans": of(names),
        "children": [{"spans": []}, {"spans": of(cuts)}],
    }})
}

// `BTreeMap` and `BTreeSet`, the whole `use`; `BTreeSet` alone; `Rc`.
fn both() -> Value {
    unused("a/src/lib.rs", &[(23, 31), (33, 41)], &[(0, 44)])
}
fn set() -> Value {
    unused("a/src/lib.rs", &[(33, 41)], &[(31, 41), (22, 23), (41, 42)])
}
fn rc() -> Value {
    unused("a/src/lib.rs", &[(48, 59)], &[(44, 61)])
}

// Whether a call is one that asks each setup what it calls unused.
fn asks(c: &Call) -> bool {
    c.is("clippy", &["--message-format=json "])
}

// A fake cargo whose strict lint is red while the lib holds `held` and whose asking passes say `said`.
fn cargo(root: &Path, held: &'static str, said: Vec<Value>) -> impl Fn(&Call) -> Ran + Send + Sync {
    let lib = lib(root);
    move |c| {
        if asks(c) {
            let lines: String = said.iter().map(|v| format!("{v}\n")).collect();
            says(0, &lines)
        } else if c.is("clippy", &["json-render"])
            && std::fs::read_to_string(&lib).unwrap().contains(held)
        {
            errs(101, "error: unused import\n")
        } else {
            says(0, "")
        }
    }
}

// What the lint fix leaves of [`LIB`] where each asking pass says what `said` gives for the root.
fn left(held: &'static str, said: impl Fn(&Path) -> Vec<Value>) -> (crate::Reply, String) {
    let (root, ..) = two_crates();
    std::fs::write(lib(&root), LIB).unwrap();
    let done = fix(&world_of(&root, cargo(&root, held, said(&root))));
    (done, std::fs::read_to_string(lib(&root)).unwrap())
}

#[test]
fn an_import_goes_only_where_the_library_and_its_tests_both_call_it_unused() {
    // the tests use `BTreeMap`, so of the library's two only `BTreeSet` goes, by the suggestion that takes out it alone
    let (done, text) = left("BTreeSet", |root| {
        let file = ["a/src/lib.rs"];
        vec![
            both(),
            unit(root, "a-1", &file),
            set(),
            rc(),
            unit(root, "a-2", &file),
            rc(),
        ]
    });
    assert_eq!(done.code, 0, "{}", done.stderr);
    assert_eq!(text, "use std::collections::BTreeMap;\n\nfn f() {}\n");
    assert!(done.stdout.contains("clippy's machine fixes applied, the imports no build setup uses taken out of 1 file(s), then formatted, and the crate lints clean"), "{}", done.stdout);
}

#[test]
fn an_import_one_setup_still_uses_stays_and_the_crate_is_not_rolled_back() {
    let (root, ..) = two_crates();
    std::fs::write(lib(&root), LIB).unwrap();
    let file = ["a/src/lib.rs"];
    let said = vec![
        both(),
        rc(),
        unit(&root, "a-1", &file),
        unit(&root, "a-2", &file),
    ];
    let world = world_of(&root, cargo(&root, "BTreeSet", said));
    let done = fix(&world);
    assert_eq!(done.code, 1);
    assert_eq!(std::fs::read_to_string(lib(&root)).unwrap(), LIB);
    assert!(
        done.stderr
            .contains("(still red under -D warnings after the fixes: clippy exit 101)\n"),
        "{}",
        done.stderr
    );
    // each setup was asked once, with its lints as warnings: nothing to take out ends the asking
    let calls = calls(&world);
    let asked: Vec<_> = calls
        .iter()
        .filter(|c| c.contains("=json --manifest"))
        .collect();
    assert_eq!(asked.len(), 2);
    assert!(asked
        .iter()
        .all(|c| c.ends_with("-- --cap-lints warn --no-deps")));
}

#[test]
fn a_file_only_the_tests_compile_is_judged_by_the_tests_alone() {
    let (root, ..) = two_crates();
    let tests = root.join("rust/a/src/my tests.rs");
    std::fs::write(&tests, "use b;\nfn t() {}\n").unwrap();
    std::fs::write(lib(&root), LIB).unwrap();
    let said = vec![
        unit(&root, "a-1", &["a/src/lib.rs"]),
        unused("a/src/my tests.rs", &[(4, 5)], &[(0, 7)]),
        // rustc writes a space in a path as `\ `
        unit(&root, "a-2", &["a/src/lib.rs", "a/src/my\\ tests.rs"]),
        // a build script's artifact is no `.rmeta`
        json!({"reason": "compiler-artifact", "filenames": ["/x/build-script-build"]}),
    ];
    let (then, at) = (cargo(&root, "BTreeSet", said), tests.clone());
    let world = world_of(&root, move |c| {
        let used = std::fs::read_to_string(&at).unwrap().contains("use b");
        if used || asks(c) {
            then(c)
        } else {
            says(0, "")
        }
    });
    assert_eq!(fix(&world).code, 0);
    assert_eq!(std::fs::read_to_string(&tests).unwrap(), "fn t() {}\n");
    assert_eq!(std::fs::read_to_string(lib(&root)).unwrap(), LIB);
}

#[test]
fn a_file_another_crate_compiles_too_is_left() {
    // `rust/b` reads the file by a `#[path]`, as `lane_batch` does `lane_snapshot`'s, and is not asked
    let said = |root: &Path| vec![rc(), unit(root, "a-1", &["a/src/lib.rs"])];
    let (root, ..) = two_crates();
    std::fs::write(lib(&root), LIB).unwrap();
    let path = "#[path = \"../../a/src/lib.rs\"]\nmod theirs;\n";
    std::fs::write(root.join("rust/b/src/lib.rs"), path).unwrap();
    fix(&world_of(&root, cargo(&root, "Rc", said(&root))));
    assert_eq!(std::fs::read_to_string(lib(&root)).unwrap(), LIB);
    // with no such line the same words take it out
    assert!(!left("Rc", said).1.contains("Rc"));
}

#[test]
fn an_import_gone_that_leaves_another_unused_is_followed_by_that_one() {
    let (root, ..) = two_crates();
    std::fs::write(lib(&root), LIB).unwrap();
    let file = ["a/src/lib.rs"];
    let (first, second) = (
        vec![rc(), unit(&root, "a-1", &file)],
        vec![both(), unit(&root, "a-1", &file)],
    );
    let [one, two] = [first, second].map(|said| cargo(&root, "BTreeMap", said));
    let at = lib(&root);
    let world = world_of(&root, move |c| {
        if std::fs::read_to_string(&at).unwrap().contains("Rc") {
            one(c)
        } else {
            two(c)
        }
    });
    let done = fix(&world);
    assert_eq!(done.code, 0, "{}", done.stderr);
    assert_eq!(
        std::fs::read_to_string(lib(&root)).unwrap(),
        "\nfn f() {}\n"
    );
}

#[test]
fn what_is_not_known_of_a_setup_leaves_every_import() {
    let file = ["a/src/lib.rs"];
    // a unit whose dep-info is gone
    let (_, gone) = left("BTreeSet", |root| {
        let made = unit(root, "a-1", &file);
        std::fs::remove_file(root.join("a-1.d")).unwrap();
        vec![both(), made]
    });
    // an import a macro wrote, and one with no suggestion
    let (_, macros) = left("BTreeSet", |root| {
        let mut said = both();
        said["message"]["spans"][0]["expansion"] = json!({"span": {}});
        let bare = unused("a/src/lib.rs", &[(48, 59)], &[]);
        vec![said, bare, unit(root, "a-1", &file)]
    });
    assert_eq!([gone.as_str(), macros.as_str()], [LIB, LIB]);
}

#[test]
fn a_file_edited_while_the_setups_are_asked_is_left() {
    let (root, ..) = two_crates();
    std::fs::write(lib(&root), LIB).unwrap();
    let said = vec![both(), unit(&root, "a-1", &["a/src/lib.rs"])];
    let (at, then) = (lib(&root), cargo(&root, "BTreeSet", said));
    let edited = format!("// edited\n{LIB}");
    let text = edited.clone();
    let world = world_of(&root, move |c| {
        if asks(c) {
            std::fs::write(&at, &text).unwrap();
        }
        then(c)
    });
    assert_eq!(fix(&world).code, 1);
    assert_eq!(std::fs::read_to_string(lib(&root)).unwrap(), edited);
}
