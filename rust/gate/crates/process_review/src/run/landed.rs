// WHETHER A TASK THAT A RUN FILED HELPED: once it has stood on `develop` for `look-after-hours` (`look-tail-after-hours` where its slow runs were the matter), its step's figure is read again by the command it was
// filed with. One whose figure fell by no more than it varies from day to day did not help, and goes to the cause reader, whose `OUT`
// files its removal. Where the figure varies by more than `varies-too-much` of what it was, hardly any mend could be told from that, and the
// reading after the landing still holds the mend's own fall: such a one is not settled (`helped` is null) and is read again at each run, until
// `settled-after-hours`, when every day that the reading is taken over comes after the landing.
// PROCESS: PROCESS_REVIEWED_DAILY.run_after_a_days_tasks

use karo_records::features::lookup::{home, Kind};
use serde_json::{json, Value};

use super::{said, Place, Settings};

// The tasks judged now, by the rows `before` this run, and the words on each that could not be read.
#[must_use]
pub fn judged(
    place: &Place<'_>,
    set: &Settings,
    before: &[Value],
    now: &str,
) -> (Vec<Value>, Vec<String>) {
    let list = |field: &'static str| {
        before
            .iter()
            .filter_map(move |r| r[field].as_array())
            .flatten()
    };
    let known = |mark: &Value| list("landed").any(|l| l["mark"] == *mark && !l["helped"].is_null());
    let now = karo_os::iso::parse(now).unwrap_or_default();
    let (mut out, mut untold) = (Vec::new(), Vec::new());
    for f in list("filed")
        .filter(|f| f["step"].is_string() && f["figure"].is_number() && !known(&f["mark"]))
    {
        let Some((task, at)) = closed(place, f["mark"].as_str().unwrap_or_default()) else {
            continue;
        };
        // the loss of a tail is taken over some days, all of which must come after the landing
        let wait = if f["tail"] == true {
            "look-tail-after-hours"
        } else {
            "look-after-hours"
        };
        if now - at < set.number(wait) * 3600.0 {
            continue;
        }
        let asks = asks(&f["step"], f["tail"] == true);
        let asks: Vec<&str> = asks.iter().map(String::as_str).collect();
        let read = (place.make)(&asks).ok();
        let Some((is, Some(varies))) = read.as_deref().and_then(said::number) else {
            untold.push(format!(
                "{task}: its figure, or how far that varies, could not be read"
            ));
            continue;
        };
        let was = f["figure"].as_f64().unwrap_or_default();
        let helped = was - is > varies;
        let unsettled = !helped
            && varies > was * set.number("varies-too-much")
            && now - at < set.number("settled-after-hours") * 3600.0;
        let helped = (!unsettled).then_some(helped);
        out.push(json!({"task": task, "mark": f["mark"], "step": f["step"], "tail": f["tail"], "before": was, "after": is, "varies": varies, "should": f["should"], "helped": helped, "tokens": spent(place, &task)}));
    }
    (out, untold)
}

// What `make` is asked for the figure of `step`: a day's seconds in its slow runs where those were what stood out (`tail`), since its usual time
// says nothing of a mend of them; its usual time else.
#[must_use]
pub fn asks(step: &Value, tail: bool) -> Vec<String> {
    let step = format!("STEP={}", step.as_str().unwrap_or_default());
    let of = tail.then(|| "OF=tail".to_owned());
    ["step-times".to_owned(), step]
        .into_iter()
        .chain(of)
        .collect()
}

// The closed task on `develop` that was filed under `mark`, and when it was closed there, in seconds since 1970.
fn closed(place: &Place<'_>, mark: &str) -> Option<(String, f64)> {
    let develop = karo_project::text("{branches.develop}");
    let dir = home(Kind::Standalone).replacen("/open/", "/closed/", 1);
    let forms = karo_records::features::task_file::forms(&format!("watch: {mark}"));
    let mut words = vec!["grep", "-l", "-x", "-F"];
    words.extend(forms.iter().flat_map(|f| ["-e", f.as_str()]));
    words.extend([develop, "--", &dir]);
    let found = (place.git)(&words).ok()?;
    let path = found.lines().last()?.split_once(':')?.1.to_owned();
    let added = (place.git)(&[
        "log",
        "--diff-filter=A",
        "--format=%ct",
        develop,
        "--",
        &path,
    ])
    .ok()?;
    let id = path.rsplit('/').next()?.strip_suffix(".md")?;
    Some((id.to_owned(), added.lines().next()?.trim().parse().ok()?))
}

// The usage log, in the git common directory.
pub const USAGE: &str = "karo-events/usage/usage.jsonl";

// The tokens that the standalone task `id` took, by the usage log.
fn spent(place: &Place<'_>, id: &str) -> u64 {
    let log = std::fs::read(place.common.join(USAGE)).unwrap_or_default();
    let log = String::from_utf8_lossy(&log);
    let named = format!("\"{id}\"");
    let rows = log.lines().filter(|l| l.contains(&named));
    let rows = rows.filter_map(|l| serde_json::from_str::<Value>(l).ok());
    let own = rows.filter(|r| {
        r["tasks"]
            .as_array()
            .is_some_and(|t| t.contains(&json!(id)))
    });
    own.filter_map(|r| r["tokens"]["total"].as_u64())
        .max()
        .unwrap_or(0)
}

// Whether the runs are to file nothing more: over half of the last `judged` tasks did not help, by the rows `all`.
#[must_use]
pub fn stopped(set: &Settings, all: &[Value]) -> bool {
    let n = set.count("judged");
    let landed: Vec<&Value> = all
        .iter()
        .filter_map(|r| r["landed"].as_array())
        .flatten()
        .filter(|l| !l["helped"].is_null())
        .collect();
    let last = landed.iter().rev().take(n);
    n > 0 && landed.len() >= n && last.filter(|l| l["helped"] == false).count() * 2 > n
}
