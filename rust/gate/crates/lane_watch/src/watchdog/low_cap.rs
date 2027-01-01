// A LOW POWER CAP THAT STAYS, said once a stretch: the laptop's firmware holds the processor to 17 W once the cooling fails, where it does half
// the work of 25 W, and every time read in it looks like slow code. The GM keeps an ice pack under the laptop and alone can change it, so the
// session is told at work or not, and tells them. On 2026-12-31 it stood so from 8:00 to 11:20 PM and was found by hand.
//
// In the night hours it is expected, nobody being there to change the pack, so nothing is said. The first check after them gives one line for the
// morning report, with how long the cap was low, where it was.
// PROCESS: COORDINATOR_KEPT_AWAKE.low_cap_told

use std::path::Path;

use karo_lane_facts::machine_load::{self, LOW_W};
use serde_json::{json, Value};

use super::noted::Note;
use super::{overload, Finding};
use crate::locks;

pub const KIND: &str = "low-power-cap";
pub(super) const NOTE: Note = Note {
    kind: KIND,
    file: "low-cap.json",
};
pub(super) const MORNING: Note = Note {
    kind: "low-power-cap-night",
    file: "low-cap-night.json",
};

// GUESS knobs (`LANE_WATCHDOG_LOW_CAP_W`, `LANE_WATCHDOG_LOW_CAP_S`): the watts at or under which the cap is low, and the seconds it must have
// stood so. The same seconds are the least of a night worth a line.
// PROCESS: COORDINATOR_KEPT_AWAKE.low_cap_told
const WATTS_KNOB: &str = "LANE_WATCHDOG_LOW_CAP_W";
const LENGTH_KNOB: &str = "LANE_WATCHDOG_LOW_CAP_S";
// PROCESS: COORDINATOR_KEPT_AWAKE.low_cap_told
const LENGTH_S: f64 = 1_200.0;
// GUESS: the share of those seconds' samples that must be low. Host's own watchdog raises the cap for 2 to 3.5 minutes at a time in such a stretch.
// PROCESS: COORDINATOR_KEPT_AWAKE.low_cap_told
const SHARE: f64 = 0.8;
// GUESS: a stretch is over once this long has passed with no such reading.
// PROCESS: COORDINATOR_KEPT_AWAKE.low_cap_told
const QUIET_S: f64 = 3_600.0;
// GUESS knobs (`LANE_WATCHDOG_NIGHT_FROM`, `LANE_WATCHDOG_NIGHT_TO`): the GM's night, in hours of their clock from midnight on, from bedtime to morning.
// PROCESS: COORDINATOR_KEPT_AWAKE.low_cap_told
const NIGHT: [(&str, f64); 2] = [
    ("LANE_WATCHDOG_NIGHT_FROM", 0.0),
    ("LANE_WATCHDOG_NIGHT_TO", 8.0),
];
// The seconds between two samples. A stretch with under half its samples says nothing.
// PROCESS: NONE - the sampler's own interval
const SAMPLE_S: f64 = 10.0;

// What the last seconds say: the mean cap, speed and fan over them, where the cap stood low and work ran.
#[derive(Debug, PartialEq)]
struct Low {
    watts: f64,
    ghz: f64,
    rpm: Option<f64>,
}

// The reading of the samples `lines` over the `length` seconds to `now`; none where too few stand, work ran in under half of them, or the cap was
// at `watts` or less in under [`SHARE`] of them.
fn low(lines: &str, now: f64, length: f64, watts: f64) -> Option<Low> {
    let (mut n, mut low, mut worked, mut fans) = (0.0, 0.0, 0.0, 0.0);
    let mut sums = [0.0; 3];
    for line in lines.lines().rev() {
        let Ok(row) = serde_json::from_str::<Value>(line) else {
            continue;
        };
        let at = row["utc"].as_str().and_then(karo_os::iso::parse);
        let Some((at, cap)) = at
            .zip(row["cpu_limit_w"].as_f64())
            .filter(|(t, _)| *t <= now)
        else {
            continue;
        };
        if at <= now - length {
            break;
        }
        n += 1.0;
        low += f64::from(u8::from(cap <= watts));
        let held = row["held"].as_array().is_some_and(|h| !h.is_empty());
        worked += f64::from(u8::from(held || row["rustc"].as_u64() > Some(0)));
        sums[0] += cap;
        sums[1] += row["cpu_ghz"].as_f64().unwrap_or_default();
        if let Some(rpm) = row["fan_rpm"].as_f64() {
            fans += 1.0;
            sums[2] += rpm;
        }
    }
    let is = n * SAMPLE_S * 2.0 >= length && worked * 2.0 >= n && low >= SHARE * n;
    is.then(|| Low {
        watts: sums[0] / n,
        ghz: sums[1] / n,
        rpm: (fans > 0.0).then(|| sums[2] / fans),
    })
}

// The finding at `now`: in the night hours none.
#[must_use]
pub fn found(common: &Path, env: &dyn Fn(&str) -> Option<String>, now: f64) -> Vec<Finding> {
    // a knob that is no number is the default
    let knob = |k, d| locks::knob(env, k, d).unwrap_or(d);
    let (watts, length) = (knob(WATTS_KNOB, LOW_W), knob(LENGTH_KNOB, LENGTH_S));
    let [from, to] = NIGHT.map(|(k, d)| knob(k, d) * 3_600.0);
    #[expect(clippy::cast_precision_loss, reason = "some hours")]
    let theirs = now + karo_os::iso::gm_utc_offset_hours() as f64 * 3_600.0;
    let midnight = now - theirs.rem_euclid(86_400.0);
    if (midnight + from..midnight + to).contains(&now) {
        return Vec::new();
    }
    let night = (now >= midnight + to).then_some((midnight + from, midnight + to));
    let night = night.and_then(|n| morning(common, n, watts, length));
    night
        .into_iter()
        .chain(stretch(common, now, watts, length))
        .collect()
}

// The notice of a stretch, where one has begun, or the last was not handed on.
fn stretch(common: &Path, now: f64, watts: f64, length: f64) -> Option<Finding> {
    let mut note = NOTE.kept(common);
    let Some(low) = low(&overload::samples(common), now, length, watts) else {
        return NOTE.unsaid(&note);
    };
    if note["last"].as_f64().is_some_and(|t| now - t <= QUIET_S) {
        note["last"] = json!(now);
        // one that cannot be noted is said again an hour on, and costs the watch nothing
        let _ = NOTE.put(common, &note);
        return NOTE.unsaid(&note);
    }
    let fan = low
        .rpm
        .map_or_else(String::new, |r| format!(", the fan at {r:.0} rpm"));
    let line = format!(
        "watchdog: THE LAPTOP IS HELD AT A LOW POWER CAP - {:.1} W at the mean over the last {:.0} minutes, while work ran, the processor at {:.2} GHz{fan}. The ice pack under it has probably warmed up: with a cold one it holds 25 W under load. Tell the GM at once, in those words: the laptop is slow for its cooling and not for our code. Until it is back, no time of ours is held against one from before",
        low.watts,
        length / 60.0,
        low.ghz
    );
    let note = json!({"from": now, "last": now, "line": line, "said": false});
    // one whose note cannot be written is not said, or it would be said each minute
    NOTE.put(common, &note).ok()?;
    Some(NOTE.finding(&line, now))
}

// The line on the night just over, worked out once, where the cap stood low for `least` seconds of it or more.
fn morning(common: &Path, night: (f64, f64), watts: f64, least: f64) -> Option<Finding> {
    let note = MORNING.kept(common);
    if note["from"] == json!(night.0) {
        return MORNING.unsaid(&note);
    }
    let each = machine_load::minutes(common, night);
    let low = each
        .values()
        .filter(|l| l.capped > 0 && l.watts <= watts)
        .count();
    let minutes = f64::from(u32::try_from(low).unwrap_or(u32::MAX));
    let line = format!(
        "watchdog: for the morning report, one line at most: the power cap stood at {watts:.0} W or less for {:.1} hours of the night, which is expected with no fresh ice pack and no fault; times of those hours are slow for the laptop's cooling",
        minutes / 60.0
    );
    let told = minutes * 60.0 >= least;
    MORNING
        .put(
            common,
            &json!({"from": night.0, "line": line, "said": !told}),
        )
        .ok()?;
    told.then(|| MORNING.finding(&line, night.0))
}

#[cfg(test)]
mod tests;
