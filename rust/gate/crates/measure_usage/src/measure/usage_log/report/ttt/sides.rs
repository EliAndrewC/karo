// WHAT RAN SIDE BY SIDE in a builder's work: the groups of what overlapped, what each thing in one is called, and its time, by the clock and
// added up. Which steps ran together, and to which stretch a group belongs, `story.rs` says.

use std::collections::{BTreeMap, BTreeSet};

use super::names::name;
use super::overlap::{by_clock, together};
use super::steps::Step;
use super::story::Rows;
use super::words::put;
use super::{why, REST};

// WHAT RAN SIDE BY SIDE (S3105): a group whose seconds by the clock are `secs`, laid to the stretch's own `rows` as they are told there,
// and what ran in them, each with the time that it took.
#[derive(Debug, Clone, Default)]
pub struct Side {
    pub secs: f64,
    pub each: Rows,
    // The time of each of `each` added up, where several of one name ran at once and that is more than the clock's.
    pub added: Rows,
    pub rows: Rows,
    // Whether `each` ran beside the stretch's work, and is another run's or another agent's: its own is then `rows` alone, and the groups in it.
    pub outside: bool,
    pub sides: Vec<Side>,
}

pub fn add(into: &mut Rows, from: Rows) {
    for (row, secs) in from {
        *into.entry(row).or_default() += secs;
    }
}

// The times of `each`, those of one name together: by the clock, and added up. The sum of 88 crates' tests, five at a time, stood as 15 min 54 s
// inside a step of 10 min (the GM, 2026-12-31, S3410: "These times look so high that they seem bugged").
// PROCESS: TASK_USAGE_LOGGED.ttt_together_stands_together
pub fn clocked(each: impl IntoIterator<Item = (String, (f64, f64))>) -> [Rows; 2] {
    let mut spans: BTreeMap<String, Vec<(f64, f64)>> = BTreeMap::new();
    for (row, span) in each {
        spans.entry(row).or_default().push(span);
    }
    let added = spans.iter().map(|(row, of)| {
        let secs = of.iter().map(|(a, b)| b - a).sum();
        (row.clone(), secs)
    });
    let added = added.collect();
    let clock = spans.into_iter().map(|(row, of)| (row, by_clock(of)));
    [clock.collect(), added]
}

impl Side {
    // Lays this one to that of `all` of its kind, the same things side by side, else after them.
    pub fn join(self, all: &mut Vec<Self>) {
        let same = |s: &&mut Self| {
            s.outside == self.outside && (s.outside || s.each.keys().eq(self.each.keys()))
        };
        let Some(one) = all.iter_mut().find(same) else {
            all.push(self);
            return;
        };
        one.secs += self.secs;
        add(&mut one.each, self.each);
        add(&mut one.added, self.added);
        add(&mut one.rows, self.rows);
        for side in self.sides {
            side.join(&mut one.sides);
        }
    }
}

// The groups of the steps that overlapped, of `moments`: each its seconds, and the steps on in it, the one that it is booked to first.
pub fn side_by_side(moments: &[(f64, Vec<&Step>)]) -> Vec<Side> {
    let of = |on: &[&Step]| -> BTreeSet<*const Step> { on.iter().map(|s| at(s)).collect() };
    let shared = moments.iter().filter(|m| m.1.len() > 1);
    let mut out = Vec::new();
    for set in together(shared.map(|m| of(&m.1))) {
        let own = moments.iter().filter(|m| !set.is_disjoint(&of(&m.1[..1])));
        let own: Vec<&(f64, Vec<&Step>)> = own.collect();
        let labels = labels(&own);
        let mut side = Side::default();
        for (secs, on) in own {
            side.secs += secs;
            *side.rows.entry(name(&on[0].step, &on[0].make)).or_default() += secs;
            let each: BTreeSet<String> = on.iter().map(|s| labels[&at(s)].clone()).collect();
            add(
                &mut side.each,
                each.into_iter().map(|n| (n, *secs)).collect(),
            );
        }
        if side.secs >= REST {
            side.join(&mut out);
        }
    }
    out
}

fn at(step: &Step) -> *const Step {
    std::ptr::from_ref(step)
}

// What each step of the group `moments` is called in it: by its name; two of one name that overlapped, by their crates too, and by their number
// where that does not tell them apart.
fn labels(moments: &[&(f64, Vec<&Step>)]) -> BTreeMap<*const Step, String> {
    let named = |s: &Step| name(&s.step, &s.make);
    let mut steps: Vec<&Step> = Vec::new();
    let mut twice: BTreeSet<String> = BTreeSet::new();
    for (_, on) in moments {
        let mut now = BTreeSet::new();
        for s in on {
            if !now.insert(named(s)) {
                twice.insert(named(s));
            }
            if !steps.iter().any(|k| std::ptr::eq(*k, *s)) {
                steps.push(s);
            }
        }
    }
    let label = |s: &Step| {
        let crates: Vec<&str> = s.crates.iter().map(|c| why::file(c)).collect();
        if twice.contains(&named(s)) && !crates.is_empty() {
            put(
                "commands",
                "of-crates",
                &[("step", &named(s)), ("crates", &crates.join(", "))],
            )
        } else {
            named(s)
        }
    };
    let mut of: BTreeMap<String, Vec<&Step>> = BTreeMap::new();
    for s in &steps {
        of.entry(label(s)).or_default().push(s);
    }
    let mut out = BTreeMap::new();
    for (label, each) in of {
        let apart = each.len() > 1 && twice.contains(&named(each[0]));
        for (n, s) in (1..).zip(&each) {
            let said = if apart {
                put(
                    "commands",
                    "one-of",
                    &[("step", &label), ("n", &n), ("all", &each.len())],
                )
            } else {
                label.clone()
            };
            out.insert(at(s), said);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::Side;

    // Catches the groups of two like sides left apart or lost where the two are laid together.
    // Asserts TASK_USAGE_LOGGED.ttt_together_stands_together.
    #[test]
    fn like_sides_are_one_and_their_groups_with_them() {
        let side = |secs| Side {
            secs,
            outside: true,
            ..Side::default()
        };
        let mut all = Vec::new();
        for _ in 0..2 {
            let mut one = side(1.0);
            one.sides = vec![side(1.0)];
            one.join(&mut all);
        }
        assert_eq!(
            (all.len(), all[0].sides.len(), all[0].sides[0].secs),
            (1, 1, 2.0)
        );
    }
}
