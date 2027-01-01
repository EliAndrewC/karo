// `make fixed-compile`, and its line at a look: how long one fixed compile takes before and after, and the builders over that time, which is
// the work a minute can carry. Nothing is compiled for it: over twelve hours of one compile timed every two minutes, the samples of the
// processor's wait and speed gave the same time, hour by hour, so the sampler's lines tell both sides of any trial, the hours before it too.
//
// It explains and does not judge. Over four days the builders over it put 70 of 100 pairs of hours in the order of their tasks handed in
// (docs/process/SETTING_CHANGED_WITHOUT_TASK/measurements/2027-01-01/s3493-fixed-compile/results.md).
// PROCESS: SETTING_CHANGED_WITHOUT_TASK.trial_looked_at

use std::path::Path;

use karo_lane_facts::machine_load::slowed;
use serde_json::{json, Value};

use super::conditions::{samples, FEWEST};
use crate::measure::how_sure::known::Period;
use crate::measure::how_sure::sums::num;

// The command of a sheet whose looks tell it.
pub const COMMAND: &str = "make fixed-compile";
// The seconds S2505's compile takes at 1 GHz with no wait for a processor: the middle of 345 timed on 2026-12-28.
// PROCESS: SETTING_CHANGED_WITHOUT_TASK.trial_looked_at
const SECONDS: f64 = 6.5;

// The means of a side's samples: builders at work, the per cent of the time that work waited for a processor, the cores' mean speed in GHz, and
// the power limit in W. The speed falls as more cores work, at one limit too, so the limits stand beside it and it is laid on neither.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Side {
    builders: f64,
    wait: f64,
    ghz: f64,
    limit: f64,
}

impl Side {
    fn of(common: &Path, spans: &[Period]) -> Option<Self> {
        let (mut sums, mut n) = ([0.0; 4], 0);
        for span in spans {
            samples(common, *span, |_, line| {
                let row: Value = serde_json::from_str(line).unwrap_or_default();
                let read = [
                    row["held"].as_array().map(|h| num(h.len())),
                    // the kernel's average of a minute
                    row["own"]["cpu_some"][1].as_f64(),
                    row["cpu_ghz"].as_f64(),
                    row["cpu_limit_w"].as_f64(),
                ];
                if read.iter().all(Option::is_some) {
                    for (sum, of) in sums.iter_mut().zip(read.iter().flatten()) {
                        *sum += of;
                    }
                    n += 1;
                }
            });
        }
        let [builders, wait, ghz, limit] = sums.map(|s| s / num(n));
        (n >= FEWEST && ghz > 0.0).then_some(Self {
            builders,
            wait,
            ghz,
            limit,
        })
    }

    fn seconds(&self) -> f64 {
        SECONDS * slowed(self.wait) / self.ghz
    }

    fn carries(&self) -> f64 {
        self.builders / self.seconds()
    }

    fn kept(&self) -> Value {
        let hundredth = |x: f64| (x * 100.0).round() / 100.0;
        json!({"seconds": hundredth(self.seconds()), "builders": hundredth(self.builders), "carries": hundredth(self.carries()), "ghz": hundredth(self.ghz), "limit_w": hundredth(self.limit)})
    }

    fn said(&self) -> String {
        format!(
            "{:.1} s with {:.1} builders at {:.2} GHz and a power limit of {:.0} W",
            self.seconds(),
            self.builders,
            self.ghz,
            self.limit
        )
    }
}

// The fixed compile over the two sides of a trial, with its words under `said`; none where a side has too few samples.
pub fn compared(common: &Path, [before, after]: [&[Period]; 2]) -> Option<Value> {
    let (b, a) = (Side::of(common, before)?, Side::of(common, after)?);
    let said = format!(
        "One fixed compile, reckoned from the samples: {} before, {} now, {:.2} times as long ({:.2} by the wait for a processor, {:.2} by its speed, which falls with more cores at work as with a lower limit). Builders over that time, the work a minute can carry: {:.2} to {:.2}. It explains and judges nothing.",
        b.said(),
        a.said(),
        a.seconds() / b.seconds(),
        slowed(a.wait) / slowed(b.wait),
        b.ghz / a.ghz,
        b.carries(),
        a.carries()
    );
    Some(json!({"before": b.kept(), "after": a.kept(), "said": said}))
}
