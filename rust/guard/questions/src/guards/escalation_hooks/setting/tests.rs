// The session's view on a setting, the model's answers given by the test: which are held, and what the session may have looked up before.

use std::cell::RefCell;
use std::path::Path;

use serde_json::{json, Value};

use super::{judge, list, told, View, FAILED};
use karo_lane_facts::knobs::list::Knobs;
use karo_os::iso::parse;
use karo_os::tempdir::TempDir;

const SAID: &str =
    "We tried 12 slots, and more would not help, because the processor is the limit.";
const NOW: &str = "2026-12-29T17:10:00Z";

// A clone with four settings and the transcript `records`.
fn world(records: &[Value]) -> TempDir {
    let d = TempDir::new("guard-setting");
    std::fs::create_dir_all(d.join(".settings")).unwrap();
    let row = |sets: &str, place: &str| json!({"takes": "count", "default": "8", "sets": sets, "place": place});
    let rows = json!({
        "compiler-places": row("the compilers at once", "sheet"),
        "builder-effort": row(&"e".repeat(200), "sheet: model-and-effort"),
        "critical-places": row("the places kept back", "general"),
        "restart-max": row("restarts", "never moved: nobody asked"),
    });
    std::fs::write(d.join(".settings/knobs.json"), rows.to_string()).unwrap();
    let lines: Vec<String> = records.iter().map(Value::to_string).collect();
    std::fs::write(d.join("tr.jsonl"), lines.join("\n") + "\n").unwrap();
    d
}

fn ran(at: &str, command: &str) -> Value {
    json!({"type": "assistant", "timestamp": at, "message": {"content": [
        {"type": "text", "text": "x"},
        {"type": "tool_use", "name": "Bash", "input": {"command": command}}]}})
}

fn gm(at: &str) -> Value {
    json!({"type": "user", "timestamp": at, "message": {"content": "is 12 better? SET="}})
}

fn view(setting: &str) -> Value {
    json!({"views": [{"sentence": SAID, "setting": setting}]})
}

// What `judge` makes of `message` in `d` with the model's `answers` in turn, and the sizes and prompts it was asked with.
type Judged = (Result<Vec<View>, &'static str>, Vec<(String, String)>);
fn judged(d: &Path, message: &str, answers: Vec<Value>) -> Judged {
    let asked = RefCell::new(Vec::new());
    let left = RefCell::new(answers.into_iter());
    let read = |size: &str, _: &str, prompt: &str| {
        asked
            .borrow_mut()
            .push((size.to_owned(), prompt.to_owned()));
        left.borrow_mut().next()
    };
    let transcript = d.join("tr.jsonl");
    let from = (d, transcript.to_str().unwrap(), parse(NOW).unwrap());
    let mut views = Vec::new();
    let done = judge(message, from, &read, &mut views).map(|()| views);
    (done, asked.into_inner())
}

fn hold() -> Value {
    json!({"verdict": "HOLD"})
}

// Would catch a view told with nothing looked up passed over, the ruling asked of the small model, and a wake that does not say what to run.
// Asserts SETTING_CHANGED_WITHOUT_TASK.view_from_the_page.
#[test]
fn a_view_with_the_page_unread_is_held_and_told_with_the_page_s_steps() {
    let d = world(&[gm("2026-12-29T17:06:00Z")]);
    let (views, asked) = judged(&d, SAID, vec![view("compiler-places"), hold()]);
    let views = views.unwrap();
    let words = told(&views).unwrap();
    // `make messages-held` tells it by these words
    assert!(words
        .lines()
        .next()
        .unwrap()
        .contains(karo_lane_facts::shown::OF_A_MESSAGE[0]));
    assert!(words.starts_with(karo_lane_facts::shown::WAKE_RULES[4]));
    assert!(words.contains(SAID), "{words}");
    let steps = "cat .settings/sheets/compiler-places.md; make settled SET=compiler-places\n";
    assert!(words.contains(steps), "{words}");
    let sizes: Vec<&str> = asked.iter().map(|(s, _)| s.as_str()).collect();
    assert_eq!(sizes, ["small", "large"]);
    assert!(asked[1]
        .1
        .contains("- `compiler-places`: the compilers at once"));
    let passed = json!({"verdict": "PASS"});
    let (views, _) = judged(&d, SAID, vec![view("compiler-places"), passed]);
    let views = views.unwrap();
    assert_eq!((views.len(), told(&views)), (1, None));
}

// Would catch a session woken though it did what the wake asks, by either way, and one let off by half of it, by another setting's, by a
// call of the day before or by a page only named in what the GM wrote.
// Asserts SETTING_CHANGED_WITHOUT_TASK.view_from_the_page.
#[test]
fn what_was_looked_up_within_the_hours_answers_and_half_of_it_does_not() {
    let at = "2026-12-29T16:00:00Z";
    let page = "cat .settings/sheets/compiler-places.md";
    let settled = "make -s settled SET=compiler-places TO=12";
    let asked_with = |records: &[Value]| {
        let d = world(records);
        let (views, asked) = judged(&d, SAID, vec![view("compiler-places"), hold()]);
        assert_eq!(views.unwrap().len() + 1, asked.len());
        asked.len()
    };
    let both = ran(at, &format!("{page}; {settled}"));
    assert_eq!(asked_with(&[both, gm(at)]), 1);
    assert_eq!(asked_with(&[ran(at, page), gm(at), ran(at, settled)]), 1);
    let set = "make tiers SET=compiler-places=12 REASON=\"x y\"";
    assert_eq!(asked_with(&[ran(at, set)]), 1);
    let old = "2026-12-29T05:00:00Z";
    for records in [
        vec![ran(at, page)],
        vec![ran(at, settled)],
        vec![ran(at, page), ran(at, "make settled SET=compiler-places-x")],
        vec![ran(old, page), ran(old, settled)],
        vec![ran(old, page), ran(old, settled), gm(old), gm(at)],
    ] {
        assert_eq!(asked_with(&records), 2, "{records:?}");
    }
}

// Would catch a read paid for a message that names no setting, a setting that is never moved held, one on the general page passed over, one told of twice, and
// the list given to the model holding a setting that nobody moves.
// Asserts SETTING_CHANGED_WITHOUT_TASK.view_from_the_page.
#[test]
fn only_a_setting_that_is_moved_is_held_and_once() {
    let d = world(&[]);
    let (views, asked) = judged(&d, "The report is ready.", vec![]);
    assert_eq!((views, asked.len()), (Ok(vec![]), 0));
    for setting in ["restart-max", "no-such"] {
        let (views, asked) = judged(&d, SAID, vec![view(setting)]);
        assert_eq!((views, asked.len()), (Ok(vec![]), 1), "{setting}");
    }
    let (views, _) = judged(&d, SAID, vec![view("critical-places"), hold()]);
    assert!(told(&views.unwrap()).unwrap().contains("sheets/general.md"));
    let row = |s: &str| json!({"sentence": s, "setting": "builder-effort"});
    let twice = json!({"views": [row(""), row("low should stay"), row("b")]});
    let (views, _) = judged(&d, SAID, vec![twice, hold()]);
    let views = views.unwrap();
    assert_eq!(
        (views.len(), views[0].sentence.as_str()),
        (1, "low should stay")
    );
    assert!(told(&views).unwrap().contains("sheets/model-and-effort.md"));
    let given = list(&Knobs::of(&d).unwrap());
    assert!(given.contains(&format!("- `builder-effort`: {}\n", "e".repeat(130))));
    assert!(given.contains("critical-places") && !given.contains("restart-max"));
}

// Would catch a read that failed, or a list that does not read, taken for a message with nothing in it.
// Asserts SETTING_CHANGED_WITHOUT_TASK.view_from_the_page.
#[test]
fn a_failed_read_is_said() {
    let d = world(&[]);
    assert_eq!(judged(&d, SAID, vec![]).0, Err(FAILED));
    let one = vec![view("compiler-places")];
    assert_eq!(judged(&d, SAID, one).0, Err(FAILED));
    std::fs::write(d.join(".settings/knobs.json"), "[").unwrap();
    let why = "the list of the settings does not read";
    assert_eq!(judged(&d, SAID, vec![]).0, Err(why));
}
