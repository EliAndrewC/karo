// What the coordinator's watchdog found and left to be filed, filed by the runner (`snapshot/watched.rs`), the filing
// program a stand-in.

use karo_lane::pool_hold::designated;
use karo_lane_facts::shown;
use karo_lane_facts::watch_filing::{waiting, Filing};
use karo_os::testkit::says;

use super::again::{batch, filer, on_staging};
use super::*;

const TASKS: &str = "specs/open/standalone-tasks";

// The slow hook `hook`, found with the figures `note` and left to be filed.
fn slow(w: &World, hook: &str, note: &str) -> Filing {
    let one = Filing {
        key: format!("slow-hook Stop {hook}"),
        mark: format!("slow-hook {hook}"),
        hook: hook.to_owned(),
        title: format!("{hook} ends in under 3 s"),
        note: note.to_owned(),
        asks: "Find it.".to_owned(),
        benefit: "1.0 min/day, counted".to_owned(),
        ..Filing::default()
    };
    std::fs::create_dir_all(w.common.join("karo-lane")).unwrap();
    one.keep(&w.common).unwrap();
    one
}

// Would catch a finding whose words say a day or `not before` refused by `make task-add` for want of `NOT_BEFORE`, as a task of its own
// or as a note.
// Asserts COORDINATOR_KEPT_AWAKE.filing_wakes_nobody.
// SLOW: three batches of the runner over a real repository
#[test]
fn a_finding_that_says_not_before_is_filed_as_waiting_for_no_day() {
    let w = World::new("watched-day");
    let filer = filer(&w);
    batch(&w, 100.0, "rust/c/a.rs", "");
    slow(&w, "a-hooks", "said `not before 21:07:00Z`, 2999-01-01");
    batch(&w, 200.0, "rust/c/b.rs", "");
    slow(&w, "a-hooks", "again not before 2999-01-01");
    batch(&w, 300.0, "rust/c/c.rs", "");
    assert_eq!(filer.count(), 2);
    for n in 0..2 {
        assert_eq!(filer.told(n, "TASK_NOT_BEFORE").unwrap(), "no");
    }
}

// Would catch a finding filed by nobody, a second task for a hook that has one, and one taken off with no task made.
// Asserts COORDINATOR_KEPT_AWAKE.filing_wakes_nobody.
#[test]
fn each_is_filed_after_a_batch_and_its_next_figures_go_into_its_task() {
    let w = World::new("watched");
    let filer = filer(&w);
    batch(&w, 100.0, "rust/c/a.rs", "");
    assert_eq!(filer.count(), 0);
    slow(&w, "a-hooks", "3 of 9");
    let build = Filing {
        key: "needless".to_owned(),
        mark: "needless-tool-build".to_owned(),
        title: "a tool built".to_owned(),
        ..Filing::default()
    };
    build.keep(&w.common).unwrap();
    batch(&w, 200.0, "rust/c/b.rs", "");
    assert_eq!((filer.count(), waiting(&w.common)), (2, Vec::new()));
    let told = |n: usize, key: &str| filer.told(n, key);
    assert_eq!(told(0, "TASK_TITLE").unwrap(), "a tool built");
    assert_eq!(told(1, "TASK_TITLE").unwrap(), "a-hooks ends in under 3 s");
    assert_eq!(told(1, "TASK_FOLD_INTO"), None);
    // the stand-in put them on `staging` as S1 and S2; the same hook, found again
    slow(&w, "a-hooks", "8 of 20");
    build.keep(&w.common).unwrap();
    batch(&w, 300.0, "rust/c/c.rs", "");
    assert_eq!((filer.count(), waiting(&w.common)), (4, Vec::new()));
    assert_eq!(told(2, "TASK_FOLD_INTO").unwrap(), "S1");
    assert_eq!(told(3, "TASK_FOLD_INTO").unwrap(), "S2");
    assert_eq!(told(3, "TASK_TITLE").unwrap(), "8 of 20");
    assert!(of(&w, "owed").is_empty());
}

// The task a session filed by hand (S1818, 2026-12-26) holds the hook, and has no header of the watchdog's. Would catch a second task beside
// it, and a note put into a task that names another hook, names it in its text alone or is no speed task.
// Asserts COORDINATOR_KEPT_AWAKE.filing_wakes_nobody.
#[test]
fn a_task_filed_by_hand_that_names_the_hook_takes_its_figures() {
    let w = World::new("watched-by-hand");
    let filer = filer(&w);
    let task = |id: &str, kind: &str, title: &str, text: &str| {
        let head = format!("---\nid: {id}\ntitle: {title}\nkind: {kind}/tooling\n---\n\n{text}\n");
        on_staging(&w.root, &format!("{TASKS}/{id}.md"), Some(&head));
    };
    // the first batch makes the tree that `task` works in
    batch(&w, 50.0, "rust/c/z.rs", "");
    task("S31", "speed", "data-hooks ends sooner", "Not a-hooks.");
    task("S32", "local", "a-hooks says why", "kind: speed/tooling");
    slow(&w, "a-hooks", "3 of 9");
    batch(&w, 100.0, "rust/c/a.rs", "");
    assert_eq!(filer.told(0, "TASK_FOLD_INTO"), None);
    task(
        "S33",
        "speed",
        "a promise check ends\ndescription: b-hooks/promise takes 5 s",
        "",
    );
    slow(&w, "b-hooks/promise", "10 of 49");
    batch(&w, 200.0, "rust/c/b.rs", "");
    assert_eq!(filer.told(1, "TASK_FOLD_INTO").unwrap(), "S33");
    assert_eq!(filer.count(), 2);
}

// Would catch a filing that fails in silence, one said at every try, one tried again after every batch (promotion's step waits for each: 83 to
// 173 s a batch on 2026-12-26), one lost, and one that stops the filing after it or the batch.
// Asserts COORDINATOR_KEPT_AWAKE.filing_wakes_nobody.
#[test]
fn a_filing_that_is_refused_is_said_once_and_the_others_are_made() {
    let w = World::new("watched-refused");
    let filer = filer(&w);
    let mut no = says(2, "");
    no.err = "task-add: refused\n".to_owned();
    *filer.refuses.borrow_mut() = Some(no);
    let first = slow(&w, "a-hooks", "3 of 9");
    batch(&w, 100.0, "rust/c/a.rs", "");
    let second = slow(&w, "b-hooks", "4 of 9");
    batch(&w, 200.0, "rust/c/b.rs", "");
    // the second batch, within the hour, asks for the second alone
    assert_eq!((filer.count(), of(&w, "owed").len()), (2, 2));
    let line = of(&w, "owed")[0]["line"].to_string();
    let good = line.contains("a-hooks ends in under 3 s is due") && line.contains("make task-add");
    assert!(good, "{line}");
    assert_eq!(waiting(&w.common), [first, second]);
    // an hour on both are tried and fail again, unsaid, and that try too holds them an hour
    batch(&w, 4000.0, "rust/c/c.rs", "");
    batch(&w, 4100.0, "rust/c/d.rs", "");
    let tried = (filer.count(), of(&w, "owed").len(), of(&w, "unfiled").len());
    assert_eq!(tried, (4, 2, 2));
    *filer.refuses.borrow_mut() = None;
    batch(&w, 8000.0, "rust/c/e.rs", "");
    assert_eq!((filer.count(), waiting(&w.common)), (6, Vec::new()));
}

// S2469 was written on 2026-12-28 and its commit refused: the next try, which asks `staging` alone, would have filed the finding a second
// time, and the `owed` line gave the command that does so too. Would catch either, and a finding not settled once its task is filed.
// Asserts COORDINATOR_KEPT_AWAKE.filing_wakes_nobody.
// SLOW: eight batches of the runner over a real repository
#[test]
fn a_task_left_written_by_a_failed_filing_is_not_filed_a_second_time() {
    let w = World::new("watched-written");
    let filer = filer(&w);
    *filer.refuses.borrow_mut() = Some(says(1, ""));
    let one = slow(&w, "a-hooks", "3 of 9");
    let tree = karo_text::layout::Layout::from_common(&w.common).coordinator();
    let file = format!("{TASKS}/S31.md");
    // `staging` holds a closed task of the same mark, whose old copy the tree still has: it is no task left written
    let old = "specs/closed/standalone-tasks/S30.md";
    batch(&w, 50.0, "rust/c/z.rs", "");
    assert_eq!(filer.count(), 1);
    on_staging(&w.root, old, Some(&one.text()));
    std::fs::create_dir_all(tree.join(TASKS)).unwrap();
    std::fs::write(tree.join(format!("{TASKS}/S30.md")), one.text()).unwrap();
    batch(&w, 4000.0, "rust/c/a.rs", "");
    assert_eq!(filer.count(), 2);
    // written and uncommitted: said with the command that files it as it stands
    std::fs::write(tree.join(&file), one.text()).unwrap();
    let owed = |n: usize| of(&w, "owed")[n]["line"].to_string();
    assert!(owed(0).contains("make task-add"), "{}", owed(0));
    batch(&w, 90_000.0, "rust/c/b.rs", "");
    let said = owed(1);
    assert!(said.contains("S31 is written and not on staging"), "{said}");
    let asks = said.contains(&file) && said.contains("make file-staged MSG=");
    assert!(asks && !said.contains("task-add"), "{said}");
    // committed on the tree's HEAD and not filed
    git(&tree, &["add", &file]);
    git(&tree, &["commit", "-q", "-m", "S31"]);
    batch(&w, 180_000.0, "rust/c/c.rs", "");
    assert!(owed(2).contains("make file-staged COMMITTED=1"));
    assert_eq!((filer.count(), waiting(&w.common)), (2, vec![one.clone()]));
    // on `staging` it holds the finding
    on_staging(&w.root, &file, Some(&one.text()));
    batch(&w, 190_000.0, "rust/c/d.rs", "");
    assert_eq!((filer.count(), waiting(&w.common)), (2, Vec::new()));
    // a note put in that task and not committed is not put there again
    slow(&w, "a-hooks", "8 of 20");
    batch(&w, 300_000.0, "rust/c/e.rs", "");
    assert!(owed(3).contains("make task-add"), "{}", owed(3));
    let noted = format!("{}      folded in: 8 of 20\n", one.text());
    std::fs::write(tree.join(&file), noted).unwrap();
    batch(&w, 400_000.0, "rust/c/f.rs", "");
    assert!(owed(4).contains("make file-staged MSG="), "{}", owed(4));
    assert_eq!(filer.count(), 3);
}

// The look S2211's finding was refused at 16:36, filed by hand as S2542 and closed with S2538, and filed again as S2685 (2026-12-28). Would
// catch that second task, and a later finding of the same mark settled by a task closed before it was found.
// Asserts COORDINATOR_KEPT_AWAKE.filing_wakes_nobody.
#[test]
fn a_task_filed_by_hand_and_closed_since_settles_its_finding() {
    let w = World::new("watched-closed");
    let filer = filer(&w);
    *filer.refuses.borrow_mut() = Some(says(2, ""));
    let one = slow(&w, "a-hooks", "3 of 9");
    batch(&w, 100.0, "rust/c/a.rs", "");
    *filer.refuses.borrow_mut() = None;
    let open = format!("{TASKS}/S31.md");
    on_staging(&w.root, &open, Some(&one.text()));
    on_staging(&w.root, &open, None);
    on_staging(
        &w.root,
        "specs/closed/standalone-tasks/S31.md",
        Some(&one.text()),
    );
    batch(&w, 4000.0, "rust/c/b.rs", "");
    assert_eq!((filer.count(), waiting(&w.common)), (1, Vec::new()));
    let settled = of(&w, "watch-settled");
    assert_eq!(
        (settled.len(), settled[0]["task"].as_str()),
        (1, Some("S31"))
    );
    // kept anew, and first kept after S31 was filed
    one.keep(&w.common).unwrap();
    let file = one.section(&w.common).with_extension("json");
    let mut held = one.json();
    held["kept"] = u64::MAX.into();
    std::fs::write(&file, held.to_string()).unwrap();
    batch(&w, 5000.0, "rust/c/c.rs", "");
    assert_eq!((filer.count(), waiting(&w.common)), (2, Vec::new()));
    assert_eq!(filer.told(1, "TASK_FOLD_INTO"), None);
}

// Would catch a task left off the GM's list or told to them at each look, one filed into a closed task, and a failed filing, or a failed note, that wakes the session.
// Asserts TARGET_TIME_RATCHETED.past_figure_worked.
// SLOW: eight batches of the runner over a real repository
#[test]
fn a_listed_task_is_put_on_the_gm_s_list_and_told_once_waking_nobody() {
    let w = World::new("watched-listed");
    let filer = filer(&w);
    designated::change(&w.common, |d| *d = Some(designated::Designated::default())).unwrap();
    batch(&w, 50.0, "rust/c/z.rs", "");
    let own = Filing {
        key: "pace".to_owned(),
        mark: "the look, a figure".to_owned(),
        title: "a cause".to_owned(),
        first: true,
        listed: true,
        ..Filing::default()
    };
    own.keep(&w.common).unwrap();
    *filer.refuses.borrow_mut() = Some(says(2, ""));
    batch(&w, 100.0, "rust/c/a.rs", "");
    let told = || shown::told_next(&w.common);
    assert!(told()
        .unwrap()
        .contains("could not be filed (exit 2: ): a cause"));
    batch(&w, 4000.0, "rust/c/b.rs", "");
    // said once a day, and in no line that wakes the session
    assert_eq!(
        (told(), of(&w, "owed").len(), of(&w, "unfiled").len()),
        (None, 0, 2)
    );
    *filer.refuses.borrow_mut() = None;
    batch(&w, 8000.0, "rust/c/c.rs", "");
    let id = "S3";
    let marks = || designated::read(&w.common).unwrap().marks;
    assert!(
        marks().contains_key(&format!("standalone {id}")),
        "{:?}",
        marks()
    );
    assert!(told().unwrap().ends_with(&format!(
        "\n- {id} goes first and is on their list: a cause"
    )));
    // found by its mark, it was told of already; a note into it by its id alone lists nothing
    own.keep(&w.common).unwrap();
    let note = |key: &str, into: &str| Filing {
        key: key.to_owned(),
        into: into.to_owned(),
        note: "3.0".to_owned(),
        ..Filing::default()
    };
    note("q", id).keep(&w.common).unwrap();
    note("r", "S99").keep(&w.common).unwrap();
    batch(&w, 9000.0, "rust/c/d.rs", "");
    assert_eq!(
        (filer.count(), waiting(&w.common), told()),
        (5, Vec::new(), None)
    );
    assert_eq!(filer.told(4, "TASK_FOLD_INTO").unwrap(), id);
    // an open task put forward by its id is told of
    let raised = Filing {
        listed: true,
        title: "b".to_owned(),
        ..note("s", id)
    };
    raised.keep(&w.common).unwrap();
    batch(&w, 9500.0, "rust/c/e.rs", "");
    assert!(told().unwrap().ends_with("on their list: b"));
    // a note that fails is told to nobody, and is tried again
    *filer.refuses.borrow_mut() = Some(says(2, ""));
    note("n", id).keep(&w.common).unwrap();
    batch(&w, 9800.0, "rust/c/n.rs", "");
    assert_eq!((told(), of(&w, "owed").len()), (None, 0));
    assert!(waiting(&w.common).iter().any(|f| f.key == "n"));
    // figures its task holds already add nothing to it, and it is put forward all the same
    let held = format!("{TASKS}/{id}.md");
    let text = format!("---\nid: {id}\ntitle: a cause\n---\n3.0\n");
    on_staging(&w.root, &held, Some(&text));
    let before = filer.count();
    raised.keep(&w.common).unwrap();
    batch(&w, 9600.0, "rust/c/f.rs", "");
    assert_eq!(filer.count(), before);
    assert!(!waiting(&w.common).iter().any(|f| f.key == "s"));
}

// The marks of a builders' step have a colon, and S3730 writes such a value quoted. Would catch a finding filed anew at every look since its
// open task, filed quoted or before that bare, is not found by its mark, and one found whose mark only opens with it.
// Asserts COORDINATOR_KEPT_AWAKE.filing_wakes_nobody.
// SLOW: one batch of the runner over a real repository
#[test]
fn a_task_is_found_by_its_mark_however_its_header_writes_it() {
    let w = World::new("watched-quoted");
    batch(&w, 50.0, "rust/c/z.rs", "");
    let header = "watch: builders-step read: a.md";
    let heads = [
        "watch: 'builders-step read: a.md'",
        header,
        "watch: 'builders-step read: a.md more'",
    ];
    for (n, head) in heads.iter().enumerate() {
        let text = format!("---\n{head}\n---\n");
        on_staging(&w.root, &format!("{TASKS}/S{n}.md"), Some(&text));
    }
    let found = super::super::again::with_header(&w.root, STAGING, TASKS, header);
    assert_eq!(found, ["S0", "S1"]);
}

// A task's file of `head` lines, filled to the 20,000-byte bar.
fn full(head: &str) -> String {
    format!("---\n{head}\n---\n\n{}\n", "x".repeat(19_900))
}

// S2266 stood at 19,583 bytes and refused its next note, as it would each one after. Would catch a note put into a full task, later ones
// not going into the newest task of the mark (`S0` stands before `S1` by name), and a finding its task holds filed again, as S2266's
// was a second time.
// Asserts COORDINATOR_KEPT_AWAKE.filing_wakes_nobody.
// SLOW: six batches of the runner over a real repository
#[test]
fn a_full_task_takes_no_note_and_a_finding_already_held_is_not_filed_again() {
    let w = World::new("watched-full");
    let filer = filer(&w);
    batch(&w, 50.0, "rust/c/z.rs", "");
    let old = full("watch: slow-hook a-hooks");
    on_staging(&w.root, &format!("{TASKS}/S0.md"), Some(&old));
    slow(&w, "a-hooks", "3 of 9");
    batch(&w, 100.0, "rust/c/a.rs", "");
    assert_eq!(filer.told(0, "TASK_FOLD_INTO"), None);
    slow(&w, "a-hooks", "8 of 20");
    batch(&w, 200.0, "rust/c/b.rs", "");
    assert_eq!(filer.told(1, "TASK_FOLD_INTO").unwrap(), "S1");
    // `S1`'s own text holds the first; `S0` holds the next as a note, marked late
    slow(&w, "a-hooks", "3 of 9");
    batch(&w, 300.0, "rust/c/c.rs", "");
    let noted = format!("{old}      folded in: 5 of 7 [late: a builder]\n");
    on_staging(&w.root, &format!("{TASKS}/S0.md"), Some(&noted));
    slow(&w, "a-hooks", "5 of 7");
    batch(&w, 400.0, "rust/c/d.rs", "");
    // filed by hand in other words, under the commit it opens with
    let by_hand =
        format!("{noted}      folded in: [kind: local/tooling] 1175cc9b7cb6 (said shorter)\n");
    on_staging(&w.root, &format!("{TASKS}/S0.md"), Some(&by_hand));
    slow(
        &w,
        "a-hooks",
        "1175cc9b7cb6 (S2168: each guard), unreviewed",
    );
    batch(&w, 500.0, "rust/c/e.rs", "");
    assert_eq!((filer.count(), waiting(&w.common)), (2, Vec::new()));
}

// The look names a task by its id, and S3717 found that a full one refused such a note at every try, quietly. Would catch a note put into a
// full named task, later ones not going into the task filed to go on from it, and that one filled in its turn taking a note.
// Asserts COORDINATOR_KEPT_AWAKE.filing_wakes_nobody.
// SLOW: four batches of the runner over a real repository
#[test]
fn a_note_into_a_full_named_task_goes_on_in_a_task_of_its_own() {
    let w = World::new("watched-full-named");
    let filer = filer(&w);
    batch(&w, 50.0, "rust/c/z.rs", "");
    let old = full("title: named");
    on_staging(&w.root, &format!("{TASKS}/S31.md"), Some(&old));
    let note = |note: &str| {
        let one = Filing {
            key: format!("raised {note}"),
            mark: "the look, a figure".to_owned(),
            title: "a figure is past".to_owned(),
            note: note.to_owned(),
            into: "S31".to_owned(),
            ..Filing::default()
        };
        std::fs::create_dir_all(w.common.join("karo-lane")).unwrap();
        one.keep(&w.common).unwrap();
    };
    note("3 of 9");
    batch(&w, 100.0, "rust/c/a.rs", "");
    assert_eq!(filer.told(0, "TASK_FOLD_INTO"), None);
    let title = filer.told(0, "TASK_TITLE").unwrap();
    assert_eq!(title, "S31 holds no more notes - a figure is past");
    note("8 of 20");
    batch(&w, 200.0, "rust/c/b.rs", "");
    assert_eq!(filer.told(1, "TASK_FOLD_INTO").unwrap(), "S1");
    on_staging(&w.root, &format!("{TASKS}/S1.md"), Some(&full("full: S31")));
    note("9 of 21");
    batch(&w, 300.0, "rust/c/c.rs", "");
    assert_eq!(filer.told(2, "TASK_FOLD_INTO"), None);
    let title = filer.told(2, "TASK_TITLE").unwrap();
    assert!(title.starts_with("S1 holds no more notes"), "{title}");
    assert_eq!((filer.count(), waiting(&w.common)), (3, Vec::new()));
}
