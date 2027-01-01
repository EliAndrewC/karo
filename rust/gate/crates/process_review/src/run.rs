// THE DAILY LOOK BACK AT WHERE THE TIME WENT. About a day's worth of finished tasks after the last, a program gathers the reports and numbers what
// stands out ([`open`]); a cheap agent goes through one checklist a report; a stronger one is asked only of what looks wrong; and the program files
// the tasks ([`filed`]) and later reads whether each one helped ([`landed`]).
//
// A run is rows of `karo-lane/process-review.jsonl`, of one `run` and numbered by `n`. The last may `ask` for one agent: the lane's runner
// (`lane_dispatch`'s `dispatch/run/review.rs`) starts it, counts its tokens, and hands its last message to `make process-review-answered` ([`take`]), which
// writes the next row. So the order of the agents stands here alone ([`next`]). A row that says `closed` ends the run. An answer handed over
// twice is taken once.
//
// Past its limit of tokens a run starts no further agent and ends with what it has, though the cause reader once started is let end; what nobody read is named
// on its page ([`page`]). That limit is the one bound: the cause reader is asked a few findings at a time till none is left, and what the limit leaves unasked
// is carried to the head of the next run ([`carried`]).
// PROCESS: PROCESS_REVIEWED_DAILY.run_after_a_days_tasks

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::io::Write as _;
use std::path::{Path, PathBuf};

use karo_gate_core::Reply;
use karo_lane_facts::machine_load::processor;
use karo_queue::builder_queue::policy::wishes;
use karo_text::names::lane_dir;
use serde_json::{json, Value};

pub mod carried;
pub mod changes;
pub mod estimates;
pub mod filed;
pub mod landed;
pub mod page;
pub mod said;
pub mod settings;
pub mod start;

use settings::Settings;

pub const ROWS: &str = "process-review.jsonl";
pub const READER: &str = "process-review";
pub const CAUSE: &str = "process-review-cause";
// The runs that `make process-review-report` prints.
// PROCESS: NONE - how much a report prints
const SHOWN: usize = 14;

// What a command is asked by its words: what it printed, or why it failed.
pub type Asks<'a> = &'a dyn Fn(&[&str]) -> Result<String, String>;

// Where a run works: the clone, the tree whose settings and pages it reads, and how `make` and `git` are asked there.
pub struct Place<'a> {
    pub common: PathBuf,
    pub tree: PathBuf,
    pub make: Asks<'a>,
    pub git: Asks<'a>,
}

impl Place<'_> {
    // The text of the tree's file `path`.
    #[must_use]
    pub fn file(&self, path: &str) -> Option<String> {
        std::fs::read_to_string(self.tree.join(path)).ok()
    }

    // Whether the agent `name` has its instructions in the tree.
    #[must_use]
    pub fn agent(&self, name: &str) -> bool {
        self.tree
            .join(format!(".claude/agents/{name}.md"))
            .is_file()
    }

    // A file of the run `utc`, `end` closing its name.
    #[must_use]
    pub fn of_run(&self, utc: &str, end: &str) -> PathBuf {
        let name = format!("process-review-{}{end}", utc.replace(':', ""));
        lane_dir(&self.common).join(name)
    }
}

// Every row kept, the oldest first.
#[must_use]
pub fn rows(common: &Path) -> Vec<Value> {
    let text = std::fs::read_to_string(lane_dir(common).join(ROWS)).unwrap_or_default();
    text.lines()
        .filter_map(|l| serde_json::from_str(l).ok())
        .collect()
}

fn keep(common: &Path, row: &Value) -> Result<(), String> {
    let at = lane_dir(common).join(ROWS);
    let file = std::fs::File::options().create(true).append(true).open(&at);
    file.and_then(|mut f| writeln!(f, "{row}"))
        .map_err(|e| format!("{}: {e}", at.display()))
}

// The words of the list `v`.
#[must_use]
pub fn words(v: &Value) -> Vec<String> {
    let list = v.as_array().into_iter().flatten();
    list.filter_map(|w| w.as_str().map(str::to_owned)).collect()
}

// Of which report the step `step` is: the one whose steps' names begin so, else the one that holds all others.
fn holder<'r>(reports: &'r [settings::Report], step: &str) -> &'r str {
    let own = reports
        .iter()
        .find(|r| !r.holds.is_empty() && step.starts_with(&r.holds));
    let own = own.or_else(|| reports.iter().find(|r| r.holds.is_empty()));
    own.map_or("", |r| &r.name)
}

// The text of `report` over the hours `from` to `to`: its commands one after another, a `{TEXT}` in one taken from the `TEXT=` that the one before
// printed, which then stands in its place; and the lines that say what the text lacks. Why there is none, else.
fn printed(
    place: &Place<'_>,
    report: &settings::Report,
    (from, to): (&str, &str),
) -> Result<(String, Vec<String>), String> {
    let (mut text, mut lacks) = (String::new(), Vec::new());
    for command in &report.commands {
        let named = text
            .split("TEXT=")
            .nth(1)
            .and_then(|t| t.split_whitespace().next());
        let named = named.unwrap_or_default().to_owned();
        let fill = |w: &str| {
            w.replace("{since}", from)
                .replace("{until}", to)
                .replace("{TEXT}", &named)
        };
        let asked: Vec<String> = command.split_whitespace().map(fill).collect();
        let asked: Vec<&str> = asked.iter().map(String::as_str).collect();
        let said = (place.make)(&asked).map_err(|why| {
            if why.contains("No rule to make target") {
                "there is no such report yet".to_owned()
            } else {
                format!("its report failed: {why}")
            }
        })?;
        lacks.extend(said::older(&said));
        if command.contains("{TEXT}") {
            text = said;
        } else {
            text += &said;
        }
    }
    lacks.extend(said::opening(&text));
    let quiet = !report.nothing.is_empty()
        && text
            .lines()
            .next()
            .is_some_and(|l| l.contains(&report.nothing));
    if text.trim().is_empty() || quiet {
        return Err("nothing ran".to_owned());
    }
    Ok((text, lacks))
}

// What `report` needs brought up to date before it is read, and the lines that say which of it failed: the report is read all the same,
// older than it could be. Only a run that is kept does it, since it may ask a model and write what it learns.
// PROCESS: PROCESS_REVIEWED_DAILY.bugs_against_fixes
fn caught_up(place: &Place<'_>, report: &settings::Report) -> Vec<String> {
    let failed = |command: &String| {
        let asked: Vec<&str> = command.split_whitespace().collect();
        let why = (place.make)(&asked).err()?;
        Some(format!(
            "make {command} failed, so this is read without it: {why}"
        ))
    };
    report.before.iter().filter_map(failed).collect()
}

// The first row of the run `now`, over the hours since `from`: its reports, `kept` as files or not, what stands out numbered, the steps with no
// estimate and what became of the tasks filed before.
fn open(place: &Place<'_>, set: &Settings, (from, now): (&str, &str), kept: bool) -> Value {
    let began = std::time::Instant::now();
    let before = rows(&place.common);
    let mut skipped = Vec::new();
    let steps: Vec<&str> = set.text("steps").split_whitespace().collect();
    let steps = (place.make)(&steps).unwrap_or_else(|why| {
        skipped.push(format!("the steps' own times: {why}"));
        String::new()
    });
    let (flags, missing, total) = said::flags(&steps);
    let reports = set.reports();
    let (mut read, mut items, mut asked) = (Vec::new(), Vec::new(), 0);
    // the seconds a day that a step must lose for anyone to be asked of it
    let least = set.number("worth-a-look") * total;
    for r in &reports {
        let Some(checklist) = place.file(&r.checklist) else {
            skipped.push(format!("{}: it has no checklist yet", r.name));
            continue;
        };
        let behind = if kept {
            caught_up(place, r)
        } else {
            Vec::new()
        };
        let (text, mut lacks) = match printed(place, r, (from, now)) {
            Ok(told) => told,
            Err(why) => {
                skipped.push(format!("{}: {why}", r.name));
                continue;
            }
        };
        lacks.extend(behind);
        let file = place.of_run(now, &format!("-{}.txt", r.name));
        if kept && std::fs::write(&file, &text).is_err() {
            skipped.push(format!("{}: its text could not be written", r.name));
            continue;
        }
        let mut ids = Vec::new();
        for flag in flags
            .iter()
            .filter(|f| holder(&reports, f["step"].as_str().unwrap_or_default()) == r.name)
        {
            let mut item = flag.clone();
            item["report"] = json!(r.name);
            // a small one is kept with no number: the page names it, and what the run before left is filed while its step still stands out
            // PROCESS: PROCESS_REVIEWED_DAILY.checklist_read_cheaply
            if item["loss_s"].as_f64().unwrap_or_default() >= least {
                asked += 1;
                item["id"] = json!(asked.to_string());
                ids.push(item["id"].clone());
            }
            items.push(item);
        }
        for (id, share, theirs) in r.lines.then(|| said::lines(&text)).into_iter().flatten() {
            ids.push(json!(id));
            items.push(json!({"id": id, "report": r.name, "line": true, "tokens_share": share, "theirs": theirs}));
        }
        ids.extend(said::questions(&checklist).into_iter().map(Value::from));
        read.push(json!({"name": r.name, "file": file, "checklist": r.checklist, "ids": ids, "first": r.first, "least": least, "lacks": lacks, "number": said::number(&text).map(|(n, _)| n)}));
    }
    if !place.agent(READER) || !place.agent(CAUSE) {
        skipped.push("every checklist: its agents are not there yet".to_owned());
    }
    let (landed, untold) = landed::judged(place, set, &before, now);
    skipped.extend(untold);
    let carried = carried::taken(&before);
    let at = |t: &str| karo_os::iso::parse(t).unwrap_or_default();
    let processor = processor::told(&place.common, (at(from), at(now)));
    json!({"run": now, "n": 0, "since": from, "processor": processor, "reports": read, "items": items, "missing": missing, "total": total, "landed": landed, "skipped": skipped, "carried": carried, "wishes": wishes::standing(&place.common, at(now)), "limit": set.number("tokens"), "seconds": began.elapsed().as_secs()})
}

// What one finding loses, on one scale for all: the largest share among the lines it is about. A question names many, and their sum is no loss of its
// own, each being one case that another question may name too. None for a question that names no line.
fn weight(of: &[Value], id: &str) -> Option<f64> {
    let lines = filed::named(of, id);
    lines.iter().map(|i| filed::share(i, of)).reduce(f64::max)
}

// What the cause reader is asked of: what the run before carried over, then the items of the run `of` that a reader called wrong and the landed tasks
// that lowered nothing. Of these the landed tasks lead, and the rest stand by what they lose.
// PROCESS: PROCESS_REVIEWED_DAILY.checklist_read_cheaply
#[must_use]
pub fn wrong(of: &[Value]) -> Vec<String> {
    let mut called: Vec<(Option<f64>, String)> = Vec::new();
    for (id, said) in of.iter().filter_map(|r| r["answers"].as_object()).flatten() {
        if said.as_str().is_some_and(|s| s.starts_with("WRONG")) {
            called.push((weight(of, id), id.clone()));
        }
    }
    // one that names no line has no loss to read: it stands as the middle one of those that have
    let mut known: Vec<f64> = called.iter().filter_map(|c| c.0).collect();
    known.sort_by(f64::total_cmp);
    let middle = known.get(known.len() / 2).copied().unwrap_or_default();
    called.sort_by(|a, b| b.0.unwrap_or(middle).total_cmp(&a.0.unwrap_or(middle)));
    let landed = of[0]["landed"].as_array().into_iter().flatten();
    let failed = landed
        .filter(|l| l["helped"] == false)
        .filter_map(|l| l["task"].as_str());
    let all = failed
        .map(str::to_owned)
        .chain(called.into_iter().map(|(_, id)| id));
    carried::at_head(of, all.collect())
}

// The tokens that the agents of the run `of` used.
#[must_use]
pub fn tokens(of: &[Value]) -> u64 {
    of.iter().filter_map(|r| r["tokens"].as_u64()).sum()
}

// The findings that the cause reader of the run `of` was asked of, over all its askings.
#[must_use]
pub fn asked(of: &[Value]) -> Vec<String> {
    of.iter()
        .filter(|r| r["took"] == CAUSE)
        .flat_map(|r| words(&r["of"]))
        .collect()
}

// The steps that the cause reader found to accomplish more than their sentence says, each with what more.
fn raised(of: &[Value]) -> Vec<(String, String)> {
    let causes = of.iter().filter(|r| r["took"] == CAUSE);
    let causes = causes.filter_map(|r| r["causes"].as_array()).flatten();
    let more = causes.filter(|c| c["kind"] == "ESTIMATE").flat_map(|c| {
        let why = c["why"].as_str().unwrap_or_default().to_owned();
        words(&c["of"]).into_iter().map(move |id| (id, why.clone()))
    });
    // a step that two findings name is asked of once
    let each: BTreeMap<String, String> = more
        .filter_map(|(id, why)| Some((filed::item(of, &id)?["step"].as_str()?.to_owned(), why)))
        .collect();
    each.into_iter().collect()
}

// The steps with no estimate, in the order of the steps' report: those with the most time first.
fn missing(of: &[Value]) -> Vec<(String, String)> {
    words(&of[0]["missing"])
        .into_iter()
        .map(|s| (s, String::new()))
        .collect()
}

// The agent that the run `of` needs next: `agent`, what it is asked `of`, and what it is told; none where the run is at its end.
fn next(place: &Place<'_>, set: &Settings, of: &[Value]) -> Option<Value> {
    let utc = of[0]["run"].as_str().unwrap_or_default();
    let page = place.of_run(utc, ".md");
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a whole count from the settings"
    )]
    let left = set.number("tokens") as u64;
    let left = left.saturating_sub(tokens(of));
    if left == 0 {
        return None;
    }
    let of_reports = || {
        let mut reports = of[0]["reports"].as_array().into_iter().flatten();
        let took = |r: &&Value| {
            !of.iter()
                .any(|t| t["took"] == READER && t["of"] == r["ids"])
        };
        let r = reports
            .find(took)
            .filter(|_| place.agent(READER) && place.agent(CAUSE))?;
        let (name, file) = (r["name"].as_str()?, r["file"].as_str()?);
        let say = format!("The checklist is `{name}`. The page is {}. The report's text is {file}. Answer as your instructions say.", page.display());
        Some(json!({"agent": READER, "of": r["ids"], "say": say}))
    };
    let caused = of.iter().position(|r| r["took"] == CAUSE);
    let of_causes = || {
        let mut ids = page::carried_on(of);
        ids.truncate(set.count("findings-an-asking").max(1));
        if ids.is_empty() || !place.agent(CAUSE) {
            return None;
        }
        let reports = of[0]["reports"].as_array().into_iter().flatten();
        let files: Vec<&str> = reports.filter_map(|r| r["file"].as_str()).collect();
        let say = format!("The page is {}. The reports' texts are {}. Say what is behind each of these findings, and what is owed: {}.", page.display(), files.join(", "), ids.join(", "));
        Some(json!({"agent": CAUSE, "of": ids, "say": say}))
    };
    let of_raised = || {
        let at = caused?;
        estimates::ask(place, set, &raised(of), &of[at..])
    };
    let before = &of[..caused.unwrap_or(of.len())];
    let mut ask = estimates::ask(place, set, &missing(of), before)
        .or_else(of_reports)
        .or_else(of_causes)
        .or_else(of_raised)?;
    let share = set.share(ask["agent"].as_str().unwrap_or_default());
    // the cause reader has none, since one ended has answered nothing: only its time bounds it
    ask["share"] = json!(share.map(|s| s.min(left)));
    Some(ask)
}

// Ends `row`, the newest of the run `of`, with what is asked next, or closes the run; the row and the page written.
fn go_on(
    place: &Place<'_>,
    set: &Settings,
    of: &mut Vec<Value>,
    (mut row, capped): (Value, bool),
) -> Result<(), String> {
    of.push(row.clone());
    if let Some(ask) = next(place, set, of) {
        row["ask"] = ask;
    } else {
        filed::close(place, set, of, &mut row, capped)?;
        carried::close(set, of, &mut row);
        let mut all = rows(&place.common);
        all.push(row.clone());
        row["review_tasks"] = json!(page::tasks_of_the_review(&all));
    }
    *of.last_mut().ok_or("a run has a row")? = row.clone();
    let at = place.of_run(row["run"].as_str().unwrap_or_default(), ".md");
    if row["closed"] == true {
        // what the lane's runner wakes the session with
        row["tell"] = json!(format!(
            "{}; its page: {}",
            line(of).trim_end(),
            at.display()
        ));
    }
    // the page first, since the runner starts a reader of it as soon as the row stands
    std::fs::write(&at, page::text(set, of)).map_err(|e| format!("{}: {e}", at.display()))?;
    keep(&place.common, &row)
}

// `make process-review KEEP=1`, the lane's runner's: a run begun at `now`, over the hours since the last.
//
// # Errors
// The settings could not be read, or a file not written.
pub fn begin(place: &Place<'_>, now: &str) -> Result<String, String> {
    let set = Settings::read(&place.tree)?;
    if !set.on() {
        return Ok(off());
    }
    let row = open(place, &set, (&since(place, now), now), true);
    let mut of = Vec::new();
    go_on(place, &set, &mut of, (row, false))?;
    Ok(line(&of))
}

fn off() -> String {
    format!("it is off (\"on\": false in {})\n", settings::FILE)
}

// When the hours of a run at `now` begin: with the last run, or a day before.
fn since(place: &Place<'_>, now: &str) -> String {
    let last = rows(&place.common)
        .iter()
        .rev()
        .find_map(|r| r["run"].as_str().map(str::to_owned));
    let day = karo_os::iso::parse(now).unwrap_or_default() - 86_400.0;
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a small value that is not negative"
    )]
    last.unwrap_or_else(|| karo_os::iso::utc(day.max(0.0) as u64))
}

// The rows of the run `utc`.
fn run_of(all: &[Value], utc: &str) -> Vec<Value> {
    all.iter().filter(|r| r["run"] == utc).cloned().collect()
}

// `make process-review-answered`: the last message of the agent that row `n` of the run `utc` asked for, in the file `log`, with the tokens it used and
// whether the week's soft cap is reached; and what comes next.
//
// # Errors
// No such row asks for an agent, or a file could not be written.
pub fn take(
    place: &Place<'_>,
    (utc, n): (&str, usize),
    log: &Path,
    (used, capped): (u64, bool),
) -> Result<String, String> {
    let set = Settings::read(&place.tree)?;
    let mut of = run_of(&rows(&place.common), utc);
    if of.len() > n + 1 {
        return Ok(line(&of)); // taken already, by a runner that was cut off before it could say so
    }
    let ask = of.get(n).map(|r| r["ask"].clone()).filter(Value::is_object);
    let ask = ask.ok_or_else(|| format!("row {n} of the run {utc} asks for no agent"))?;
    let (agent, names) = (ask["agent"].as_str().unwrap_or_default(), words(&ask["of"]));
    let text = std::fs::read_to_string(log).unwrap_or_default();
    let mut row = json!({"run": utc, "n": n + 1, "took": agent, "of": ask["of"], "tokens": used});
    match agent {
        READER => row["answers"] = said::read(&text, &names),
        CAUSE => {
            // it may name a line that its finding is about, though no reader called that line wrong by itself
            let items = of[0]["items"].as_array().into_iter().flatten();
            let lines = items.filter_map(|i| i["id"].as_str().map(str::to_owned));
            let known: Vec<String> = names.iter().cloned().chain(lines).collect();
            row["causes"] = json!(said::causes(&text, &known));
            row["nothing"] = json!(filed::nothing(&of, &row));
        }
        estimates::SENTENCE => {
            (row["sentences"], row["sent"]) = estimates::sentences(&text, &names)
        }
        _ => {
            let at = of.iter().position(|r| r["took"] == CAUSE);
            let wanted = at.map_or_else(|| missing(&of), |_| raised(&of));
            let since = &of[at.unwrap_or(0)..];
            let now = karo_gate_core::record::repo::utc_now();
            match estimates::keep(place, &set, (&text, &names, &now), (since, &wanted)) {
                Ok(done) => row["estimated"] = json!(done),
                Err(why) => row["failed"] = json!(format!("the estimates were not filed: {why}")),
            }
        }
    }
    go_on(place, &set, &mut of, (row, capped))?;
    Ok(line(&of))
}

// One line on the run `of`.
fn line(of: &[Value]) -> String {
    let (first, last) = (&of[0], of.last().unwrap_or(&Value::Null));
    let mut out = format!("RUN {}: ", first["run"].as_str().unwrap_or_default());
    let n = |v: &Value| v.as_array().map_or(0, Vec::len);
    if last["closed"] == true {
        let _ = write!(
            out,
            "{} findings, {} tasks filed, {} left",
            wrong(of).len(),
            n(&last["filed"]),
            n(&last["left"])
        );
    } else {
        let _ = write!(
            out,
            "at work, waiting for {}",
            last["ask"]["agent"].as_str().unwrap_or("nobody")
        );
    }
    #[allow(
        clippy::cast_precision_loss,
        reason = "the count is far under 2^52, shown rounded"
    )]
    let _ = write!(out, "; {:.2} million tokens", tokens(of) as f64 / 1e6);
    let silent = page::unanswered(of);
    if last["closed"] == true && !silent.is_empty() {
        let _ = write!(out, "; not answered: {}", silent.join(", "));
    }
    let carried = last["carried"].as_array().map_or(0, Vec::len);
    if carried > 0 {
        let _ = write!(out, "; carried to the next run: {carried}");
    }
    let untold = page::untold(of);
    if last["closed"] == true && !untold.is_empty() {
        let _ = write!(out, "; not told by its report: {}", untold.join(", "));
    }
    for s in words(&first["skipped"]) {
        let _ = write!(out, "; skipped: {s}");
    }
    out + "\n"
}

// `make process-review-report`: the last runs, a line each, then how many were begun, how many of those begun over `least-hours` ago never closed or had no
// checklist read, the most tokens one used, in millions, and how many questions the last whole run found no answer to in its reports.
fn report(place: &Place<'_>, now: f64) -> Result<String, String> {
    let set = Settings::read(&place.tree)?;
    let all = rows(&place.common);
    let mut runs: Vec<Vec<Value>> = Vec::new();
    for r in all {
        match runs.last_mut().filter(|of| of[0]["run"] == r["run"]) {
            Some(of) => of.push(r),
            None => runs.push(vec![r]),
        }
    }
    let mut out = if set.on() { String::new() } else { off() };
    for of in runs.iter().skip(runs.len().saturating_sub(SHOWN)) {
        out += &line(of);
        out += &page::itself(&set, of);
    }
    out += &page::tasks_of_the_review(&runs.concat());
    let old = |of: &&Vec<Value>| {
        let began = of[0]["run"].as_str().and_then(karo_os::iso::parse);
        now - began.unwrap_or_default() > set.number("least-hours") * 3600.0
    };
    let whole = |of: &&Vec<Value>| {
        of.iter().any(|r| r["closed"] == true) && of.iter().any(|r| r["took"] == READER)
    };
    let read = runs.iter().rev().find(whole);
    let untold = read.map_or(0, |of| page::untold(of).len());
    let (dropped, askings) = read.map_or((0, 0), |of| {
        let askings = of.iter().filter(|r| r["took"] == CAUSE).count();
        (page::dropped(of).len(), askings)
    });
    let unclosed = runs.iter().filter(|of| old(of) && !whole(of)).count();
    #[allow(
        clippy::cast_precision_loss,
        reason = "the count is far under 2^52, shown rounded"
    )]
    let most = runs.iter().map(|of| tokens(of)).max().unwrap_or(0) as f64 / 1e6;
    let _ = writeln!(
        out,
        "RUNS {}\nUNCLOSED {unclosed}\nMOST-TOKENS {most:.2}\nUNTOLD {untold}\nDROPPED {dropped}\nASKINGS {askings}",
        runs.len()
    );
    Ok(out)
}

// `make process-review`: the page of the hours since the last run as it would stand now; nothing kept, nobody asked.
fn shown(place: &Place<'_>, now: &str) -> Result<String, String> {
    let set = Settings::read(&place.tree)?;
    let row = open(place, &set, (&since(place, now), now), false);
    let off = if set.on() { String::new() } else { off() };
    Ok(off + &page::text(&set, &[row]))
}

// `karo-gate measure process-review show|keep|report|changes <since>|start-load <1: only where it is due>|answered <run> <n> <log> <tokens> <1 at the soft cap>`.
#[must_use]
pub fn cli(args: &[String], place: &Place<'_>) -> Reply {
    let given: Vec<&str> = args.iter().map(String::as_str).collect();
    let now = karo_gate_core::record::repo::utc_now();
    let done = match given[..] {
        ["show"] => shown(place, &now),
        ["keep"] => begin(place, &now),
        ["report"] => report(place, karo_os::iso::now()),
        ["changes", since] => changes::report(place, karo_os::iso::now(), since),
        ["start-load", due] => start::report(place, karo_os::iso::now(), !due.is_empty()),
        ["answered", utc, n, log, used, capped] => match (n.parse(), used.parse()) {
            (Ok(n), Ok(used)) => take(place, (utc, n), Path::new(log), (used, capped == "1")),
            _ => Err(format!("{n:?} is no row's number, or {used:?} no count of tokens")),
        },
        _ => Err("usage: karo-gate measure process-review show|keep|report|changes <since>|start-load <1: only where it is due>|answered <run> <n> <log> <tokens> <1 at the soft cap> (make process-review, process-review-report, changes-short, start-load, process-review-answered)".to_owned()),
    };
    let (stdout, stderr, code) = match done {
        Ok(said) => (said, String::new(), 0),
        Err(why) => (String::new(), format!("process-review: {why}\n"), 1),
    };
    Reply {
        stdout,
        stderr,
        code,
    }
}

#[cfg(test)]
mod tests;
