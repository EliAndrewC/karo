// One promotion told from its snapshot to its place on `develop`: parts that lie end to end, so that they add up to its time, and
// the steps that each check logged, which `laid.rs` lays in bullets. Everything here is a plain value with a name; the words for each stand in the templates ([`super::template`]).

use serde_json::Value;

use super::read::{Promotion, Run, Step};

// A stretch that no step covers stands out from this length on.
// SOURCE: S3354's task text: "A stretch of over 10 seconds that no step covers is named as uncovered."
// PROCESS: NONE (the figure is that task's own)
pub const BARE_S: f64 = 10.0;

// The steps whose span holds others: the shared cache is open from a run's first compile to its last, and what fills it says so of that whole
// time, each compile being a step of its own. They cover nothing, and nothing ran beside them.
const OVER: [&str; 2] = ["shared-build", "shared-fill"];

// One part of a promotion: `kind` is `setup`, `check`, `asked`, `red`, `wait`, `builder` or `move`.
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

// The parts of `p`, end to end. After a red check stands the runner's look at whether `develop` fails the same tests; between two runs, the wait until a repair's builder was started, then that builder; its own run of the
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
        if run.code != 0 {
            push("asked", String::new(), run.said, &mut at);
        }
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
        if let Some(of) = &s.of {
            return *of == p.id && (part.span.0..=part.span.1).contains(&middle);
        }
        s.again == run.repair.is_some()
            && match tree {
                Some(t) => t.tree.is_empty() || t.tree == s.tree,
                None => run.repair.is_some() || s.tree.rsplit('/').next() == Some(RUNNERS),
            }
            && (part.span.0..=part.span.1).contains(&middle)
    };
    all.iter().filter(own).collect()
}

pub fn secs(v: &Value) -> f64 {
    v["secs"].as_f64().unwrap_or(0.0)
}

impl Step {
    pub fn over(&self) -> bool {
        OVER.contains(&&*self.kind) || self.row["over"] == true
    }

    // Whether its exit says that it found a fault: the look at a crate's need of a compile answers by its exit.
    pub fn failed(&self) -> bool {
        self.code != 0 && self.kind != "slot-tell"
    }
}
