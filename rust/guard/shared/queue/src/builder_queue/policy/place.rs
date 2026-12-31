// PROCESS: BUILDER_SCHEDULING_POLICY.perf_by_benefit
// A TASK'S NUMBER, by which the queue orders all work that no class of the record and no feature `first` ranks: the higher the sooner. It is
// the points of what the task is ([`Kind`]), plus its saving in proportion, plus its age where the record gives age any points (none by default: each weight
// tried lost more minutes to waiting). Of two alike the older goes first. A saving has no cut-off and no fraction of it is
// lost, so a larger one never stands below a smaller. One whose size is not said is unsaid and not 0: its task keeps the points of a saving.
//
// The points stand in the record's `[points]` table ([`Points`], [`super::FILE`]), so that a changed one orders the next pick with no build.
// Replayed over two windows of 2026-12-25 to 31, this order lost fewer minutes and fewer tokens to waiting than five classes with no sizes,
// at the same wait of critical bugs (`docs/process/BUILDER_SCHEDULING_POLICY/measurements/2026-12-30/s2451-number/results.md`).

use karo_lane::class_tags::labels::Weight;
use karo_lane::class_tags::severity::{self, Severity};
use karo_lane::class_tags::{bugfix, measurement};

use super::benefit;

// The points as the record gives them.
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Points {
    // A bug that lost work or gave a wrong result unseen.
    pub critical: f64,
    // A task that says it saves time or tokens, whatever the size.
    pub saving: f64,
    // Next after what is critical, ahead of other bug fixes and process improvements: the GM's ruling of 2026-12-16.
    pub measurement: f64,
    // Any other bug that happened.
    pub bug: f64,
    pub rest: f64,
    // A bug that never happened.
    pub theoretical: f64,
    // For each percent of a week's spend saved.
    pub week_percent: f64,
    // For each 100 minutes a day saved.
    pub minutes_100: f64,
    // For each 100 tasks filed since.
    pub age_100: f64,
}

impl Default for Points {
    fn default() -> Self {
        Self {
            critical: 400.0,
            saving: 300.0,
            measurement: 350.0,
            bug: 200.0,
            rest: 100.0,
            theoretical: 0.0,
            week_percent: 20.0,
            minutes_100: 10.0,
            age_100: 0.0,
        }
    }
}

impl Eq for Points {}

impl Points {
    // The record's `[points]` table, a name it leaves out at its default.
    //
    // # Errors
    // A name that is none of them, or a value that is no number of 0 or more: a negative one would put a larger saving lower.
    pub fn of(table: &serde_json::Value) -> Result<Self, String> {
        let said: Self = serde_json::from_value(table.clone()).map_err(|e| e.to_string())?;
        let held = serde_json::to_value(said).unwrap_or_default();
        let wrong = |(_, v): &(&String, &serde_json::Value)| v.as_f64().is_none_or(|v| v < 0.0);
        match held.as_object().into_iter().flatten().find(wrong) {
            Some((name, _)) => Err(format!("{name} is no number of 0 or more")),
            None => Ok(said),
        }
    }

    fn of_kind(&self, kind: Kind) -> f64 {
        match kind {
            Kind::Critical => self.critical,
            Kind::Saving => self.saving,
            Kind::Measurement => self.measurement,
            Kind::Bug => self.bug,
            Kind::Forward => f64::midpoint(self.rest, self.bug),
            Kind::Rest => self.rest,
            Kind::Theoretical | Kind::Behind => self.theoretical,
        }
    }
}

// What a task is to the number; one that is several counts as the first of these.
#[derive(
    Debug,
    Clone,
    Copy,
    Default,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    serde::Serialize,
    serde::Deserialize,
)]
pub enum Kind {
    Critical,
    Measurement,
    Saving,
    Bug,
    // Plain work of a feature whose form puts it forward (`all`, a floor not met): half way from other plain work to a bug.
    Forward,
    #[default]
    Rest,
    Theoretical,
    // Plain work of a feature that holds its floor: behind other plain work.
    Behind,
}

impl Kind {
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Self::Critical => "critical bug",
            Self::Saving => "saving",
            Self::Measurement => "measurement",
            Self::Bug => "bug",
            Self::Rest => "other work",
            Self::Forward => "work of a feature put forward",
            Self::Theoretical => "theoretical bug",
            Self::Behind => "work of a feature at its floor",
        }
    }
}

// What the number is made of, read from a task's line; the savings in millionths, so that work compares as whole numbers.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Worth {
    pub kind: Kind,
    // Minutes a day, where they are said.
    pub minutes: Option<u64>,
    // Percent of a week's spend, where it is said.
    pub week: Option<u64>,
}

// The unit a number is compared in.
// PROCESS: NONE
const MILLION: f64 = 1e6;

// `n` in millionths; an estimate is no negative number and none past a billion counts for more.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "clamped to 0..=1e15, well inside u64"
)]
fn micro(n: f64) -> u64 {
    (n * MILLION).round().clamp(0.0, 1e15) as u64
}

#[expect(
    clippy::cast_precision_loss,
    reason = "an estimate in millionths stays far under 2^53"
)]
fn whole(micro: u64) -> f64 {
    micro as f64 / MILLION
}

impl Worth {
    // The worth of the task whose line after its id is `title` and whose types are `types` (`Lane, Speed-up`); `perf` where it is
    // performance work by its section's heading.
    #[must_use]
    pub fn of(title: &str, types: &str, perf: bool) -> Self {
        let said = benefit::of(title);
        let is = |t: &str| types.split(',').any(|own| own.trim() == t);
        let how_bad = severity::of(title);
        let kind = if matches!(how_bad, Some(Severity::Showstopper | Severity::Critical)) {
            Kind::Critical
        } else if is("Measurement") || measurement(title) {
            Kind::Measurement
        } else if perf || said.is_some() || is("Speed-up") || is("Token-efficiency") {
            Kind::Saving
        } else if bugfix(title) && how_bad != Some(Severity::Theoretical) {
            Kind::Bug
        } else if bugfix(title) {
            Kind::Theoretical
        } else {
            Kind::Rest
        };
        Self {
            kind,
            minutes: said.as_ref().and_then(|b| b.said_minutes()).map(micro),
            week: said.and_then(|b| b.week).map(micro),
        }
    }

    // The worth with its feature's form counted, `tier` from [`super::form_tier`]: a form moves plain work alone, as it did among classes.
    #[must_use]
    pub fn of_form(&self, tier: usize) -> Self {
        let kind = match (self.kind, tier) {
            (Kind::Rest, 0 | 1) => Kind::Forward,
            (Kind::Rest, 3) => Kind::Behind,
            (kind, _) => kind,
        };
        Self {
            kind,
            ..self.clone()
        }
    }

    // The more pressing of two tasks worked as one piece, and the larger of each saving.
    #[must_use]
    pub fn or(self, other: Self) -> Self {
        Self {
            kind: self.kind.min(other.kind),
            minutes: self.minutes.max(other.minutes),
            week: self.week.max(other.week),
        }
    }

    // The number under `p` of a task `behind` tasks older than the newest, in millionths, and its parts as a reader is told them.
    #[must_use]
    pub fn number(&self, p: &Points, behind: usize) -> (u64, String) {
        let base = p.of_kind(self.kind);
        let tokens = self.week.map_or(0.0, whole) * p.week_percent;
        let time = self.minutes.map_or(0.0, whole) / 100.0 * p.minutes_100;
        let behind = f64::from(u32::try_from(behind).unwrap_or(u32::MAX));
        let age = behind / 100.0 * p.age_100;
        let unsaid = self.kind == Kind::Saving && self.minutes.is_none() && self.week.is_none();
        let all = base + tokens + time + age;
        // a part that adds nothing is left out, but a saving that is not said is told as such
        let told = |n: f64| (n * 10.0).round() / 10.0;
        let mut said = self.kind.word().to_owned();
        if unsaid {
            said += ", size not said";
        }
        for (name, n) in [("tokens", tokens), ("time", time), ("age", age)] {
            if n > 0.0 {
                said += &format!(", {name} {}", told(n));
            }
        }
        (micro(all), format!("number {} ({said})", told(all)))
    }
}

// `number` multiplied by the weight `by`, in thousandths, of the label `label`, and its parts as a reader is told them.
#[must_use]
pub fn weighed((n, said): (u64, String), label: &str, by: u32) -> (u64, String) {
    let all = u64::try_from(u128::from(n) * u128::from(by) / 1000).unwrap_or(u64::MAX);
    let told = (whole(all) * 10.0).round() / 10.0;
    let by = Weight::Times(by);
    (
        all,
        format!("number {told} (x{by} by label {label}: {said})"),
    )
}

// The number of a standalone task's id (`S2451`, `S2288a`), which are given in the order of filing; none for a feature's.
#[must_use]
pub fn filed(id: &str) -> Option<usize> {
    let digits = id.strip_prefix('S')?;
    let end = digits
        .find(|c: char| !c.is_ascii_digit())
        .unwrap_or(digits.len());
    digits[..end].parse().ok()
}
