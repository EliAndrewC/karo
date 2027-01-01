// The writer of a step that `karo_os::steps` holds: its `Phase` line, in the one form ([`super::phase_row`]). A step that a signal cut off
// says `"cut": true`, its code the exit the signal gives (143 for a TERM). A reader of red lines passes over it (`lane_base`'s `attribute.rs`): the step was
// stopped, and says nothing of the code it checked.

use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, SystemTime};

use karo_os::steps::{Ended, Write};
use karo_text::env::Rooted;
use serde_json::{Map, Value};

use super::{append_row_with, phase_row};

// The writer of `src`'s steps under the make target `make`, in the tree `root`, `fields` on each line.
#[must_use]
pub fn writer(root: &Rooted, src: &str, make: &str, fields: Map<String, Value>) -> Write {
    let (root, src, make) = (root.clone(), src.to_owned(), make.to_owned());
    Arc::new(move |e: &Ended| {
        let mut row = phase_row(&src, &e.step, e.span, e.code, &make, &root);
        row.extend(fields.clone());
        row.extend(karo_os::cpu::told(e.span.0));
        row.extend(e.cut.then(|| ("cut".to_owned(), Value::Bool(true))));
        let _ = append_row_with(&root, None, row, root.reader());
    })
}

// When the process `pid` of `proc` began: a process that asks it of the outermost make above it, or of itself where there is none, has
// all the time it did not spend itself. None where `proc` does not say.
#[must_use]
pub fn began(proc: &Path, pid: u32) -> Option<SystemTime> {
    let up = std::fs::read_to_string(proc.join("uptime")).ok()?;
    let up: f64 = up.split_whitespace().next()?.parse().ok()?;
    let stat = std::fs::read_to_string(proc.join(pid.to_string()).join("stat")).ok()?;
    // the fields after the command's `)`, the twentieth its start in the kernel's hundredths of a second
    let ticks: f64 = stat
        .rsplit_once(')')?
        .1
        .split_whitespace()
        .nth(19)?
        .parse()
        .ok()?;
    let ago = Duration::try_from_secs_f64(up - ticks / 100.0).ok()?;
    SystemTime::now().checked_sub(ago)
}

// The process that started `pid`.
#[must_use]
pub fn above(proc: &Path, pid: u32) -> Option<u32> {
    let stat = std::fs::read_to_string(proc.join(pid.to_string()).join("stat")).ok()?;
    // the fields after the command's `)`: the state, then the parent
    let fields = stat.rsplit_once(')')?.1;
    fields.split_whitespace().nth(1)?.parse().ok()
}

// The start of `first`, `own` or a process above it, as that of a step which `own` tells of: each process between them, `first` with them, waits for the
// next one, and what they have spent of the processor till now is the step's.
// PROCESS: DECISION_REMEASURED_AT_TRIGGER.time_judged_with_load
#[must_use]
pub fn began_above(proc: &Path, own: u32, first: u32) -> Option<SystemTime> {
    let from = began(proc, first)?;
    let next = |at: &u32| above(proc, *at).filter(|_| *at != first);
    let those: Vec<u32> = std::iter::successors(Some(own), next).skip(1).collect();
    karo_os::cpu::began_by(proc, &those, from);
    Some(from)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rows(dir: &Path) -> Vec<Value> {
        let all = std::fs::read_dir(dir).unwrap().flatten();
        let text: String = all
            .filter(|e| e.path().is_file())
            .map(|e| std::fs::read_to_string(e.path()).unwrap())
            .collect();
        text.lines()
            .map(|l| serde_json::from_str(l).unwrap())
            .collect()
    }

    // Asserts DECISION_REMEASURED_AT_TRIGGER.time_judged_with_load.
    // Would catch a stopped step that reads as a red one, an ended step marked as stopped, and a field of the caller's lost.
    #[test]
    fn a_stopped_step_says_so_and_an_ended_one_does_not() {
        let dir = karo_os::tempdir::TempDir::new("event-log-steps");
        let events = dir.join("events");
        std::fs::create_dir_all(&events).unwrap();
        let root = Rooted::with(dir.path(), &[("KARO_EVENTS_DIR", events.to_str().unwrap())]);
        let fields = Map::from_iter([("crates".to_owned(), Value::from(vec!["rust/a"]))]);
        let write = writer(&root, "rust", "rust-test", fields);
        for (step, code, cut) in [("test", 0, false), ("build", 143, true)] {
            write(&Ended {
                step: step.to_owned(),
                span: (karo_os::cpu::began(), SystemTime::now()),
                code,
                cut,
            });
        }
        let told = rows(&events);
        let of = |r: &Value| (r["step"].clone(), r["code"].clone(), r["cut"] == true);
        assert_eq!(of(&told[0]), ("test".into(), 0.into(), false));
        assert_eq!(of(&told[1]), ("build".into(), 143.into(), true));
        assert!(told.iter().all(|r| r["crates"][0] == "rust/a"
            && r["make"] == "rust-test"
            && r["src"] == "rust"
            && r["cpu"].is_f64()
            && r["wrote"].is_u64()));
    }

    // Would catch a start read from another field, a name holding a `)` shifting them, and a time given where none is told.
    #[test]
    fn a_process_s_start_is_read_from_the_kernel_s_count() {
        let dir = karo_os::tempdir::TempDir::new("event-log-began");
        std::fs::create_dir_all(dir.join("7")).unwrap();
        std::fs::write(dir.join("uptime"), "100.50 9.0\n").unwrap();
        let stat = "7 (a b) c) S 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 9050 20\n";
        std::fs::write(dir.join("7/stat"), stat).unwrap();
        let ago = began(&dir, 7).unwrap().elapsed().unwrap().as_secs_f64();
        assert!((10.0..70.0).contains(&ago), "{ago}");
        assert_eq!(began(&dir, 8), None);
    }

    // Asserts DECISION_REMEASURED_AT_TRIGGER.time_judged_with_load.
    // Would catch a command's whole run without the processor seconds of the make and the shell that led to it, or with those of what stands above its make.
    #[test]
    fn a_command_is_told_what_all_of_it_computed() {
        let dir = karo_os::tempdir::TempDir::new("event-log-above");
        std::fs::write(dir.join("uptime"), "100.50 9.0\n").unwrap();
        for (pid, ticks) in [(9, 900_000), (10, 30_000), (11, 20_000), (12, 0)] {
            let up = pid - 1;
            let line =
                format!("{pid} (make) S {up} 0 0 0 0 0 0 0 0 0 {ticks} 0 0 0 20 0 1 0 90{pid:02}");
            std::fs::create_dir_all(dir.join(pid.to_string())).unwrap();
            std::fs::write(dir.join(pid.to_string()).join("stat"), line).unwrap();
        }
        let told = |own, first| {
            let from = began_above(&dir, own, first)?;
            karo_os::cpu::since(from)
        };
        let whole = told(12, 10).unwrap();
        assert!((500.0..600.0).contains(&whole), "{whole}");
        // the program is the make's own start: nothing stands between
        assert!(told(12, 12).unwrap() < 100.0);
        assert_eq!(told(12, 4), None);
    }
}
