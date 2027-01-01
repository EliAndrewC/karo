// Whether a suite is past its bar, and not only slowed by what runs beside it. A run's time is divided by how much slower than when calm the
// machine was. A first run, beside others, that is within the bar by its own time or by that one ends it. One past it both ways is run again
// alone, once, since its builder waits for each run; that run is judged.
// PROCESS: HOOK_SUITES_RUN_BY_CHANGE.long_suite_refused

use std::collections::BTreeMap;

// A run of a suite, and how many times slower than when calm the machine was; none where that is not known.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Timed {
    pub secs: f64,
    pub ratio: Option<f64>,
}

// A suite's seconds, and what they say. Past the bar and not judged where nothing tells the machine's load.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Verdict {
    Within(f64),
    Past(f64),
    Unjudged(f64),
}

impl Timed {
    // the seconds it would take on a calm machine, as far as its load is known
    fn calm(self) -> f64 {
        self.ratio.map_or(self.secs, |r| self.secs / r)
    }
}

// The suite whose run beside others was `first`, held to `bar`; `alone` runs it again.
//
// # Errors
//
// `alone`'s: a run that was red.
pub fn judged(
    first: Timed,
    bar: f64,
    alone: &mut dyn FnMut() -> Result<Timed, ()>,
) -> Result<Verdict, ()> {
    if first.secs <= bar {
        return Ok(Verdict::Within(first.secs));
    }
    if first.calm() <= bar {
        return Ok(Verdict::Within(first.calm()));
    }
    let run = alone()?;
    Ok(match (run.calm(), run.ratio) {
        (secs, _) if secs <= bar => Verdict::Within(secs),
        (secs, Some(_)) => Verdict::Past(secs),
        // with no load known, the shorter run is the better guide
        (secs, None) => Verdict::Unjudged(secs.min(first.secs)),
    })
}

// A line of the list of slow suites: the seconds the suite is held to, and `standing` or why it can be no faster.
#[derive(Clone, Debug, PartialEq)]
pub struct Listed {
    pub secs: f64,
    pub why: String,
}

// The list `tests/hooks/slow-suites.txt`: `<suite> <seconds> standing`, or `<suite> <seconds> <why>`, a line; `#` opens a comment.
//
// # Errors
//
// The line that is none of these, or names a suite twice.
pub fn listed(text: &str) -> Result<BTreeMap<String, Listed>, String> {
    let mut out = BTreeMap::new();
    for line in text.lines().map(str::trim) {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let mut words = line.splitn(3, ' ');
        let (job, secs, why) = (words.next(), words.next(), words.next());
        let secs = secs
            .and_then(|s| s.parse::<f64>().ok())
            .filter(|s| *s > 0.0);
        let (Some(job), Some(secs), Some(why)) = (job, secs, why) else {
            return Err(format!(
                "{line:?} is not `<suite> <seconds> standing`, or a reason in its place"
            ));
        };
        let row = Listed {
            secs,
            why: why.to_owned(),
        };
        if out.insert(job.to_owned(), row).is_some() {
            return Err(format!("{job} has two lines"));
        }
    }
    Ok(out)
}

// The seconds the suite `job` may take: `bar`, or its own time in the list where that is longer; none where it has neither.
#[must_use]
pub fn limit(list: &BTreeMap<String, Listed>, job: &str, bar: Option<f64>) -> Option<f64> {
    list.get(job)
        .map(|l| bar.map_or(l.secs, |bar| l.secs.max(bar)))
        .or(bar)
}

// The `bar-times` and `bar-over` of the table of rates `expected-rates.tsv`.
#[must_use]
pub fn rates(table: &str) -> Option<(f64, f64)> {
    let value = |name: &str| {
        table.lines().find_map(|l| {
            let mut words = l.split('\t');
            (words.next() == Some(name)).then(|| words.next()?.parse::<f64>().ok())?
        })
    };
    value("bar-times").zip(value("bar-over"))
}

// `expected-suites.sh sums`: `<suite> <expected seconds>`, a line each.
#[must_use]
pub fn sums(said: &str) -> BTreeMap<String, f64> {
    said.lines()
        .filter_map(|l| {
            let (job, secs) = l.split_once(' ')?;
            Some((job.to_owned(), secs.parse().ok()?))
        })
        .collect()
}

// The bar of a suite expected to take `secs`: past it at over `times` that and at least `over` seconds more.
#[must_use]
pub fn bar(secs: f64, (times, over): (f64, f64)) -> f64 {
    (secs * times).max(secs + over)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn after(
        first: f64,
        load: Option<f64>,
        runs: &[(f64, Option<f64>)],
    ) -> (Result<Verdict, ()>, usize) {
        let mut n = 0;
        let mut alone = || {
            let run = runs.get(n).map(|&(secs, ratio)| Timed { secs, ratio });
            n += 1;
            run.ok_or(())
        };
        let first = Timed {
            secs: first,
            ratio: load,
        };
        (judged(first, 20.0, &mut alone), n)
    }

    // Asserts HOOK_SUITES_RUN_BY_CHANGE.long_suite_refused.
    // Would catch a suite named for a busy machine, one run again for nothing, and one judged where the load is not known.
    #[test]
    fn a_time_is_judged_by_its_calm_part() {
        assert_eq!(after(20.0, None, &[]), (Ok(Verdict::Within(20.0)), 0));
        assert_eq!(after(60.0, Some(4.0), &[]), (Ok(Verdict::Within(15.0)), 0));
        assert_eq!(
            after(60.0, None, &[(18.0, None)]),
            (Ok(Verdict::Within(18.0)), 1)
        );
        assert_eq!(
            after(60.0, Some(2.0), &[(30.0, Some(1.5))]),
            (Ok(Verdict::Within(20.0)), 1)
        );
        assert_eq!(
            after(24.0, Some(1.0), &[(50.0, Some(2.0))]),
            (Ok(Verdict::Past(25.0)), 1)
        );
        assert_eq!(
            after(60.0, None, &[(50.0, None)]),
            (Ok(Verdict::Unjudged(50.0)), 1)
        );
        assert_eq!(
            after(40.0, None, &[(50.0, None)]),
            (Ok(Verdict::Unjudged(40.0)), 1)
        );
        assert_eq!(after(60.0, None, &[]), (Err(()), 1));
    }

    // Asserts HOOK_SUITES_RUN_BY_CHANGE.long_suite_split.
    // Would catch a bar that is not the suite's own, one of the two margins dropped, and a rate or a sum read from the wrong column.
    #[test]
    fn the_bar_is_made_from_the_suite_s_own_expected_time() {
        let slow =
            rates("# c\ngit\t0.01\ta call\tm\nbar-times\t3\tx\tGUESS\nbar-over\t1\tx\tGUESS\n");
        assert_eq!(slow, Some((3.0, 1.0)));
        assert_eq!(rates("bar-times\t3\n"), None);
        assert_eq!([bar(0.2, (3.0, 1.0)), bar(5.0, (3.0, 1.0))], [1.2, 15.0]);
        assert_eq!(
            sums("a 0.50\nkaro-gate.5 5.20\nno\n"),
            BTreeMap::from([("a".to_owned(), 0.5), ("karo-gate.5".to_owned(), 5.2)])
        );
    }

    // Asserts HOOK_SUITES_RUN_BY_CHANGE.long_suite_refused.
    // Would catch a listed suite held to the bar, a listed time under the bar taken for it, and a line read by halves.
    #[test]
    fn a_listed_suite_is_held_to_its_own_time() {
        let list =
            listed("# a comment\n\na 80.5 standing\nb 12 it starts make for each of 9 targets\n")
                .unwrap();
        assert_eq!(list["b"].why, "it starts make for each of 9 targets");
        assert_eq!(
            [
                limit(&list, "a", Some(20.0)),
                limit(&list, "b", Some(20.0)),
                limit(&list, "b", None),
                limit(&list, "c", Some(20.0)),
                limit(&list, "c", None)
            ],
            [Some(80.5), Some(20.0), Some(12.0), Some(20.0), None]
        );
        for bad in [
            "a 80",
            "a eighty standing",
            "a 0 standing",
            "a 1 standing\na 2 standing",
        ] {
            assert!(listed(bad).is_err(), "{bad}");
        }
    }
}
