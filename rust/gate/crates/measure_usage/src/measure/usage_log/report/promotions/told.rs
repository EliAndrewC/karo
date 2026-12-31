// One promotion told from its snapshot to its place on `develop`: parts that lie end to end, so that they add up to its time, and under each
// check the steps that it logged. Everything here is a plain value with a name; the words for each stand in the templates ([`super::template`]).

use serde_json::{json, Value};

use super::read::{Promotion, Run, Step};

// A stretch that no step covers is named from this length on.
// SOURCE: S3354's task text: "A stretch of over 10 seconds that no step covers is named as uncovered."
// PROCESS: NONE (the figure is that task's own)
pub const BARE_S: f64 = 10.0;

// Steps of one kind in a row, each under this, are told as one with their count and their sum.
// PROCESS: GUESS (the 36 looks at whether a crate needs a compile, 0.1 s each, of check-5119)
const SMALL_S: f64 = 1.0;

// The steps whose span holds others: the shared cache is open from a run's first compile to its last, and what fills it says so of that whole
// time, each compile being a step of its own. They cover nothing, and nothing ran beside them.
const OVER: [&str; 2] = ["shared-build", "shared-fill"];

// One part of a promotion: `kind` is `setup`, `check`, `red`, `wait`, `builder` or `move`.
pub struct Part<'a> {
    pub kind: &'static str,
    pub name: String,
    pub span: (f64, f64),
    pub code: i64,
    // The run whose check it is, and that run's place among the promotion's.
    pub run: Option<(usize, &'a Run)>,
}

impl Part<'_> {
    pub fn secs(&self) -> f64 {
        self.span.1 - self.span.0
    }
}

// The parts of `p`, end to end. Between two runs stands the wait until a repair's builder was started, then that builder; its own run of the
// checks is told as those checks.
pub fn parts(p: &Promotion) -> Vec<Part<'_>> {
    let end = p.to.unwrap_or(p.from);
    let mut out: Vec<Part> = Vec::new();
    let mut at = p.from;
    let mut sent = p.sent.iter().peekable();
    let mut state = "setup";
    let mut push = |kind: &'static str, name: String, to: f64, at: &mut f64| {
        if to > *at {
            out.push(Part {
                kind,
                name,
                span: (*at, to),
                code: 0,
                run: None,
            });
            *at = to;
        }
    };
    let mut spans = Vec::new();
    for (n, run) in p.runs.iter().enumerate() {
        while let Some(s) = sent.next_if(|s| s.at <= run.span.0) {
            push(
                if state == "builder" {
                    "builder"
                } else {
                    "wait"
                },
                s.repair.clone(),
                s.at,
                &mut at,
            );
            state = "builder";
        }
        // a run by a repair's builder whose start the log lacks is still that builder's
        let kind = if run.repair.is_some() && state != "setup" {
            "builder"
        } else {
            state
        };
        push(
            kind,
            run.repair.clone().unwrap_or_default(),
            run.span.0,
            &mut at,
        );
        spans.push((n, run));
        at = at.max(run.span.1);
        state = if run.code == 0 { "move" } else { "red" };
    }
    while let Some(s) = sent.next_if(|s| s.at <= end) {
        push("wait", s.repair.clone(), s.at, &mut at);
        state = "builder";
    }
    push(state, String::new(), end, &mut at);
    for (n, run) in spans {
        for c in &run.checks {
            out.push(Part {
                kind: "check",
                name: c.name.clone(),
                span: c.span,
                code: c.code,
                run: Some((n, run)),
            });
        }
    }
    out.sort_by(|a, b| a.span.0.total_cmp(&b.span.0));
    out
}

// The folder of the tree in which the lane's runner checks a promotion. It checks `develop` itself in another, at the same time.
// PROCESS: NONE (the runner's own folder, read here)
const RUNNERS: &str = "check";

// The steps of `all` that ran in the `part` of `p`: those of its own tree and run whose middle is inside it.
pub fn inside<'a>(all: &'a [Step], p: &Promotion, part: &Part) -> Vec<&'a Step> {
    let Some((_, run)) = part.run else {
        return Vec::new();
    };
    let tree = p
        .sent
        .iter()
        .rfind(|s| Some(&s.repair) == run.repair.as_ref());
    let own = |s: &&Step| {
        let middle = f64::midpoint(s.span.0, s.span.1);
        s.again == run.repair.is_some()
            && match tree {
                Some(t) => t.tree.is_empty() || t.tree == s.tree,
                None => run.repair.is_some() || s.tree.rsplit('/').next() == Some(RUNNERS),
            }
            && (part.span.0..=part.span.1).contains(&middle)
    };
    all.iter().filter(own).collect()
}

// The seconds of `span` that none of `steps`, by their start, covers, each stretch with what ended before it and what began after it.
pub fn bare(steps: &[&Step], span: (f64, f64)) -> Vec<Value> {
    let (mut at, mut last, mut out) = (span.0, None, Vec::new());
    let named =
        |s: Option<&Step>| s.map_or(Value::Null, |s| json!({"kind": s.kind, "name": s.name}));
    for s in steps.iter().filter(|s| !s.over()) {
        if s.span.0 > at {
            out.push(json!({"from": at, "secs": s.span.0 - at, "after": named(last), "before": named(Some(s))}));
        }
        if s.span.1 > at {
            at = s.span.1;
            last = Some(s);
        }
    }
    if span.1 > at {
        out.push(
            json!({"from": at, "secs": span.1 - at, "after": named(last), "before": Value::Null}),
        );
    }
    out
}

pub fn secs(v: &Value) -> f64 {
    v["secs"].as_f64().unwrap_or(0.0)
}

// The slowest tests that the attempt's own `log` names of the crate `of`, as it has them.
fn slowest(log: &str, of: &str) -> Option<String> {
    let mut lines = log.lines();
    lines.find(|l| l.contains(&format!("test on {of}: test result")))?;
    let mut own = lines.take_while(|l| l.contains("SLOW:"));
    own.find_map(|l| Some(l.split_once("its slowest tests: ")?.1.to_owned()))
}

// The crates that a build compiled, the longest first where the log has their times.
fn units(row: &Value) -> Vec<Value> {
    let mut all: Vec<Value> = row["units"].as_array().cloned().unwrap_or_default();
    all.sort_by(|a, b| secs(b).total_cmp(&secs(a)));
    let each = all.iter();
    each.map(|u| json!({"crate": u["crate"], "kind": u["kind"], "secs": secs(u), "why": u["why"]}))
        .collect()
}

// The `steps` of a check as the page lists them, `log` the text that the check wrote.
pub fn listed(steps: &[&Step], log: &str) -> Vec<Value> {
    let mut out: Vec<Value> = Vec::new();
    for (n, s) in steps.iter().enumerate() {
        let small = s.secs() < SMALL_S && !s.failed();
        if let Some(last) = out
            .last_mut()
            .filter(|l| small && l["small"] == true && l["kind"] == s.kind.as_str())
        {
            last["count"] = json!(last["count"].as_u64().unwrap_or(0) + 1);
            last["secs"] = json!(secs(last) + s.secs());
            last["name"] = json!("");
            if let Some(names) = last["names"].as_array_mut() {
                names.push(json!(s.name));
            }
            continue;
        }
        let beside = steps.iter().enumerate();
        let beside = beside.filter(|(m, o)| {
            *m != n && !s.over() && !o.over() && o.span.0 < s.span.1 && o.span.1 > s.span.0
        });
        let beside: Vec<Value> = beside
            .map(|(_, o)| json!({"kind": o.kind, "name": o.name}))
            .collect();
        out.push(json!({"kind": s.kind, "name": s.name, "from": s.span.0, "secs": s.secs(), "count": 1, "names": [s.name], "small": small,
            "code": s.code, "failed": s.failed(), "over": s.over(), "beside": beside, "compiled": s.row["compiled"].as_u64(),
            "crates": s.row["crates"].as_array().map_or(0, Vec::len), "units": units(&s.row), "again": s.row["again"],
            "git": s.row["git_starts"].as_u64().unwrap_or(0), "hits": s.row["hits"].as_u64(), "misses": s.row["misses"].as_u64(),
            "libraries": s.row["libraries"].as_u64(), "log": s.row["log"].as_str().unwrap_or_default(),
            "slowest": slowest(log, &s.name).unwrap_or_default()}));
    }
    out
}

impl Step {
    pub fn over(&self) -> bool {
        OVER.contains(&&*self.kind)
    }

    // Whether its exit says that it found a fault: the look at a crate's need of a compile answers by its exit.
    pub fn failed(&self) -> bool {
        self.code != 0 && self.kind != "slot-tell"
    }
}
