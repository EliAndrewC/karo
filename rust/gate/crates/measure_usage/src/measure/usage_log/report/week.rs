// The report's last table: every token of the window by the hour and by source, weighted by price, beside how far each account's week went.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use super::super::after::QUIET_S;
use super::super::list_prices::{self, price, Unlisted, BASE, BASE_DOLLARS};
use super::super::sources::{self, hour_of, Counts, HOUR, NAMES};
use super::super::{utc_of, UNKNOWN};
use super::{float, head, int, line, millions, share, text, token_spend, ts, Row, FILL};

// `n` of `model` as fresh tokens of [`BASE`], by price.
pub(in super::super) fn weigh(model: &str, n: &Counts) -> f64 {
    let each = n[1..].iter().zip(price(model).dollars);
    each.map(|(n, p)| float(*n) * p).sum::<f64>() / BASE_DOLLARS[0]
}

// A line's reading of the weekly percentage, written as it was read.
pub(super) struct Reading<'a> {
    pub(super) utc: &'a str,
    pub(super) account: &'a str,
    pub(super) resets: &'a str,
    pub(super) percent: f64,
}

pub(super) fn reading(row: &Row) -> Option<Reading<'_>> {
    // a filled line's percentage is the one of the line it stands in for
    let percent = row
        .get("percent")?
        .as_f64()
        .filter(|_| !row.contains_key("filled"))?;
    Some(Reading {
        utc: text(row, "utc"),
        account: row["account"]["name"].as_str().unwrap_or("unknown"),
        resets: text(row, "resets"),
        percent,
    })
}

// Every reading of `rows` with the moment it was read, each week given to its owner ([`owned`]); one with no such moment is left out.
pub(super) fn read_at(rows: &[Row]) -> Vec<(Reading<'_>, f64)> {
    let each = rows
        .iter()
        .filter_map(|r| Some((reading(r)?, ts(text(r, "read")).ok()?)));
    let (mut readings, moments): (Vec<Reading>, Vec<f64>) = each.unzip();
    owned(&mut readings);
    readings.into_iter().zip(moments).collect()
}

// The sources in the order the tables have them.
pub(super) const SOURCES: [&str; 6] = [
    sources::COORDINATOR,
    sources::BUILDERS,
    sources::SUBAGENTS,
    sources::CLOSE_OUTS,
    sources::SHORT_READS,
    sources::OTHER,
];

// What the window's hours came to.
#[derive(Default)]
pub(super) struct Week {
    // Each source's counts, and their weight by price.
    pub(super) sums: BTreeMap<&'static str, (Counts, f64)>,
    // The models no price is known for, each with the one whose prices it took.
    pub(super) unpriced: Unlisted,
    // The finished hours with no line, and those not finished.
    pub(super) missing: Vec<String>,
    pub(super) open: Vec<String>,
    // What other projects' sessions took, in no sum here: turns and weight.
    pub(super) apart: (i64, f64),
}

impl Week {
    // Adds what other projects' sessions took in the hour's line `row`, apart from the rest.
    pub(super) fn apart(&mut self, row: &Row) {
        let mut theirs = Self::default();
        self.apart.1 += theirs.source(row, sources::OTHER_PROJECTS);
        self.apart.0 += theirs.sums.values().map(|s| s.0[0]).sum::<i64>();
    }

    // The weight of `name`'s models in the hour's line `row`, added to its sum.
    pub(super) fn source(&mut self, row: &Row, name: &'static str) -> f64 {
        let models = row.get("sources").and_then(|s| s[name].as_object());
        let mut own = 0.0;
        let sum = self.sums.entry(name).or_default();
        for (model, n) in models.into_iter().flatten() {
            let n: Counts = NAMES.map(|k| int(&n[k]));
            let p = price(model);
            if !p.own {
                self.unpriced.insert(model.clone(), p.row);
            }
            own += weigh(model, &n);
            for (s, n) in sum.0.iter_mut().zip(n) {
                *s += n;
            }
        }
        sum.1 += own;
        own
    }

    // Names each model priced as another, a line each.
    pub(super) fn name_unpriced(&self, out: &mut String) {
        out.push_str(&list_prices::told(&self.unpriced));
    }
}

// THE WEEK'S OWNER: each week, known by when it resets, given to the account that logged it most, the first by name on a tie. The log's
// oldest lines name the login's account whatever week the usage hook's file held ([`super::super::weeks`]), so without this one account's
// column would jump between two accounts' percentages.
pub(super) fn owned<'a>(readings: &mut [Reading<'a>]) {
    let mut count: BTreeMap<(&'a str, &'a str), usize> = BTreeMap::new();
    for r in readings.iter().filter(|r| r.resets != UNKNOWN) {
        *count.entry((r.resets, r.account)).or_default() += 1;
    }
    let mut owner: BTreeMap<&'a str, (usize, &'a str)> = BTreeMap::new();
    for ((resets, account), n) in count {
        let held = owner.entry(resets).or_insert((n, account));
        if n > held.0 {
            *held = (n, account);
        }
    }
    for r in readings.iter_mut() {
        if let Some((_, account)) = owner.get(r.resets) {
            r.account = account;
        }
    }
}

// The accounts the column names: those read inside the window, else the one last read before it.
pub(super) fn accounts<'a>(readings: &[Reading<'a>], (lo, hi): (&str, &str)) -> Vec<&'a str> {
    let mut before = readings.iter().filter(|r| r.utc < hi);
    let mut named: BTreeSet<&str> = before
        .clone()
        .filter(|r| r.utc >= lo)
        .map(|r| r.account)
        .collect();
    if named.is_empty() {
        named.extend(before.next_back().map(|r| r.account));
    }
    named.into_iter().collect()
}

// `account`'s percentage last read before `end`; `readings` in the order of time.
pub(super) fn used(readings: &[Reading], account: &str, end: &str) -> String {
    let mut before = readings
        .iter()
        .filter(|r| r.utc < end && r.account == account);
    before
        .next_back()
        .map_or_else(|| UNKNOWN.to_owned(), |r| format!("{}%", r.percent))
}

// The hours of `window`, each with its tokens by source, weighted by price, beside the weekly percentage of each account.
pub(super) fn week(out: &mut String, rows: &[Row], window: (f64, f64), now: f64) {
    let _ = writeln!(
        out,
        "\n## What used the week: tokens weighted by price, in millions\n\nEach token weighed by its list price against a fresh \
         token of {BASE}, so a figure is that many of those. Hours are UTC and whole, the window's first and last among them. The \
         percentage is the last read in or before the hour, a column for each account, each week given to the account that logged \
         it most.\n"
    );
    let mut readings: Vec<Reading> = rows.iter().filter_map(reading).collect();
    readings.sort_by_key(|r| r.utc);
    owned(&mut readings);
    let named = accounts(&readings, (&utc_of(window.0), &utc_of(window.1)));
    let held = token_spend::lines(rows);
    let mut columns: Vec<String> = ["hour"]
        .into_iter()
        .chain(SOURCES)
        .chain(["all"])
        .map(str::to_owned)
        .collect();
    columns.extend(named.iter().map(|a| format!("week used, {a}")));
    if named.is_empty() {
        columns.push("week used".to_owned());
    }
    head(out, &columns.iter().map(String::as_str).collect::<Vec<_>>());
    let mut all = Week::default();
    let mut hour = hour_of(window.0);
    while hour < window.1 {
        let (at, end) = (utc_of(hour), utc_of(hour + HOUR));
        hour += HOUR;
        if let Some(row) = held.get(at.as_str()) {
            all.apart(row);
            let each = SOURCES.map(|name| all.source(row, name));
            let mut cells = vec![at];
            cells.extend(each.map(millions));
            cells.push(millions(each.iter().sum()));
            cells.extend(named.iter().map(|a| used(&readings, a, &end)));
            if named.is_empty() {
                cells.push(UNKNOWN.to_owned());
            }
            line(out, &cells);
        } else if hour + QUIET_S <= now {
            all.missing.push(at);
        } else {
            all.open.push(at);
        }
    }
    by_source(out, &all);
    notes(out, &all, &readings, window);
}

// The sums of `all` by source.
pub(super) fn by_source(out: &mut String, all: &Week) {
    let _ = writeln!(out, "\nBy source over those hours (tokens in millions):\n");
    let columns = "source,weighted,share,tokens,turns,fresh,cache written,cache read,output";
    head(out, &columns.split(',').collect::<Vec<_>>());
    let whole: f64 = all.sums.values().map(|s| s.1).sum();
    for name in SOURCES {
        let (n, weighted) = all.sums.get(name).copied().unwrap_or_default();
        let mut cells = vec![
            name.to_owned(),
            millions(weighted),
            share(weighted, whole),
            millions(float(n[1..].iter().sum())),
            n[0].to_string(),
        ];
        let kinds = [n[1], n[2] + n[3], n[4], n[5]];
        cells.extend(kinds.map(|x| millions(float(x))));
        line(out, &cells);
    }
    if all.apart.0 > 0 {
        let _ = writeln!(
            out,
            "\nOther projects' sessions took {} million more in {} turns: in no figure here.",
            millions(all.apart.1),
            all.apart.0
        );
    }
    out.push('\n');
}

// How far each account's week went inside `window`, and what the tables lack.
pub(super) fn notes(out: &mut String, all: &Week, readings: &[Reading], (lo, hi): (f64, f64)) {
    let (from, to) = (utc_of(lo), utc_of(hi));
    let mut weeks: BTreeMap<(&str, &str), Vec<f64>> = BTreeMap::new();
    let inside = readings.iter().filter(|r| *r.utc >= *from && *r.utc <= *to);
    for r in inside {
        let week = weeks.entry((r.account, r.resets)).or_default();
        week.push(r.percent);
    }
    for ((account, resets), read) in &weeks {
        let (a, b) = (read[0], read[read.len() - 1]);
        let _ = writeln!(
            out,
            "{account}: {a}% to {b}% of the week that resets {resets}."
        );
    }
    let lacking = format!("No line for these hours, so in no figure above ({FILL})");
    let open = "Not finished, so not yet logged";
    for (what, hours) in [(lacking.as_str(), &all.missing), (open, &all.open)] {
        if !hours.is_empty() {
            let _ = writeln!(out, "{what}: {}.", hours.join(", "));
        }
    }
    all.name_unpriced(out);
}
