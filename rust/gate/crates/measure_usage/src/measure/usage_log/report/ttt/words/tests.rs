use karo_os::tempdir::TempDir;

use super::super::look::Look;
use super::super::page::html;
use super::*;

fn lay(dir: &TempDir, file: File, text: &str) {
    let at = dir.join(file.at);
    std::fs::create_dir_all(at.parent().unwrap()).unwrap();
    std::fs::write(at, text).unwrap();
}

// Catches a word, an order or a color of the page that stands in the code still, so that changing it needs a build.
// Asserts REPORT_TO_GM_READS_ALONE.reworded_without_build.
#[test]
fn a_word_an_order_and_a_color_change_by_the_files_alone() {
    let dir = TempDir::new("ttt-words");
    let tree = dir.join("");
    let made = || {
        let mut files = Files::of(&tree, &dir.join("git"));
        let text = files.report("", sample(""));
        let look = Look {
            page: files.page(),
            ..Look::default()
        };
        assert!(files.notes.is_empty(), "{:?}", files.notes);
        (text.clone(), html(&text, &look))
    };
    let before = made();
    lay(
        &dir,
        WORDS,
        &WORDS.built_in.replace("What it took:", "Its cost:"),
    );
    lay(&dir, PAGE, &PAGE.built_in.replace("#8f4c00", "#123456"));
    let time = "  (\"time\", \"time\"),\n";
    let tokens = "  (\"tokens\", \"tokens, millions\"),\n";
    let turned = REPORT
        .built_in
        .replace(time, "")
        .replace(tokens, &format!("{tokens}{time}"));
    lay(&dir, REPORT, &turned.replace("As it was", "x"));
    let after = made();
    assert!(before.1.contains("<p>What it took:</p>") && before.1.contains("#8f4c00"));
    assert!(after.1.contains("<p>Its cost:</p>") && after.1.contains("#123456"));
    assert!(!after.1.contains("What it took") && !after.1.contains("#8f4c00"));
    assert_eq!(check(&tree), [""; 0]);
    // a step's words, and those of a key that the file lacks
    lay(&dir, WORDS, "[steps]\nbuild = \"making it\"\n");
    Files::of(&tree, &dir.join("git"));
    assert_eq!(pair("steps", "build"), Some(("making it", None)));
    assert_eq!(said("steps", "format"), "formatting");
    assert_eq!((pair("steps", "no"), said("no", "no")), (None, ""));
}

// Catches a file tried by `make ttt CHECK=1` whose fault is not said, and a built-in file that has one.
// Asserts REPORT_TO_GM_READS_ALONE.reworded_without_build.
#[test]
fn what_is_wrong_with_a_file_is_said() {
    let dir = TempDir::new("ttt-words");
    let tree = dir.join("");
    assert_eq!(check(&tree), [""; 0]);
    for file in [WORDS, REPORT, PAGE] {
        lay(&dir, file, file.built_in);
    }
    assert_eq!(check(&tree), [""; 0]);
    let words = WORDS.built_in.replacen("tool = ", "tol = ", 1);
    lay(&dir, WORDS, &format!("{words}\n[steps2]\nx = \"y\"\n"));
    lay(&dir, REPORT, "{{ macine }}{{ done }}");
    lay(&dir, PAGE, "{{ body ");
    let got = check(&tree);
    let at = ".settings/ttt/";
    assert_eq!(
        got[..2],
        [
            format!("{at}words.toml: [gaps] `tool` is missing"),
            format!("{at}words.toml: the program asks for no [gaps] `tol`")
        ]
    );
    assert_eq!(
        got[2],
        format!("{at}words.toml: the program asks for no [steps2] `x`")
    );
    assert_eq!(got[3], format!("{at}report.jinja: no field `macine`"));
    let held = got[4].starts_with(&format!("{at}page.jinja: syntax error"));
    assert!(held, "{got:?}");
    lay(&dir, WORDS, "no = ");
    assert_eq!(check(&tree).len(), 3);
}

// Found by the plan review of S3355. Catches a task that `STEP=` no longer finds once the heading of a task is worded another way.
// Asserts REPORT_TO_GM_READS_ALONE.reworded_without_build.
#[test]
fn a_task_is_found_whatever_its_heading_says() {
    let dir = TempDir::new("ttt-head");
    let tree = dir.join("");
    let head = "## {{ t.took }}: {{ t.name }}{%";
    assert!(REPORT.built_in.contains(head));
    lay(
        &dir,
        REPORT,
        &REPORT
            .built_in
            .replace(head, "## The task {{ t.name }} took {{ t.took }}{%"),
    );
    let mut files = Files::of(&tree, &dir.join("git"));
    let text = files.report("", sample(""));
    let of = |asked| super::super::text::form(&text, "p", (asked, false));
    let (task, step) = (of("S1").unwrap(), of("S1.1").unwrap());
    assert!(task.starts_with("## The task S1 took 1 min 0 s"), "{task}");
    assert!(step.starts_with("1. 1s 1t: x"), "{step}");
    assert!(of("S2").is_none());
    assert!(html(&text, &Look::default()).contains("<h2>The task S1 took "));
}

// Catches a key that the code names and the file has not, which prints nothing.
// Asserts REPORT_TO_GM_READS_ALONE.reworded_without_build.
#[test]
fn each_word_that_the_code_names_is_in_the_file() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/measure/usage_log/report");
    let mut files = vec![dir.join("ttt.rs")];
    let all = std::fs::read_dir(dir.join("ttt")).unwrap();
    files.extend(all.map(|e| e.unwrap().path()));
    files.retain(|f| f.extension().is_some_and(|e| e == "rs") && !f.ends_with("tests.rs"));
    let mut found = 0;
    for file in files {
        let text = std::fs::read_to_string(&file).unwrap();
        let text = text
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .replace("( ", "(");
        for part in text.split("(\"").skip(1) {
            let Some((table, rest)) = part.split_once("\", \"") else {
                continue;
            };
            let Some(all) = BUILT_IN.get(table) else {
                continue;
            };
            let key = rest.split('"').next().unwrap();
            let held = all.get(key).is_some();
            assert!(held, "{}: [{table}] `{key}`", file.display());
            found += 1;
        }
    }
    assert!(found > 100, "{found}");
}

// Catches a figure put at the wrong place or read back from it, and a text taken for a word that it is not.
// Asserts REPORT_TO_GM_READS_ALONE.reworded_without_build.
#[test]
fn a_text_is_known_by_the_key_of_its_word() {
    let earlier = put("waits", "earlier-for", &[("what", &"compiling")]);
    assert_eq!(earlier, "waiting for an earlier command to end: compiling");
    assert_eq!(
        held("waits", "earlier-for", "what", &earlier),
        Some("compiling")
    );
    assert_eq!(held("waits", "earlier-for", "no", &earlier), None);
    assert_eq!(held("waits", "earlier-for", "what", "compiling"), None);
    let two = put("checks", "stopped-two", &[("one", &"a"), ("two", &"b")]);
    let of = |name| held("checks", "stopped-two", name, &two);
    assert_eq!((of("one"), of("two")), (Some("a"), Some("b")));
    assert!(is("waits", "earlier", said("waits", "earlier")) && !is("waits", "earlier", &earlier));
    assert!(any("waits", &earlier) && !any("waits", "compiling"));
    assert_eq!(
        [several(1, "turn"), several(2, "turn")],
        ["1 turn", "2 turns"]
    );
    assert_eq!(several(3, "of-them-failed"), "3 of them failed");
    assert_eq!(
        [
            number("turn", "1 turn"),
            number("turn", "12 turns"),
            number("turn", "12")
        ],
        [Some("1"), Some("12"), None]
    );
    assert!(looks("looking up the builds") && !looks("running tests") && !looks("x"));
    assert!(
        tells("answers", "red", "* make x came back red after 2 s: y")
            && !tells("answers", "red", "make x: y")
    );
    // a figure that the program has not is left out, and a `{` that nothing closes is a letter
    assert_eq!(filled("a {no}b {c", &[("n", &1)]), "a b {c");
}

// Catches a word that the program could not fill, or not tell from another, passed by `make ttt CHECK=1`.
// Asserts REPORT_TO_GM_READS_ALONE.reworded_without_build.
#[test]
fn a_word_that_does_not_fit_its_figures_is_named() {
    let dir = TempDir::new("ttt-figures");
    let mut text = WORDS.built_in.to_owned();
    for (from, to) in [
        (
            "review = \"waiting for the plan review\"",
            "review = \"waiting for {it}\"",
        ),
        (
            "earlier-for = \"waiting for an earlier command to end: {what}\"",
            "earlier-for = \" {what} \"",
        ),
        ("run = \"waiting for a run to end\"", "run = 5"),
    ] {
        assert!(text.contains(from), "{from}");
        text = text.replace(from, to);
    }
    lay(&dir, WORDS, &text);
    let mut got = check(&dir.join(""));
    got.sort();
    let at = ".settings/ttt/words.toml: [waits]";
    let want = [
        format!("{at} `earlier-for` says nothing beside its figures"),
        format!("{at} `review` has no figure `{{it}}`"),
        format!("{at} `run` is no word"),
    ];
    assert_eq!(got, want);
}
