// Would catch a wish of the GM's left out because its file quotes them in another form, and one said that is young, designated, held, in a tree or
// no wish at all.

use std::path::Path;

use karo_lane::pool_hold::{self, designated};
use karo_os::tempdir::TempDir;

use super::{said, standing, told, wished};
use crate::testkit::git;

const DAY_S: f64 = 86_400.0;

fn put(clone: &Path, path: &str, text: &str) {
    let at = clone.join(path);
    std::fs::create_dir_all(at.parent().unwrap()).unwrap();
    std::fs::write(at, text).unwrap();
}

fn own(clone: &Path, id: &str, header: &str) {
    let path = format!("specs/open/standalone-tasks/{id}.md");
    put(
        clone,
        &path,
        &format!("---\nid: {id}\n{header}\ntype: Lane\n---\n\ntext\n"),
    );
}

fn commit(clone: &Path) {
    git(clone, &["add", "-A"]);
    git(
        clone,
        &[
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "commit",
            "-qm",
            "x",
        ],
    );
}

// Asserts POOL_TREES_KEPT_BUSY.wishes_outside_said.
// SLOW: builds a repository and ranks its whole queue with git, which is what it proves
#[test]
fn a_wish_outside_the_designated_work_stands_after_two_days() {
    let dir = TempDir::new("wishes");
    let clone = std::fs::canonicalize(dir.path()).unwrap();
    git(&clone, &["init", "-q"]);
    let common = clone.join(".git");
    own(&clone, "S1", "title: a\npurpose: to see more; GUESS: none");
    own(&clone, "S2", "title: b (the GM, 2026-12-23, RN-246)");
    own(&clone, "S3", "title: c\ndescription: nobody asked for it");
    own(&clone, "S4", "title: d\npurpose: designated");
    own(&clone, "S5", "title: e\npurpose: held");
    own(&clone, "S6", "title: f\npurpose: in a tree");
    own(
        &clone,
        "S7",
        "title: g (the GM, 2026-12-23)\nwatch: small changes",
    );
    put(
        &clone,
        "specs/open/features/470-x/tasks.md",
        "- [ ] T1 one in a list (the GM, 2026-12-23)\n",
    );
    put(
        &common,
        "builder-pool.json",
        r#"{"trees": [{"tree": "/b0", "feature": "standalone", "tasks": ["S6"], "since": ""}]}"#,
    );
    commit(&clone);
    let now = karo_os::iso::now();
    let after = |days: f64| standing(&common, now + days * DAY_S);
    // the whole queue is handed out
    assert_eq!(after(3.0), None);
    designated::change(&common, |d| {
        *d = Some(designated::Designated {
            names: vec!["standalone S4".to_owned()],
            ..Default::default()
        });
    })
    .unwrap();
    let held = pool_hold::parse("standalone S5").unwrap();
    pool_hold::set(&common, &held, "wait for the go", "t").unwrap();
    // with no branch that files go to, no file's age is known
    assert_eq!(after(3.0), Some(vec![]));
    git(&clone, &["branch", "staging"]);
    assert_eq!(after(1.0), Some(vec![]));
    assert_eq!(after(3.0).unwrap(), ["standalone S1", "standalone S2"]);
    let line = said(&told(&common, now + 3.0 * DAY_S).unwrap());
    let held_2 = line.starts_with("2 task(s) that came of the GM's words");
    assert!(held_2, "{line}");
    assert!(line.contains("standalone S1 (not their words: to see more; GUESS: none); standalone S2 (not their words: b (the GM,"), "{line}");
    designated::change(&common, |d| {
        d.as_mut().unwrap().names = ["S1", "S2"].map(|s| format!("standalone {s}")).to_vec();
    })
    .unwrap();
    assert_eq!(after(3.0).unwrap(), ["standalone S4"]);
    // every wish designated: no age is asked
    designated::change(&common, |d| {
        d.as_mut().unwrap().names = ["S1", "S2", "S4"]
            .map(|s| format!("standalone {s}"))
            .to_vec();
    })
    .unwrap();
    assert_eq!(after(3.0), Some(vec![]));
}

// The words of S2510 and of S1222, which lay unseen, are among them.
// Asserts POOL_TREES_KEPT_BUSY.wishes_outside_said.
#[test]
fn the_words_are_the_gm_s_own_where_the_task_quotes_them() {
    let of = |title: &str, text: &str| {
        wished(String::new(), title, None, text).map(|w| (w.words, w.quoted))
    };
    let theirs = |words: &str| Some((words.to_owned(), true));
    let ours = |words: &str| Some((words.to_owned(), false));
    let quoted = of(
        "slow; the GM did (10:44 and 10:52 AM ET: 'if it\n is slow, aren't we to measure?'). Why",
        "",
    );
    assert_eq!(quoted, theirs("if it is slow, aren't we to measure?"));
    assert_eq!(of("a", "The GM on it: \"go\"\n### S1 (x)"), theirs("go"));
    // S1651, S1050 and S2630, which the first form of this missed
    assert_eq!(of("a", "text\n### S1 (x)\n\n- **The GM's answer** (2026-12-25, 4:21 PM ET): \"Yes, delete\nit\""), theirs("Yes, delete it"));
    assert_eq!(
        of("set on the GM's words ('please do the restart')", ""),
        theirs("please do the restart")
    );
    assert_eq!(
        of(
            "moved at the GM's word, are read there: 'I am fine with it'",
            ""
        ),
        theirs("I am fine with it")
    );
    assert_eq!(
        of("it goes, as the GM said on 2026-12-25: a, b", ""),
        ours("it goes, as the GM said on 2026-12-25: a, b")
    );
    // S2464, S985, S2155, S2244, S1640, S2683, S1631, S2176, S861, S1070
    let message = "the GM's message of 2026-12-28T14:46:32Z: promotion \"has been stuck\", though";
    assert_eq!(of("a", message), theirs("has been stuck"));
    assert_eq!(
        of("its share (477 T648, the GM 2026-12-16)", ""),
        ours("its share (477 T648, the GM 2026-12-16)")
    );
    for asks in [
        "the GM asked for automated checks on this",
        "the GM asked that these times be looked at",
        "something stuck (the GM's RN-235)",
        "- **Why**: complaint #3 (`make complaints`): it sat far back",
        "nowhere (a.rs; answers RN-007 and RN-169)",
        "left of the process reviewer notes by 530 T20: RN-046",
        "**From the process reviewer notes** (S3370). RN-209: how narrow",
        "folded in: RN-225 and RN-226 wait on this task too",
    ] {
        assert_eq!(of("a", asks), ours("a"), "{asks}");
    }
    assert_eq!(of("a", "a test's time is no load gauge (RN-225)"), None);
    assert_eq!(
        of(
            "not only a stop the GM asked for",
            "ask the GM: keep them; the GM's words alone"
        ),
        None
    );
    // the form's own lines, and its lists
    assert_eq!(of("a", "### S1 (x)\n\nG: the GM's words; R: a page\n\n### S1 Questions: Aim\n\nthe GM: 'words'"), None);
    assert_eq!(
        of("says its origin (the GM, 2026-12-23, RN-246)", ""),
        ours("says its origin (the GM, 2026-12-23, RN-246)")
    );
    assert_eq!(of("the GM 2026-12-21 ('can we?')", ""), theirs("can we?"));
    assert_eq!(of("withdrawn on the word of the GM, 2026-12-23", ""), None);
    assert_eq!(of("held for the GM's word", ""), None);
    assert_eq!(
        wished(String::new(), "a", Some("to see it"), "").map(|w| (w.words, w.quoted)),
        ours("to see it")
    );
}

// Catches a line that counts wishes where none stands, or that puts the GM's quoted words as ours.
// Asserts POOL_TREES_KEPT_BUSY.wishes_outside_said.
#[test]
fn the_line_says_none_or_quotes_the_gm() {
    assert!(said(&[]).starts_with("0 task(s)"));
    let wish = super::Wish {
        name: "standalone S1".to_owned(),
        words: "go".to_owned(),
        quoted: true,
    };
    assert!(said(&[wish]).contains("standalone S1 \"go\""));
}
