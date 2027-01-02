// How long a program that another runs, a guard's suite say, only waited: for a sleep, or for a wait that runs out. A busy machine stretches
// work and not such a wait, so a time judged by the machine's load (`calm.rs`) keeps it whole.
//
// The processes are looked at some fifty times a second, and a time counts as waited by either of two signs:
//
// - none was at work at two looks that found the same ones, since a shell between two short programs looks idle too. A process that waits
//   for its turn on a processor is at work (`R`), and so is one that waits for the disk (`D`);
// - a `sleep` or a `timeout` of [`LONG`] or more lived as long as its words say, whatever ran beside it. One that was ended sooner held nothing up:
//   a suite starts `sleep 600` as a live process to look at. Nor did one where a process above it started another meanwhile: a live process
//   of the kind `until ...; do sleep 3; done &`, beside which the suite goes on. A shorter one is mostly a look again at work that the load does
//   stretch.
//
// Only what the program itself started counts, not its runner's own waits. A process that outlives its parent is followed by its number.
// PROCESS: HOOK_SUITES_RUN_BY_CHANGE.long_suite_refused

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::process::{Child, Output};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

// Between two looks.
// PROCESS: GUESS
const LOOK: Duration = Duration::from_millis(20);
// The seconds from which a `sleep` or a `timeout` that ran out counts though others were at work.
// PROCESS: GUESS
const LONG: f64 = 1.0;
// How much sooner than its words say such a one may seem to end, the looks being late on a busy machine; and how long after it the branches
// beside it may still be started.
// PROCESS: GUESS
const LATE: f64 = 0.25;

// What one look found.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Look {
    // the processes, and of them those of the program asked about
    pub pids: BTreeSet<u32>,
    pub inside: BTreeSet<u32>,
    pub at_work: bool,
    // which started which
    pub parents: BTreeMap<u32, u32>,
    // of those inside, each long `sleep` and `timeout`, with the milliseconds it is told to take
    pub timers: BTreeMap<u32, u64>,
}

// The seconds that a command line, its words ended by NULs, asks `sleep` or `timeout` to take; none for another program.
fn told(line: &str) -> Option<f64> {
    let secs = |w: &str| {
        let unit = w.trim_start_matches(|c: char| c.is_ascii_digit() || c == '.');
        let n: f64 = w.strip_suffix(unit)?.parse().ok()?;
        let each = match unit {
            "" | "s" => 1.0,
            "m" => 60.0,
            "h" => 3600.0,
            _ => return None,
        };
        Some(n * each)
    };
    let mut words = line.split('\0').filter(|w| !w.is_empty());
    match words.next()?.rsplit('/').next()? {
        "sleep" => words.map(secs).sum(),
        "timeout" => {
            while let Some(word) = words.next() {
                if ["-k", "-s"].contains(&word) {
                    words.next();
                } else if !word.starts_with('-') {
                    return secs(word);
                }
            }
            None
        }
        _ => None,
    }
}

// The processes that `was` found and all below them, as the process table at `table` (`/proc`) has them now. `of` is in the command line of
// the program asked about.
#[must_use]
pub fn look(table: &Path, was: &Look, of: &str) -> Look {
    let mut found = Look::default();
    let from = was.pids.iter();
    let mut next: Vec<(u32, bool)> = from.map(|p| (*p, was.inside.contains(p))).collect();
    while let Some((pid, within)) = next.pop() {
        if found.pids.contains(&pid) {
            continue;
        }
        let line = std::fs::read(table.join(format!("{pid}/cmdline"))).unwrap_or_default();
        let line = String::from_utf8_lossy(&line);
        let within = within || line.contains(of);
        let tasks = std::fs::read_dir(table.join(format!("{pid}/task")));
        for task in tasks.into_iter().flatten().flatten() {
            let read = |name: &str| std::fs::read_to_string(task.path().join(name));
            // the name before the state may hold anything, a bracket too
            let Ok(stat) = read("stat") else { continue };
            let state = stat.rsplit_once(") ").map_or("", |(_, rest)| rest);
            if state.starts_with(['Z', 'X']) {
                continue;
            }
            found.pids.insert(pid);
            found.at_work |= state.starts_with(['R', 'D']);
            let below = read("children").unwrap_or_default();
            for p in below.split_whitespace().filter_map(|p| p.parse().ok()) {
                found.parents.insert(p, pid);
                next.push((p, within));
            }
        }
        if within && found.pids.contains(&pid) {
            found.inside.insert(pid);
            if let Some(secs) = told(&line).filter(|s| *s >= LONG) {
                #[expect(
                    clippy::cast_possible_truncation,
                    clippy::cast_sign_loss,
                    reason = "a positive sleep's milliseconds"
                )]
                let millis = (secs * 1000.0) as u64;
                found.timers.insert(pid, millis);
            }
        }
    }
    found
}

#[derive(Debug, Default)]
struct Timer {
    from: f64,
    to: f64,
    above: BTreeSet<u32>,
}

// The processes above `pid` in `look`, those of the program asked about alone.
fn above(look: &Look, mut pid: u32) -> BTreeSet<u32> {
    let mut out = BTreeSet::new();
    while let Some(by) = look.parents.get(&pid).filter(|p| look.inside.contains(p)) {
        // a number given again could close a ring
        if !out.insert(*by) {
            break;
        }
        pid = *by;
    }
    out
}

// What the looks so far came to, each at its second.
#[derive(Debug, Default)]
pub struct Waits {
    last: Option<(Look, f64)>,
    spans: Vec<(f64, f64)>,
    // each long timer: when it was first and last seen, and the processes above it
    timers: BTreeMap<(u32, u64), Timer>,
    // each process that started another, and when that one was first seen
    started: Vec<(u32, f64)>,
}

impl Waits {
    // The look `now`, taken at the second `at`.
    pub fn saw(&mut self, now: Look, at: f64) {
        for (pid, told) in &now.timers {
            let timer = self.timers.entry((*pid, *told));
            timer
                .or_insert_with(|| Timer {
                    from: at,
                    to: at,
                    above: above(&now, *pid),
                })
                .to = at;
        }
        if let Some((was, from)) = &self.last {
            let new = now.parents.iter().filter(|(p, _)| !was.pids.contains(p));
            self.started.extend(new.map(|(_, by)| (*by, at)));
            let inside = !was.inside.is_empty() && !now.inside.is_empty();
            if inside && !was.at_work && !now.at_work && was.pids == now.pids {
                self.spans.push((*from, at));
            }
        }
        self.last = Some((now, at));
    }

    // The seconds waited, those of two waits side by side once.
    #[must_use]
    pub fn total(mut self) -> f64 {
        let started = self.started;
        let ran_out = self.timers.into_iter().filter_map(|((_, told), t)| {
            let out = t.to - t.from + LATE >= Duration::from_millis(told).as_secs_f64();
            let meanwhile = |at: f64| at > t.from + LATE && at <= t.to;
            let passed = started
                .iter()
                .any(|(by, at)| t.above.contains(by) && meanwhile(*at));
            (out && !passed).then_some((t.from, t.to))
        });
        self.spans.extend(ran_out);
        self.spans.sort_by(|a, b| a.0.total_cmp(&b.0));
        let (mut sum, mut end) = (0.0, 0.0_f64);
        for (a, b) in self.spans {
            sum += (b - a.max(end)).max(0.0);
            end = end.max(b);
        }
        sum
    }
}

// What `child` came to, with the seconds that the program in whose command line `of` stands, started by it, only waited.
//
// # Errors
//
// That its output cannot be read.
pub fn output(child: Child, of: &str) -> std::io::Result<(Output, f64)> {
    let mut was = Look {
        pids: BTreeSet::from([child.id()]),
        ..Look::default()
    };
    let ended = AtomicBool::new(false);
    std::thread::scope(|s| {
        let looks = s.spawn(|| {
            let (from, mut waits) = (Instant::now(), Waits::default());
            while !ended.load(Ordering::Relaxed) {
                was = look(Path::new("/proc"), &was, of);
                waits.saw(was.clone(), from.elapsed().as_secs_f64());
                std::thread::sleep(LOOK);
            }
            waits.total()
        });
        let out = child.wait_with_output();
        ended.store(true, Ordering::Relaxed);
        Ok((out?, looks.join().unwrap_or_default()))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    // Asserts HOOK_SUITES_RUN_BY_CHANGE.long_suite_refused.
    // Would catch a process waiting for a processor or the disk taken for idle, a thread or a process two levels down not looked at, an ended one
    // counted, a runner's own sleep taken for its suite's, and a process forgotten as its parent goes.
    #[test]
    fn a_look_finds_what_is_at_work_and_what_sleeps() {
        let dir = crate::tempdir::TempDir::new("waited");
        let put = |pid: u32, tid: u32, state: &str, below: &str, line: &str| {
            let at = dir.path().join(format!("{pid}/task/{tid}"));
            std::fs::create_dir_all(&at).unwrap();
            std::fs::write(at.join("stat"), format!("{tid} (a) R b) {state} 1 1")).unwrap();
            std::fs::write(at.join("children"), below).unwrap();
            std::fs::write(dir.path().join(format!("{pid}/cmdline")), line).unwrap();
        };
        let first = Look {
            pids: BTreeSet::from([1]),
            ..Look::default()
        };
        put(1, 1, "S", "2 4 9 6 ", "bash\0run\0");
        put(2, 2, "S", "3 ", "sh\0x/test-a.sh\0");
        put(3, 3, "S", "5 ", "bash\0");
        put(4, 4, "Z", "", "");
        put(5, 5, "S", "", "sleep\x005\0");
        put(6, 6, "S", "", "sleep\x0030\0");
        let found = look(dir.path(), &first, "/test-a.sh");
        assert_eq!(found.pids, BTreeSet::from([1, 2, 3, 5, 6]));
        assert_eq!(found.inside, BTreeSet::from([2, 3, 5]));
        assert_eq!(found.timers, BTreeMap::from([(5, 5000)]));
        assert_eq!(above(&found, 5), BTreeSet::from([2, 3]));
        let ring = Look {
            inside: BTreeSet::from([1, 2]),
            parents: BTreeMap::from([(1, 2), (2, 1)]),
            ..Look::default()
        };
        assert_eq!(above(&ring, 1), BTreeSet::from([1, 2]));
        assert!(!found.at_work);
        for state in ["R", "D"] {
            put(3, 7, state, "", "bash\0");
            assert!(look(dir.path(), &found, "/test-a.sh").at_work);
        }
        std::fs::remove_dir_all(dir.path().join("3")).unwrap();
        let after = look(dir.path(), &found, "/test-a.sh");
        assert_eq!(after.inside, BTreeSet::from([2, 5]));
    }

    // Asserts HOOK_SUITES_RUN_BY_CHANGE.long_suite_refused.
    // Would catch a child's output lost to the looks beside it, and its work told as a wait of the program named.
    // SLOW: it starts a program and waits for one look past its end.
    #[test]
    fn a_child_s_output_comes_with_the_seconds_it_waited() {
        let mut sh = std::process::Command::new("sh");
        sh.args(["-c", "sleep 0.05; echo said"])
            .stdout(std::process::Stdio::piped());
        let child = crate::spawn::spawn(&mut sh).unwrap();
        let (out, idle) = output(child, "/no-such-suite.sh").unwrap();
        assert_eq!((out.stdout.as_slice(), idle), (&b"said\n"[..], 0.0));
    }

    // Asserts HOOK_SUITES_RUN_BY_CHANGE.long_suite_refused.
    // Would catch a wait whose length is read from the wrong word.
    #[test]
    fn a_timer_s_seconds_are_read_from_its_words() {
        let line = |words: &str| told(&(words.replace(' ', "\0") + "\0"));
        assert_eq!(line("/usr/bin/sleep 1m 2.5"), Some(62.5));
        assert_eq!(line("timeout -k 9 --foreground 5s sleep 7"), Some(5.0));
        assert_eq!(line("timeout 1h x"), Some(3600.0));
        for none in ["sleep 5x", "timeout --help", "bash 5", ""] {
            assert_eq!(line(none), None, "{none}");
        }
    }

    // Asserts HOOK_SUITES_RUN_BY_CHANGE.long_suite_refused.
    // Would catch a sleep hidden by the work beside it, one beside which its suite goes on taken for a wait, a live process ended early taken for a wait, two waits side by side counted twice, a wait ahead of
    // the suite counted, and the moment between two programs of a shell taken for one.
    #[test]
    fn a_wait_is_idle_time_or_a_sleep_that_ran_out() {
        let at = |pids: &[u32], at_work: bool, timers: &[(u32, u64)]| Look {
            pids: pids.iter().copied().collect(),
            inside: pids.iter().copied().filter(|p| *p > 1).collect(),
            at_work,
            parents: pids
                .iter()
                .filter(|p| **p > 1)
                .map(|p| (*p, if *p > 2 { 2 } else { 1 }))
                .collect(),
            timers: timers.iter().copied().collect(),
        };
        let total = |looks: &[(f64, Look)]| {
            let mut waits = Waits::default();
            for (second, look) in looks {
                waits.saw(look.clone(), *second);
            }
            waits.total().to_bits()
        };
        let idle = at(&[1, 2], false, &[]);
        assert_eq!(
            total(&[(0.0, idle.clone()), (2.0, idle.clone())]),
            2.0_f64.to_bits()
        );
        assert_eq!(
            total(&[(0.0, at(&[1], false, &[])), (2.0, at(&[1], false, &[]))]),
            0
        );
        assert_eq!(
            total(&[(0.0, idle.clone()), (2.0, at(&[1, 3], false, &[]))]),
            0
        );
        assert_eq!(total(&[(0.0, idle), (2.0, at(&[1, 2], true, &[]))]), 0);
        let beside = at(&[1, 2, 3, 4], true, &[(3, 5000), (4, 600_000)]);
        assert_eq!(
            total(&[(1.0, beside.clone()), (6.0, beside.clone())]),
            5.0_f64.to_bits()
        );
        assert_eq!(total(&[(1.0, beside.clone()), (4.0, beside.clone())]), 0);
        let goes_on = at(&[1, 2, 3, 4, 5], true, &[(3, 5000), (4, 600_000)]);
        assert_eq!(
            total(&[
                (1.0, beside.clone()),
                (3.0, goes_on.clone()),
                (6.0, goes_on.clone())
            ]),
            0
        );
        assert_eq!(
            total(&[(1.0, beside), (1.1, goes_on.clone()), (6.0, goes_on)]),
            5.0_f64.to_bits()
        );
        let two = at(&[1, 2, 3, 4], false, &[(3, 5000), (4, 5000)]);
        assert_eq!(total(&[(1.0, two.clone()), (6.0, two)]), 5.0_f64.to_bits());
    }
}
