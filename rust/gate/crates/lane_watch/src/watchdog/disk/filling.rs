// PROCESS: DISK_SWEPT_BY_AGE.swept_hourly
// A disk running out while its sweeps end on time, so that [`super::found`] is silent. Builds take tens of gigabytes and give them back
// within hours, and none of that is said: a disk is short under its floor, or where it stands so far under the low point of the day before,
// and has so fallen in the last hours, that either fall would bring it there within a day. A forecast whose time passed with the disk no
// lower is not told again. The rest stays in the sweeps' record, which gives, for the disk of the repository and the build output
// (the image) and for `/tmp`'s, what was freed, what was free as the sweep ended, and the largest folders passed over and why
// (`rust/guard/upkeep/src/guards/scratch_sweep_hooks/sweep/hourly/passed.rs`). Said for each disk once and then hourly. Before either, and
// whatever is free, comes a sweep whose time ran out with no build folder reached, or that found none where sweeps before it did (the
// project's setting lost, or its folder): that one gives nothing back.

use std::path::Path;

use karo_lane_facts::builds_outside;
use serde_json::{json, Value};

use super::super::{stall, stamp, Finding};

// GUESS knob: below this many gigabytes free the image is short. A runner starts a sweep at once at 40, so that sweep has had its try
// before anything is said.
// PROCESS: DISK_SWEPT_BY_AGE.swept_hourly
pub const IMAGE_FLOOR_GB: f64 = 30.0;
pub const IMAGE_FLOOR_KNOB: &str = "LANE_WATCHDOG_DISK_FLOOR_GB";
// GUESS knob: the same for `/tmp`'s disk.
// PROCESS: DISK_SWEPT_BY_AGE.swept_hourly
pub const TMP_LOW_GB: f64 = 20.0;
pub const TMP_LOW_KNOB: &str = "LANE_WATCHDOG_TMP_LOW_GB";

// The two days compared, and the time between two sayings of a sweep that reached no build folder.
// PROCESS: DISK_SWEPT_BY_AGE.swept_hourly
const DAY: f64 = 86_400.0;
// GUESS knob: the hours a forecast's rate is read over. Sweeps are hourly, so a dip given back shows within them.
// PROCESS: DISK_SWEPT_BY_AGE.swept_hourly
const RECENT: f64 = 6.0 * 3600.0;

// The finding's kind in the watchdog's log.
pub const KIND: &str = "disk-filling";

// The gigabytes free under which each disk is short.
#[derive(Debug, Clone, Copy)]
pub struct Bounds {
    pub image: f64,
    pub tmp: f64,
}

impl Bounds {
    // The bounds from `env`; a knob that is no number is the default.
    pub fn of(env: &dyn Fn(&str) -> Option<String>) -> Self {
        let knob = |k, d| crate::locks::knob(env, k, d).unwrap_or(d);
        Self {
            image: knob(IMAGE_FLOOR_KNOB, IMAGE_FLOOR_GB),
            tmp: knob(TMP_LOW_KNOB, TMP_LOW_GB),
        }
    }
}

// One disk's part of a sweep that ended: when, and its gigabytes freed and left free.
struct Pass<'a> {
    t: f64,
    freed: f64,
    free: f64,
    passed: &'a Value,
}

// Whether line `l`'s image figures are of the disk `on`, that of the last line to name one. A line that names none is taken, but where it
// found no build folder: those written before a line named its disk gave the free space of the home's `.cache`.
// PROCESS: DISK_SWEPT_BY_AGE.swept_hourly
fn of_image(l: &Value, on: Option<u64>) -> bool {
    l["disk"]
        .as_u64()
        .map_or(l["folders"]["of"] != 0, |d| Some(d) == on)
}

// `disk`'s part of each sweep in `record`, in order, its free space under `free`. A line that lacks one of the figures is no pass, and
// the image's are those of one disk alone ([`of_image`]).
fn passes<'a>(record: &'a [Value], disk: &str, free: &str) -> Vec<Pass<'a>> {
    let gb = |v: &Value| v.as_f64().map(|b| b / 1e9);
    let on = record.iter().rev().find_map(|l| l["disk"].as_u64());
    record
        .iter()
        .filter(|l| disk != "image" || of_image(l, on))
        .filter_map(|l| {
            Some(Pass {
                t: karo_os::iso::parse(l["utc"].as_str()?)?,
                freed: gb(&l["freed"][disk])?,
                free: gb(&l[free])?,
                passed: &l["passed"][disk],
            })
        })
        .collect()
}

// A disk's low point of the day before, what it has free now and had free some hours ago, and when the fall of those hours reaches the
// floor.
struct Trend {
    was: f64,
    then: (f64, f64),
    at: f64,
}

// The trend at the sweep at `i` where it reaches `floor` within a day, by the fall from the low point of the day before to what is free now
// and by the fall of the last hours both: space a dip took and gave back is in neither. None where that sweep left more free than the one
// before, is under the floor, which is said as it stands, or the record does not hold two days.
// PROCESS: DISK_SWEPT_BY_AGE.swept_hourly
fn trend(all: &[Pass], i: usize, floor: f64) -> Option<Trend> {
    let (now, free) = (all[i].t, all[i].free);
    let before = &all[..i];
    let last = before.last()?;
    if free > last.free || free < floor || now - all[0].t < 2.0 * DAY {
        return None;
    }
    // the low point of the sweeps that ended one to two days before this one
    let aged = before
        .iter()
        .filter(|p| (DAY..2.0 * DAY).contains(&(now - p.t)));
    let was = aged.map(|p| p.free).min_by(f64::total_cmp)?;
    // the first sweep of the last hours, or the one before this where they hold no other
    let then = before.iter().find(|p| now - p.t <= RECENT).unwrap_or(last);
    let reaches = |fall: f64, secs: f64| (fall > 0.0).then(|| (free - floor) / fall * secs);
    let day = reaches(was - free, DAY)?;
    let lately = reaches(then.free - free, now - then.t)?;
    (day < DAY && lately < DAY).then_some(Trend {
        was,
        then: (then.free, then.t),
        at: now + lately,
    })
}

// Whether `log`, the watchdog's, holds a forecast for `disk` whose time passed in the day before `now` with the disk, now `free`, no lower
// than when it was told: it did not come true.
// PROCESS: DISK_SWEPT_BY_AGE.swept_hourly
fn untrue(log: &[Value], disk: &str, now: f64, free: f64) -> bool {
    let told = log.iter().filter_map(|l| l["found"].as_array()).flatten();
    told.filter(|f| f["kind"] == KIND && f["evidence"]["disk"] == disk)
        .filter_map(|f| {
            let by = karo_os::iso::parse(f["evidence"]["by"].as_str()?)?;
            Some((by, f["evidence"]["free_gb"].as_f64()?))
        })
        .any(|(by, then)| by <= now && now - by < DAY && free >= then)
}

// The largest folders the last sweep in `all` to size any passed over, as the finding names them. A sweep that freed something sizes none.
fn largest(all: &[Pass]) -> String {
    let Some((p, folders)) = all
        .iter()
        .rev()
        .find_map(|p| Some((p, p.passed["largest"].as_array()?)))
    else {
        return "none sized".to_owned();
    };
    let named: Vec<String> = folders
        .iter()
        .filter_map(|f| {
            let gb = f["bytes"].as_f64()? / 1e9;
            let (folder, why) = (f["folder"].as_str()?, f["why"].as_str()?);
            Some(format!("{folder} {gb:.1} GB ({why})"))
        })
        .collect();
    let left = match p.passed["unsized"].as_u64() {
        Some(n) if n > 0 => format!("; {n} more not sized"),
        _ => String::new(),
    };
    let named = if named.is_empty() {
        "none sized".to_owned()
    } else {
        named.join(", ")
    };
    format!("{named}{left}, as of {}", stamp(p.t))
}

// The key of a run of sweeps that began at `since`, for `what`, in its period of `again` seconds at `now`; None where `log`, the
// watchdog's, has said it or the clock is behind the sweep's.
fn fresh(log: &[Value], what: &str, since: f64, now: f64, again: f64) -> Option<String> {
    let n = stall::period(since, now, 0.0, again)?;
    let key = format!("{what}:{}", stall::key(since, n));
    (!stall::said(log, KIND, &key)).then_some(key)
}

// Whether the sweep of line `l` found no build folder, here or on the external drive. A line without the count is unknown, and no such one.
// The drive's scratch folder, which the sweep finds by the drive's own setting whatever `builds` says, is no build folder.
fn found_none(l: &Value) -> bool {
    let builds = |at: &String| !Path::new(at).ends_with(builds_outside::SCRATCH);
    let outside = l["outside"].as_object();
    l["folders"]["of"] == 0 && !outside.is_some_and(|o| o.keys().any(builds))
}

// The finding where the last sweep in `record`, ended within `bound` seconds, ran out of time with none of the build folders reached, or
// found none though the record has a sweep that did. The record tells the second and not the setting, which the watchdog reads from the
// same file as the sweep: lost, it is lost to both. A project that names no folder never had one found, and is not told. Said
// once for an unbroken run of such sweeps and then daily, since a mend takes its hours to reach the tools the sweep runs.
fn unreached(record: &[Value], log: &[Value], now: f64, bound: f64) -> Option<Finding> {
    let ends: Vec<(f64, &Value)> = record
        .iter()
        .filter_map(|l| Some((karo_os::iso::parse(l["utc"].as_str()?)?, l)))
        .collect();
    let of = |l: &Value| l["folders"]["of"].as_u64().unwrap_or(0);
    let some = record.iter().any(|l| of(l) > 0);
    let none = |l: &Value| {
        let ran_out = l["cut"] == true && of(l) > 0 && l["folders"]["reached"] == 0;
        ran_out || some && found_none(l)
    };
    let run = ends.iter().rev().take_while(|(_, l)| none(l));
    let since = run.last()?.0;
    let (t, last) = ends.last().filter(|(t, _)| now - t < bound)?;
    let key = fresh(log, "unreached", since, now, DAY)?;
    let free = last["free_after"].as_f64().unwrap_or(0.0) / 1e9;
    let line = if found_none(last) {
        format!(
            "watchdog: the disk sweep ended at {} found no build folder, where sweeps before it did, so it gave none of their space back \
             ({free:.1} GB free) - see that `builds` of [folders] in .settings/project/names.toml of the coordinator's tree names the \
             folder the builds go in and that `make disk-sweep` there lists them; do nothing where the project took its folder out",
            stamp(*t),
        )
    } else {
        format!(
            "watchdog: the disk sweep ended at {} reached none of the {} build folders: its {} s ran out first, so it gave none of their \
             space back ({free:.1} GB free) - find what took the time (its line in karo-lane/disk-sweep.jsonl gives each part) and file the \
             mend, or do nothing where an open task mends it; a folder freed by hand or lower ages do not",
            stamp(*t),
            last["folders"]["of"],
            last["secs"],
        )
    };
    Some(Finding {
        kind: KIND,
        line,
        evidence: json!({"key": key, "free_gb": free}),
    })
}

// The findings at `now`: a last sweep that reached no build folder, then one for each disk that is short or will be within a day as its
// last sweep, ended within `bound` seconds, left it, and which `log`, the watchdog's, has not said in this period of `again` seconds. The
// periods count from the first such sweep of an unbroken run of them. An older sweep is [`super::found`]'s to say.
#[must_use]
pub fn found(
    common: &Path,
    log: &[Value],
    now: f64,
    (bound, again): (f64, f64),
    b: &Bounds,
) -> Vec<Finding> {
    let record = super::record(common);
    let disks = [
        (
            "image",
            "free_after",
            b.image,
            "the image (repository and build output)",
        ),
        ("tmp", "tmp_free_after", b.tmp, "/tmp"),
    ];
    let mut out: Vec<Finding> = unreached(&record, log, now, bound).into_iter().collect();
    for (disk, free, floor, name) in disks {
        let all = passes(&record, disk, free);
        let short = |i: usize| all[i].free < floor || trend(&all, i, floor).is_some();
        let run = (0..all.len()).rev().take_while(|i| short(*i)).last();
        let (Some(first), Some(last)) = (run, all.last()) else {
            continue;
        };
        let forecast = trend(&all, all.len() - 1, floor);
        if now - last.t >= bound || forecast.is_some() && untrue(log, disk, now, last.free) {
            continue;
        }
        let Some(key) = fresh(log, disk, all[first].t, now, again) else {
            continue;
        };
        let by = forecast.as_ref().map(|t| stamp(t.at));
        let how = forecast.map_or_else(
            || format!("under {floor:.0} GB"),
            |t| {
                format!(
                    "under {floor:.0} GB by {} at this rate: it fell from {:.1} GB at {}, and the low point of the day before was {:.1} GB",
                    stamp(t.at),
                    t.then.0,
                    stamp(t.then.1),
                    t.was
                )
            },
        );
        out.push(Finding {
            kind: KIND,
            line: format!(
                "watchdog: {name} has {:.1} GB free, {how}; the disk sweep ended at {} freed {:.1} GB - the largest passed over: {} - free \
                 one of them by hand once nothing uses it, or lower the ages the sweep goes by (make disk-sweep lists what it would take now)",
                last.free,
                stamp(last.t),
                last.freed,
                largest(&all),
            ),
            evidence: json!({"key": key, "disk": disk, "by": by, "free_gb": last.free, "freed_gb": last.freed}),
        });
    }
    out
}

#[cfg(test)]
mod tests;
