// A DAY OF THE COORDINATING SESSION'S PAST ITS LINE, on its way to a task of its own. The count of its turns finds one as the day ends
// (`make session-turns`'s, in the lane's watch crate), and the promotion's runner files it beside the next batch's run (the tier crate's
// `snapshot/busy_day.rs`): the two crates know nothing of each other, so the day waits here between them, in the lane's directory.
// PROCESS: COORDINATOR_ONLY_ORCHESTRATES.busy_day_filed

use std::path::{Path, PathBuf};

use karo_text::task_parts::described;
use serde_json::{json, Value};

fn file(common: &Path) -> PathBuf {
    karo_text::names::lane_dir(common).join("busy-day.json")
}

// Keeps `day` to be filed: what its task's title says of it, and its figures. A day still waiting is written over by the newer one,
// whose table shows them both.
//
// # Errors
// The file could not be written.
pub fn keep(common: &Path, day: &str, said: &str, figures: &str) -> std::io::Result<()> {
    let kept = json!({"day": day, "said": said, "figures": figures});
    std::fs::write(file(common), kept.to_string())
}

// The day waiting, its words and its figures.
#[must_use]
pub fn waiting(common: &Path) -> Option<[String; 3]> {
    let kept: Value = serde_json::from_str(&std::fs::read_to_string(file(common)).ok()?).ok()?;
    let of = |k: &str| kept[k].as_str().map(str::to_owned);
    Some([of("day")?, of("said")?, of("figures")?])
}

// Forgets the day waiting: it is filed, or an open task holds the matter.
pub fn done(common: &Path) {
    let _ = std::fs::remove_file(file(common));
}

// The answers `make task-add` is given, as its recipe hands them on.
#[must_use]
pub fn answers(day: &str, said: &str) -> Vec<(&'static str, String)> {
    let title = format!("the coordinating session's day was past its line on {day}");
    let about = format!("The session {said}. Whether that is too many for the work done is settled first, then the largest cause is taken away or handed to a helper.");
    let rest = [
        ("TASK_KIND", "local/tooling"),
        ("TASK_RULE", "unsettled"),
        ("TASK_PRIORITY", "first"),
        ("TASK_BLOCKING", "0"),
        ("TASK_RESEARCH", "rendering"),
        // its aim is fewer wakes and turns
        ("TASK_TYPE", "Lane, Token-efficiency"),
        ("TASK_SORT", "changed"),
        // PROCESS: NEW_TASKS_COUNTED_BY_KIND.kinds_apart
        ("TASK_ORIGIN", "unknown"),
        ("TASK_SPEEDUP", "no: a count of wakes and commands"),
        (
            "TASK_LANDS_CODE",
            "the lane or a guard, where a cause is taken away",
        ),
        ("TASK_DOCS_MINUTES", "0"),
        // PROCESS: TASK_IS_ITS_OWN_FILE.purpose_asked
        ("TASK_PURPOSE", "no: a count of the session's own day"),
        // PROCESS: BUILDER_SCHEDULING_POLICY.perf_by_benefit
        // ESCAPE RECORDED ELSEWHERE: BENEFIT_OK
        ("BENEFIT_OK", "its cause is not found yet"),
    ];
    let mut all = vec![
        ("TASK_TITLE", title),
        ("TASK_DESCRIPTION", described(&about)),
    ];
    all.extend(rest.map(|(k, v)| (k, v.to_owned())));
    all
}

#[cfg(test)]
mod tests {
    use super::{answers, done, keep, waiting};
    use karo_os::tempdir::TempDir;

    // Catches a day lost on its way from the count to its task, or filed twice.
    // Asserts COORDINATOR_ONLY_ORCHESTRATES.busy_day_filed.
    #[test]
    fn a_day_kept_waits_until_it_is_done() {
        let d = TempDir::new("busy-day");
        std::fs::create_dir_all(karo_text::names::lane_dir(&d)).unwrap();
        assert_eq!(waiting(&d), None);
        keep(&d, "2027-01-01", "was busy", "9 turns").unwrap();
        let held = ["2027-01-01", "was busy", "9 turns"].map(str::to_owned);
        assert_eq!(waiting(&d), Some(held));
        done(&d);
        assert_eq!(waiting(&d), None);
    }

    // Catches a task filed with no title naming the day, or with its words lost.
    // Asserts COORDINATOR_ONLY_ORCHESTRATES.busy_day_filed.
    #[test]
    fn a_busy_day_s_task_names_the_day_and_what_was_said() {
        let all = answers("2027-01-01", "took 900 turns");
        assert!(all[0].1.ends_with("past its line on 2027-01-01"), "{all:?}");
        assert!(all[1].1.contains("took 900 turns"), "{all:?}");
        let rule = ("TASK_RULE", "unsettled".to_owned());
        assert!(all.contains(&rule), "{all:?}");
    }
}
