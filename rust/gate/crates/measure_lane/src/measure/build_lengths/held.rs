// Which seconds of a build held its task up, and the sums over stretches of time that it takes.

use super::{Span, Step, SLACK};

// The seconds from which a call that names no make is one that waits, as a script that runs the make or a wait on its process does: a search or a
// read is over sooner. A GUESS.
// PROCESS: GUESS
const WAITS: f64 = 10.0;

// `spans` in order, those that meet made one.
pub fn union(mut spans: Vec<Span>) -> Vec<Span> {
    spans.sort_by(|x, y| x.0.total_cmp(&y.0));
    let mut out: Vec<Span> = Vec::new();
    for (a, b) in spans {
        match out.last_mut() {
            Some(last) if a <= last.1 => last.1 = last.1.max(b),
            _ => out.push((a, b)),
        }
    }
    out
}

// What both `one` and `other`, each a union, hold.
pub fn both(one: &[Span], other: &[Span]) -> Vec<Span> {
    one.iter()
        .flat_map(|x| other.iter().map(move |y| (x.0.max(y.0), x.1.min(y.1))))
        .filter(|(a, b)| a < b)
        .collect()
}

// What `of` holds and `less` does not, each a union.
pub fn without(of: &[Span], less: &[Span]) -> Vec<Span> {
    let mut out = Vec::new();
    for &(from, b) in of {
        let mut a = from;
        for &(c, d) in less.iter().filter(|(c, d)| *d > from && *c < b) {
            if c > a {
                out.push((a, c));
            }
            a = d;
        }
        if a < b {
            out.push((a, b));
        }
    }
    out
}

pub fn long(spans: &[Span]) -> f64 {
    spans.iter().map(|(a, b)| b - a).sum()
}

// When `build`, its wait counted from `from`, held its task up: while a call of its session that waits for it was open, and nothing of its make beside it ended later. A
// call waits for it that names its make, that was open when it began, whatever it names (a make that runs another, or a script), or that names
// no make and takes long (`WAITS`). Any other, made while the build ran on by itself, is other work. None where the session has no call on record. `beside` is every build and test of the tree and the make; `calls` the session's.
pub fn up<'a>(
    build: &Step,
    from: f64,
    beside: impl Iterator<Item = &'a Step>,
    calls: Option<&Vec<(String, Span)>>,
) -> Option<Vec<Span>> {
    let waits = |(make, (a, b)): &&(String, Span)| {
        let began_in = *a <= from + SLACK && *b > from;
        *make == build.make || began_in || (make.is_empty() && b - a >= WAITS)
    };
    let waited = union(calls?.iter().filter(waits).map(|(_, at)| *at).collect());
    let later = beside.filter(|s| s.sid == build.sid && s.at.1 > build.at.1);
    let later = union(later.map(|s| s.at).collect());
    Some(without(&both(&waited, &[(from, build.at.1)]), &later))
}
