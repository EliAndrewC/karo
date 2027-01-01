// The processor seconds a step took, beside its span by the clock: on a loaded machine the clock says how long a step waited for its turn
// as much as what it did. They are this process's own and those of each child it has waited for, so a step is told right where no
// other runs beside it in the process. A step that began before this process is given what those that led to it spent ([`began_by`]).
// Not counted: a process left behind, and the compiler cache's server.
// PROCESS: DECISION_REMEASURED_AT_TRIGGER.time_judged_with_load

use std::cell::Cell;
use std::os::unix::process::ExitStatusExt as _;
use std::path::Path;
use std::process::{Child, ExitStatus};
use std::sync::{Mutex, PoisonError};
use std::time::SystemTime;

// The seconds spent at the start of each step that asked for them, by its start on the wall clock.
static STARTS: Mutex<Vec<(SystemTime, f64)>> = Mutex::new(Vec::new());

// The kernel's clock ticks a second, as `/proc` counts them on every Linux.
// PROCESS: NONE - the kernel's own unit, no process decision lies behind it.
const TICKS: f64 = 100.0;

thread_local! {
    // the seconds of the children this thread waited for by [`waited`]; none where it waited for none
    static WAITED: Cell<Option<f64>> = const { Cell::new(None) };
}

extern "C" {
    fn getrusage(who: i32, usage: *mut i64) -> i32;
    fn wait4(pid: i32, status: *mut i32, options: i32, usage: *mut i64) -> i32;
}
// PROCESS: NONE - the kernel's own numbers of a process and of the children it has waited for
const WHO: [i32; 2] = [0, -1];

// The processor seconds this process and the children it has waited for have spent, to the microsecond.
#[must_use]
pub fn used() -> f64 {
    let each = WHO.map(|who| {
        let mut usage = [0i64; 18];
        // SAFETY: getrusage(2) writes its block of 18 words, which `usage` holds
        unsafe { getrusage(who, usage.as_mut_ptr()) };
        seconds(&usage)
    });
    each.iter().sum()
}

// The processor seconds of the system's block: the user time and the system time, two words each, and fourteen counts.
#[expect(
    clippy::cast_precision_loss,
    reason = "seconds and microseconds, far under 2^52"
)]
fn seconds(usage: &[i64; 18]) -> f64 {
    (usage[0] + usage[2]) as f64 + (usage[1] + usage[3]) as f64 / 1e6
}

// `child` waited for to its end, what it and the children it waited for spent put to this thread's count ([`by_waited`]). The process's own
// count cannot tell one of several children that run at once.
//
// # Errors
//
// The wait's.
pub fn waited(mut child: Child) -> std::io::Result<ExitStatus> {
    // as `Child::wait` does, so that a child that reads its input to the end does end
    drop(child.stdin.take());
    let pid = i32::try_from(child.id()).map_err(std::io::Error::other)?;
    loop {
        let (mut status, mut usage) = (0, [0i64; 18]);
        // SAFETY: wait4(2) writes one int and its block of 18 words, which the two hold
        if unsafe { wait4(pid, &raw mut status, 0, usage.as_mut_ptr()) } == pid {
            let had = WAITED.get().unwrap_or_default();
            WAITED.set(Some(had + seconds(&usage)));
            return Ok(ExitStatus::from_raw(status));
        }
        let e = std::io::Error::last_os_error();
        if e.kind() != std::io::ErrorKind::Interrupted {
            return Err(e);
        }
    }
}

// What `run` gives, and the processor seconds of the children that this thread waited for in it by [`waited`], to the thousandth; none
// where it waited for none.
pub fn by_waited<T>(run: impl FnOnce() -> T) -> (T, Option<f64>) {
    let before = WAITED.replace(None);
    let out = run();
    let own = WAITED.get();
    let all = [before, own].into_iter().flatten().reduce(|a, b| a + b);
    WAITED.set(all);
    (out, own.map(|s| (s * 1e3).round() / 1e3))
}

// What the process of `dir`, a `/proc/<pid>`, and the children it has waited for have spent. Its own time is told to the nanosecond beside the
// ticks, which are cut off at a hundredth.
fn spent(dir: &Path) -> Option<f64> {
    let read = |name: &str| std::fs::read_to_string(dir.join(name)).ok();
    let text = read("stat")?;
    // the name before the last `)` may hold spaces
    let fields = text.rsplit(')').next()?.split_whitespace();
    let ticks: Vec<f64> = fields.skip(11).take(4).flat_map(str::parse).collect();
    let [user, system, theirs @ ..] = &ticks[..] else {
        return None;
    };
    let own = read("schedstat").and_then(|s| s.split(' ').next()?.parse::<f64>().ok());
    let own = own.map_or((user + system) / TICKS, |ns| ns / 1e9);
    (theirs.len() == 2).then(|| own + theirs.iter().sum::<f64>() / TICKS)
}

// A step's start: `SystemTime::now()`, with what the process had spent read beside it.
#[must_use]
pub fn began() -> SystemTime {
    began_at(SystemTime::now())
}

// The same where the step's start is told by another clock just read, as a file's time.
#[must_use]
pub fn began_at(wall: SystemTime) -> SystemTime {
    noted(wall, used());
    wall
}

fn noted(wall: SystemTime, then: f64) {
    let mut starts = STARTS.lock().unwrap_or_else(PoisonError::into_inner);
    starts.push((wall, then));
}

// `from`, the start of a step that the processes `above` this one in `proc` began, made known to [`since`]: what this process has spent
// since it began is the step's, and what each of those had spent till now. They wait for this one, so they spend nothing more.
pub fn began_by(proc: &Path, above: &[u32], from: SystemTime) {
    let dirs = above.iter().map(|pid| proc.join(pid.to_string()));
    noted(from, -dirs.filter_map(|d| spent(&d)).sum::<f64>());
}

// The processor seconds spent since a start that [`began`] or [`began_by`] was asked for, to the thousandth; none for any other.
#[must_use]
pub fn since(from: SystemTime) -> Option<f64> {
    let now = used();
    let starts = STARTS.lock().unwrap_or_else(PoisonError::into_inner);
    let (_, then) = starts.iter().rev().find(|(wall, _)| *wall == from)?;
    Some(((now - then) * 1e3).round() / 1e3)
}

#[cfg(test)]
mod tests {
    use super::*;

    // Asserts DECISION_REMEASURED_AT_TRIGGER.time_judged_with_load.
    // Would catch a field read one off, a name holding a space or `)` shifting them, and a file that is no such line given a figure.
    #[test]
    fn the_four_times_are_summed_whatever_the_name() {
        let dir = crate::tempdir::TempDir::new("os-cpu");
        let (at, dir) = (dir.join("stat"), dir.path());
        let line = "7 (a b) c) S 1 2 3 4 5 6 7 8 9 10 150 50 200 100 20 0 1\n";
        std::fs::write(&at, line).unwrap();
        assert_eq!(spent(dir), Some(5.0));
        std::fs::write(dir.join("schedstat"), "2004000000 9 9\n").unwrap();
        assert_eq!(spent(dir), Some(5.004));
        std::fs::write(&at, "7 (a) S 1 2 3\n").unwrap();
        assert_eq!(spent(dir), None);
        assert_eq!(spent(&dir.join("none")), None);
    }

    // Asserts DECISION_REMEASURED_AT_TRIGGER.time_judged_with_load.
    // Would catch a command's whole run told without what its make and the shell between had spent, and one of them that is gone ending the count.
    #[test]
    fn a_start_counts_what_those_above_it_spent() {
        let proc = crate::tempdir::TempDir::new("os-cpu-above");
        for (pid, own) in [("7", 30_000), ("8", 20_000)] {
            std::fs::create_dir_all(proc.join(pid)).unwrap();
            let line = format!("{pid} (make) S 1 2 3 4 5 6 7 8 9 10 {own} 0 0 0 20\n");
            std::fs::write(proc.join(pid).join("stat"), line).unwrap();
        }
        let from = SystemTime::now() - std::time::Duration::from_secs(600);
        began_by(proc.path(), &[7, 8, 9], from);
        let told = since(from).unwrap();
        assert!((500.0..600.0).contains(&told), "{told}");
    }

    // Asserts DECISION_REMEASURED_AT_TRIGGER.time_judged_with_load.
    // Would catch a step's children left out, and a start nothing was read for given a figure.
    #[test]
    fn a_step_is_told_what_it_and_its_children_spent() {
        let from = began();
        // the kernel counts whole hundredths of a second, so the child works longer until one is told
        let told = [20_000, 200_000, 2_000_000].into_iter().any(|turns| {
            let work = format!("i=0; while [ $i -lt {turns} ]; do i=$((i+1)); done");
            let mut child = std::process::Command::new("sh");
            let ran = crate::spawn::output(child.args(["-c", &work])).unwrap();
            assert!(ran.status.success());
            since(from).unwrap() > 0.0
        });
        assert!(told);
        assert_eq!(since(from - std::time::Duration::from_secs(1)), None);
    }

    // Asserts DECISION_REMEASURED_AT_TRIGGER.time_judged_with_load.
    // Would catch a check given the seconds of one that ran beside it, a second run in one check left out, an exit lost, and a check that waited for
    // no child told as one that computed nothing.
    #[test]
    fn each_of_two_waits_at_once_is_told_its_own_child_s_seconds() {
        let sh = |work: &str| {
            let mut c = std::process::Command::new("sh");
            waited(crate::spawn::spawn(c.args(["-c", work])).unwrap()).unwrap()
        };
        let busy = "i=0; while [ $i -lt 300000 ]; do i=$((i+1)); done; exit 3";
        let (works, idles) = std::thread::scope(|s| {
            let works = s.spawn(|| by_waited(|| (by_waited(|| sh(busy)), sh("exit 0"))));
            let idles = by_waited(|| sh("sleep 0.1; kill -9 $$"));
            (works.join().unwrap(), idles)
        });
        let (((status, first), _), both) = works;
        assert_eq!(status.code(), Some(3));
        assert!(first.unwrap() > 0.02 && both.unwrap() >= first.unwrap());
        assert_eq!((idles.0.code(), idles.0.signal()), (None, Some(9)));
        assert!(idles.1.unwrap() < first.unwrap());
        assert_eq!(by_waited(|| 7), (7, None));
    }

    // Asserts DECISION_REMEASURED_AT_TRIGGER.time_judged_with_load.
    // Would catch a wait for a child that is gone told as an exit, or going on for ever.
    #[test]
    fn a_child_already_waited_for_is_an_error() {
        let mut child = crate::spawn::spawn(&mut std::process::Command::new("true")).unwrap();
        child.wait().unwrap();
        assert!(waited(child).is_err());
    }
}
