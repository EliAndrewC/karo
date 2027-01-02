// THE USAGE LOG, which ties the share of the week's usage that is spent to the work it went on: `<git common
// dir>/karo-events/usage/usage.jsonl`, one JSON line a finished task - the weekly percentage, its account and the task's own turns and
// tokens - and one without a task each time the percentage moves, so that hours with no hand-in, and work that is no task, show in the
// log too. Never committed.
//
// WRITTEN BY the memory sampler after a sample, for each hand-in the pool's log says ended ([`handed::Looks`]) and where the percentage
// moved ([`moved`]), and, every few minutes, a hand-in's line whole and the work it misses ([`after::sweep`]); and by `make usage-fill` for the tasks with no line ([`after::fill`]). READ BY `make task-time-turns-and-tokens` ([`report`]). No write can fail its caller: a line that
// cannot be written is lost.
//
// A LINE: `utc`; `feature` and `tasks` (a task's alone; a bundle is one line, its tokens not told apart); `percent`, the account's 7-day
// figure; `resets`, when its week resets; `read`, when the figure was read; `account`, its `name` and the first 8 characters of its `id`,
// never the email; `turns` and `tokens` (`fresh`, `cache_write`, `cache_read`, `output`, `total`); what they went on - `parts`,
// `activity`, `minutes`, `held`, `builds` ([`parts`]); `for`, the tasks a repair or a fix round mended. What could not be read, and a figure of a
// week since reset, is the word `unknown`; a line with no `parts` at all waits for the sampler, whose own holds `whole`, when it was
// written. In an old line with no `cache_write`, `fresh` holds both.
//
// AN HOUR'S LINE holds no task and no percentage: `hour` and `sources` ([`sources`]' doc).
//
// A TASK'S WHOLE is its last line without `after`, plus the `after` lines that follow it ([`after`]'s doc, and what `filled` says).
//
// THE ACCOUNT is the login token's, read as the user's own usage hook reads it: a token's SHA-256 names its account in that hook's
// `tokens.json`. Accounts take turns here, and `/login` leaves the account that Claude Code records in its own state file, not its
// settings, on the one before, so that file is never asked. A token the hook has not met yet (it asks the network; this does not) is
// `unknown`.
//
// A TASK'S TOKENS are those of every transcript of its own ([`read`]'s doc): a builder, the one after its handoff, a repair's, its
// close-out's, and every agent under one, each message once, up to the time of the line. So of two hand-in lines of one task the last
// holds the first.
//
// A FOLDER OF ITS OWN under `karo-events/`, as the samples have: every reader of that directory takes a `.jsonl` there for a feature's
// event log, and none descends.

mod activity;
pub mod after;
mod beside;
pub mod folders;
pub mod handed;
pub mod keyed;
pub mod list_prices;
mod parts;
mod phases;
pub mod price;
mod read;
pub mod report;
mod rule_block;
mod sources;
pub mod totals;
mod weeks;

use std::io::{Read as _, Seek as _, SeekFrom, Write as _};
use std::path::{Path, PathBuf};

use karo_base::sha256;
use karo_base::soft_cap::object;
use karo_os::iso;
use serde_json::{json, Map, Value};

use phases::Logged;
use read::{Agent, Head, Index};

// The log, under the git common directory.
pub const FILE: &str = "karo-events/usage/usage.jsonl";
// What a line says where a reading is missing or of a week since reset.
// PROCESS: TASK_USAGE_LOGGED.unread_is_unknown
pub const UNKNOWN: &str = "unknown";
// How far back [`last`] first reads for the last percentage, in bytes: some two hundred lines; four times as far each time none is found.
const TAIL: u64 = 64 << 10;

// Where Claude Code and the user's usage hook keep what a line reads; none where no home is set.
#[derive(Debug, Clone, Default)]
pub struct Homes {
    // The hook's state directory (`karo_base::soft_cap::cap_dir`).
    pub cap: Option<PathBuf>,
    // The login's credentials.
    pub credentials: Option<PathBuf>,
    // The transcripts' directory.
    pub projects: Option<PathBuf>,
}

impl Homes {
    // Those the variables `var` name: `HOME`, and the hook's own `USAGE_CAP_DIR` and `USAGE_CAP_CREDENTIALS` over it.
    pub fn of(var: &dyn Fn(&str) -> String) -> Self {
        let given = |n: &str| Some(var(n)).filter(|v| !v.is_empty());
        let home = |rel: &str| given("HOME").map(|h| Path::new(&h).join(rel));
        Self {
            cap: karo_base::soft_cap::cap_dir(&given),
            credentials: given("USAGE_CAP_CREDENTIALS")
                .map(PathBuf::from)
                .or_else(|| home(".claude/.credentials.json")),
            projects: home(".claude/projects"),
        }
    }
}

// A finished task's line: `tasks` of `feature` (its number, or `main` for a lane repair) as its hand-in ended, at `now`. What the task
// took is added once its transcripts stand still ([`after::sweep`]).
// PROCESS: TASK_USAGE_LOGGED.logged_as_task_finishes
pub fn finished(common: &Path, (feature, tasks): (&str, &[String]), homes: &Homes, now: u64) {
    let mut row = own(common, homes, now);
    row.insert("feature".to_owned(), feature.into());
    row.insert("tasks".to_owned(), json!(tasks));
    append(&common.join(FILE), row);
}

// When the pool's log `log` first names one of `tasks` of `feature` (epoch seconds), before which none of their transcripts was last
// written: a builder starts once its brief is logged, a close-out after its task. The start of time where one of them is not named.
fn briefed(log: &str, feature: &str, tasks: &[String]) -> f64 {
    let words = |t: &str| -> Vec<String> {
        let split = t.split(|c: char| !c.is_ascii_alphanumeric());
        split.filter(|w| !w.is_empty()).map(str::to_owned).collect()
    };
    let first = |task: &String| {
        let mut asked = words(task);
        asked.push(feature.to_owned());
        // a row is parsed only where the words stand somewhere in it: the log holds tens of megabytes
        let rows = log.lines().filter(|l| asked.iter().all(|w| l.contains(w)));
        let rows = rows.filter_map(|l| serde_json::from_str::<Value>(l).ok());
        rows.filter(|r| {
            // the hand-in's own rows, written after the builder's last word, are no brief
            if matches!(r["event"].as_str(), Some("done" | "release")) {
                return false;
            }
            let named = words(r["detail"].as_str().unwrap_or_default());
            asked.iter().all(|w| named.contains(w))
        })
        .find_map(|r| iso::parse(r["utc"].as_str()?))
        .unwrap_or(0.0)
    };
    tasks.iter().map(first).reduce(f64::min).unwrap_or(0.0)
}

// What the transcripts `found` of `tasks`, read as `agents`, say inside `range` ([`parts::fields`]), with `for` where they mended another's; none where
// no turn falls in it. `logged` is the event logs' where the caller has read them.
fn fields(
    (common, index): (&Path, &Index),
    (tasks, found, agents): (&[String], &[&(PathBuf, Head)], &[Agent]),
    range: (f64, f64),
    logged: Option<&Logged>,
) -> Option<Map<String, Value>> {
    let turns = agents.iter().flat_map(|a| &a.turns);
    let since = turns
        .filter(|t| t.at > range.0)
        .map(|t| t.from.max(range.0));
    let since = since.reduce(f64::min)?;
    let own = match logged {
        Some(_) => Logged::default(),
        None => phases::load(common, since),
    };
    let logged = logged.unwrap_or(&own);
    let fix_round = found.iter().any(|(p, _)| index.fix_round_of(p).is_some());
    let mut out = parts::fields(&logged.started(agents), range, &logged.phases, fix_round)?;
    let mended = after::mended(common, index, tasks, found);
    if !mended.is_empty() {
        out.insert("for".to_owned(), json!(mended));
    }
    Some(out)
}

// Each of `keys` as a reading that is missing.
fn unknown(keys: &[&str]) -> Map<String, Value> {
    let of = |k: &&str| ((*k).to_owned(), UNKNOWN.into());
    keys.iter().map(of).collect()
}

// The usage of a line written so long after its work that no reading is its own.
fn unknown_state() -> Map<String, Value> {
    unknown(&["percent", "resets", "read", "account"])
}

#[expect(clippy::cast_precision_loss, reason = "epoch seconds")]
fn secs(now: u64) -> f64 {
    now as f64
}

// A moment as a line writes it, to the second.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "epoch seconds, whose part of a second is dropped; a negative one reads 0"
)]
fn utc_of(t: f64) -> String {
    iso::utc(t as u64)
}

// Every line of the log, one that does not parse skipped.
fn log(common: &Path) -> Vec<Map<String, Value>> {
    let text = std::fs::read_to_string(common.join(FILE)).unwrap_or_default();
    let rows = text.lines().map(serde_json::from_str);
    rows.filter_map(Result::ok).collect()
}

// The log as a report of the tasks `asked` alone needs it: each line of theirs whole, of one that names none of them the percentage and its week, which
// stand first, and any other whole. The lines of all the tasks were nine tenths of the log, parsed for a day's hundred (S3653).
fn log_of(common: &Path, asked: &dyn Fn(&str) -> bool) -> Vec<Map<String, Value>> {
    let text = std::fs::read_to_string(common.join(FILE)).unwrap_or_default();
    let rows = text.lines().map(|l| match opening(l, asked) {
        Some(opening) => serde_json::from_str(&format!("{opening}}}")),
        None => serde_json::from_str(l),
    });
    rows.filter_map(Result::ok).collect()
}

// What stands in the log's line `line` before its task, where it names tasks and none of `asked`; none where it names one, names no task, or is of
// another shape than a line is written in.
fn opening<'a>(line: &'a str, asked: &dyn Fn(&str) -> bool) -> Option<&'a str> {
    let (opening, rest) = line.split_once(",\"feature\":\"")?;
    let (_, named) = rest.split_once("\",\"tasks\":[\"")?;
    let (ids, _) = named.split_once("\"]")?;
    if ids.split("\",\"").any(asked) {
        return None;
    }
    // a filled line's percentage is of the line it stands in for, and its mark may stand last: of one of another task nothing is read
    let filled = line.contains("\"filled\":");
    Some(if filled { "{" } else { opening })
}

// The lines without a task, one for each account whose percentage is not the one the log last knew for it; none for one whose week is
// unknown. The usage hook keeps a file for each account it has met, and all are asked ([`readings`]), so the week of one that nobody is
// logged in to here counts too. A reading of another account's week is logged as that account's ([`weeks`]), so the column of each stays its own.
// PROCESS: TASK_USAGE_LOGGED.week_and_hours_logged
// PROCESS: GM_ESCALATIONS_FILTERED.complaint_proved
pub fn moved(common: &Path, homes: &Homes, now: u64) {
    let file = common.join(FILE);
    let what = |r: &Map<String, Value>| (r["percent"].clone(), r["account"]["id"].clone());
    for (account, read) in readings(homes) {
        let row = row_of(common, (&account, &read), now);
        let id = row["account"]["id"].as_str().unwrap_or_default();
        if row["percent"] != UNKNOWN && last(&file, id).is_none_or(|l| what(&l) != what(&row)) {
            append(&file, row);
        }
    }
}

// Each account that the usage hook has a file for, with its reading. Of files that hold one week, known by when it resets, the one read
// last alone, so that two figures of one week never take turns; of one moment, the login's.
fn readings(homes: &Homes) -> Vec<(Map<String, Value>, Map<String, Value>)> {
    let login = account(homes).unwrap_or_default();
    let mut all = Vec::new();
    let files = homes.cap.iter().filter_map(|d| std::fs::read_dir(d).ok());
    for file in files.flatten().flatten() {
        let name = file.file_name().to_string_lossy().into_owned();
        let id = name.strip_prefix("account-");
        let Some(id) = id.and_then(|n| n.strip_suffix(".json")) else {
            continue;
        };
        let read = object(&file.path());
        let own = login.get("uuid").is_some_and(|u| u == id);
        let mut whose = if own {
            login.clone()
        } else {
            let named = read.get("account").and_then(Value::as_object);
            named.cloned().unwrap_or_default()
        };
        whose.insert("uuid".to_owned(), id.into());
        all.push((at(&read, "at"), own, whose, read));
    }
    all.sort_by_key(|(when, own, ..)| std::cmp::Reverse((*when, *own)));
    let mut weeks = std::collections::BTreeSet::new();
    all.retain(|(.., read)| at(read, "seven_day_resets_at").is_none_or(|t| weeks.insert(t)));
    all.into_iter().map(|(.., who, read)| (who, read)).collect()
}

// A task's line's usage at `now` (a hand-in's, or an `after` one's): the login's. Where the hook's file holds another account's week, it
// is the login's own reading the log last said, or unknown, so that no line gives one account's percentage under another's name.
fn own(common: &Path, homes: &Homes, now: u64) -> Map<String, Value> {
    let file = &common.join(FILE);
    let row = state(common, homes, now);
    let login = account(homes).unwrap_or_default();
    let id = short(
        login
            .get("uuid")
            .and_then(Value::as_str)
            .unwrap_or_default(),
    );
    if row["account"]["id"].as_str().is_none_or(|of| of == id) {
        return row;
    }
    let mut mine = last(file, &id)
        .filter(|l| {
            l.get("resets")
                .and_then(Value::as_str)
                .and_then(iso::parse)
                .is_some_and(|t| secs(now) <= t)
        })
        .map_or_else(unknown_state, |l| {
            let keys = ["percent", "resets", "read"];
            keys.iter()
                .map(|k| ((*k).to_owned(), l[*k].clone()))
                .collect()
        });
    mine.insert("utc".to_owned(), iso::utc(now).into());
    mine.insert("account".to_owned(), named(&login, &id));
    mine
}

// The usage as it stands at `now`: the fields every line holds, of the login's reading, named for the account whose week it is
// ([`weeks`]).
fn state(common: &Path, homes: &Homes, now: u64) -> Map<String, Value> {
    let account = account(homes).unwrap_or_default();
    let id = account.get("uuid").and_then(Value::as_str);
    let read = id
        .zip(homes.cap.as_deref())
        .map(|(id, dir)| object(&dir.join(format!("account-{id}.json"))))
        .unwrap_or_default();
    row_of(common, (&account, &read), now)
}

// The fields every line holds at `now`, of the reading `read` in the file of `account`; a figure of a week since reset is unknown.
fn row_of(
    common: &Path,
    (account, read): (&Map<String, Value>, &Map<String, Value>),
    now: u64,
) -> Map<String, Value> {
    let id = account.get("uuid").and_then(Value::as_str);
    let past = at(read, "seven_day_resets_at").is_some_and(|t| now > t);
    let read = if past { Map::new() } else { read.clone() };
    let when = |key: &str| at(&read, key).map_or(UNKNOWN.into(), |t| Value::from(iso::utc(t)));
    let percent = read.get("seven_day").filter(|p| p.is_number());
    let mut row = Map::new();
    row.insert("utc".to_owned(), iso::utc(now).into());
    row.insert(
        "percent".to_owned(),
        percent.cloned().unwrap_or_else(|| UNKNOWN.into()),
    );
    row.insert("resets".to_owned(), when("seven_day_resets_at"));
    row.insert("read".to_owned(), when("at"));
    let login = id.map_or(UNKNOWN.into(), |id| named(account, &short(id)));
    let whose = at(&read, "seven_day_resets_at").filter(|_| percent.is_some() && id.is_some());
    let named = whose.map_or_else(|| login.clone(), |t| weeks::owner(common, t, &login, now));
    row.insert("account".to_owned(), named);
    row
}

// An account's id as a line writes it: its first 8 characters.
fn short(id: &str) -> String {
    id.chars().take(8).collect()
}

// An account as a line names it, `id` already [`short`].
fn named(account: &Map<String, Value>, id: &str) -> Value {
    json!({"name": name(account), "id": id})
}

// An account's name; unknown where it has none, or where the hook, finding none, wrote the opening of its email there.
// PROCESS: TASK_USAGE_LOGGED.account_never_email
fn name(account: &Map<String, Value>) -> &str {
    let text = |k: &str| account.get(k).and_then(Value::as_str).unwrap_or_default();
    let (name, email) = (text("name"), text("email"));
    let of_email = name.contains('@') || email.split('@').next() == Some(name);
    if name.is_empty() || of_email {
        UNKNOWN
    } else {
        name
    }
}

// A moment a reading holds in epoch seconds, whole.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "epoch seconds, whose part of a second is dropped; a negative one reads 0"
)]
fn at(reading: &Map<String, Value>, key: &str) -> Option<u64> {
    Some(reading.get(key)?.as_f64()? as u64)
}

// The login token's account, as the hook's `tokens.json` names it by the token's hash.
fn account(homes: &Homes) -> Option<Map<String, Value>> {
    let login = object(homes.credentials.as_deref()?);
    let login = login.get("claudeAiOauth")?;
    let known = object(&homes.cap.as_deref()?.join("tokens.json"));
    ["accessToken", "refreshToken"]
        .iter()
        .filter_map(|k| login[*k].as_str())
        .find_map(|t| known.get(&sha256::hex(t.as_bytes()))?.as_object().cloned())
}

// The last line of the log of account `id` (as a line writes it) that knew the percentage, and knew it then: a `filled` one says
// that of the line it replaces.
fn last(file: &Path, id: &str) -> Option<Map<String, Value>> {
    let mut f = std::fs::File::open(file).ok()?;
    let len = f.metadata().ok()?.len();
    let mut back = TAIL;
    loop {
        let from = len.saturating_sub(back);
        f.seek(SeekFrom::Start(from)).ok()?;
        let mut tail = Vec::new();
        f.read_to_end(&mut tail).ok()?;
        let found = String::from_utf8_lossy(&tail)
            .lines()
            .rev()
            .filter(|l| l.contains(id))
            .filter_map(|l| serde_json::from_str::<Map<String, Value>>(l).ok())
            .filter(|r| !r.contains_key("filled"))
            .filter(|r| r.get("account").and_then(|a| a["id"].as_str()) == Some(id))
            .find(|r| r.get("percent").is_some_and(Value::is_number));
        if found.is_some() || from == 0 {
            return found;
        }
        back *= 4;
    }
}

// `row` at the log's end in one write, its folder made.
// PROCESS: TASK_USAGE_LOGGED.unread_is_unknown
fn append(file: &Path, row: Map<String, Value>) {
    let _ = file.parent().map(std::fs::create_dir_all);
    let open = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(file);
    if let Ok(mut f) = open {
        let _ = f.write_all(format!("{}\n", Value::Object(row)).as_bytes());
    }
}

#[cfg(test)]
mod tests;
