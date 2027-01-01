// THE STEPS OF A CHECK OR A REPAIR LAID AS THE REPORT OF THE TASKS LAYS THEM (S3378), one list of bullets in the order things happened: steps
// that ran at the same time stand under one bullet by the clock, by that report's own rule ([`together`]), a step that ran alone is one of its own,
// and so is time that no step covers. So the bullets of one level add up to the one above them, but for those of a group, which ran at once.
//
// A STEP THAT LIES WHOLLY INSIDE ANOTHER'S TIME IS STILL A STEP BESIDE IT: the checks run many at a time, so a compile inside a suite's time may be of any
// of the suites then on, and the log does not say of which.
//
// Everything here is a plain value with a name, each bullet of the same names ([`node`]); the words stand in the templates. A report of another
// run of checks (F534.T09) lays its steps by [`laid`] too.
// PROCESS: TASK_USAGE_LOGGED.ttt_together_stands_together, TASK_USAGE_LOGGED.ttt_line_clear_alone

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{json, Value};

use super::super::ttt::{ending, gap, starting, together, Repaired, GAP, GAP_S, OVERLAP, REST};
use super::read::Step;
use super::told::{secs, BARE_S};

// Steps in a row, each under this and none failed, are told as one bullet with their count and their sum.
// PROCESS: GUESS (the 36 looks at whether a crate needs a compile, 0.1 s each, of check-5119)
const SMALL_S: f64 = 1.0;

// A bullet: what it `is`, its seconds, and every other name that a template can ask of one, `more` having those that this one fills.
fn node(is: &str, secs: f64, more: Value) -> Value {
    let mut out = json!({"is": is, "secs": secs, "kind": "", "name": "", "names": [], "count": 1, "kinds": [], "failed": 0, "idle": 0, "what": "",
        "detail": null, "turns": 0, "compiles": 0, "tests": 0, "cut": false, "all": secs, "under": []});
    if let (Some(out), Value::Object(more)) = (out.as_object_mut(), more) {
        out.extend(more);
    }
    out
}

// The slowest tests that the attempt's own `log` names of the crate `of`, as it has them.
fn slowest(log: &str, of: &str) -> Option<String> {
    let mut lines = log.lines();
    lines.find(|l| l.contains(&format!("test on {of}: test result")))?;
    let mut own = lines.take_while(|l| l.contains("SLOW:"));
    own.find_map(|l| Some(l.split_once("its slowest tests: ")?.1.to_owned()))
}

// The slowest cases of a suite or tests of a crate that its own line names, as the attempt's log words them; none for a line of before S3366.
fn named(row: &Value) -> Option<String> {
    let each = row["slowest"].as_array()?.iter();
    let each = each.map(|c| format!("{} {:.3} s", c["name"].as_str().unwrap_or("?"), secs(c)));
    Some(each.collect::<Vec<_>>().join(", "))
}

// The crates that a build compiled, the longest first where the log has their times.
fn units(row: &Value) -> Vec<Value> {
    let mut all: Vec<Value> = row["units"].as_array().cloned().unwrap_or_default();
    all.sort_by(|a, b| secs(b).total_cmp(&secs(a)));
    let each = all.iter();
    each.map(|u| json!({"crate": u["crate"], "kind": u["kind"], "secs": secs(u)}))
        .collect()
}

// How long `s` ran inside `span`: the lane's log times a check to the half second, so a step can reach over its edge.
fn within(s: &Step, span: (f64, f64)) -> f64 {
    (s.span.1.min(span.1) - s.span.0.max(span.0)).max(0.0)
}

fn step(s: &Step, (span, log): ((f64, f64), &str)) -> Value {
    let detail = json!({"code": s.code, "compiled": s.row["compiled"].as_u64(), "crates": s.row["crates"].as_array().map_or(0, Vec::len),
        "units": units(&s.row), "again": s.row["again"], "same": s.row["same"], "git": s.row["git_starts"].as_u64().unwrap_or(0),
        "log": s.row["log"].as_str().unwrap_or_default(), "slowest": named(&s.row).or_else(|| slowest(log, &s.name)).unwrap_or_default()});
    let more =
        json!({"kind": s.kind, "name": s.name, "failed": i32::from(s.failed()), "detail": detail});
    node("step", within(s, span), more)
}

// `steps`, by their start, in the sets that ran together, by the start of each: one that ran alone is a set of itself.
fn sets<'a>(steps: &[&'a Step]) -> Vec<Vec<&'a Step>> {
    let shares = |a: &Step, b: &Step| {
        let inside = |a: &Step, b: &Step| a.span.0 < b.span.0 && b.span.1 < a.span.1;
        let shared = a.span.1.min(b.span.1) - a.span.0.max(b.span.0);
        shared >= OVERLAP || inside(a, b) || inside(b, a)
    };
    let all = steps.iter().enumerate();
    let moments = all.map(|(n, s)| -> BTreeSet<usize> {
        let after = steps.iter().enumerate().skip(n + 1);
        let on = after
            .take_while(|(_, o)| o.span.0 <= s.span.1)
            .filter(|(_, o)| shares(s, o));
        on.map(|(m, _)| m).chain([n]).collect()
    });
    // by the first of each, so by its start
    let mut out = together(moments);
    out.sort();
    out.into_iter()
        .map(|set| set.into_iter().map(|n| steps[n]).collect())
        .collect()
}

// The steps by their kind, in the order that the kinds began.
fn by_kind<'a>(set: &[&'a Step]) -> Vec<(&'a str, Vec<&'a Step>)> {
    let mut out: Vec<(&str, Vec<&Step>)> = Vec::new();
    for s in set {
        match out.iter_mut().find(|k| k.0 == s.kind) {
            Some(one) => one.1.push(s),
            None => out.push((&s.kind, vec![s])),
        }
    }
    out
}

// What a bullet of several steps says of them all.
fn of_all(set: &[&Step], under: &[Value]) -> Value {
    let kinds = by_kind(set).into_iter();
    let kinds = kinds.map(|(kind, own)| json!({"kind": kind, "count": own.len()}));
    let idle = set.iter().filter(|s| s.row["compiled"] == 0).count();
    json!({"kinds": kinds.collect::<Value>(), "count": set.len(), "failed": set.iter().filter(|s| s.failed()).count(), "idle": idle, "under": under})
}

// The bullet of the steps `set` that ran together for `secs` by the clock. Of one kind, each step stands under it, the longest first. Of several, the
// kinds do, each by the clock of its own steps, with those in their order under it.
fn group(set: &[&Step], secs: f64, at: ((f64, f64), &str)) -> Value {
    let kinds = by_kind(set);
    let mut under: Vec<Value> = if kinds.len() == 1 {
        set.iter().map(|s| step(s, at)).collect()
    } else {
        kinds.iter().map(|(_, own)| of_kind(own, at)).collect()
    };
    under.sort_by(|a, b| self::secs(b).total_cmp(&self::secs(a)));
    node("group", secs, of_all(set, &under))
}

// The bullet of all the steps of one kind among those that ran together.
fn of_kind(own: &[&Step], at: ((f64, f64), &str)) -> Value {
    if let [one] = own {
        return step(one, at);
    }
    let mut list = List::default();
    for (set, secs, _) in clocked(own, at.0) {
        list.put(&set, secs, at);
    }
    match <[Value; 1]>::try_from(list.out) {
        Ok([one]) => one,
        Err(under) => {
            let sum = under.iter().map(secs).sum();
            node("kind", sum, of_all(own, &under))
        }
    }
}

// The sets of `steps` in their order inside `span`, each with its seconds by the clock and those that no step covers before it.
fn clocked<'a>(steps: &[&'a Step], span: (f64, f64)) -> Vec<(Vec<&'a Step>, f64, f64)> {
    let mut at = span.0;
    let each = sets(steps).into_iter().map(|set| {
        let from = set[0].span.0.clamp(at, span.1);
        let to = set.iter().map(|s| s.span.1).fold(from, f64::max);
        let to = to.min(span.1);
        let bare = from - at;
        at = to;
        (set, to - from, bare)
    });
    each.collect()
}

// One level of bullets, as it grows.
#[derive(Default)]
struct List<'a> {
    out: Vec<Value>,
    // The short steps at its end that are one bullet, with their seconds.
    small: Vec<(&'a Step, f64)>,
    // The gaps too short for a bullet of their own, by what the program did in them: how many and their sum.
    gaps: BTreeMap<&'static str, (u64, f64)>,
}

impl<'a> List<'a> {
    fn put(&mut self, set: &[&'a Step], secs: f64, at: ((f64, f64), &str)) {
        let [one] = set else {
            self.small.clear();
            self.out.push(group(set, secs, at));
            return;
        };
        if secs >= SMALL_S || one.failed() {
            self.small.clear();
            self.out.push(step(one, at));
            return;
        }
        if !self.small.is_empty() {
            self.out.pop();
        }
        self.small.push((one, secs));
        let told = match &self.small[..] {
            [_] => step(one, at),
            all => short(all),
        };
        self.out.push(told);
    }

    // Time that no step covers: `what` the program did in it, where that is known.
    fn gap(&mut self, secs: f64, what: Option<&'static str>) {
        let what = what.unwrap_or_default();
        if secs >= GAP {
            self.small.clear();
            self.out.push(node("gap", secs, json!({"what": what})));
        } else if secs > 0.0 {
            let one = self.gaps.entry(what).or_default();
            *one = (one.0 + 1, one.1 + secs);
        }
    }

    fn done(mut self) -> Vec<Value> {
        let gaps = std::mem::take(&mut self.gaps);
        // less than the page can show is none
        let gaps = gaps
            .into_iter()
            .filter(|(_, (_, secs))| *secs >= REST)
            .map(|(what, (n, secs))| node("gap", secs, json!({"what": what, "count": n})));
        self.out.extend(gaps);
        self.out
    }
}

// The bullet of the short steps `all`, which came one after another: under it each kind of them, where there are several.
fn short(all: &[(&Step, f64)]) -> Value {
    let steps: Vec<&Step> = all.iter().map(|s| s.0).collect();
    let kinds = by_kind(&steps);
    let one = |(kind, own): &(&str, Vec<&Step>)| {
        let each = all.iter().filter(|s| s.0.kind == *kind);
        let mut more = of_all(own, &[]);
        more["names"] = own
            .iter()
            .map(|s| s.name.as_str())
            .filter(|n| !n.is_empty())
            .collect();
        node("short", each.map(|s| s.1).sum(), more)
    };
    if let [only] = &kinds[..] {
        return one(only);
    }
    let under: Vec<Value> = kinds.iter().map(one).collect();
    node(
        "short",
        under.iter().map(secs).sum(),
        of_all(&steps, &under),
    )
}

// The bullets of a check that took `span`, `steps` its own by their start and `log` the text that it wrote.
pub fn laid(steps: &[&Step], span: (f64, f64), log: &str) -> Vec<Value> {
    // the shared cache's own span stands around the compiles and tests
    let own: Vec<&Step> = steps.iter().copied().filter(|s| !s.over()).collect();
    let secs = span.1 - span.0;
    if own.is_empty() {
        let bare = node("gap", secs, json!({}));
        return Some(bare).filter(|_| secs >= BARE_S).into_iter().collect();
    }
    let known = |secs: f64, what: &'static str| Some(what).filter(|_| secs <= GAP_S);
    let mut list = List::default();
    let mut last: Option<&Step> = None;
    let mut covered = span.0;
    for (set, secs, bare) in clocked(&own, span) {
        let what = match last {
            None => known(bare, starting()),
            Some(last) => gap(&last.kind, &set[0].kind).and_then(|what| known(bare, what)),
        };
        list.gap(bare, what);
        list.put(&set, secs, (span, log));
        covered += bare + secs;
        last = set.into_iter().max_by(|a, b| a.span.1.total_cmp(&b.span.1));
    }
    let rest = span.1 - covered;
    list.gap(rest, known(rest, ending()));
    list.done()
}

// The bullets of the repair `r` in the stretch `span` of its builder, as the report of the tasks tells them. A step that ran on into a check stands with
// its seconds up to it and is `cut`: the rest of it is that check's.
pub fn mended(r: &Repaired, span: (f64, f64)) -> Vec<Value> {
    let mut list = List::default();
    let mut at = span.0;
    let mut began = false;
    for s in &r.steps {
        let from = s["from"].as_f64().unwrap_or(0.0);
        let to = from + secs(s);
        let (a, b) = (from.max(at), to.min(span.1));
        began |= from < span.0;
        if b <= a {
            continue;
        }
        if began {
            list.gap(a - at, None);
        } else if a > at {
            list.out.push(node("start", a - at, json!({})));
        }
        began = true;
        at = b;
        let cut = to - from - (b - a) > GAP;
        // what it was made of is known for all of it alone
        let mut more =
            json!({"name": s["name"], "cut": cut, "all": to - from, "under": s["under"]});
        if from >= span.0 {
            for key in ["turns", "compiles", "tests"] {
                more[key] = s[key].clone();
            }
        }
        list.out.push(node("model", b - a, more));
    }
    list.gap(span.1 - at, None);
    list.done()
}

// What the shared compile cache had ready for the check, what it lacked, and how many of our libraries it kept, by its own steps.
pub fn cached(steps: &[&Step]) -> Value {
    let of = |key: &str| {
        let each = steps.iter().filter(|s| s.over());
        each.filter_map(|s| s.row[key].as_u64()).sum::<u64>()
    };
    json!({"hits": of("hits"), "misses": of("misses"), "libraries": of("libraries")})
}
