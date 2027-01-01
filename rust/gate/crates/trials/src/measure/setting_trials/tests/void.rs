// A trial that a test, a mistake or a restore opened is closed by hand, with a reason and no look (S3725).

use karo_os::iso::epoch;
use serde_json::{json, Value};

use super::super::record;
use super::{cli, lines, log, scratch, write_executable, Place, World, DUE, SET};

const LATER: &str = "2026-12-20T13:00:00Z";

fn ask(place: &Place, now: &str, words: &[&str]) -> crate::Reply {
    let args: Vec<String> = words.iter().map(|w| (*w).to_owned()).collect();
    cli(&args, place, epoch(now))
}

fn void(place: &Place, set: &str, why: &str) -> crate::Reply {
    let words = ["void", "--set", "builders", "--void", set, "--why", why];
    ask(place, LATER, &words)
}

// Catches a closed trial looked at all the same, one closed with no reason or twice, another trial closed in its place, and one counted
// with those that a second set ended.
// Asserts SETTING_CHANGED_WITHOUT_TASK.trial_looked_at.
#[test]
fn a_trial_opened_by_mistake_is_closed_with_its_reason_and_never_looked_at() {
    let dir = scratch("trial-void");
    let place = Place {
        tree: dir.to_path_buf(),
        common: dir.to_path_buf(),
        shell: "/none".into(),
    };
    let file = log(&place.common);
    for (setting, utc) in [("builders", SET), ("plain", LATER)] {
        let set = json!({"event": "set", "trial": format!("{setting}@{utc}"), "setting": setting, "utc": utc, "from": "4", "to": "8", "look_at": DUE});
        record::append(&file, &set).unwrap();
    }
    let bare = void(&place, SET, " ");
    assert_eq!((bare.code, lines(&file).len()), (1, 2));
    assert!(bare.stderr.contains("VOID= needs WHY="));
    let other = void(&place, LATER, "a stray test");
    let none = "trials: no trial builders@2026-12-20T13:00:00Z is open";
    assert!(other.stderr.starts_with(none));
    let said = void(&place, SET, "a stray test");
    assert_eq!(said.stdout, "The trial of builders 4 to 8, set 2026-12-20T12:00:00Z, is closed with no look, not judged: a stray test. The value of the setting stands.\n");
    let rows = lines(&file);
    let row = json!({"event": "look", "trial": format!("builders@{SET}"), "utc": LATER, "word": "NOT JUDGED", "why": "a stray test", "void": true});
    assert_eq!((rows.len(), &rows[2]), (3, &row));
    assert_eq!(void(&place, SET, "a stray test").code, 1);
    // the look takes the other trial alone, which has no sheet here to be read by
    let look = ask(&place, DUE, &["look"]);
    assert!(look.stderr.contains("plain 4 to 8") && !look.stderr.contains("builders"));
    let listed = |setting: &str| ask(&place, DUE, &["list", "--set", setting]).stdout;
    let of_it = listed("builders");
    assert!(of_it.contains("Running:\n- none\n"), "{of_it}");
    assert!(of_it.contains("CLOSED BY HAND 1, with no look, for a test, a mistake or a restore opened them (VOID=):\n- builders 4 to 8, set 2026-12-20T12:00:00Z, closed 2026-12-20T13:00:00Z: a stray test\n"), "{of_it}");
    assert!(of_it.contains("set again within the span: 0."), "{of_it}");
    assert!(listed("plain").contains("CLOSED BY HAND 0,"));
}

// Catches a trial judged and told although it was closed while its look ran, which takes minutes.
// Asserts SETTING_CHANGED_WITHOUT_TASK.trial_looked_at.
// SLOW: a whole look is run, its sheet's commands by a shell that closes the trial, since only within a look can one be closed meanwhile
#[test]
fn a_trial_closed_while_its_look_runs_is_not_judged() {
    let w = World::new("trial-void-meanwhile");
    w.squeezed();
    w.set("builders", "8", SET, "");
    let file = log(&w.place.common);
    let row: Value =
        json!({"event": "look", "trial": format!("builders@{SET}"), "utc": DUE, "void": true});
    let shell = w.place.common.join("closing");
    write_executable(
        &shell,
        &format!("#!/bin/sh\necho '{row}' >> '{}'\n", file.display()),
    );
    let place = Place {
        shell,
        ..Place::of(&w.place.tree)
    };
    let said = cli(&["look".to_owned()], &place, epoch(DUE));
    assert_eq!((said.code, said.stderr.as_str()), (0, ""));
    assert_eq!(
        said.stdout,
        "builders 4 to 8: closed while it was looked at\n"
    );
    assert!(w.kept().is_empty());
    assert!(lines(&file).iter().all(|r| r["word"].is_null()));
}
