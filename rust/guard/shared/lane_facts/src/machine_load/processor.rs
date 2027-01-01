// WHAT THE PROCESSOR WAS LET DO over a stretch, for the head of each report of times: its speed, its temperature and its power cap, the hours
// under a low cap, and the hours told apart where the speed or the cap moved. The temperature alone misleads: it stood at 81 to 82 C under both
// caps of S3486, at 0.65 GHz under the one and 1.38 under the other, so the speed and the cap stand with it.
//
// Every sample of the stretch counts, those of idle hours too: this says what the machine was, and judges no time ([`super::over`] does).
// PROCESS: DECISION_REMEASURED_AT_TRIGGER.time_judged_with_load

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;

use karo_os::iso;
use serde_json::{json, Value};

use super::{each_line, field, minute, CAPS_APART, LOW_W};

// PROCESS: NONE (the seconds of an hour)
const HOUR_S: f64 = 3_600.0;
// The sampler's names for the speed in GHz, the temperature in C and the power cap in W, in the order they are told.
const FIELDS: [&str; 3] = ["\"cpu_ghz\":", "\"cpu_temp_c\":", "\"cpu_limit_w\":"];

// Each field's sum and how many samples held it.
#[derive(Clone, Copy, Default)]
struct Sums([(f64, f64); 3]);

impl Sums {
    fn add(&mut self, more: &Self) {
        for (own, (sum, n)) in self.0.iter_mut().zip(more.0) {
            own.0 += sum;
            own.1 += n;
        }
    }

    fn mean(&self, n: usize) -> Option<f64> {
        let (sum, count) = self.0[n];
        (count > 0.0).then(|| sum / count)
    }

    // Whether the speed or the cap of `next` is another than here. The speed goes as about the square of the cap.
    fn moved(&self, next: &Self) -> bool {
        let apart = |n: usize, by: f64| {
            let both = self.mean(n).zip(next.mean(n));
            both.is_some_and(|(a, b)| a.max(b) >= a.min(b) * by)
        };
        apart(0, CAPS_APART * CAPS_APART) || apart(2, CAPS_APART)
    }

    fn told(&self) -> [String; 3] {
        let said = |n: usize, places: usize, unit: &str, none: &str| {
            let none = || none.to_owned();
            self.mean(n)
                .map_or_else(none, |v| format!("{v:.places$} {unit}"))
        };
        [
            said(0, 2, "GHz", "speed not on record"),
            said(1, 0, "C", "temperature not on record"),
            said(2, 1, "W", "not on record"),
        ]
    }
}

// The processor over `span`, its ends in UTC seconds, as fields for a report's template: `speed`, `temperature` and `cap` with their units; `low`, the
// hours at a cap of `low_w` W or less, none where no cap is on record; `hours`, those that samples stand for; and `each`, the hours in rows of
// like ones, each `from`, `to` and the three, empty where nothing moved. Null where no sample holds any of the three.
// PROCESS: DECISION_REMEASURED_AT_TRIGGER.time_judged_with_load
#[must_use]
pub fn told(common: &Path, span: (f64, f64)) -> Value {
    let mut minutes: BTreeMap<i64, Sums> = BTreeMap::new();
    each_line(common, span.0, &mut |at, line| {
        let of = FIELDS.map(|f| field(line, f).map_or((0.0, 0.0), |v| (v, 1.0)));
        if span.0 <= at && at < span.1 && of.iter().any(|f| f.1 > 0.0) {
            minutes.entry(minute(at)).or_default().add(&Sums(of));
        }
    });
    if minutes.is_empty() {
        return Value::Null;
    }
    let mut whole = Sums::default();
    let mut hours: BTreeMap<i64, Sums> = BTreeMap::new();
    for (at, of) in &minutes {
        whole.add(of);
        hours.entry(at.div_euclid(60)).or_default().add(of);
    }
    // the hours from one to another and what they add up to
    let mut rows: Vec<(i64, i64, Sums)> = Vec::new();
    for (at, of) in hours {
        match rows.last_mut().filter(|r| r.1 == at && !r.2.moved(&of)) {
            Some(row) => {
                row.1 = at + 1;
                row.2.add(&of);
            }
            None => rows.push((at, at + 1, of)),
        }
    }
    // a stretch of like hours with a gap in its samples has not moved
    let moved = rows.windows(2).any(|w| w[0].2.moved(&w[1].2));
    let rows = rows.iter().filter(|_| moved).map(|(from, to, of)| {
        let [speed, temperature, cap] = of.told();
        let (from, to) = (hour(*from).max(span.0), hour(*to).min(span.1));
        json!({"from": utc(from), "to": utc(to), "speed": speed, "temperature": temperature, "cap": cap})
    });
    let low = minutes.values().filter_map(|m| m.mean(2));
    let low = low.filter(|w| *w <= LOW_W).count();
    let low = whole.mean(2).map(|_| of_minutes(low));
    let [speed, temperature, cap] = whole.told();
    json!({"speed": speed, "temperature": temperature, "cap": cap, "low_w": format!("{LOW_W:.0}"), "low": low,
        "hours": of_minutes(minutes.len()), "each": rows.collect::<Value>()})
}

#[expect(clippy::cast_precision_loss, reason = "hours since 1970")]
fn hour(at: i64) -> f64 {
    at as f64 * HOUR_S
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "seconds since 1970"
)]
fn utc(at: f64) -> String {
    iso::utc(at as u64)
}

fn of_minutes(n: usize) -> String {
    let n = f64::from(u32::try_from(n).unwrap_or(u32::MAX));
    format!("{:.1}", n / 60.0)
}

// What [`told`] gave, in words, for a page that no template makes: a line, then one for each row of hours where it moved.
#[must_use]
pub fn words(of: &Value) -> String {
    let text = |v: &Value| v.as_str().unwrap_or_default().to_owned();
    let three = |v: &Value| {
        let [speed, temperature, cap] = ["speed", "temperature", "cap"].map(|k| text(&v[k]));
        format!("{speed}, {temperature}, power cap {cap}")
    };
    if of.is_null() {
        return "The processor: no sample of its speed, temperature and power cap was kept.\n"
            .to_owned();
    }
    let hours = text(&of["hours"]);
    let mut out = format!("The processor, at the mean of {hours} h: {}", three(of));
    if let Some(low) = of["low"].as_str() {
        let _ = write!(
            out,
            "; {low} h at a cap of {} W or less",
            text(&of["low_w"])
        );
    }
    out += ".\n";
    for row in of["each"].as_array().into_iter().flatten() {
        let (from, to) = (text(&row["from"]), text(&row["to"]));
        let _ = writeln!(out, "- {from} to {to}: {}", three(row));
    }
    out
}

#[cfg(test)]
mod tests;
