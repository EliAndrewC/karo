// THE PROCESSOR SECONDS OF A STEP'S OWN PROGRAMS (S2558), which its `Phase` line says beside its span as `cpu`: a compile of 40 s that
// used 5 waited for its turn, and one that used 38 was slow. S2551 had the clock alone, 4.24 s quiet and 41.2 s with twelve builders.
//
// WHY NOT THE PROCESS'S OWN COUNT, which `phase.rs`'s `stretch` and the hand-in read: tests run several crates at once and beside a build,
// and a child is added to that count as it ends, so each step would be given its neighbors' too. A program is therefore read as it
// ends, by the thread that waited for it, and a step adds up those its own thread saw end since it began ([`since`]). The bytes it
// wrote are read with them ([`wrote`]), a build's files being most of what a task writes (S3684).
//
// WHAT IS COUNTED: the program and every process below it that was waited for - cargo's compilers and their linkers, a test program's
// children. The shared cache has each compile done below cargo (`shared.rs`), so a compile is here whether or not the cache was asked. Not
// counted: a process left behind, and the cache's server, whose own seconds are on the `shared-build` line.

use std::cell::RefCell;
use std::path::Path;
use std::process::{Child, ExitStatus};
use std::time::SystemTime;

// The clock ticks a second in which `/proc` counts processor time, the same on every Linux this runs on.
// PROCESS: NONE
const TICKS: f64 = 100.0;

thread_local! {
    // The programs this thread waited for: when each had ended, the seconds it used and the bytes it wrote.
    static ENDED: RefCell<Vec<(SystemTime, f64, u64)>> = const { RefCell::new(Vec::new()) };
}

extern "C" {
    fn clock_gettime(clock: i32, at: *mut i64) -> i32;
}
// PROCESS: NONE - the kernel's number of the clock of one thread's processor time
const THREAD_CLOCK: i32 = 3;

// The processor seconds a `/proc/<pid>/stat` says its process and the children it waited for have used; none where it does not say.
pub(super) fn of(stat: &Path) -> Option<f64> {
    let said = std::fs::read_to_string(stat).ok()?;
    // the name in brackets may hold a space; after it the state is the first word, and the four times the twelfth to the fifteenth
    let words = said.rsplit_once(')')?.1.split_whitespace();
    let ticks: Vec<u32> = words.skip(11).take(4).flat_map(str::parse).collect();
    (ticks.len() == 4).then(|| f64::from(ticks.iter().sum::<u32>()) / TICKS)
}

// `child` waited for to its end, and what it used and wrote noted.
pub(super) fn ended(child: Child) -> std::io::Result<ExitStatus> {
    let (status, used, wrote) = karo_os::cpu::ended(child)?;
    noted(used, wrote);
    Ok(status)
}

// Notes the `used` processor seconds and the bytes `wrote` of a program that ended now on this thread.
pub(super) fn noted(used: f64, wrote: u64) {
    ENDED.with_borrow_mut(|all| all.push((SystemTime::now(), used, wrote)));
}

// The processor seconds that this thread has used itself, to far less than a tick.
#[expect(
    clippy::cast_precision_loss,
    reason = "the clock's words are far under 2^52"
)]
pub(super) fn thread() -> f64 {
    let mut at = [0i64; 2];
    // SAFETY: clock_gettime(2) writes the seconds and nanoseconds, two words of 64 bits, which `at` holds
    unsafe { clock_gettime(THREAD_CLOCK, at.as_mut_ptr()) };
    at[0] as f64 + at[1] as f64 / 1e9
}

// The processor seconds of the programs that ended on this thread since `began`; none where none did, which is not 0.
pub(super) fn since(began: SystemTime) -> Option<f64> {
    ENDED.with_borrow(|all| {
        let its = all
            .iter()
            .filter(|(at, ..)| *at >= began)
            .map(|(_, s, _)| *s);
        its.reduce(|a, b| a + b).map(rounded)
    })
}

// The bytes that the programs which ended on this thread since `began` wrote; none where none did.
pub(super) fn wrote(began: SystemTime) -> Option<u64> {
    ENDED.with_borrow(|all| {
        let its = all.iter().filter(|(at, ..)| *at >= began).map(|(.., b)| *b);
        its.reduce(|a, b| a + b)
    })
}

// The processor seconds so far of this thread and of the programs that ended on it: a stretch beside other threads is told by this, before and after.
pub(super) fn here() -> f64 {
    thread() + ENDED.with_borrow(|all| all.iter().map(|(_, s, _)| s).sum::<f64>())
}

// To the hundredth, which is as fine as the ticks are.
pub(super) fn rounded(secs: f64) -> f64 {
    (secs * TICKS).round() / TICKS
}
