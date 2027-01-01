// `make trials`, and the steps behind it: what a new value of a setting did, its figures taken before and after by a tool (529 plan D11).
//
// - `began`, run by every command that sets a setting: opens its trial ([`opened`]).
// - `figures`, started by it apart: the sheet's commands over the hours before.
// - `look`, started by the lane's runner once the span has passed (`dispatch/run/trials.rs` of the lane's dispatch crate): the trial judged.
// - `answer`, `stood`, `void` and `list`, by whoever sets a value; `waits` (`make place-waits`), the next value by any hours ([`next`]);
//   `fixed` (`make fixed-compile`), how long one fixed compile takes in them ([`fixed`]).
// - `settled` (`make settled`) and `moved`: which answers of earlier trials still stand ([`settled`]).

use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use karo_gate_core::record::args::{parse_with, Parsed, Spec};
use karo_text::layout::common_git_dir;
use karo_text::names::lane_dir;
use serde_json::{json, Value};

use super::reply;
use crate::Reply;

mod conditions;
mod fixed;
mod look;
mod next;
mod opened;
mod record;
mod settled;
mod sheet;
mod stood;
#[cfg(test)]
mod tests;

use record::{append, look_at, said, text};
use sheet::Sheet;

const USAGE: &str = "usage: make trials [SET=<setting>]\n   or: make trials SET=<setting> CHANGE=<setting> IS=<spoils|goes-on> WHY=\"<reason>\"   (what a change of another setting does to a running trial)\n   or: make trials SET=<setting> FIRST=\"<compiled|documentation|research> ...\"   (the kinds put first)\n   or: make trials STOOD=\"<from>..<to>\" WHY=\"<what stood still>\"   (hours left out of every trial whose sheet leaves out those that stood still)\n   or: make trials SET=<setting> VOID=<utc of its set> WHY=\"<reason>\"   (an open trial that a test, a mistake or a restore opened, closed with no look)\n   or: make place-waits BEFORE=<from>..<to> AFTER=<from>..<to>   (whether compiler-places goes up, down or stays, by what builders waited)\n   or: make fixed-compile BEFORE=<from>..<to> AFTER=<from>..<to>   (how long one fixed compile takes in each, and the work a minute can carry)";

// What a sheet's command may take: 1.5 GB of address space, and ten minutes. GUESSES: `make measure-compare`, the largest, took
// 279 MB with its children, and up to 257 s, over a look's own hours on 2026-12-26; its build of three days before took 2.2 GB and ran
// the machine out of memory.
// PROCESS: GUESS
const MOST: &str = "ulimit -v 1500000";

// Where a trial's files are, and the shell its commands run in.
pub struct Place {
    pub tree: PathBuf,
    pub common: PathBuf,
    pub shell: PathBuf,
}

impl Place {
    #[must_use]
    pub fn of(tree: &Path) -> Self {
        Self {
            tree: tree.to_owned(),
            common: common_git_dir(tree),
            shell: "sh".into(),
        }
    }

    fn command(&self, line: &str) -> Command {
        let mut c = Command::new(&self.shell);
        c.arg("-c")
            .arg(line)
            .current_dir(&self.tree)
            .env("KARO_TRIALS", lane_dir(&self.common).join("trials"))
            .stdin(Stdio::null());
        karo_os::kept_build::under_make(&mut c, &self.tree);
        c
    }

    // Whether `line` ended well.
    fn run(&self, line: &str) -> bool {
        karo_gate_core::spawn::output(&mut self.command(line)).is_ok_and(|o| o.status.success())
    }

    // What a sheet's command printed, and whether it ended well. No command is let grow past [`MOST`]: it runs unasked, beside builders.
    fn output(&self, line: &str) -> (String, bool) {
        let bounded = format!("{MOST}; timeout 600 {line} 2>&1");
        karo_gate_core::spawn::output(&mut self.command(&bounded)).map_or_else(
            |e| (format!("{e}\n"), false),
            |o| {
                let said = String::from_utf8_lossy(&o.stdout).into_owned();
                (said, o.status.success())
            },
        )
    }
}

// The newest running trial of `setting` at `now`.
fn running<'a>(rows: &'a [Value], setting: &str, now: f64) -> Result<&'a Value, String> {
    record::open(rows)
        .filter(|s| s["setting"] == setting && now < look_at(s))
        .last()
        .ok_or_else(|| format!("no trial of {setting} is running: make trials lists them"))
}

// What a change of another setting does to a running trial, or the kinds put first, written on its trial.
// PROCESS: SETTING_CHANGED_WITHOUT_TASK.trial_looked_at
fn answered(place: &Place, p: &Parsed, now: f64) -> Result<String, String> {
    let log = record::log(&place.common);
    let rows = record::rows(&place.common);
    let set = running(&rows, p.text("--set", ""), now)?;
    let utc = super::how_sure::stamp(now);
    let change = p.text("--change", "");
    if change.is_empty() {
        let (first, unread) = opened::kinds(p.text("--first", ""));
        if !unread.is_empty() || first.is_empty() {
            return Err("FIRST= takes compiled, documentation and research".to_owned());
        }
        append(
            &log,
            &json!({"event": "first", "trial": set["trial"], "utc": utc, "first": first}),
        )?;
        return Ok(format!("{}: put first, {}\n", said(set), first.join(", ")));
    }
    let (is, why) = (p.text("--is", ""), p.text("--why", "").trim());
    if !matches!(is, "spoils" | "goes-on") {
        return Err(format!("IS={is}: spoils, or goes-on"));
    }
    if is == "goes-on" && why.is_empty() {
        return Err("goes-on needs WHY=, the reason the change is not enough to matter".to_owned());
    }
    if !record::changes(&rows, set).any(|c| c["setting"] == change) {
        return Err(format!(
            "{change} was not set since the trial of {} began",
            said(set)
        ));
    }
    append(
        &log,
        &json!({"event": "answer", "trial": set["trial"], "utc": utc, "change": change, "is": is, "why": why}),
    )?;
    Ok(format!("{}: the change of {change} {is}\n", said(set)))
}

// The hours given by hand as stood still, in the log of the trials.
// PROCESS: SETTING_CHANGED_WITHOUT_TASK.trial_looked_at
fn stood_still(place: &Place, p: &Parsed, now: f64) -> Result<String, String> {
    let why = p.text("--why", "").trim();
    if why.is_empty() {
        return Err("STOOD= needs WHY=, what stood still".to_owned());
    }
    let (from, to) = super::how_sure::period(p.text("--stood", ""), now)?;
    let [from, to, utc] = [from, to, now].map(super::how_sure::stamp);
    let row = json!({"event": "stood", "utc": utc, "from": from, "to": to, "why": why});
    append(&record::log(&place.common), &row)?;
    Ok(format!("{from} to {to} is left out of the trials whose sheets leave out hours stood still, and their looks are put off by as much\n"))
}

// An open trial closed by hand, never judged, no other opened: one that a test, a mistake or a restore opened, and nobody's decision. It is
// named by the time of its set, so that none opened meanwhile is closed in its place.
// PROCESS: SETTING_CHANGED_WITHOUT_TASK.trial_looked_at
fn void(place: &Place, p: &Parsed, now: f64) -> Result<String, String> {
    let why = p.text("--why", "").trim();
    if why.is_empty() {
        return Err("VOID= needs WHY=, what opened the trial that was no decision".to_owned());
    }
    let trial = format!("{}@{}", p.text("--set", ""), p.text("--void", ""));
    let rows = record::rows(&place.common);
    let set = record::open(&rows)
        .find(|s| s["trial"] == *trial)
        .ok_or_else(|| format!("no trial {trial} is open: make trials lists them, each with the time of its set, which VOID= takes"))?;
    let row = json!({"event": "look", "trial": trial, "utc": super::how_sure::stamp(now), "word": "NOT JUDGED", "why": why, "void": true});
    append(&record::log(&place.common), &row)?;
    Ok(format!("The trial of {}, set {}, is closed with no look, not judged: {why}. The value of the setting stands.\n", said(set), text(set, "utc")))
}

// Whether the count of compiler places goes up, down or stays, by the hours of `--before` and `--after`.
fn waits(place: &Place, p: &Parsed, now: f64) -> Result<String, String> {
    let of = |flag: &str| super::how_sure::period(p.text(flag, ""), now);
    look::asked(place, "compiler-places", (of("--before")?, of("--after")?))
}

// How long one fixed compile takes in the hours of `--before` and in those of `--after`.
fn fixed_compile(place: &Place, p: &Parsed, now: f64) -> Result<String, String> {
    let of = |flag: &str| super::how_sure::period(p.text(flag, ""), now);
    look::fixed_compile(place, (of("--before")?, of("--after")?))
}

// A looked trial's figures in one cell: `all 18.5 to 18.8 CANNOT TELL; ...`.
fn figures(line: &Value) -> String {
    let each = line["figures"].as_object().into_iter().flatten();
    each.map(|(name, f)| {
        f["word"].as_str().map_or_else(
            || format!("{name} none"),
            |word| format!("{name} {} to {} {word}", f["before"], f["after"]),
        )
    })
    .collect::<Vec<_>>()
    .join("; ")
}

fn changed(line: &Value) -> String {
    let each = line["changes"].as_array().into_iter().flatten();
    let mut parts: Vec<String> = each
        .map(|c| {
            format!(
                "{}, {} ({}): {}",
                said(c),
                text(c, "is"),
                text(c, "by"),
                text(c, "why")
            )
        })
        .collect();
    let steps = line["steps"].as_array().into_iter().flatten();
    let steps = steps.map(|s| format!("{} by the sampler", said(s)));
    parts.extend(steps);
    if parts.is_empty() {
        "nothing".to_owned()
    } else {
        parts.join("; ")
    }
}

// How many of the looks `lines` compared the price and the reds, how many were judged by a sheet that lacks one of them, and how many closed
// with no figure at all. A look at idle hours has both on its sheet and nothing to compare, and is in none of the three.
// PROCESS: SETTING_CHANGED_WITHOUT_TASK.judged_by_kind
fn weighed(lines: &[Value]) -> String {
    let of = |is: &dyn Fn(&Value) -> bool| lines.iter().filter(|l| is(l)).count();
    let each =
        |l: &Value, is: fn(&Value) -> bool| ["price", "reds"].iter().all(|k| is(&l["figures"][k]));
    let read = of(&|l| each(l, |f| f["after"].is_number()));
    let bare = of(&|l| l["figures"].is_null());
    let lacks = of(&|l| !l["figures"].is_null() && !each(l, Value::is_object));
    let asked = of(&|l| l["asks_next"] == true && l["word"] != "NOT JUDGED");
    let named = of(&|l| l["next"].is_object());
    let moves = of(&|l| matches!(text(&l["next"], "word"), "UP" | "DOWN"));
    let asked_fixed = of(&|l| l["asks_fixed"] == true && l["word"] != "NOT JUDGED");
    let fixed = of(&|l| l["fixed_compile"].is_object() && l["word"] != "NOT JUDGED");
    format!("\nPRICE AND REDS READ {read} NOT ASKED {lacks} NO FIGURES {bare}: where they were not asked, the word says nothing of them.\nNEXT NAMED {named} NEXT MISSING {}: looks at a sheet that names a next value; {moves} of them said up or down.\nFIXED COMPILE TOLD {fixed} FIXED COMPILE MISSING {}: looks at a sheet that asks how long one fixed compile takes.\n", asked.saturating_sub(named), asked_fixed.saturating_sub(fixed))
}

// The trials of `sets` closed by hand, each with its reason, and their count.
fn voided<'a>(rows: &[Value], sets: impl Iterator<Item = &'a Value>) -> String {
    let (mut each, mut count) = (String::new(), 0);
    for s in sets {
        let Some(closed) = record::closed(rows, s).filter(|r| r["void"] == true) else {
            continue;
        };
        count += 1;
        let (set, utc, why) = (text(s, "utc"), text(closed, "utc"), text(closed, "why"));
        let _ = writeln!(each, "- {}, set {set}, closed {utc}: {why}", said(s));
    }
    format!("\nCLOSED BY HAND {count}, with no look, for a test, a mistake or a restore opened them (VOID=):\n{each}")
}

// The trials, of `setting` alone where one is named: those running, those looked at, and those ended with no look.
fn list(place: &Place, setting: &str, now: f64) -> String {
    let rows = record::rows(&place.common);
    let wanted = |r: &Value| setting.is_empty() || r["setting"] == setting;
    let mut out = "# Trials of settings (make trials)\n\nRunning:\n".to_owned();
    let (mut none, mut left_out) = (true, String::new());
    for s in record::open(&rows).filter(|r| wanted(r)) {
        none = false;
        let due = if look_at(s) <= now { ", due" } else { "" };
        let _ = writeln!(
            out,
            "- {}, set {}, looked at {}{due}",
            said(s),
            text(s, "utc"),
            text(s, "look_at")
        );
        if let Ok((_, sheet)) = Sheet::of(&place.tree, text(s, "setting")) {
            for c in record::changes(&rows, s) {
                let stand = record::stand(&rows, s, c, &sheet);
                let is = if stand.spoils { "spoils it" } else { "goes on" };
                let by = if stand.answered {
                    "answered"
                } else {
                    "the sheet's own answer"
                };
                let _ = writeln!(out, "  - meanwhile {}: {is}, {by} ({})", said(c), stand.why);
            }
        }
    }
    if none {
        out += "- none\n";
    }
    out += "\nLooked at (tasks an hour; a compiled task's minutes; a task's price in thousands of tokens; the reds of a hundred handed in):\n\n| set | value | first | figures | meanwhile | word |\n|---|---|---|---|---|---|\n";
    let mut looked = record::lines(&record::kept(&place.tree));
    looked.retain(&wanted);
    for l in &looked {
        let first: Vec<&str> = l["first"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .collect();
        let first = if first.is_empty() {
            "none".to_owned()
        } else {
            first.join(", ")
        };
        let lacks: Vec<&str> = l["lacks"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .collect();
        if !lacks.is_empty() {
            let _ = writeln!(
                left_out,
                "- {}, set {}: {}",
                said(l),
                text(l, "set"),
                lacks.join("; ")
            );
        }
        let mut why = Some(text(l, "why"))
            .filter(|w| !w.is_empty())
            .map_or_else(String::new, |w| format!(": {w}"));
        if l["next"].is_object() {
            why = format!("{why}. {}", text(&l["next"], "said"));
        }
        let _ = writeln!(
            out,
            "| {} | {} | {first} | {} | {} | {}{why} |",
            text(l, "set"),
            said(l),
            figures(l),
            changed(l),
            text(l, "word")
        );
    }
    out += &weighed(&looked);
    if !left_out.is_empty() {
        let _ = write!(out, "\nCommands of a sheet that gave no figure, for time, memory or an error of their own:\n{left_out}");
    }
    let again = record::sets(&rows)
        .filter(|s| {
            wanted(s)
                && record::closed(&rows, s)
                    .is_some_and(|r| r["setting"].is_null() && r["void"].is_null())
        })
        .count();
    out += &voided(&rows, record::sets(&rows).filter(|s| wanted(s)));
    let _ = writeln!(out, "\nEnded with no look, since their setting was set again within the span: {again}. A trial by turns is one of those: ask make how-sure, with the periods of each side.\nCANNOT TELL is no \"no difference\": of a limit on how much runs at once the higher value stays. Trials of before the tool are on the sheets.");
    out
}

// The step `figures`: the sheet's commands over the hours before the set of `--set` at `--at`.
fn figures_before(place: &Place, p: &Parsed) -> Result<String, String> {
    let rows = record::rows(&place.common);
    let trial = format!("{}@{}", p.text("--set", ""), p.text("--at", ""));
    let set = record::sets(&rows)
        .find(|s| s["trial"] == *trial)
        .ok_or_else(|| format!("no trial {trial}"))?;
    let (_, sheet) = Sheet::of(&place.tree, text(set, "setting"))?;
    look::kept(
        place,
        &sheet,
        set,
        &look::Side::Before(record::before(&rows, set, &sheet)),
    )?;
    Ok(format!("{}: the figures of before are kept\n", said(set)))
}

// `karo-gate measure trials [began|figures|look|answer|void] [--set S] [--at UTC] [--change S] [--is W] [--why W] [--first K]`, at `now`.
#[must_use]
pub fn cli(args: &[String], place: &Place, now: f64) -> Reply {
    let specs = [
        "--set", "--at", "--change", "--is", "--why", "--first", "--to", "--ask", "--stood",
        "--before", "--after", "--void",
    ]
    .map(Spec::value);
    let (step, rest) = match args.split_first() {
        Some((word, rest)) if !word.starts_with("--") => (word.as_str(), rest),
        _ => ("list", args),
    };
    let p = match parse_with(rest, &specs, 0) {
        Ok(p) => p,
        Err(why) => return reply(String::new(), format!("{USAGE}\n{why}\n"), 2),
    };
    let one = |done: Result<String, String>| match done {
        Ok(said) => reply(said, String::new(), 0),
        Err(why) => reply(String::new(), format!("trials: {why}\n"), 1),
    };
    let several = |(said, failed): (String, String)| {
        let code = i32::from(!failed.is_empty());
        reply(said, failed, code)
    };
    match step {
        "list" => one(Ok(list(place, p.text("--set", ""), now))),
        "answer" => one(answered(place, &p, now)),
        "stood" => one(stood_still(place, &p, now)),
        "void" => one(void(place, &p, now)),
        "waits" => one(waits(place, &p, now)),
        "fixed" => one(fixed_compile(place, &p, now)),
        "began" => several(opened::began(
            place,
            p.text("--first", ""),
            (p.text("--why", ""), &super::how_sure::stamp(now)),
        )),
        "figures" => one(figures_before(place, &p)),
        "look" => several(look::look(place, now)),
        "settled" => one(settled::list(
            place,
            p.text("--set", ""),
            p.text("--to", ""),
            p.text("--ask", ""),
            now,
        )),
        "moved" => one(settled::moved(place, now)),
        _ => reply(String::new(), format!("{USAGE}\n"), 2),
    }
}
