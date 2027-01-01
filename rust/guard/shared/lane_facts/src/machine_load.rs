// HOW BUSY THE MACHINE WAS over a span, from the memory sampler's lines (`karo-events/samples`, one every ten seconds), for every tool that
// prints or judges a time: the same step takes six times as long on a busy machine, so a time alone says nothing of the change it is held
// against.
//
// A time is judged with two figures. The first is the share of the time that some process here waited for a processor (`own.cpu_some`, the
// kernel's average of a minute): with the times of four steps nobody changed it went as closely as the load average does, and it counts what
// waited here and not what ran (docs/process/DECISION_REMEASURED_AT_TRIGGER/measurements/2026-12-28/time-beside-load). The second is the
// processors' mean speed, which a power limit holds down though no more work waits (2027-01-01/s3520-speed-in-the-factor/ there). The disk's
// and the memory's stand beside them, to be read.
//
// The power cap stands beside them too, and by it times are kept apart: the laptop's firmware lowers it as the machine warms, and the same work
// under the same load ran at 0.65 GHz under 17.5 W and at 1.38 under 25 W (measurements/2027-01-01/s3486-power-caps/ there).
// PROCESS: DECISION_REMEASURED_AT_TRIGGER.time_judged_with_load

pub mod ran;

use std::collections::BTreeMap;
use std::io::{BufRead as _, BufReader};
use std::path::Path;

use karo_os::iso;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

// The samples' folder, under the git common directory (`measure_where`'s `shared/samples.rs` reads it by the same name).
const DIR: &str = "karo-events/samples";
// The processor stall, in per cent, that adds an idle machine's time once more to a step: 11.5, 12.2, 12.7 and 13.4 for four steps nobody
// changed, over 11,244 runs of 2026-12-26 to 28.
// PROCESS: DECISION_REMEASURED_AT_TRIGGER.time_judged_with_load
const DOUBLES: f64 = 12.0;
// The power of the processors' speed that a step's time goes by. Under 1, since a walk through memory does not wait for the clock: over the 81
// hours with runs from 2026-12-28 to 2027-01-01, four steps nobody changed scattered 0.79 to 0.86 times as much with it as by the wait alone.
// PROCESS: DECISION_REMEASURED_AT_TRIGGER.time_judged_with_load
const BY_SPEED: f64 = 0.5;
// The speed, in GHz, at which a step's time is told: the middle of the 30,390 samples of those days, so that the usual time of a step stays
// what it was by the wait alone.
// PROCESS: DECISION_REMEASURED_AT_TRIGGER.time_judged_with_load
const USUAL_GHZ: f64 = 1.28;
// The part of a step's time, the wait for a processor taken out, that its processor seconds come to where it is one that computes. Of 74 steps
// that logged both at two power caps, 67 came to 0.7 of it or more and 4 to under a tenth; the 3 between, at 0.40, 0.48 and 0.66, are the
// keeping of a run's test times (measurements/2027-01-01/s3607-who-goes-by-the-speed/ there).
// PROCESS: DECISION_REMEASURED_AT_TRIGGER.time_judged_with_load
const COMPUTES: f64 = 0.5;
// How many times as long an unchanged step takes in one span as in another from which the load is said to have moved. Of three tried on three
// unchanged steps, hour against hour, it caught the most false misses: 18 of 24 on days it was not chosen by, where 1.25 caught 7 (the same
// folder's past-cases.txt).
// PROCESS: DECISION_REMEASURED_AT_TRIGGER.time_judged_with_load
const MOVES: f64 = 1.1;
// How far a time strays beside what the load makes of it: of four tried by the same count the least, a wider one letting off more real slowdowns.
// PROCESS: DECISION_REMEASURED_AT_TRIGGER.time_judged_with_load
pub const DIFFERS: f64 = 1.25;
// How many times one span's mean power cap is another's from which their times are not compared. The speed goes as about the square of the cap,
// so this is 1.2 times in speed, within [`DIFFERS`]; from 1.05 on, 15 of 21 neighboring spans of four hours were apart, from here on 6.
// PROCESS: DECISION_REMEASURED_AT_TRIGGER.time_judged_with_load
const CAPS_APART: f64 = 1.1;
// The power cap, in W, at or under which the processor is held back by its heat: with an ice pack under the laptop it holds 25, without one 17.5.
// PROCESS: GUESS
pub const LOW_W: f64 = 20.0;

// The mean of a span's samples: the per cent of the time that some process waited for a processor, and that all waited for the disk or for
// memory; the processors' mean speed in GHz, over the `sped` samples of them that hold it; and the mean power cap in W over the `capped` that hold
// one, with the two caps that most of them had and how many did.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Load {
    pub cpu: f64,
    pub disk: f64,
    pub memory: f64,
    pub samples: u32,
    pub ghz: f64,
    pub sped: u32,
    pub watts: f64,
    pub capped: u32,
    pub most: [(f64, u32); 2],
}

// What a step spends its time on, which says whether the processor's speed is in that time: one that waits for the disk, the network, a
// model or a lock is not excused by a slow processor. A step that logs no processor seconds is of unknown kind.
// PROCESS: DECISION_REMEASURED_AT_TRIGGER.time_judged_with_load
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Computes,
    Waits,
    #[default]
    Unknown,
}

impl Kind {
    // By runs of one step, each its processor seconds and its clock seconds with the wait for a processor taken out ([`slowed`]).
    // PROCESS: DECISION_REMEASURED_AT_TRIGGER.time_judged_with_load
    #[must_use]
    pub fn of(runs: impl Iterator<Item = (f64, f64)>) -> Self {
        let (cpu, secs) = runs.fold((0.0, 0.0), |(a, b), (cpu, secs)| (a + cpu, b + secs));
        if secs <= 0.0 {
            Self::Unknown
        } else if cpu >= secs * COMPUTES {
            Self::Computes
        } else {
            Self::Waits
        }
    }
}

impl Load {
    fn add(&mut self, own: &Value) {
        let minute = |k: &str| own[k][1].as_f64().unwrap_or_default();
        self.samples += 1;
        let n = f64::from(self.samples);
        self.cpu += (minute("cpu_some") - self.cpu) / n;
        self.disk += (minute("io_full") - self.disk) / n;
        self.memory += (minute("mem_full") - self.memory) / n;
    }

    // The speed a sample's line holds, which one written before S2300, or on a host that shows none, does not.
    fn add_speed(&mut self, line: &str) {
        if let Some(ghz) = field(line, "\"cpu_ghz\":") {
            self.sped += 1;
            self.ghz += (ghz - self.ghz) / f64::from(self.sped);
        }
    }

    // The power cap a sample's line holds, counted in `each` by its tenths of a watt.
    fn add_cap(&mut self, line: &str, each: &mut BTreeMap<i64, u32>) {
        if let Some(watts) = field(line, "\"cpu_limit_w\":") {
            self.capped += 1;
            self.watts += (watts - self.watts) / f64::from(self.capped);
            *each.entry(tenths(watts)).or_default() += 1;
        }
    }

    // The two caps of `each` that most samples had, the commonest first.
    fn keep_most(&mut self, each: &BTreeMap<i64, u32>) {
        let mut each: Vec<(f64, u32)> = each
            .iter()
            .map(|(w, n)| (f64::from(i32::try_from(*w).unwrap_or(i32::MAX)) / 10.0, *n))
            .collect();
        each.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
        for (kept, one) in self.most.iter_mut().zip(each) {
            *kept = one;
        }
    }

    // As a record keeps it, to a tenth, the speed to a hundredth where one is held.
    #[must_use]
    pub fn kept(&self) -> Value {
        let tenth = |x: f64| (x * 10.0).round() / 10.0;
        let mut kept =
            json!({"cpu": tenth(self.cpu), "disk": tenth(self.disk), "memory": tenth(self.memory)});
        if self.sped > 0 {
            kept["ghz"] = json!((self.ghz * 100.0).round() / 100.0);
        }
        if self.capped > 0 {
            kept["watts"] = json!(tenth(self.watts));
        }
        kept
    }

    // The speed a time is judged with: none where most of the samples hold none, those few telling nothing of the rest.
    fn known_ghz(&self) -> Option<f64> {
        (self.sped * 2 > self.samples && self.ghz > 0.0).then_some(self.ghz)
    }

    // How many times as long as on an idle machine of the usual speed a step takes; by the wait alone where the speed is not known.
    // PROCESS: DECISION_REMEASURED_AT_TRIGGER.time_judged_with_load
    #[must_use]
    pub fn slowed(&self) -> f64 {
        let ghz = self.known_ghz().unwrap_or(USUAL_GHZ);
        slowed(self.cpu) * (USUAL_GHZ / ghz).powf(BY_SPEED)
    }

    // As [`Load::slowed`] for a step of `kind`: the speed is in the time of one that computes alone, and the wait in every one's.
    // PROCESS: DECISION_REMEASURED_AT_TRIGGER.time_judged_with_load
    #[must_use]
    pub fn slowed_for(&self, kind: Kind) -> f64 {
        match kind {
            Kind::Computes => self.slowed(),
            Kind::Waits | Kind::Unknown => slowed(self.cpu),
        }
    }

    // The mean speed in words, with how many of the samples hold one where not all do; nothing where none does.
    fn speed(&self) -> String {
        let part = match self.sped {
            0 => return String::new(),
            n if n == self.samples => String::new(),
            n => format!(" (by {n} of {} samples)", self.samples),
        };
        format!(", at a mean processor speed of {:.2} GHz{part}", self.ghz)
    }

    // The mean power cap in words, with the caps most samples had; nothing where none holds one.
    fn cap(&self) -> String {
        if self.capped == 0 {
            return String::new();
        }
        let most = self.most.iter().filter(|(_, n)| *n > 0);
        let most: Vec<String> = most.map(|(w, n)| format!("{w} W in {n}")).collect();
        format!(
            ", under a power cap of {:.1} W at the mean ({} of {} samples)",
            self.watts,
            most.join(", "),
            self.capped
        )
    }
}

// The number that stands after `name` in a sample's line.
fn field(line: &str, name: &str) -> Option<f64> {
    let (_, rest) = line.split_once(name)?;
    rest.split([',', '}']).next()?.trim().parse().ok()
}

#[expect(clippy::cast_possible_truncation, reason = "tenths of some watts")]
fn tenths(watts: f64) -> i64 {
    (watts * 10.0).round() as i64
}

// The load over `spans` together, each its two ends in UTC seconds, read only in the hours of them in which steps ran ([`ran`]), or in all of
// them where no event log tells of a step; none where no sample falls in those.
// PROCESS: DECISION_REMEASURED_AT_TRIGGER.time_judged_with_load
#[must_use]
pub fn over(common: &Path, spans: &[(f64, f64)]) -> Option<Load> {
    let first = spans.iter().map(|s| s.0).fold(f64::INFINITY, f64::min);
    let mut load = Load::default();
    let mut caps = BTreeMap::new();
    let ran = ran::since(common, first);
    for e in std::fs::read_dir(common.join(DIR)).ok()?.flatten() {
        let written = e.metadata().ok().and_then(|m| m.modified().ok());
        let written = written.and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok());
        let mine = e.file_name().to_string_lossy().starts_with("mem-samples");
        if !mine || written.is_none_or(|w| w.as_secs_f64() < first) {
            continue;
        }
        let Ok(file) = std::fs::File::open(e.path()) else {
            continue;
        };
        for line in BufReader::new(file).lines().map_while(Result::ok) {
            // the time and the one reading alone are parsed: a week holds 60,000 lines of 2 kB
            let at = line.strip_prefix("{\"utc\":\"").and_then(|l| l.get(..20));
            let Some(at) = at.and_then(iso::parse) else {
                continue;
            };
            let asked = spans.iter().any(|(from, to)| *from <= at && at < *to);
            if !asked || ran.as_ref().is_some_and(|r| !ran::within(r, at)) {
                continue;
            }
            let own = line.split_once("\"own\":").map(|(_, rest)| rest);
            let own = own.and_then(|o| serde_json::Deserializer::from_str(o).into_iter().next());
            if let Some(Ok(own)) = own {
                load.add(&own);
                load.add_speed(&line);
                load.add_cap(&line, &mut caps);
            }
        }
    }
    load.keep_most(&caps);
    (load.samples > 0).then_some(load)
}

// The minute that `at`, in UTC seconds, falls in.
#[expect(clippy::cast_possible_truncation, reason = "minutes since 1970")]
#[must_use]
pub fn minute(at: f64) -> i64 {
    (at / 60.0).floor() as i64
}

// The load of each minute from `from` to `to` that a sample stands for, with its speed and its power cap, so that each of a million runs can be laid beside its
// own minutes with the samples read once.
// PROCESS: DECISION_REMEASURED_AT_TRIGGER.time_judged_with_load
#[must_use]
pub fn minutes(common: &Path, (from, to): (f64, f64)) -> BTreeMap<i64, Load> {
    let mut all: BTreeMap<i64, Load> = BTreeMap::new();
    for e in std::fs::read_dir(common.join(DIR))
        .into_iter()
        .flatten()
        .flatten()
    {
        let written = e.metadata().ok().and_then(|m| m.modified().ok());
        let written = written.and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok());
        let old = written.is_none_or(|w| w.as_secs_f64() < from);
        if old || !e.file_name().to_string_lossy().starts_with("mem-samples") {
            continue;
        }
        let Ok(file) = std::fs::File::open(e.path()) else {
            continue;
        };
        for line in BufReader::new(file).lines().map_while(Result::ok) {
            let at = line.strip_prefix("{\"utc\":\"").and_then(|l| l.get(..20));
            let at = at.and_then(iso::parse).filter(|at| from <= *at && *at < to);
            let own = line.split_once("\"own\":").map(|(_, rest)| rest);
            let own = own.and_then(|o| serde_json::Deserializer::from_str(o).into_iter().next());
            if let (Some(at), Some(Ok(own))) = (at, own) {
                let load = all.entry(minute(at)).or_default();
                load.add(&own);
                load.add_speed(&line);
                load.add_cap(&line, &mut BTreeMap::new());
            }
        }
    }
    all
}

// The mean power cap over the minutes of `each` that `spans` touch; none where no sample of them holds one.
#[must_use]
pub fn cap_over(each: &BTreeMap<i64, Load>, spans: &[(f64, f64)]) -> Option<f64> {
    let (mut sum, mut n) = (0.0, 0.0);
    for (from, to) in spans.iter().filter(|(from, to)| from <= to) {
        for (_, l) in each.range(minute(*from)..=minute(*to)) {
            sum += l.watts * f64::from(l.capped);
            n += f64::from(l.capped);
        }
    }
    (n > 0.0).then(|| sum / n)
}

// How many times the mean power cap of `before` that of `now` is, where the two are apart by [`CAPS_APART`] or more, so that times of the two
// are not compared; none where they are alike or not both on record.
// PROCESS: DECISION_REMEASURED_AT_TRIGGER.time_judged_with_load
#[must_use]
pub fn caps_apart(before: Option<&Load>, now: Option<&Load>) -> Option<f64> {
    let of = |l: Option<&Load>| l.filter(|l| l.capped > 0 && l.watts > 0.0).map(|l| l.watts);
    let times = of(now)? / of(before)?;
    (times >= CAPS_APART || times <= 1.0 / CAPS_APART).then_some(times)
}

// That `before` and `now` stand at two power caps, in words, where they do.
// PROCESS: DECISION_REMEASURED_AT_TRIGGER.time_judged_with_load
#[must_use]
pub fn two_caps(before: Option<&Load>, now: Option<&Load>) -> Option<String> {
    caps_apart(before, now)?;
    Some(format!(
        "TWO POWER CAPS, {:.1} W before and {:.1} W now at the mean: times of the two are not compared, since the processor runs at another speed; take hours of both at one cap (`make sampler-report` prints a span's)",
        before?.watts, now?.watts
    ))
}

// How many times an idle machine's time a step takes where work waits for a processor `cpu` per cent of the time, whatever the speed.
#[must_use]
pub fn slowed(cpu: f64) -> f64 {
    1.0 + cpu / DOUBLES
}

// How many times as long a step nobody changed takes under `now` as under `before`, by the wait and the speed, or by the wait alone where the
// speed of either is not known; none where either is not on record.
#[must_use]
pub fn times(before: Option<&Load>, now: Option<&Load>) -> Option<f64> {
    let (before, now) = (before?, now?);
    if before.known_ghz().is_some() && now.known_ghz().is_some() {
        Some(now.slowed() / before.slowed())
    } else {
        Some(slowed(now.cpu) / slowed(before.cpu))
    }
}

// Which way the load moved a time by more than can be told apart: `Some(true)` made longer, `Some(false)` shorter, none where the two are
// near or not both on record.
#[must_use]
pub fn moved(times: Option<f64>) -> Option<bool> {
    let times = times?;
    (times >= MOVES || times <= 1.0 / MOVES).then_some(times > 1.0)
}

// A span's load in words.
#[must_use]
pub fn words(load: Option<&Load>) -> String {
    load.map_or_else(
        || "not on record".to_owned(),
        |l| {
            format!(
                "work waited for a processor {:.1}% of the time, for the disk {:.1}%, for memory {:.1}%{}{}",
                l.cpu,
                l.disk,
                l.memory,
                l.speed(),
                l.cap()
            )
        },
    )
}

// The load over `now` beside that over `before`, read from the clone's samples, in [`compared`]'s words.
#[must_use]
pub fn beside(common: &Path, before: (f64, f64), now: (f64, f64)) -> String {
    let of = |span| over(common, &[span]);
    compared(of(before).as_ref(), of(now).as_ref())
}

// Two spans' loads in words, and whether times of the two can be told apart from them: at two power caps they are not compared at all.
#[must_use]
pub fn compared(before: Option<&Load>, now: Option<&Load>) -> String {
    let times = times(before, now);
    let said = match (times, moved(times)) {
        (None, _) => "so whether the load moved a time is not known".to_owned(),
        (Some(t), None) => format!("so a step nobody changed takes {t:.2} times as long now, too near to matter"),
        (Some(t), Some(_)) => format!("so a step nobody changed takes {t:.2} times as long now: a time that moved by about as much says nothing of a change"),
    };
    let said = two_caps(before, now).unwrap_or(said);
    format!(
        "The machine before: {}; now: {}; {said}.",
        words(before),
        words(now)
    )
}

#[cfg(test)]
mod tests;
