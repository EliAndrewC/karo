// A made-up tree whose bakery is the project worked on. Each case is a file of the tools' and what the script makes of it.

use std::path::Path;

use karo_gate_core::record::repo::git;
use karo_os::tempdir::TempDir;

use super::{cli, taken};

const LISTS: &[(&str, &str)] = &[
    (
        ".settings/split/sides.json",
        r#"{"factory": ["rust/", "Makefile", "run.sh", "flow.js"], "map project": ["icing/"]}"#,
    ),
    (".settings/split/by-hand.json", "[]"),
    (
        ".settings/split/words.json",
        r#"{"cakes": ["icing"], "own names": ["bakery"], "root": ["/bakery"]}"#,
    ),
    (".settings/split/branches.json", r#"{"branches": ["rising"]}"#),
    (
        ".settings/split/renames.toml",
        "[parts]\n\"icing/\" = \"{folders.top}/\"\n\"icing-check\" = \"{checks.top-most}\"\n\"refs/heads/rising\" = \"refs/heads/{branches.next}\"\n[whole]\n\"rising\" = \"{branches.next}\"\n",
    ),
    ("icing/a.rs", ""),
    ("rust/oven/Cargo.toml", "[package]\nname = \"oven\"\n\n[dependencies]\ntray = { path = \"../tray\" }\n"),
    ("rust/tray/Cargo.toml", "[package]\nname = \"tray\"\n"),
];

// The tree with the files `own` in it, its paths, and what the script says of it.
fn run(own: &[(&str, &str)], packages: &[&str]) -> (TempDir, Result<String, String>) {
    let tree = TempDir::new("split-taken");
    let mut files = Vec::new();
    for (path, text) in LISTS.iter().chain(own) {
        let at = tree.path().join(path);
        std::fs::create_dir_all(at.parent().unwrap()).unwrap();
        std::fs::write(at, text).unwrap();
        files.push((*path).to_owned());
    }
    let said = taken(tree.path(), &files, packages, true);
    (tree, said)
}

fn read(tree: &TempDir, path: &str) -> String {
    std::fs::read_to_string(tree.path().join(path)).unwrap()
}

// What the script makes of a function's body or a file of the tools', and what it says.
fn one(text: &str) -> (String, String) {
    let (tree, said) = run(&[("rust/oven/src/lib.rs", text)], &[]);
    (read(&tree, "rust/oven/src/lib.rs"), said.unwrap())
}

// Catches a string put where no call can stand, and one that is passed over.
#[test]
fn a_string_becomes_what_can_stand_in_its_place() {
    for (old, new) in [
        (
            r#"fn a() { f("icing/a.rs"); }"#,
            r#"fn a() { f(karo_project::text("{folders.top}/a.rs")); }"#,
        ),
        (
            r##"fn a() { re(r#"^icing/\d"#); }"##,
            r##"fn a() { re(karo_project::pattern(r#"^{folders.top}/\d"#)); }"##,
        ),
        (
            r#"fn a() { format!("refs/heads/rising..{b}") }"#,
            r#"fn a() { format!("refs/heads/{next}..{b}", next = karo_project::text("{branches.next}")) }"#,
        ),
        (
            r#"fn a() { writeln!(o, "{next} icing-check icing-check {}", b,) }"#,
            r#"fn a() { writeln!(o, "{next} {top_most} {top_most} {}", b, top_most = karo_project::text("{checks.top-most}")) }"#,
        ),
        (
            r#"fn a() { assert_eq!(b, "rising", "{next:?} rising/icing/a icing/b") }"#,
            r#"fn a() { assert_eq!(b, karo_project::text("{branches.next}"), "{next:?} rising/icing/a {top}/b", top = karo_project::text("{folders.top}")) }"#,
        ),
        (
            r#"fn a() { panic!("{top} icing/b") }"#,
            r#"fn a() { panic!("{top} {top_name}/b", top_name = karo_project::text("{folders.top}")) }"#,
        ),
        (
            r#"fn a() { if matches!(f("rising"), Some(_)) {} vec!["rising"]; v["rising"]; json!({"b": "icing/"}) }"#,
            r#"fn a() { if matches!(f(karo_project::text("{branches.next}")), Some(_)) {} vec![karo_project::text("{branches.next}")]; v["rising"]; json!({"b": karo_project::text("{folders.top}/")}) }"#,
        ),
        (
            "/* icing/ */ fn a<'a>() { ('\"', \"icing/\") } // \"icing/\"",
            "/* icing/ */ fn a<'a>() { ('\"', karo_project::text(\"{folders.top}/\")) } // \"icing/\"",
        ),
    ] {
        assert_eq!(one(old).0, new);
    }
}

// Catches a pattern, an attribute or a text of the compiler's made a call, which would not compile, and a why that is not said.
#[test]
fn a_string_that_must_be_written_out_is_left_and_told() {
    let pattern = "in a pattern that a value is matched with";
    for (text, why) in [
        (r#"fn a() { match b { "icing/" => 1 } }"#, pattern),
        (
            r#"fn a() { match b { "x" | "icing/" if c => 1 } }"#,
            pattern,
        ),
        (
            r#"fn a() { match b { Some("icing/") if c => 1 } }"#,
            pattern,
        ),
        (r#"fn a() { match b { A { c: "icing/" } => 1 } }"#, pattern),
        (r#"fn a() { if let a::Some("icing/") = b {} }"#, pattern),
        (r#"fn a() { matches!(b, "icing/") }"#, pattern),
        (r#"#[doc = "icing/"] fn a() {}"#, "in an attribute"),
        (r#"#![doc = "icing/"]"#, "in an attribute"),
        (
            r#"fn a() { concat!("icing/", "a") }"#,
            "read when the code is compiled",
        ),
        (
            r#"fn a() { json!({"icing/": 1}) }"#,
            "a field's name in `json!`",
        ),
        (r#"fn a() { f(b"icing/") }"#, "bytes and no text"),
        (
            r#"const fn a() -> &'static str { { "icing/" } }"#,
            "in a `const fn`, which runs when the code is compiled",
        ),
        (
            r#"impl A { const B: &str = "icing/"; }"#,
            "a constant of a type, which no `static` can be",
        ),
        (
            r#"const B: &str = "icing/"; fn a() { f("pub const B") }"#,
            "a constant that a check looks for in this file's text",
        ),
        (
            r#"const B: &[&[&str]] = &[&["icing/"]];"#,
            "a constant with a list inside a list",
        ),
        (
            r#"const B: (&[&str], u8) = (LIST, f("icing/"));"#,
            "a constant of a type that this script does not know",
        ),
        (
            r#"fn a() { f("icings") }"#,
            "no row of renames.toml names it",
        ),
        (
            r#"fn a() { f("/bakery/a") }"#,
            "no row of renames.toml names it",
        ),
        (
            r#"fn a() { re(r"T\d") }"#,
            "a lookup that reads a task's id, which needs the project told to it",
        ),
    ] {
        let (after, said) = one(text);
        assert_eq!(after, text);
        assert!(said.contains(&format!("({why})\n")), "{text}: {said}");
    }
}

// Catches a name of the code's own, or a message, listed for a hand to mend.
#[test]
fn what_the_count_excepts_is_left_and_not_told() {
    let text = "fn icing() { f(\"the icing dries in air\") }";
    let (after, said) = one(text);
    assert_eq!(after, text);
    assert!(said.contains(" 0 with a name left"), "{said}");
}

const LIB: &str = r#"mod b;
pub mod kept;
pub const TOP: &str = "icing/";
pub const ALL: &'static [&str] = &["icing/", "x"];
const TWO: [&str; 2] = [TOP, "y"];
static LATE: LazyLock<Regex> = LazyLock::new(|| re("icing/"));
static KEPT: Kept<[&str; 1]> = Kept::new(|| ["icing/"]);
const N: usize = 3;
fn c() {
    const TOP: &str = "icing/c";
    f(TOP, LATE, N);
    format!("{TOP:?} {TOP}");
    replace("{TOP}");
}
fn d() {
    f(self::TOP, TOP.len(), TOP.into(), ALL, &ALL[1..], a.TOP);
    let two = |x| TWO;
}
#[cfg(test)]
mod tests {
    use super::{ALL, TOP};
    fn t() { f(TOP, "icing/"); }
}
"#;
const LIB_AFTER: &str = r#"mod b;
pub mod kept;
pub static TOP: karo_project::Kept<&str> = karo_project::Kept::new(|| karo_project::text("{folders.top}/"));
pub static ALL: karo_project::Kept<Vec<&str>> = karo_project::Kept::new(|| vec![karo_project::text("{folders.top}/"), "x"]);
static TWO: karo_project::Kept<[&str; 2]> = karo_project::Kept::new(|| [*TOP, "y"]);
static LATE: LazyLock<Regex> = LazyLock::new(|| re(karo_project::text("{folders.top}/")));
static KEPT: Kept<[&str; 1]> = Kept::new(|| [karo_project::text("{folders.top}/")]);
const N: usize = 3;
fn c() {
    static TOP: karo_project::Kept<&str> = karo_project::Kept::new(|| karo_project::text("{folders.top}/c"));
    f(*TOP, LATE, N);
    format!("{TOP:?} {TOP}", TOP = *TOP);
    replace("{TOP}");
}
fn d() {
    f(*self::TOP, TOP.len(), (*TOP).into(), &**ALL, &ALL[1..], a.TOP);
    let two = |x| *TWO;
}
#[cfg(test)]
mod tests {
    use super::{ALL, TOP};
    fn t() { f(*TOP, "icing/"); }
}
"#;

// Catches a use missed, in another file or package too, and one of another constant of the same name changed.
#[test]
fn a_constant_is_made_when_it_is_asked_for_and_each_use_follows() {
    let b = "use crate::{ALL, TOP as HIGH};\npub const OWN: &str = crate::TOP;\nfn e() { f(HIGH, OWN); format!(\"{HIGH}\") }\n";
    let b_after = "use crate::{ALL, TOP as HIGH};\npub static OWN: karo_project::Kept<&str> = karo_project::Kept::new(|| *crate::TOP);\nfn e() { f(*HIGH, *OWN); format!(\"{HIGH}\", HIGH = *HIGH) }\n";
    let kept = "pub const TOP: &str = \"b\";\nfn e() { f(TOP) }\n";
    let tray = "fn e() { f(oven::TOP) }\n#[cfg(test)]\n#[path = \"held.rs\"]\nmod t;\n#[cfg(test)]\nmod u;\n";
    let test = "mod deep;\nfn e() { \"icing/\" }\n";
    let own = [
        ("rust/oven/src/lib.rs", LIB),
        ("rust/oven/src/b.rs", b),
        ("rust/oven/src/kept.rs", kept),
        ("rust/tray/src/lib.rs", tray),
        ("rust/tray/src/held.rs", test),
        ("rust/tray/src/held/deep.rs", test),
        ("rust/oven/src/tests.rs", test),
    ];
    let (tree, said) = run(&own, &["rust/oven"]);
    let said = said.unwrap();
    assert_eq!(read(&tree, "rust/oven/src/lib.rs"), LIB_AFTER);
    assert_eq!(read(&tree, "rust/oven/src/b.rs"), b_after);
    assert_eq!(read(&tree, "rust/oven/src/kept.rs"), kept);
    assert_eq!(
        read(&tree, "rust/tray/src/lib.rs"),
        tray.replace("oven", "*oven")
    );
    let manifest = read(&tree, "rust/oven/Cargo.toml");
    let line = "\n[dependencies]\nkaro_project = { path = \"../guard/shared/project\" }\ntray = ";
    assert!(manifest.contains(line), "{manifest}");
    assert!(!read(&tree, "rust/tray/Cargo.toml").contains("karo_project"));
    let counts = "     13      0  rust/oven\n      1      0  rust/tray\n";
    assert!(said.contains(counts), "{said}");
}

// Catches a constant changed though a use of it is fixed, by way of another constant too.
#[test]
fn a_constant_whose_use_is_fixed_stays() {
    let text = "const A: &str = \"icing/\";\nconst B: &str = A;\nfn c() {\n    match d {\n        B => 1,\n    }\n}\n";
    let (after, said) = one(text);
    assert_eq!(after, text);
    let why = "rust/oven/src/lib.rs:1: icing/ (a constant used at rust/oven/src/lib.rs:5 in a pattern that a value is matched with)";
    assert!(said.contains(why), "{said}");
}

// Catches names of a file that is no Rust passed over, and a test's names counted as the code's.
#[test]
fn what_is_left_is_counted_by_file_and_why() {
    let own = [
        ("Makefile", "a:\n\tcat icing/a.rs\n"),
        ("run.sh", "cat icing/a.rs\n"),
        ("flow.js", "f('icing/a.rs')\n"),
        ("rust/oven/a.json", "\"icing/a.rs\"\n"),
        (
            "rust/tray/src/lib.rs",
            "#[cfg(test)]\nmod t;\nfn a() { (\"icing/\", \"icing\") }\n",
        ),
        ("rust/tray/src/t.rs", "mod u;\nfn a() { \"icing/\" }\n"),
        ("rust/tray/src/t/u.rs", "fn a() { \"icing/\" }\n"),
    ];
    let (tree, said) = run(&own, &[]);
    let said = said.unwrap();
    for line in [
        "      1      5  all: 1 files changed, 5 with a name left, 1 of them both\n",
        "      1  in a make file, which has no reader of the settings yet\n         Makefile:2: icing/a.rs (",
        "      1  in a shell script, which has no reader of the settings yet\n         run.sh:1: ",
        "      1  in a workflow, which can read no file\n         flow.js:1: ",
        "      1  in a file of data\n         rust/oven/a.json:1: ",
        "      0      3  none\n",
    ] {
        assert!(said.contains(line), "{line}: {said}");
    }
    let made = "[package]\nname = \"tray\"\n\n[dependencies]\nkaro_project = { path = \"../guard/shared/project\" }\n";
    assert_eq!(read(&tree, "rust/tray/Cargo.toml"), made);
    // a package that has the reader is given no second one
    let files = [("rust/tray/src/lib.rs", "fn a() { f(\"icing/\") }")];
    let (tree, _) = run(&files, &[]);
    std::fs::write(tree.path().join("rust/tray/src/lib.rs"), files[0].1).unwrap();
    let all: Vec<String> = LISTS.iter().chain(&files).map(|f| f.0.to_owned()).collect();
    let said = taken(tree.path(), &all, &[], false).unwrap();
    assert!(said.ends_with("of them both\n"), "{said}");
    assert_eq!(read(&tree, "rust/tray/Cargo.toml"), made);
}

#[test]
fn a_package_that_is_none_and_lists_not_there_are_said() {
    let said = run(&[], &["rust/shelf"]).1;
    assert_eq!(said.unwrap_err(), "rust/shelf is no package's folder");
    let tree = TempDir::new("split-taken-none");
    std::fs::create_dir_all(tree.path().join(".settings/split")).unwrap();
    for (path, text) in &LISTS[..2] {
        std::fs::write(tree.path().join(path), text).unwrap();
    }
    let why = taken(tree.path(), &[], &[], false).unwrap_err();
    assert_eq!(why, ".settings/split/renames.toml could not be read");
}

fn said(words: &[&str]) -> (String, String, i32) {
    let words: Vec<String> = words.iter().map(|w| (*w).to_owned()).collect();
    let reply = cli(&words);
    (reply.stdout, reply.stderr, reply.code)
}

// Catches a tree with work in it changed, which git could then not undo.
#[test]
fn only_a_clean_tree_is_changed() {
    assert_eq!(said(&[""]).2, 2);
    let (tree, _) = run(&[], &[]);
    let at = tree.path().display().to_string();
    let bad = format!("split-names: {at}: no git tree, or one with changes not committed\n");
    assert_eq!(said(&[&at]), (String::new(), bad.clone(), 1));
    let run = |args: &[&str]| git(Path::new(&at), args);
    run(&["init", "-q"]);
    assert_eq!(said(&[&at]).1, bad);
    run(&["add", "-A"]);
    run(&[
        "-c",
        "user.name=a",
        "-c",
        "user.email=a@b",
        "commit",
        "-qm",
        "a",
    ]);
    let (stdout, _, code) = said(&[&at, "each", "rust/oven"]);
    assert_eq!((stdout.lines().count(), code), (2, 0), "{stdout}");
}
