// WHICH LINES OF THE USAGE LOG ARE OF FINISHED TASKS, for every report that counts them. The log holds a task found built already, and so
// withdrawn, in the same form as one that was done, since both took tokens; the pool's log says which it was. A line has the feature and
// the tasks of its hand-in's row there, and was written some seconds after that row, or, up to 2026-12-21, one or two before it. A line
// with no row there is of a finished task: some were filed by hand, as 516 T19 was (S3532).

use std::collections::HashMap;
use std::path::Path;

use karo_lane::lane_log::kept::pool_lines;

use super::super::events::ts;
use super::Key;

// The feature that the log's lines give a repair of `main`.
const MAIN: &str = "main";
// How long before its row a line may have been written, in seconds.
// PROCESS: GUESS (the longest seen is two)
const BEFORE_S: f64 = 5.0;

// What the pool's log says of each hand-in's end: by `<feature> <tasks>`, when, and whether it was a withdrawal, in the log's order.
#[derive(Debug, Default)]
pub struct Ends(HashMap<String, Vec<(f64, bool)>>);

impl Ends {
    #[must_use]
    pub fn read(common: &Path) -> Self {
        let mut out = Self::default();
        for r in pool_lines(common, &["\"done\"", "\"withdrawn\""]) {
            let event = r["event"].as_str().unwrap_or_default();
            let at = r["utc"].as_str().and_then(|t| ts(t).ok());
            if let ("done" | "withdrawn", Some(at), Some(of)) = (event, at, r["detail"].as_str()) {
                let own = out.0.entry(of.to_owned()).or_default();
                own.push((at, event == "withdrawn"));
            }
        }
        out
    }

    // Whether the line that the usage log has at `at` of `feature`'s `tasks`, joined by commas, is of a withdrawal: the last end before
    // it was one. A task withdrawn and later done is finished by its later line.
    #[must_use]
    pub fn withdrawn(&self, (feature, tasks): (&str, &str), at: f64) -> bool {
        let own = self.0.get(&format!("{feature} {tasks}"));
        let before = own
            .into_iter()
            .flatten()
            .rfind(|end| end.0 <= at + BEFORE_S);
        before.is_some_and(|end| end.1)
    }
}

// The tasks that a line of `feature` names by `tasks`, joined by commas: `<feature>:<id>` is another feature's own.
#[must_use]
pub fn tasks_of(feature: &str, tasks: &str) -> Vec<Key> {
    let one = |t: &str| {
        let (of, id) = t.split_once(':').unwrap_or((feature, t));
        (of.to_owned(), id.to_owned())
    };
    tasks.split(',').map(one).collect()
}

// Whether such a line is a repair's: of `main`, or a batch's fix-up, which names each task with its feature.
#[must_use]
pub fn repair(feature: &str, tasks: &str) -> bool {
    feature == MAIN || tasks.split(',').all(|t| t.contains(':'))
}

#[cfg(test)]
mod tests {
    use karo_os::tempdir::TempDir;

    use super::*;

    // Catches a withdrawn task taken for a finished one, one of no row taken for a withdrawn one, one done after its withdrawal left out, and one done before it.
    #[test]
    fn a_line_is_of_the_last_end_before_it() {
        let dir = TempDir::new("usage-ended");
        let row = |event: &str, detail: &str, hour: u32| {
            format!("{{\"utc\":\"2026-12-28T{hour:02}:00:00Z\",\"event\":\"{event}\",\"detail\":\"{detail}\"}}\n")
        };
        let text = row("withdrawn", "9 T1", 1)
            + &row("done", "9 T1", 3)
            + &row("done", "9 T2,T3", 1)
            + &row("withdrawn", "9 T2,T3", 3)
            + &row("release", "9 T4 \\\"withdrawn\\\"", 1);
        std::fs::write(dir.join(karo_text::names::POOL_LOG), text).unwrap();
        let ends = Ends::read(&dir);
        let at = |hour: f64| ts("2026-12-28T00:00:00Z").unwrap() + hour * 3600.0;
        for (tasks, hour, wanted) in [
            ("T1", 0.5, false),
            ("T1", 1.0, true),
            ("T1", 1.01, true),
            ("T1", 3.0, false),
            // a second before its row
            ("T1", 2.9998, false),
            ("T2,T3", 2.0, false),
            ("T2,T3", 3.01, true),
            ("T4", 2.0, false),
        ] {
            let got = ends.withdrawn(("9", tasks), at(hour));
            assert_eq!(got, wanted, "{tasks} at {hour}");
        }
    }

    // Catches a bundle's task taken for its line's feature's, and a repair taken for a task.
    #[test]
    fn a_bundle_names_each_task_by_its_own_feature() {
        let key = |f: &str, t: &str| (f.to_owned(), t.to_owned());
        let bundle = tasks_of("496", "T1,490:T94");
        assert_eq!(bundle, [key("496", "T1"), key("490", "T94")]);
        let repairs = [
            ("main", "r7"),
            ("496", "496:T1,490:T94"),
            ("496", "T1,490:T94"),
        ];
        assert_eq!(repairs.map(|(f, t)| repair(f, t)), [true, true, false]);
    }
}
