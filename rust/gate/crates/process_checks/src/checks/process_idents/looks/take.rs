// `make process-looks`: the looks that are due taken, each a line of its decision's `measurements/looks.jsonl`, all of them one commit filed
// onto `staging`. The coordinator's watchdog starts it (`lane_watch`'s `watchdog/looks.rs`).
//
// The triggers are read from `develop`, less those `staging` no longer holds, and the records from `staging`, where they are filed first. What
// a miss asks for is done before the record is written, so a run cut short is done over and loses nothing: a filing kept again replaces the
// first, and ongoing damage is said once.
//
// A record names a rule of its own decision bare, as every file in a decision's directory must (483 plan D11): [`bare`] writes it so, and
// [`recorded`] puts the decision back before it, so that all else here knows a rule by its full name.

use std::fmt::Write as _;
use std::path::Path;
use std::process::Command;

use karo_lane_facts::machine_load;
use karo_lane_facts::watch_filing::Filing;
use serde_json::{json, Value};

use super::super::landed::{args, landed};
use super::{
    asking, clock, earliest, is_minor, left_to_agent, line, next, over, scatter, stands, without,
    words, Stands, FIGURES, KIND, LOOKS, MINOR, PAST, READ_AT, SMALL, WORKS,
};
use crate::checks::{git_text, Outcome};

// The seconds a figure's command may take.
// PROCESS: GUESS
pub(super) const COMMAND_S: &str = "600";
// The ref that holds the commit until it is filed.
const REF: &str = "refs/karo/looks";
// In the lane's directory: the lock one run holds, and when the last good end was.
const LOCK: &str = "looks.lock";
pub const DONE: &str = "looks.json";
// The misses that are ongoing damage, one a line, which the watchdog's log keeps.
pub const DAMAGE: &str = "looks-damage.jsonl";

// What a run reads and calls, handed in so that a test can drive it.
pub struct World<'a> {
    // The coordinator's tree.
    pub tree: &'a Path,
    pub common: &'a Path,
    pub now: f64,
    // When the last run ended well, after which nothing now due was looked for; none where none did.
    pub before: Option<f64>,
    // A make target with its words run: what it printed, or none where it failed.
    pub run: &'a dyn Fn(&str) -> Option<String>,
    // A commit filed onto `staging`.
    pub file: &'a dyn Fn(&str) -> Result<(), String>,
}

// One trigger that stands, with its start: the first tip of `develop` that held the change, and when.
pub(super) struct Standing {
    pub(super) ident: String,
    pub(super) trigger: Value,
    pub(super) records: String,
    pub(super) last: usize,
    pub(super) start: Option<(f64, String)>,
}

impl Standing {
    fn is(&self, v: &Value) -> bool {
        same(v, &self.trigger)
    }

    // Whether its looks are over. Where an agent alone reads its figures, a third look is left while the second is unanswered, or let a miss
    // go as too small for a task.
    fn over(&self) -> bool {
        let newest = recorded(&self.ident, &self.records)
            .filter(|r| self.is(r))
            .last();
        let asked = newest.is_some_and(|r| {
            let open = |n: &str| ["unjudged", SMALL].contains(&words(&r["figures"][n], "stands"));
            FIGURES.into_iter().any(open)
        });
        over(&self.trigger, self.last) && (self.last >= LOOKS.len() || !asked)
    }

    fn path(&self, file: &str) -> String {
        format!("{}/{}/{file}", super::super::DIR, self.ident)
    }
}

pub(super) use super::super::rules::RECORDS;

fn same(a: &Value, b: &Value) -> bool {
    words(a, "task") == words(b, "task") && words(a, "rule") == words(b, "rule")
}

pub(crate) fn utc(t: f64) -> String {
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a time of day after 1970"
    )]
    karo_os::iso::utc(t as u64)
}

pub(crate) fn rows(text: &str) -> impl Iterator<Item = Value> + '_ {
    text.lines().filter_map(|l| serde_json::from_str(l).ok())
}

// The tips `develop` was promoted to, oldest first, by the lane's log in `common`.
pub(crate) fn promoted(common: &Path) -> Vec<(f64, String)> {
    let log = karo_text::names::lane_dir(common).join(karo_text::names::LANE_LOG);
    let text = std::fs::read_to_string(log).unwrap_or_default();
    let lines = text.lines().filter(|l| l.contains("\"promoted\""));
    lines
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .filter(|l| l["event"] == "promoted")
        .filter_map(|l| {
            let tip = l["develop"].as_str()?.to_owned();
            Some((karo_os::iso::parse(l["utc"].as_str()?)?, tip))
        })
        .collect()
}

impl World<'_> {
    pub(super) fn git(&self, args: &[&str]) -> String {
        git_text(self.tree, args)
    }

    pub(super) fn at(&self, rev: &str, path: &str) -> String {
        self.git(&["show", &format!("{rev}:{path}")])
    }

    // The first of the tips `promoted` that holds the change of trigger `t` in the file at `path`. A tip holds what the one before it did,
    // so the first is found by halving.
    pub(super) fn start(
        &self,
        promoted: &[(f64, String)],
        path: &str,
        t: &Value,
    ) -> Option<(f64, String)> {
        let landed = words(t, "landed");
        let whole = self.git(&[
            "rev-parse",
            "-q",
            "--verify",
            &format!("{landed}^{{commit}}"),
        ]);
        let holds = |tip: &str| {
            if landed.is_empty() {
                let file = serde_json::from_str(&self.at(tip, path)).unwrap_or(Value::Null);
                return triggers(&file, ident_of(path)).any(|x| same(&x, t));
            }
            !whole.is_empty() && self.git(&["merge-base", landed, tip]) == whole
        };
        let first = promoted.partition_point(|(_, tip)| !holds(tip));
        promoted.get(first).cloned()
    }

    // Every trigger that stands in the decisions `idents` names, `*` being all of them.
    pub(super) fn standing(&self, idents: &str) -> Vec<Standing> {
        let develop = karo_os::work_base::of(self.tree);
        let staging = karo_os::work_base::handed_in(self.tree);
        let files = format!("{}/{idents}/ident.json", super::super::DIR);
        let found = self.git(&["grep", "-l", "-F", "\"looks\"", develop, "--", &files]);
        let promoted = promoted(self.common);
        let mut out = Vec::new();
        for path in found
            .lines()
            .filter_map(|l| l.split_once(':'))
            .map(|(_, p)| p)
        {
            let read = |rev| serde_json::from_str(&self.at(rev, path)).unwrap_or(Value::Null);
            let (here, kept): (Value, Value) = (read(develop), read(staging));
            let ident = ident_of(path);
            for trigger in
                triggers(&here, ident).filter(|t| triggers(&kept, ident).any(|k| same(&k, t)))
            {
                let mut one = Standing {
                    ident: ident.to_owned(),
                    trigger,
                    records: String::new(),
                    last: 0,
                    start: None,
                };
                one.records = self.at(staging, &one.path(RECORDS));
                // the first look's record holds the start, so it is found once
                let last = recorded(ident, &one.records).filter(|r| one.is(r)).last();
                one.start = match &last {
                    Some(r) => karo_os::iso::parse(words(r, "start")).map(|t| {
                        (
                            t,
                            words(r, karo_project::text("{branches.develop}")).to_owned(),
                        )
                    }),
                    None => self.start(&promoted, path, &one.trigger),
                };
                let look = last.and_then(|r| r["look"].as_u64()).unwrap_or(0);
                one.last = usize::try_from(look).unwrap_or(0);
                out.push(one);
            }
        }
        out
    }

    // The look of `one` that is due, and the tasks landed since its start.
    pub(super) fn due(&self, one: &Standing) -> Option<(usize, usize)> {
        if is_minor(&one.trigger) || one.over() {
            return None;
        }
        let (start, tip) = one.start.as_ref()?;
        let gone = self.now - start;
        if gone < earliest(one.last)? {
            return None;
        }
        let range = format!("{tip}..{}", karo_os::work_base::of(self.tree));
        let words = args(&range, None);
        let words: Vec<&str> = words.iter().map(String::as_str).collect();
        let tasks = landed(&self.git(&words), None);
        let n = next(one.last, tasks, gone)?;
        // a look that would run no command and read nothing is not taken
        let idle = n < READ_AT && one.trigger["figures"].is_object() && over(&one.trigger, READ_AT);
        (!idle).then_some((n, tasks))
    }

    // The changes to the rule of `of`, a trigger or a record, that reached `develop` after `start`, the first first: each its time and its
    // trigger or record. `all` holds its decision's triggers that stand; one whose looks are over is on record alone.
    pub(super) fn later(&self, all: &[Standing], of: &Value, start: f64) -> Vec<(f64, Value)> {
        let rule = words(of, "rule");
        let ident = rule.split('.').next().unwrap_or_default();
        let path = format!("{}/{ident}/{RECORDS}", super::super::DIR);
        let records = self.at(karo_os::work_base::handed_in(self.tree), &path);
        let standing = all
            .iter()
            .filter_map(|o| Some((o.start.as_ref()?.0, o.trigger.clone())));
        let looked = recorded(ident, &records)
            .filter_map(|r| Some((karo_os::iso::parse(words(&r, "start"))?, r)));
        let mut out: Vec<(f64, Value)> = standing
            .chain(looked)
            .filter(|(t, o)| *t > start && words(o, "rule") == rule && !same(o, of))
            .collect();
        out.sort_by(|a, b| {
            let key = |v: &(f64, Value)| words(&v.1, "task").to_owned();
            a.0.total_cmp(&b.0).then_with(|| key(a).cmp(&key(b)))
        });
        out.dedup_by(|a, b| same(&a.1, &b.1));
        out
    }

    // The last change to the rule of `one` since its start that was itself to move the figure `f`: its time and its task.
    fn mended(&self, all: &[Standing], one: &Standing, f: &Value) -> Option<(f64, String)> {
        let start = one.start.as_ref()?.0;
        let its_own = |o: &Value| {
            let g = &o["figures"][WORKS];
            ["target", "figure"]
                .iter()
                .all(|k| words(g, k) == words(f, k))
        };
        let later = self.later(all, &one.trigger, start);
        let (t, o) = later.into_iter().rfind(|(_, o)| its_own(o))?;
        Some((t, words(&o, "task").to_owned()))
    }

    // The other changes to the figure `f` of `one` in its span: those whose own looks still stand, and those recorded since its start.
    fn beside(&self, all: &[Standing], one: &Standing, f: &Value) -> Vec<String> {
        let start = one.start.as_ref().map_or(self.now, |s| s.0);
        let names = |figures: &Value| {
            FIGURES.into_iter().any(|n| {
                let g = &figures[n];
                words(g, "target") == words(f, "target") && words(g, "figure") == words(f, "figure")
            })
        };
        let standing = all
            .iter()
            .filter(|o| !one.is(&o.trigger) && o.start.is_some())
            .map(|o| o.trigger.clone());
        let looked = all
            .iter()
            .flat_map(|o| recorded(&o.ident, &o.records))
            .filter(|r| {
                !one.is(r) && karo_os::iso::parse(words(r, "start")).is_some_and(|t| t >= start)
            });
        let mut out: Vec<String> = standing
            .chain(looked)
            .filter(|o| names(&o["figures"]))
            .map(|o| format!("{} ({})", words(&o, "task"), words(&o, "rule")))
            .collect();
        out.sort();
        out.dedup();
        out
    }

    // Look `n` of `one` taken, `tasks` landed since its start: its record, what is past its line filed and ongoing damage said.
    #[expect(clippy::unnecessary_wraps, reason = "the signature its caller takes")]
    fn look(
        &self,
        all: &[Standing],
        one: &Standing,
        (n, tasks): (usize, usize),
    ) -> Result<Value, String> {
        let (start, tip) = one.start.clone().unwrap_or_default();
        let (from, now) = (utc(start), utc(self.now));
        let clocked = |name: &str| clock::clocked(name, &one.trigger["figures"][name]);
        // the load since the change landed, and over as long before it
        let load = |from, to| machine_load::over(self.common, &[(from, to)]);
        let (before, since) = if FIGURES.into_iter().any(clocked) {
            (
                load(start - (self.now - start), start),
                load(start, self.now),
            )
        } else {
            (None, None)
        };
        let times = machine_load::times(before.as_ref(), since.as_ref());
        let cap = machine_load::caps_apart(before.as_ref(), since.as_ref());
        // the figure `name` as its command prints it, counted from the time `from`
        let read = |name: &str, from: &str| {
            let f = &one.trigger["figures"][name];
            let command = called(words(f, "target"), from, &now);
            let printed = (!command.is_empty())
                .then(|| (self.run)(&command))
                .flatten();
            let out = printed.unwrap_or_default();
            let x = number(&out, words(f, "figure"));
            let mut how = stands(name, f, n, x);
            let mut row = f.clone();
            if clocked(name) {
                how = clock::weighed(how, f, n, times, x.unwrap_or_default());
                how = clock::capped(how, f, n, cap);
                row["clock"] = json!(true);
                row["load"] = json!({"before": before.map(|l| l.kept()), "now": since.map(|l| l.kept()), "times": times.map(|t| (t * 100.0).round() / 100.0), "cap_times": cap.map(|c| (c * 100.0).round() / 100.0),
                    "said": machine_load::compared(before.as_ref(), since.as_ref())});
            }
            if let Some(error) = scatter::beside(&out, words(f, "figure")) {
                how = scatter::weighed(how, f, n, x.unwrap_or_default(), error);
                row[scatter::ERROR] = json!(error);
            }
            row["ran"] = json!(command);
            row["value"] = json!(x);
            (how, row)
        };
        let settled: Vec<Value> = recorded(&one.ident, &one.records)
            .filter(|r| one.is(r) && r["look"].as_u64() >= Some(READ_AT as u64))
            .collect();
        let mut figures = json!({});
        for name in FIGURES {
            let f = &one.trigger["figures"][name];
            let (mut how, mut row) = read(name, &from);
            // a miss that a later change to the rule mended is not filed again: that change's own looks go on asking for the same number
            if matches!(how, Stands::Missed | Stands::Damage)
                && words(f, "target").contains("{start}")
            {
                if let Some((t, task)) = self.mended(all, one, f) {
                    let (since_then, mut again) = read(name, &utc(t));
                    if since_then == Stands::Good {
                        again["mended"] =
                            json!({"by": task, "start": utc(t), "value": row["value"]});
                        (how, row) = (since_then, again);
                    }
                }
            }
            row["stands"] = json!(format!("{how:?}").to_lowercase());
            // read already, and its miss not let go as too small
            let had = |r: &Value| {
                let f = &r["figures"][name];
                f["read"].is_string() && f["stands"] != SMALL
            };
            if left_to_agent(f) && settled.iter().any(had) {
                row["stands"] = json!("over");
            }
            let beside = self.beside(all, one, f);
            if !beside.is_empty() && !words(f, "target").is_empty() {
                row["beside"] = json!(beside);
            }
            // no task yet: an agent asks first whether the miss stands (`asking/by_hand.rs`)
            if matches!(how, Stands::Unread | Stands::Missed | Stands::Damage) {
                row["checked"] = json!(false);
            }
            figures[name] = row;
        }
        // how long it may have stood due: since its time had passed and the last run looked
        let late = self
            .before
            .map(|b| (self.now - b.max(start + earliest(n - 1).unwrap_or(0.0))).round());
        let mut record = json!({
            "utc": now, "task": words(&one.trigger, "task"), "rule": words(&one.trigger, "rule"), "look": n,
            "start": from, "develop": tip, "tasks": tasks, "late_s": late, "figures": figures,
        });
        // the share of past cases it was to catch, beside what the figures show
        if !one.trigger[PAST].is_null() {
            record[PAST] = one.trigger[PAST].clone();
        }
        if n > one.last + 1 && !over(&one.trigger, READ_AT) {
            record["passed_over"] = json!((one.last + 1..n).collect::<Vec<_>>());
        }
        Ok(record)
    }

    // The figure `row`, called `name`, past its line at look `n` of the change `of`, a trigger or a record: left for promotion's
    // runner to file, and said at once where it is ongoing damage.
    pub(super) fn missed(
        &self,
        of: &Value,
        (n, name): (usize, &str),
        row: &Value,
        damage: bool,
    ) -> Result<(), String> {
        let (task, rule) = (words(of, "task"), words(of, "rule"));
        let by_hand = words(row, "by_hand");
        let said = if !by_hand.is_empty() {
            format!("was read as {}, past its line", row["value"])
        } else if row["value"].is_null() {
            let counted = match &row["counted"] {
                Value::Null => "nobody could count it".to_owned(),
                x => format!("was counted as {x}"),
            };
            format!(
                "gives no number that `{}` matches, and {counted}",
                words(row, "figure")
            )
        } else {
            format!("is {}, {} its line", row["value"], line(row))
        };
        let before = match &row["before"] {
            Value::Null => String::new(),
            b => format!("; before the change it was {b}"),
        };
        let beside: Vec<&str> = row["beside"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .collect();
        let beside = if beside.is_empty() {
            String::new()
        } else {
            format!("; the same figure was to be moved in this time by {} too, so neither is credited with it", beside.join(", "))
        };
        let from = if by_hand.is_empty() {
            let how = match words(row, "how") {
                "" => "no agent checked it",
                how => how,
            };
            format!("`make {}`; {how}", words(row, "ran"))
        } else {
            format!("{}; the figure: {by_hand}", words(row, "how"))
        };
        let cost = match words(&row["worth"], "cost") {
            "" => String::new(),
            c => format!("; what it costs: {c}"),
        };
        let past = match words(of, PAST) {
            "" => String::new(),
            p => format!("; of past cases it was to have {p}"),
        };
        let load = match words(&row["load"], "said") {
            "" => String::new(),
            load => format!(". {}", load.trim_end_matches('.')),
        };
        let note = format!(
            "look {n} at {task}: its figure `{name}` {said} ({from}){before}{cost}{past}{beside}{load}"
        )
        .replace('\n', " ");
        let mark = format!("look {task} {rule} {name}");
        let filing = Filing {
            key: format!("{mark} {n}"),
            mark: mark.clone(),
            title: format!("{task} did not do all it was for, by its figure `{name}`"),
            note: note.clone(),
            asks: format!("A further attempt at `{rule}`. The change stands and nothing was undone. Say first why it was not enough: read the figure's command, then what landed since."),
            rule: format!("changes {rule}"),
            first: damage,
            ..Filing::default()
        };
        filing
            .keep(self.common)
            .map_err(|e| format!("the filing of {mark}: {e}"))?;
        if !damage {
            return Ok(());
        }
        let key = format!("{mark} {n}");
        let at = karo_text::names::lane_dir(self.common).join(DAMAGE);
        let mut had = std::fs::read_to_string(&at).unwrap_or_default();
        if rows(&had).any(|l| l["key"] == key.as_str()) {
            return Ok(());
        }
        let line = format!("watchdog: ongoing damage from a process change - {note}; its task is filed first in the queue after the next batch");
        let _ = writeln!(had, "{}", json!({"key": key, "line": line}));
        std::fs::write(&at, had).map_err(|e| format!("{}: {e}", at.display()))
    }

    // The records `taken` written onto `staging`, each change's trigger cut out after its last look, and those of `gone`, which have none left.
    fn record(&self, taken: &[(&Standing, Value)], gone: &[&Standing]) -> Result<(), String> {
        let staging = karo_os::work_base::handed_in(self.tree);
        let mut files: Vec<(String, String)> = Vec::new();
        let kept = taken.iter().map(|(one, r)| (*one, Some(r)));
        for (one, record) in kept.chain(gone.iter().map(|one| (*one, None))) {
            let mut edit = |path: String, to: &dyn Fn(String) -> String| {
                let at = files
                    .iter()
                    .position(|(p, _)| *p == path)
                    .unwrap_or_else(|| {
                        files.push((path.clone(), self.at(staging, &path)));
                        files.len() - 1
                    });
                files[at].1 = to(std::mem::take(&mut files[at].1));
            };
            if let Some(record) = record {
                let own = bare(&one.ident, record);
                edit(one.path(RECORDS), &|had| format!("{had}{own}\n"));
            }
            let last = record.is_some_and(|r| r["look"].as_u64() >= Some(LOOKS.len() as u64));
            let t = &one.trigger;
            // one whose second look is an agent's to answer goes once it is answered
            if record.is_none() || is_minor(t) || last {
                let rule = words(t, "rule");
                let (task, rule) = (words(t, "task"), rule.rsplit('.').next().unwrap_or(rule));
                edit(one.path("ident.json"), &|had| {
                    without(&had, task, rule).unwrap_or(had)
                });
            }
        }
        let mut names: Vec<String> = taken
            .iter()
            .map(|(_, r)| match r["look"].as_u64() {
                Some(n) => format!("{} look {n} taken", words(r, "task")),
                None => format!("{} minor, no look", words(r, "task")),
            })
            .collect();
        if !gone.is_empty() {
            names.push(format!("{} trigger(s) with no look left out", gone.len()));
        }
        let subject = format!("process-looks: {} (make process-looks)", names.join(", "));
        self.commit(&files, &subject)
    }

    // Each of `files`, its path and its whole text, written onto `staging` in one commit.
    pub(super) fn commit(&self, files: &[(String, String)], subject: &str) -> Result<(), String> {
        let staging = karo_os::work_base::handed_in(self.tree);
        let base = self.git(&["rev-parse", staging]);
        let who = self.git(&["var", "GIT_COMMITTER_IDENT"]);
        let mut stream = format!(
            "commit {REF}\ncommitter {}\ndata {}\n{subject}\nfrom {}\n",
            who.trim(),
            subject.len(),
            base.trim()
        );
        for (path, text) in files {
            let _ = write!(
                stream,
                "M 100644 inline {path}\ndata {}\n{text}\n",
                text.len()
            );
        }
        imported(self.tree, &stream)?;
        let made = self.git(&["rev-parse", REF]);
        (self.file)(made.trim())
    }
}

// The commit `stream` tells of, made by `git fast-import` in `tree`'s repository, with no working tree and no index.
fn imported(tree: &Path, stream: &str) -> Result<(), String> {
    let mut git = Command::new("git");
    git.arg("-C")
        .arg(tree)
        .args(["fast-import", "--quiet", "--force"]);
    let done =
        karo_os::spawn::fed_bytes(&mut git, stream.as_bytes().to_vec()).map_err(unstarted)?;
    if done.status.success() {
        return Ok(());
    }
    let why = String::from_utf8_lossy(&done.stderr);
    Err(format!("git fast-import made no commit: {}", why.trim()))
}

// Why `git fast-import` did not run at all.
fn unstarted(e: std::io::Error) -> String {
    format!("git fast-import: {e}")
}

// PROCESS: DECISION_REMEASURED_AT_TRIGGER.process_change_looked_at
// The make target and words that `target` is run as, its times filled in. A `make` before them is dropped, since the look writes its own:
// `make make queue` has no target `make`, and the eleven figures written so had no number at any look (S3247).
pub(super) fn called(target: &str, start: &str, now: &str) -> String {
    let words = target.strip_prefix("make ").unwrap_or(target);
    words.replace("{start}", start).replace("{now}", now)
}

// The number `pattern`'s first group finds in `out`.
pub(super) fn number(out: &str, pattern: &str) -> Option<f64> {
    let caps = karo_text::regex::build(pattern)
        .ok()?
        .captures(out)
        .ok()
        .flatten()?;
    caps.get(1)?.as_str().trim().replace(',', "").parse().ok()
}

// The ident in whose directory `path` stands.
pub(super) fn ident_of(path: &str) -> &str {
    let own = path.strip_prefix(super::super::DIR).unwrap_or_default();
    own.split('/').nth(1).unwrap_or_default()
}

// `v`, a trigger or a record of `ident`'s, with the decision before its rule, as every other file names it. One that names it already is left
// as it is: the looks on record before S2019 did, and with the name twice each counted as never taken (17 were taken again, S2039).
fn full(ident: &str, mut v: Value) -> Value {
    let rule = words(&v, "rule");
    if !rule.starts_with(&format!("{ident}.")) {
        v["rule"] = Value::from(format!("{ident}.{rule}"));
    }
    v
}

// The records in `text`, the `looks.jsonl` of `ident`, each rule in full.
pub(super) fn recorded<'a>(ident: &'a str, text: &'a str) -> impl Iterator<Item = Value> + 'a {
    rows(text).map(move |r| full(ident, r))
}

// `record` as the `looks.jsonl` of `ident` holds it: its rule bare, and each rule of `ident` beside a figure.
fn bare(ident: &str, record: &Value) -> Value {
    let mut own = record.clone();
    let rule = words(record, "rule");
    own["rule"] = json!(rule.rsplit('.').next().unwrap_or(rule));
    for name in FIGURES {
        for b in own["figures"][name]["beside"]
            .as_array_mut()
            .into_iter()
            .flatten()
        {
            let said = b.as_str().unwrap_or_default();
            *b = json!(said.replace(&format!("({ident}."), "("));
        }
    }
    own
}

// The `looks` triggers of the `ident.json` of `ident`, each rule with its decision before it, as every other file names it.
fn triggers<'a>(file: &'a Value, ident: &'a str) -> impl Iterator<Item = Value> + 'a {
    let all = file["triggers"].as_array().into_iter().flatten();
    all.filter(|t| t["kind"] == KIND)
        .map(move |t| full(ident, t.clone()))
}

// The looks that are due taken: what was done, in words.
//
// # Errors
// A filing, the word to the watchdog or the commit that could not be written; the looks are then due again.
// PROCESS: DECISION_REMEASURED_AT_TRIGGER.process_change_looked_at
pub fn take(w: &World) -> Result<String, String> {
    let began = karo_os::iso::now();
    let all = w.standing("*");
    let mut taken = Vec::new();
    // one whose figures an agent read already, from when each was looked at up to three times
    let done: Vec<&Standing> = all
        .iter()
        .filter(|o| !is_minor(&o.trigger) && o.over())
        .collect();
    for one in &all {
        if let (true, Some((start, _))) = (is_minor(&one.trigger), &one.start) {
            let t = &one.trigger;
            taken.push((one, json!({"utc": utc(w.now), "task": t["task"], "rule": t["rule"], "start": utc(*start), MINOR: t[MINOR]})));
        }
        if let Some(due) = w.due(one) {
            taken.push((one, w.look(&all, one, due)?));
        }
    }
    let took = (karo_os::iso::now() - began).round();
    for (_, r) in &mut taken {
        r["run_s"] = json!(took);
    }
    if !taken.is_empty() || !done.is_empty() {
        w.record(&taken, &done)?;
    }
    // said last, so that the others are taken: it would never come due, and no one would hear
    let gone = |o: &&Standing| {
        let at = words(&o.trigger, "landed");
        !at.is_empty()
            && w.git(&["rev-parse", "-q", "--verify", &format!("{at}^{{commit}}")])
                .is_empty()
    };
    if let Some(o) = all.iter().find(gone) {
        return Err(format!(
            "{}'s looks trigger for {} names a commit nobody holds: {}",
            o.ident,
            words(&o.trigger, "task"),
            words(&o.trigger, "landed")
        ));
    }
    let lost = all.iter().filter(|o| o.start.is_none()).count();
    let mut out = format!(
        "process-looks: {} trigger(s) stand: {} look(s) taken, {} not due, {lost} not on develop yet\n",
        all.len(),
        taken.iter().filter(|(_, r)| r[MINOR].is_null()).count(),
        all.len() - taken.len() - lost
    );
    for (_, r) in taken.iter().filter(|(_, r)| r[MINOR].is_null()) {
        let of = |n: &str| {
            format!(
                "{n} {} ({})",
                r["figures"][n]["value"],
                words(&r["figures"][n], "stands")
            )
        };
        let said = FIGURES.map(of).join(", ");
        let _ = writeln!(out, "  {} look {}: {said}", words(r, "task"), r["look"]);
    }
    Ok(out)
}

// The looks on record on `staging`, each rule in full.
fn on_record(root: &Path) -> Vec<Value> {
    let staging = karo_os::work_base::handed_in(root);
    let files = format!("{}/*/{RECORDS}", super::super::DIR);
    let found = git_text(root, &["grep", "-F", "\"look\"", staging, "--", &files]);
    let row = |line: &str| {
        let own = line.strip_prefix(staging)?.strip_prefix(':')?;
        let (path, row) = own.split_once(':')?;
        let record = serde_json::from_str(row).ok()?;
        Some(full(ident_of(path), record))
    };
    found.lines().filter_map(row).collect()
}

// How many of `all` are of a look that another of them holds already.
fn twice(all: &[Value]) -> usize {
    let looks: std::collections::BTreeSet<_> = all
        .iter()
        .map(|r| (words(r, "rule"), words(r, "task"), r["look"].as_u64()))
        .collect();
    all.len() - looks.len()
}

// `make process-looks COUNT=1`: the looks on record on `staging`, those that may have waited past an hour, the longest run, those taken
// twice, what became of the means that came with their scatter, and what was asked of an agent after them ([`asking::counted`]).
#[must_use]
pub fn counted(root: &Path) -> Outcome {
    let all = on_record(root);
    let late = all
        .iter()
        .filter(|r| r["late_s"].as_f64().is_some_and(|s| s > 3_600.0))
        .count();
    // the clock times looked at since a look sets the load beside them, those that it could not tell, those whose load was not on
    // record, and those whose load since the change holds no speed of the processor
    let timed: Vec<&Value> = all
        .iter()
        .flat_map(|r| FIGURES.into_iter().map(move |n| &r["figures"][n]))
        .filter(|f| f["load"].is_object())
        .collect();
    let of = |is: &dyn Fn(&Value) -> bool| timed.iter().filter(|f| is(f)).count();
    let untold = of(&|f| f["stands"] == "cannottell");
    let bare = of(&|f| f["load"]["times"].is_null());
    let speedless = of(&|f| f["load"]["now"]["ghz"].is_null());
    let slowest = all
        .iter()
        .filter_map(|r| r["run_s"].as_f64())
        .fold(0.0, f64::max);
    Outcome::out(format!(
        "TAKEN {} LATE {late} SLOWEST {slowest} TWICE {} CLOCKED {} UNTOLD {untold} LOADLESS {bare} SPEEDLESS {speedless} {} {}\n",
        all.len(),
        twice(&all),
        timed.len(),
        scatter::counted(&all),
        asking::counted(root)
    ))
}

// `make process-looks`, from any tree of the clone `root` is in: one run at a time, its good end stamped for the watchdog.
#[must_use]
pub fn cli(root: &Path) -> Outcome {
    let common = git_text(
        root,
        &["rev-parse", "--path-format=absolute", "--git-common-dir"],
    );
    let common = Path::new(common.trim());
    let tree = karo_text::layout::Layout::from_common(common).coordinator();
    let make = maker(&tree);
    let file = filer(&tree, karo_os::kept_build::start);
    let last =
        std::fs::read_to_string(karo_text::names::lane_dir(common).join(DONE)).unwrap_or_default();
    let before = serde_json::from_str::<Value>(&last)
        .ok()
        .and_then(|v| v["done"].as_f64());
    let now = karo_os::iso::now();
    guarded(&World {
        tree: &tree,
        common,
        now,
        before,
        run: &make,
        file: &file,
    })
}

// What `make <target>` prints in `tree`; nothing where it did not end well.
fn maker(tree: &Path) -> impl Fn(&str) -> Option<String> + '_ {
    move |target| {
        let words = format!("make -s {target}");
        let mut c = kept(Command::new("timeout"));
        c.args(["-k", "10", COMMAND_S, "bash", "-c", &words])
            .current_dir(tree);
        karo_os::kept_build::under_make(&mut c, tree);
        let done = karo_gate_core::spawn::output(&mut c)
            .ok()
            .filter(|o| o.status.success())?;
        Some(String::from_utf8_lossy(&done.stdout).into_owned())
    }
}

// The commit it is given filed onto `staging` by the gate's program, which `start` asks for in `tree`.
fn filer(tree: &Path, start: fn(&Path) -> Command) -> impl Fn(&str) -> Result<(), String> + '_ {
    move |sha| {
        let mut c = kept(start(tree));
        c.args(["land", "--file-beside", sha]).current_dir(tree);
        let done = karo_gate_core::spawn::output(&mut c).map_err(|e| e.to_string())?;
        let said = String::from_utf8_lossy(&done.stderr).trim().to_owned();
        done.status.success().then_some(()).ok_or(said)
    }
}

// PROCESS: COVERAGE_FLOOR_FULL.own_lines_own_tests
// The `make` of a look that runs none.
pub(super) fn unrun(_: &str) -> Option<String> {
    None
}

// The filing of a look that writes no commit.
#[expect(
    clippy::unnecessary_wraps,
    reason = "the shape of the filing a look takes"
)]
pub(super) fn unfiled(_: &str) -> Result<(), String> {
    Ok(())
}

// What the looks and the asking after them came to, each done whatever became of the other.
fn both(looks: Result<String, String>, asked: Result<String, String>) -> Result<String, String> {
    match (looks, asked) {
        (Ok(looks), Ok(asked)) => Ok(looks + &asked),
        (Err(a), Err(b)) => Err(format!("{a}; {b}")),
        (Err(e), _) | (_, Err(e)) => Err(e),
    }
}

// `c` with the kept tools and nothing built.
fn kept(mut c: Command) -> Command {
    c.envs([("KARO_GATE_TOOLS", "1"), ("KARO_GATE_STALE_OK", "1")]);
    c
}

// [`take`] and what is asked of an agent after it ([`asking::step`]) under its lock, a second run ending at once, and its good end stamped.
pub(super) fn guarded(w: &World) -> Outcome {
    let dir = karo_text::names::lane_dir(w.common);
    let lock = match karo_os::tool::flock_within(&dir.join(LOCK), 0.0) {
        Ok(Some(lock)) => lock,
        Ok(None) => return Outcome::out("process-looks: another run takes the looks\n".to_owned()),
        Err(e) => return Outcome::refuse(format!("process-looks: {e}\n")),
    };
    let stamp = |_: &String| std::fs::write(dir.join(DONE), json!({"done": w.now}).to_string());
    let both = both(take(w), asking::step(w));
    let done = both.and_then(|said| stamp(&said).map(|()| said).map_err(|e| e.to_string()));
    // let go for every copy of it: a child another thread starts may still hold one
    karo_os::tool::flock_released(&lock);
    match done {
        Ok(said) => Outcome::out(said),
        Err(e) => Outcome::refuse(format!(
            "process-looks: {e} - run make process-looks again\n"
        )),
    }
}

#[cfg(test)]
mod unreached {
    use std::path::Path;
    use std::process::Command;

    use karo_lane_facts::watch_filing::waiting;
    use karo_os::tempdir::TempDir;
    use serde_json::json;

    use super::*;
    use crate::checks::tests::{held, put};

    fn world<'a>(tree: &'a Path, common: &'a Path) -> World<'a> {
        World {
            tree,
            common,
            now: 1_796_083_200.0,
            before: None,
            run: &unrun,
            file: &unfiled,
        }
    }

    // Would catch a miss told without what else was to move its figure, its past cases or its load, and a filing or a line of damage
    // lost with nothing said.
    // Asserts DECISION_REMEASURED_AT_TRIGGER.process_change_looked_at.
    #[test]
    fn a_miss_says_all_that_is_known_of_it_and_what_could_not_be_kept() {
        assert_eq!((unrun("x"), unfiled("x")), (None, Ok(())));
        let of = json!({"task": "T1", "rule": "SOME_RULE.one", "past_cases": "caught 1 of 2"});
        let row = json!({"value": 9, "above": 3, "figure": "N", "ran": "count", "beside": ["T2 (one)"], "load": {"said": "the machine was busy."}});
        let dir = TempDir::new("take-missed");
        let common = dir.join("common");
        world(&dir, &common)
            .missed(&of, (1, "works"), &row, false)
            .unwrap();
        let note = waiting(&common)[0].note.clone();
        for part in [
            "T2 (one) too",
            "it was to have caught 1 of 2",
            ". the machine was busy",
        ] {
            assert!(note.contains(part), "{part}: {note}");
        }
        let file = dir.join("file");
        std::fs::write(&file, "x").unwrap();
        let said = world(&dir, &file).missed(&of, (1, "works"), &row, false);
        assert!(said.unwrap_err().starts_with("the filing of look T1"));
        let damage = karo_text::names::lane_dir(&common).join(DAMAGE);
        std::fs::create_dir_all(&damage).unwrap();
        let said = world(&dir, &common).missed(&of, (2, "works"), &row, true);
        assert!(said.unwrap_err().contains(DAMAGE));
    }

    // Would catch a commit git did not make taken for one made.
    // Asserts DECISION_REMEASURED_AT_TRIGGER.process_change_looked_at.
    #[test]
    fn a_stream_git_cannot_read_and_a_git_that_did_not_start_are_said() {
        let dir = karo_gate_core::checks::scratch("take-imported");
        let said = imported(&dir, "no stream\n").unwrap_err();
        let held = said.starts_with("git fast-import made no commit:");
        assert!(held, "{said}");
        let none = std::io::Error::other("no git");
        assert_eq!(unstarted(none), "git fast-import: no git");
    }

    // Would catch a failed `make` read as a figure, and a refused filing read as filed.
    // Asserts DECISION_REMEASURED_AT_TRIGGER.process_change_looked_at.
    #[test]
    // SLOW: it starts `make` and two small programs
    fn a_target_is_run_and_a_commit_filed_by_their_programs() {
        let dir = TempDir::new("take-programs");
        put(&dir, "Makefile", "a:\n\t@echo N 5\n");
        let make = maker(&dir);
        assert_eq!(make("a"), Some("N 5\n".to_owned()));
        assert_eq!(make("none"), None);
        let good: fn(&Path) -> Command = |_| Command::new("true");
        let bad: fn(&Path) -> Command = |_| Command::new("false");
        assert_eq!(filer(&dir, good)("abc"), Ok(()));
        assert_eq!(filer(&dir, bad)("abc"), Err(String::new()));
        let gone: fn(&Path) -> Command = |_| Command::new("/no/such/program");
        assert!(filer(&dir, gone)("abc").is_err());
    }

    // Would catch one failure hiding the other, and a run that could not lock or stamp its end told as a good one.
    // Asserts DECISION_REMEASURED_AT_TRIGGER.owed_not_refused.
    #[test]
    // SLOW: a whole run over a repository in memory
    fn a_run_says_every_failure_and_that_its_end_was_not_kept() {
        let ok = |s: &str| Ok::<_, String>(s.to_owned());
        let err = |s: &str| Err::<String, _>(s.to_owned());
        assert_eq!(both(ok("a"), ok("b")), ok("ab"));
        assert_eq!(both(err("a"), err("b")), err("a; b"));
        assert_eq!(both(ok("a"), err("b")), err("b"));
        let dir = super::super::tests::world_in(held("take-guarded"), &[]);
        let common = dir.join(".git");
        let lane = karo_text::names::lane_dir(&common);
        std::fs::create_dir_all(lane.join(DONE)).unwrap();
        let said = guarded(&world(&dir, &common));
        assert!(
            said.stderr.contains("run make process-looks again"),
            "{}",
            said.stderr
        );
        std::fs::remove_file(lane.join(LOCK)).ok();
        std::fs::create_dir_all(lane.join(LOCK)).unwrap();
        let said = guarded(&world(&dir, &common));
        assert!(said.code != 0 && said.stderr.starts_with("process-looks: "));
    }
}
