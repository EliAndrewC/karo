// Each filing says whether the GM's words call it a priority (`PRIORITY=`), and its task takes its place on the list as it is filed.

use karo_gate_core::ci::fixtures::task_files;
use std::path::PathBuf;

use karo_gate_core::ci::fixtures::put;
use karo_gate_task_tree::told::Told;
use karo_lane::pool_hold::run;

use super::super::cli_kind_with;
use super::env_of;
use super::own_file::AGAIN;
use super::{common_of, landed, quick_repo, words};
use crate::Reply;

// The filing world: feature 9001 with one open box, and the names its list holds.
struct World {
    _dir: Told,
    root: PathBuf,
}

impl World {
    fn new(name: &str) -> Self {
        let (dir, root) = quick_repo(name);
        task_files(&root.join("specs/open/features/9001-x"), "# Tasks\n");
        let own = "---\nid: F9001.T01\ntitle: an open one\nresearch: rendering\n---\n";
        put(&root, "specs/open/features/9001-x/tasks/F9001.T01.md", own);
        put(&root, "specs/open/features/9001-x/plan.md", "");
        landed(&root);
        Self { _dir: dir, root }
    }

    fn add(&self, args: &[&str], title: &str, more: &[(&str, &str)]) -> Reply {
        let code = ("TASK_LANDS_CODE", "the gate's code");
        // a quotation of the GM's has a colon, so the words stand in the description
        let (title, about) = if title.contains(':') {
            ("the one task", title)
        } else {
            (title, "why")
        };
        let env = [
            &[
                ("TASK_DESCRIPTION", about),
                ("TASK_KIND", KIND),
                ("TASK_RESEARCH", "rendering"),
                code,
                ("TASK_DOCS_MINUTES", "0"),
                ("TASK_ORIGIN", "new"),
            ],
            more,
        ]
        .concat();
        cli_kind_with(&words(args), &self.root, title, &env_of(&env))
    }

    fn filed(&self, title: &str, priority: &str) -> Reply {
        self.add(&["9001"], title, &[("TASK_PRIORITY", priority)])
    }

    fn list(&self) -> Vec<String> {
        run::standing_priority(&common_of(&self.root))
    }

    fn refused(&self, r: &Reply, word: &str) {
        assert_eq!(r.code, 2, "{}", r.stdout);
        assert!(r.stderr.contains(word), "{}", r.stderr);
        let tasks = super::listed(&self.root);
        assert!(!tasks.contains("T02"), "{tasks}");
        assert!(self.list().is_empty());
    }
}

const KIND: &str = "mechanism/tooling";
const HIS: &str =
    "the watchdog names it (the GM, 2026-12-22: 'hopefully that one can be like a high priority to fix')";

fn ok(r: &Reply) {
    assert_eq!(r.code, 0, "{}{}", r.stdout, r.stderr);
}

// 502 T26's own line, its opening: filed from the words of [`HIS`], with nothing of them on it.
// Asserts BUILDER_SCHEDULING_POLICY.priority_asked.
#[test]
fn a_filing_that_says_nothing_of_its_priority_is_refused() {
    let w = World::new("priority-unsaid");
    let title = "our own tools give memory back while they wait: at 11:58 AM ET on 2026-12-22, over 40 s, 4 hand-ins held 0.74 GiB of their own";
    for (more, word) in [
        (&[][..], "PRIORITY=first (the head"),
        (&[("TASK_PRIORITY", "yes")][..], "PRIORITY=first (the head"),
        (
            &[("TASK_PRIORITY", "no: not one")][..],
            "PRIORITY=first (the head",
        ),
    ] {
        w.refused(&w.add(&["9001"], title, more), word);
    }
    ok(&w.filed("a plain one", "no"));
    assert!(w.list().is_empty());
}

// Asserts BUILDER_SCHEDULING_POLICY.priority_asked.
#[test]
fn no_is_refused_where_his_quoted_words_call_it_a_priority() {
    let w = World::new("priority-his-words");
    w.refused(&w.filed(HIS, "no"), "words it quotes hold `priorit`");
    // a quote with an apostrophe in it is read to its end
    let late = "a fix (the GM 2026-12-22, in chat: 'that\u{27}s one we need as soon as possible')";
    w.refused(&w.filed(late, "no"), "`as soon as possible`");
}

// Asserts BUILDER_SCHEDULING_POLICY.priority_asked.
#[test]
fn no_is_taken_where_the_word_stands_outside_his_quote() {
    let w = World::new("priority-outside");
    let title =
        "the priority's list, its critical build (the GM, 2026-09-22: 'show it to me'), urgent";
    let r = w.filed(title, "no");
    ok(&r);
    assert!(r
        .stdout
        .contains("given no place on the priority's list (PRIORITY=no)"));
}

// Would catch: what the GM called out today filed as plain work, his words holding none of the priority words.
// Asserts BUILDER_SCHEDULING_POLICY.priority_asked.
#[test]
fn no_is_refused_where_the_title_holds_what_he_called_out_lately() {
    let w = World::new("priority-called-out");
    let now = karo_gate_core::record::repo::utc_now();
    let today = now.get(..10).unwrap();
    let quote = format!("the line goes. The GM, {today}: \"why do we hide that stuff?\"");
    let word =
        format!("holds what the GM called out on {today}: PRIORITY=first; or, where he put it off");
    w.refused(&w.filed(&quote, "no"), &word);
    let message = format!("the line goes, by the GM's message of {today}");
    w.refused(&w.filed(&message, "no"), &word);
    ok(&w.filed(&quote, "last: 'not this week', he said"));
    // the two filed as his own go first, and not the one filed as put off, which quotes him too
    let first = [("TASK_PRIORITY", "first"), AGAIN];
    ok(&w.add(&["9001"], &quote, &first));
    ok(&w.filed(&message, "first"));
    assert_eq!(w.list(), ["9001 T04", "9001 T03", "9001 T02"]);
}

// Asserts BUILDER_SCHEDULING_POLICY.priority_asked.
#[test]
fn first_and_last_place_the_task_as_it_is_filed() {
    let w = World::new("priority-places");
    let r = w.filed("one after T01", "first");
    ok(&r);
    // what it waits on ahead of it, read from its line, which no branch holds yet
    assert_eq!(w.list(), ["9001 T01", "9001 T02"]);
    assert!(r.stdout.contains(
        "task-add: its place - prioritize: 9001 T02 stands at place 2 of the priority's list"
    ));
    ok(&w.filed("another", "last: his word is of the lane"));
    ok(&w.filed("a third", "first"));
    assert_eq!(w.list(), ["9001 T04", "9001 T01", "9001 T02", "9001 T03"]);
}

// Asserts BUILDER_SCHEDULING_POLICY.priority_asked.
#[test]
fn last_without_its_reason_is_refused_and_with_one_the_output_says_it() {
    let w = World::new("priority-last");
    w.refused(&w.filed(HIS, "last"), "PRIORITY=last gives its reason");
    let r = w.filed(HIS, "last: he says it of the status line");
    ok(&r);
    let said =
        "its place (last: he says it of the status line) - prioritize: 9001 T02 stands at place 1";
    assert!(r.stdout.contains(said), "{}", r.stdout);
}

// Asserts BUILDER_SCHEDULING_POLICY.priority_asked.
#[test]
fn a_fold_is_asked_too_and_its_answer_places_the_box_it_goes_under() {
    let w = World::new("priority-fold");
    let into = |priority: &str| {
        let more = [("TASK_FOLD_INTO", "T01"), ("TASK_PRIORITY", priority)];
        w.add(&["9001"], &format!("a note {priority}"), &more)
    };
    w.refused(&into(""), "PRIORITY=first (the head");
    ok(&into("first"));
    assert_eq!(w.list(), ["9001 T01"]);
    ok(&w.filed("one behind it", "last: a word of something else"));
    // the box a later note says `last` of keeps its place
    ok(&into("last: not of this"));
    assert_eq!(w.list(), ["9001 T01", "9001 T02"]);
}

// Asserts BUILDER_SCHEDULING_POLICY.priority_asked.
#[test]
fn a_file_of_its_own_takes_its_place_too() {
    let w = World::new("priority-file");
    let form = &["9001", "--form", "file"];
    let more = |p| [("TASK_PRIORITY", p)];
    w.refused(&w.add(form, "one", &[]), "PRIORITY=first (the head");
    ok(&w.add(form, "one", &more("no")));
    assert!(w.list().is_empty());
    ok(&w.add(form, "two", &more("first")));
    assert_eq!(w.list(), ["9001 T03"]);
}

// Catches the gap the plan review found in S3728: a figure's reader, an agent the runner started, files `PRIORITY=first` itself, and
// that is read as the GM's naming, which lifts holds. The task still takes its place.
// SLOW: a real filing in a scratch repository
// Asserts BUILDER_SCHEDULING_POLICY.priority_asked.
// Asserts COORDINATOR_KEPT_AWAKE.filing_wakes_nobody.
#[test]
fn a_filing_from_a_session_the_runner_started_is_no_naming_of_the_gm_s() {
    let w = World::new("priority-program");
    let from = [("TASK_PRIORITY", "first"), ("KARO_LANE_AGENT", "pace-look")];
    ok(&w.add(&["9001"], "the cause of one figure", &from));
    assert_eq!(w.list(), ["9001 T02"]);
    let common = common_of(&w.root);
    let filed = karo_lane::pool_hold::named::filed;
    let by_program = filed(&common, karo_lane::pool_hold::named::BY_PROGRAM);
    assert_eq!(by_program, ["9001 T02"]);
    assert!(filed(&common, karo_lane::pool_hold::named::FILED_FIRST).is_empty());
}

// Catches a follow-up that stands on the list moved by `no`, a filing not asked given a place, and one that cannot be given its place
// told as done or taken back.
// Asserts BUILDER_SCHEDULING_POLICY.priority_asked.
// SLOW: a whole filing in a repository
#[test]
fn a_follow_up_on_the_list_keeps_its_place_and_one_that_gets_none_says_the_command() {
    use super::super::priority::{put as placed, Place};
    let w = World::new("priority-follow-up");
    ok(&w.filed("one", "first"));
    let d = w.root.join("specs/open/features/9001-x");
    let said = |id: &str, place: &Place| {
        let filed = crate::reply("filed\n".to_owned(), String::new(), 0);
        placed((&w.root, &d), (id, "one"), place, filed)
    };
    let list = w.list();
    let kept = said("T02", &Place::No);
    let words = "its place (PRIORITY=no, a follow-up) - ";
    assert!(kept.stdout.contains(words), "{}", kept.stdout);
    assert_eq!(said("T02", &Place::Unasked).stdout, "filed\n");
    assert_eq!(w.list(), list);
    let lock = common_of(&w.root).join(karo_lane::pool_hold::lock::FILE);
    std::fs::remove_file(&lock).ok();
    std::fs::create_dir(&lock).unwrap();
    let no = said("T03", &Place::First);
    assert_eq!((no.code, no.stdout.as_str()), (0, "filed\n"));
    let words = "T03 filed, but given no place on the priority's list - ";
    assert!(no.stderr.contains(words), "{}", no.stderr);
    let command = "make prioritize T=T03 F=9001 puts it first";
    assert!(no.stderr.contains(command), "{}", no.stderr);
}
