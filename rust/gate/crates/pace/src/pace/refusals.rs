// THE STOPS THAT A HOOK REFUSED, for every ten messages of the GM's, by `make messages-held`. A Stop hook speaks where the session has written to
// the GM, so an hour's count reads low at night and hides a day of many (the GM, 2026-12-31). A look with fewer than [`FEWEST`] of their messages has
// no figure, and the next counts from where the last figure ended, so that no refusal is lost.
//
// Beside it each rule's refusals, and after how many the session did something. A rule that fewer than half of its last ten or more changed anything
// is the cause by itself ([`vain`]), whatever the reader would name. So is one that refused again and again within a day ([`REPEATS`]): a hook that
// catches a true fault once works as meant, and a repeated one says that a mistake is repeated (the GM, 2026-12-31). The two figures have one task.
// PROCESS: TARGET_TIME_RATCHETED.past_figure_worked

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;
use std::process::Command;

use serde_json::{json, Value};

pub const NAME: &str = "refusals-ten";

// The most times that one rule spoke of a message in the day before the look.
pub const REPEATS: &str = "rule-repeats";
// PROCESS: TARGET_TIME_RATCHETED.past_figure_worked
const DAY_S: f64 = 86_400.0;

// The GM's messages that a figure takes: one refusal at three messages would read as 3.3.
// PROCESS: GUESS
const FEWEST: u64 = 10;
// The refusals that a rule is judged on.
// PROCESS: TARGET_TIME_RATCHETED.past_figure_worked
const JUDGED: u64 = 10;

// Where the count of the look that opens at `since` begins: at the last look, of `before`, that had the figure or saw a task for it landed.
#[must_use]
pub fn from<'a>(before: &'a [Value], since: &'a str) -> &'a str {
    let looks = || before.iter().filter(|r| r["utc"].is_string());
    let ends = |r: &&Value| r["refusals"]["rate"].is_number() || r["landed"][NAME].is_string();
    let had = looks().rfind(ends).and_then(|r| r["utc"].as_str());
    // looks from before this was counted owe nothing
    let first = looks().find(|r| r["refusals"].is_object());
    let first = first.and_then(|r| r["refusals"]["since"].as_str());
    had.or(first).unwrap_or(since)
}

// What `make messages-held` says of the hours from `since` to `until`; a null where it gave no count.
#[must_use]
pub fn read(make: &Path, tree: &Path, (since, until): (&str, &str)) -> Value {
    let mut c = Command::new(make);
    c.args(["-s", "messages-held"])
        .args([format!("SINCE={since}"), format!("UNTIL={until}")])
        .current_dir(tree);
    let out = karo_os::spawn::output(c.env_remove("MAKEFLAGS").env_remove("MAKELEVEL"));
    let said = out.map_or(String::new(), |o| {
        String::from_utf8_lossy(&o.stdout).into_owned()
    });
    let count = |l: &str| {
        let (held, gm) = l.strip_prefix("HELD ")?.split_once(" OF_GM ")?;
        Some((held.parse::<u64>().ok()?, gm.parse::<u64>().ok()?))
    };
    let Some((held, gm)) = said.lines().rev().find_map(count) else {
        return Value::Null;
    };
    let rule = |l: &str| {
        let (counts, name) = l.strip_prefix("RULE ")?.split_once(": ")?;
        let (n, did) = counts.split_once(" DID ")?;
        let counts = json!([n.parse::<u64>().ok()?, did.parse::<u64>().ok()?]);
        Some((name.to_owned(), counts))
    };
    let rules: serde_json::Map<String, Value> = said.lines().filter_map(rule).collect();
    let mut row = json!({"since": since, "held": held, "gm": gm, "rules": rules});
    if gm >= FEWEST {
        #[allow(
            clippy::cast_precision_loss,
            reason = "counts of refusals, far below 2^52"
        )]
        let rate = held as f64 * 10.0 / gm as f64;
        row["rate"] = json!(rate);
    }
    row
}

// The rule that spoke the most in the day before `until`, or since the look, of `before`, that saw a task for the refusals landed; 0 times where none did,
// and a null where there is no count.
#[must_use]
pub fn repeats(make: &Path, tree: &Path, before: &[Value], until: &str) -> Value {
    let opens = super::utc(karo_os::iso::parse(until).unwrap_or_default() - DAY_S);
    let landed = before
        .iter()
        .rev()
        .find(|r| r["landed"][REPEATS].is_string());
    let landed = landed.and_then(|r| r["utc"].as_str()).unwrap_or_default();
    let since = landed.max(&*opens);
    let day = read(make, tree, (since, until));
    let Some(rules) = day["rules"].as_object() else {
        return Value::Null;
    };
    let times = |of: &Value| of[0].as_u64().unwrap_or(0);
    let most = rules.iter().max_by_key(|(_, of)| times(of));
    let (rule, n) = most.map_or(("", 0), |(name, of)| (name, times(of)));
    json!({"since": since, "rule": rule, "times": n, "rules": rules})
}

// The rule that is the cause by the count, in the words of a title: one that refuses in vain, else one past its limit for a day.
#[must_use]
pub fn named(row: &Value) -> Option<String> {
    let vain = row["refusals"]["vain"][0].as_str();
    let vain = vain.map(|rule| {
        format!("the Stop hook's rule {rule} refuses messages and mostly nothing changes")
    });
    let again = || {
        let of = &row["repeats"];
        let rule = of["rule"]
            .as_str()
            .filter(|_| !row["past"][REPEATS].is_null())?;
        Some(format!(
            "the Stop hook's rule {rule} spoke {} times in a day",
            of["times"]
        ))
    };
    vain.or_else(again)
}

// Each rule's refusals and those that changed something, over the looks since a task for them last landed, the newest first, until the rule has
// [`JUDGED`]: `row` and the rows `before` it. A look with no figure is counted within the next one.
fn rules(row: &Value, before: &[Value]) -> BTreeMap<String, [u64; 2]> {
    let mut all: BTreeMap<String, [u64; 2]> = BTreeMap::new();
    let older = before.iter().rev();
    let older = older.take_while(|r| !r["landed"][NAME].is_string());
    let older = older.filter(|r| r["refusals"]["rate"].is_number());
    for r in [row].into_iter().chain(older) {
        for (name, of) in r["refusals"]["rules"].as_object().into_iter().flatten() {
            let sum = all.entry(name.clone()).or_default();
            if sum[0] < JUDGED {
                let [n, did] = [0, 1].map(|i| of[i].as_u64().unwrap_or(0));
                *sum = [sum[0] + n, sum[1] + did];
            }
        }
    }
    all
}

// The rule most of whose refusals changed nothing, where those that did are fewer than half of ten or more, with its two counts.
#[must_use]
pub fn vain(row: &Value, before: &[Value]) -> Option<(String, [u64; 2])> {
    let all = rules(row, before).into_iter();
    let of = all.filter(|(_, [n, did])| *n >= JUDGED && did * 2 < *n);
    of.max_by_key(|(_, [n, did])| n - did)
}

// The part of the page on the repeats.
#[must_use]
pub fn page_of_repeats(row: &Value) -> String {
    let r = &row["repeats"];
    let mut out = format!(
        "\nEach rule that spoke of a message since {}, how often, and after how many something changed:\n\n",
        r["since"].as_str().unwrap_or_default()
    );
    out += &listed(&r["rules"]);
    if let Some(cause) = named(row) {
        let _ = writeln!(
            out,
            "\nTHE CAUSE IS NAMED: {cause}. Say in your answer what mends it."
        );
    }
    out + "\nIt has one task with refusals-ten: where both are here, answer both with the one cause.\n"
}

// The rules `of` a look, a line each.
fn listed(of: &Value) -> String {
    let mut out = String::new();
    for (name, of) in of.as_object().into_iter().flatten() {
        let _ = writeln!(out, "- {name}: {}, {} of them", of[0], of[1]);
    }
    out
}

// The figure's part of the page.
#[must_use]
pub fn page(row: &Value) -> String {
    let r = &row["refusals"];
    let since = r["since"].as_str().unwrap_or_default();
    let mut out = format!(
        "\n{} Stops refused since {since} beside {} messages of the GM's (`make messages-held SINCE={since}` prints each). By rule, a later wake about a message with them, and after how many something changed:\n\n",
        r["held"], r["gm"]
    );
    out += &listed(&r["rules"]);
    if r["vain"].is_array() {
        let said = in_vain(r);
        let _ = writeln!(
            out,
            "\nTHE CAUSE IS NAMED: {said}. Say in your answer what mends it."
        );
    }
    out
}

// How often the rule that is the cause by itself changed something, "" where none is.
#[must_use]
pub fn in_vain(refusals: &Value) -> String {
    let of = &refusals["vain"];
    of[0].as_str().map_or_else(String::new, |name| {
        format!("the Stop hook's rule {name} refused {} messages, and after {} of them something changed", of[1], of[2])
    })
}
