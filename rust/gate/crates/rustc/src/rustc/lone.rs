// ONE TEST TIMED BY ITSELF, THE MACHINE'S LOAD TAKEN OUT: the one timer of `new_slow.rs` and of `make test-times`.
//
// The test runs alone in a process of its own, and its time is the one the test program gives, with no start of a program in it. A fixed loop is timed
// in this process just before and just after. Its time over the least that this machine has done it in is the ratio, the larger of the two and
// never under 1, and the test's time over the ratio is its CALM TIME. Other builders work beside nearly every run, so a time as read says as much of them
// as of the test. The machine's load average is no such ratio: it says nothing of the moment at which the test ran.
//
// THE LOOP IS MADE AS LONG AS THE TEST, up to `MOST` times over. A low-priority program on a busy machine waits its turn in long and few waits, and one loop of 15 ms
// that meets such a wait reads a load of 40, though a test of a second beside it was drawn out threefold: a test of 0.8 s was so
// told as one of 0.05. Of a loop repeated for as long as the test, both meet their share.
//
// THE LEAST TIME IS LEARNED, not written down: each loop that beats it takes its place, in one file for every tree of the repository, by the
// processor's name and the build of this program. No reading of a few loops can be trusted for it: at a load of 28 the least of 50 in a row was
// 21.8 ms where the machine can do 14.1. So some runs each add a batch of `LEARN` loops, and until `KNOWN` are in there is no ratio. The batches are taken `APART`
// from each other: four runs can follow in minutes, and 200 loops of one busy stretch gave a least of 17.9 ms of processor time where the machine can do 11.8.
// The loops beside tests in the hours between count toward the least as well. Full speed comes in rare, short bursts on a machine held to its power: of 22 batches one came near the lowest.
//
// EACH LOOP STARTS `STARTS` PROGRAMS TOO, `true`: at a load of 70 a fast test that starts three was told as one of 43 ms beside loops that only reckoned,
// since each start waits its turn anew. With one in a loop, a fast test that starts four was still told for sure as 25 and 31 ms in 2 runs of 22 at a load of 45 to 63.
//
// THE PROCESSOR'S SECONDS ARE A FLOOR. The larger of two loops and the least of the runs both pull the calm time down: at a load of 47 to 98 a test of 0.8 s
// read a quarter of the truth and was refused in none of 22 runs. Other work makes a test wait, which costs it no processor time, so a calm time is never told under the
// processor seconds of its run (`spent.rs`), divided by how much slower the processor went and then less `START` for the program's own start: the loops' own
// processor time over its least, since a busy core is shared and some cores are slower. Here it is the SMALLER of the two loops: the least of the three runs errs low by itself, and with
// the larger a test of 0.65 s was refused by 30 of 58 such readings, with the smaller by 49, while none refused a test of half its time. What that floor puts past a bar is surely past it. It is never
// over the time read, which a test of several threads could otherwise be.
//
// ONLY WAITING MAKES THE MACHINE BUSY. The ratio has two parts: the processor went slower, which draws the loop and the test out alike, and both waited for other work, which
// comes in lumps that one may meet and the other not. The second is the ratio over the loop's own processor ratio, and the limit `BUSY` is held against that alone. Held against the
// whole, it left 1474 of 1731 tests unread: at 0.6 GHz the processor alone was 5 to 12 times slower than in its best burst, however calm the machine. The division itself holds there: 53
// known tests read again at 0.6 to 0.7 GHz came to 0.99 of their listed times in the median (`measurements/2027-01-01/f536-t12-waiting/results.md`).
//
// NOT SEEN: a slow disk, which the loop does not wait for, and under load a test that mostly waits, which has no such floor.
// PROCESS: TESTS_DECIDE_ON_VALUES.slow_test_rewritten

use std::hint::black_box;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant, SystemTime};

use serde_json::{json, Map, Value};

use super::{alive, own, spent, Ran};

// How many times a test is timed alone at most. A GUESS.
pub(super) const RUNS: usize = 3;
// The waiting past which a reading is little to go by: the ratio, less what of it is the processor's slowness. A GUESS.
// PROCESS: GUESS
const BUSY: f64 = 3.0;
// How many times its bar a test must take where the waiting is past `BUSY`. A GUESS.
// PROCESS: GUESS
const BUSY_BY: f64 = 2.0;
// And where there is no ratio, which is also how many times a bar, raised by the ratio, ends a run. A GUESS.
// PROCESS: GUESS
pub(super) const FAR: f64 = 10.0;

// The processor seconds taken off a run for the start of its program, in the namespaces' wrap, at the processor's full speed: a slow one draws the start out as it does the test, so it
// comes off after the division. Taken off before it, it left the most of a start in, and those 53 read 1.39 times their listed times. Half of 475 starts took 7 ms, the longest 20. A GUESS.
// PROCESS: GUESS
const START: f64 = 0.02;

// The turns of the loop: 14 to 22 ms on the machine this was made on, in either build. A GUESS.
// PROCESS: GUESS
const TURNS: u32 = if cfg!(test) {
    1_000
} else if cfg!(debug_assertions) {
    1_000_000
} else {
    4_000_000
};
// The programs that each starts. A GUESS.
// PROCESS: GUESS
const STARTS: u32 = if cfg!(test) { 0 } else { 4 };
// About how long one takes, in seconds, and how many stand beside a test at most. GUESSES.
// PROCESS: GUESS
const LONG: f64 = 0.015;
// PROCESS: GUESS
pub(super) const MOST: usize = 10;
// How many loops a batch has while the least time is being learned, and how many it takes in all. GUESSES.
// PROCESS: GUESS
const LEARN: usize = 50;
// PROCESS: GUESS
pub(super) const KNOWN: usize = 200;
// The seconds from one batch to the next, so that they meet the load of moments far apart: 6 hours. A GUESS.
// PROCESS: GUESS
pub(super) const APART: f64 = 6.0 * 3_600.0;
// The days after which it is learned anew, so that a machine or a compiler since made slower is not taken for a busy one. A GUESS.
// PROCESS: GUESS
const STANDS: f64 = 30.0;
// Where it is kept, under the common git directory.
const FILE: &str = "karo-cache/calm-loop.json";

// The machine's load at a moment: how many times its least the loop took by the clock, and how many times by its processor time. Neither is under 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Load {
    pub(super) ratio: f64,
    pub(super) slower: f64,
}

impl Load {
    // How many times longer the loop took for waiting its turn, the processor's own slowness taken out.
    fn wait(self) -> f64 {
        (self.ratio / self.slower).max(1.0)
    }
}

// Times that many loops now: the load they met, or none while their least is not known.
pub(super) type Beat = Box<dyn Fn(usize) -> Option<Load> + Send + Sync>;
// Runs the test program with the words it is given, ended where it takes longer than the time.
pub(super) type Alone<'a> = &'a dyn Fn(&[String], Option<Duration>) -> Ran;

// The loop and its programs' starts in seconds, and the loop's processor seconds. A unit test starts no program.
fn turn() -> (f64, f64) {
    let (began, used) = (Instant::now(), spent::thread());
    let mut x = 1u64;
    for i in 0..TURNS {
        x = black_box(x.wrapping_mul(6_364_136_223_846_793_005)).wrapping_add(u64::from(i));
    }
    black_box(x);
    let used = spent::thread() - used;
    #[cfg_attr(
        test,
        expect(
            clippy::reversed_empty_ranges,
            reason = "a test's loops start no program"
        )
    )]
    for _ in 0..STARTS {
        let _ = karo_os::spawn::output(&mut karo_os::tool::command("true"));
    }
    (began.elapsed().as_secs_f64(), used)
}

// The processor's name, of `/proc/cpuinfo`'s text.
pub(super) fn machine(cpuinfo: &str) -> Option<&str> {
    let line = cpuinfo.lines().find(|l| l.starts_with("model name"))?;
    Some(line.split_once(':')?.1.trim())
}

// The timing of the loop in the repository of the tree at `root`.
pub(super) fn beat(root: &Path) -> Beat {
    let at = karo_gate_core::codeid::common_git_dir(root).map(|d| d.join(FILE));
    let learned = AtomicBool::new(false);
    Box::new(move |loops| {
        let cpu = std::fs::read_to_string("/proc/cpuinfo").unwrap_or_default();
        let key = format!("{} {TURNS} {STARTS} starts", machine(&cpu)?);
        let first = !learned.swap(true, Ordering::Relaxed);
        let now = karo_os::iso::now();
        load((at.as_deref()?, &key), (first, now), loops, &turn)
    })
}

// The load that `count` turns met, by the least kept in the file `at` for the machine and build `key`, the least learned further first where too few loops
// are in, this is the run's `first` and the last batch is `APART` old. What cannot be written is learned by a later run.
pub(super) fn load(
    (at, key): (&Path, &str),
    (first, now): (bool, f64),
    count: usize,
    turn: &dyn Fn() -> (f64, f64),
) -> Option<Load> {
    let text = std::fs::read_to_string(at).unwrap_or_default();
    let mut all: Map<String, Value> = serde_json::from_str(&text).unwrap_or_default();
    let of = |what: &str| all.get(key)?.get(what)?.as_f64();
    let stood = of("since").filter(|since| now - since < STANDS * 86_400.0);
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a count this file wrote"
    )]
    let kept =
        stood.and_then(|since| Some((since, (of("least")?, of("cpu")?), of("loops")? as usize)));
    let mut batch = kept.and_then(|_| of("batch"));
    let (since, mut least, mut loops) = kept.unwrap_or((now, (f64::INFINITY, f64::INFINITY), 0));
    let less = |a: (f64, f64), b: (f64, f64)| (a.0.min(b.0), a.1.min(b.1));
    let (was, before) = (least, loops);
    let due = batch.is_none_or(|last| now - last >= APART);
    if loops < KNOWN && first && due {
        least = (0..LEARN).map(|_| turn()).fold(least, less);
        loops += LEARN;
        batch = Some(now);
    }
    let took: Vec<(f64, f64)> = (0..count).map(|_| turn()).collect();
    least = took.iter().copied().fold(least, less);
    if least != was || loops > before {
        let (clock, cpu) = least;
        let row =
            json!({"since": since, "least": clock, "cpu": cpu, "loops": loops, "batch": batch});
        all.insert(key.to_owned(), row);
        let new = at.with_extension(format!("new-{}", std::process::id()));
        let _ = std::fs::create_dir_all(at.parent().unwrap_or(Path::new(".")));
        let _ = std::fs::write(&new, Value::Object(all).to_string())
            .and_then(|()| std::fs::rename(&new, at));
    }
    let (clock, used) = took.iter().fold((0.0, 0.0), |s, t| (s.0 + t.0, s.1 + t.1));
    let count = f64::from(u32::try_from(count).unwrap_or(u32::MAX));
    (loops >= KNOWN).then(|| Load {
        ratio: clock / (count * least.0),
        slower: used / (count * least.1),
    })
}

// One run of a test alone: the seconds it took, the ratio of its moment and the part of it that was waiting, the calm seconds that its processor time alone shows, whether it was ended for its length and whether it passed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Took {
    pub(super) seconds: f64,
    pub(super) ratio: Option<f64>,
    pub(super) wait: Option<f64>,
    pub(super) floor: f64,
    pub(super) ended: bool,
    pub(super) passed: bool,
}

impl Took {
    // What it would have taken on a calm machine, as read where there is no ratio.
    pub(super) fn calm(&self) -> f64 {
        (self.seconds / self.ratio.unwrap_or(1.0)).max(self.floor)
    }

    // Whether its calm time is at `bar` or more. A run ended for its length is past any: how much longer it would have gone on nobody knows, and
    // a load that rose while it ran would otherwise make a test that never ends a fast one.
    pub(super) fn past(&self, bar: f64) -> bool {
        self.ended || self.calm() >= bar
    }

    // Whether it surely is past `bar`: where the run waited much, it must be further off, but for what its processor time shows.
    pub(super) fn over(&self, bar: f64) -> bool {
        let by = match self.wait {
            None => FAR,
            Some(w) if w > BUSY => BUSY_BY,
            Some(_) => 1.0,
        };
        self.past(by * bar) || self.floor >= bar
    }

    // Whether its calm time can be written down: the load is known, and no more than `BUSY` of it was waiting.
    pub(super) fn steady(&self) -> bool {
        self.wait.is_some_and(|w| w <= BUSY)
    }

    // The machine's part in it, for whoever reads the time.
    pub(super) fn load(&self) -> String {
        let known = self.ratio.zip(self.wait);
        known.map_or("load unknown".to_owned(), |(r, w)| {
            format!("load {r:.1}, waiting {w:.1}")
        })
    }
}

// The runs of tests one after another, each between two loops: the one after a run is the one before the next.
pub(super) struct Timer<'a> {
    beat: &'a dyn Fn(usize) -> Option<Load>,
    // the loops last timed, how many and what they said
    last: Option<(usize, Option<Load>)>,
}

impl<'a> Timer<'a> {
    pub(super) fn new(beat: &'a dyn Fn(usize) -> Option<Load>) -> Self {
        Self { beat, last: None }
    }

    // The test `name`, which took `about` so many seconds before, run once by `alone` and ended at `most` calm seconds. None where the program gave
    // no time for it.
    pub(super) fn run(
        &mut self,
        (name, about): (&str, f64),
        most: Option<f64>,
        alone: Alone,
    ) -> Option<Took> {
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "a small count, clamped"
        )]
        let count = ((about / LONG).round() as usize).clamp(1, MOST);
        let last = self.last.filter(|(n, _)| *n >= count);
        let before = last.map_or_else(|| (self.beat)(count), |(_, said)| said);
        let words = [
            own(&alive::TIMES),
            own(&[name, "--exact", "--test-threads=1"]),
        ];
        let most = most.map(|s| s * before.map_or(1.0, |b| b.ratio));
        let began = SystemTime::now();
        let ran = alone(&words.concat(), most.map(Duration::from_secs_f64));
        let used = spent::since(began).unwrap_or(0.0);
        let after = (self.beat)(count);
        self.last = Some((count, after));
        let ended = ran.stderr.contains(alive::ENDED);
        let (_, lines) = alive::split(&ran.stdout);
        let read = tests(&lines).find(|(_, n)| *n == name).map(|(t, _)| t);
        let seconds = if ended { most } else { read }?;
        let met = before.zip(after);
        let slower = met.map(|(a, b)| a.slower.min(b.slower));
        Some(Took {
            seconds,
            ratio: met.map(|(a, b)| a.ratio.max(b.ratio)),
            wait: met.map(|(a, b)| a.wait().max(b.wait())),
            floor: slower.map_or(0.0, |s| (used / s - START).clamp(0.0, seconds)),
            ended,
            passed: ran.code == 0,
        })
    }
}

// Each test of a run's per-test `lines` with its time, by the name the program lists it under.
pub(super) fn tests(lines: &[String]) -> impl Iterator<Item = (f64, &str)> {
    let all = alive::timed(lines).into_iter();
    all.map(|(t, n)| (t, n.strip_suffix(" - should panic").unwrap_or(n)))
}
