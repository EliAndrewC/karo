// PROCESS: `BUILDER_ACCOUNT_BY_KNOB.account_by_knob`
// The account a builder runs on. The clone's knob `builder-account` (`karo_lane::tiers::builder_account`: `inherit`, `julie`,
// `eli`) is read at each builder dispatch, the run list's (`super::run`) and a fix-up's or repair's (`super::builder::send_as`),
// before its brief takes a tree. At `inherit` the runner's environment passes through, the login with it. At a key account the
// builder is given `ANTHROPIC_API_KEY` and `ANTHROPIC_CUSTOM_HEADERS: anthropic-workspace-id: <id>` from the secrets file
// [`FILE`], and the login's token (`CLAUDE_CODE_OAUTH_TOKEN`) is taken out of its environment. The header is needed because the
// keys are not scoped to a workspace, and a request without it is refused with a 400.
//
// THE ORDER: the key named, then the knob's other key, then the login (the GM, 2027-01-01: the keys' monthly credits are used up first).
// A key is passed over where the API has refused it for want of credit this month ([`marks`]), or its month-to-date spend ([`spend`],
// its builders' transcripts at API prices) has reached its budget, which bounds a key whose account would reload by itself. No start is
// refused for a spent key. A line the secrets file lacks is said once ([`at_dispatch`]) and that key passed over. A builder whose key
// runs out under it is resumed on the next account ([`refused`]).
//
// A key is never printed: [`Chosen`]'s `Debug` shows only the names of its variables, and a refusal quotes nothing of the file's
// values but the dollars.
//
// DECISION: the secrets file lies under the runner's `HOME`, outside every repository, so it can never be committed, and it is the
// keys' one place: they are never copied, and no second place is looked in.

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::process::Command;

use karo_gate_measure_usage::measure::usage_log::list_prices::{aside, Unlisted};

pub mod marks;
pub mod month;
pub mod refused;
pub mod research;
pub mod spend;

// PROCESS: `BUILDER_ACCOUNT_BY_KNOB.keys_in_one_file`
// The secrets file under the runner's `HOME`: `KEY=value` lines, `#` comments.
pub const FILE: &str = ".config/l7r/builder-keys.env";
// The variable a builder's API key is passed in.
pub const KEY_VAR: &str = "ANTHROPIC_API_KEY";
// The variable a builder's workspace header is passed in.
pub const HEADERS_VAR: &str = "ANTHROPIC_CUSTOM_HEADERS";
// PROCESS: `BUILDER_ACCOUNT_BY_KNOB.key_replaces_login`
// The login's token, taken out of a key account's builder.
pub const OAUTH_VAR: &str = "CLAUDE_CODE_OAUTH_TOKEN";
// The dollars kept back where the file names no `KARO_MARGIN`: none, since a builder whose key runs out goes on upon the next account.
// PROCESS: `BUILDER_ACCOUNT_BY_KNOB.spent_key_passed_over`
pub const MARGIN: f64 = 0.0;
// PROCESS: `BUILDER_ACCOUNT_BY_KNOB.named_start_own_account`
// The account of one start, in place of the knob's: set by `make builders-start ACCOUNT=` and by the resume of a builder it
// started, inside this program alone.
pub const ONE: &str = "KARO_START_ACCOUNT";
// The dispatch line's field that keeps it for a resume.
pub const FIELD: &str = "account";
// The dispatch line's fields that name the account a builder runs on, and why each account before it was passed over.
pub const ON: &str = "on";
pub const PASSED: &str = "passed";
// The move that says what the secrets file lacks, once for the same words.
pub const LACKS: &str = "key-lacks";

// The account a builder is started on: its name and, for a key account, the environment it is given. `Debug` is written by hand
// below, because a derived one would print the key.
#[derive(Clone, PartialEq)]
pub struct Chosen {
    pub name: String,
    env: Vec<(String, String)>,
    // Why each key tried before it was passed over.
    pub passed: Vec<String>,
    // What the secrets file lacks, and the line to add.
    lacks: Vec<String>,
}

impl Chosen {
    // The logged-in account: the environment passed through.
    #[must_use]
    pub fn inherit() -> Self {
        Self {
            name: karo_lane::tiers::INHERIT.to_owned(),
            env: Vec::new(),
            passed: Vec::new(),
            lacks: Vec::new(),
        }
    }

    // Whether it runs on an API key.
    #[must_use]
    pub fn keyed(&self) -> bool {
        !self.env.is_empty()
    }

    // The account in words.
    #[must_use]
    pub fn said(&self) -> String {
        if self.keyed() {
            format!("{}'s API key", self.name)
        } else {
            "the logged-in account".to_owned()
        }
    }

    // Writes on the dispatch line `mv` the account it runs on, and why no account before it. Nothing where the login is the setting's.
    pub fn note(&self, mv: &mut serde_json::Value) {
        if self.keyed() || !self.passed.is_empty() {
            mv[ON] = serde_json::json!(self.said());
        }
        if !self.passed.is_empty() {
            mv[PASSED] = serde_json::json!(self.passed.join("; "));
        }
    }

    // `cmd` given the account's environment: a key account's key and workspace header, the login's token taken out.
    pub fn apply(&self, cmd: &mut Command) {
        if self.keyed() {
            cmd.envs(self.env.iter().map(|(k, v)| (k, v)))
                .env_remove(OAUTH_VAR);
        }
    }

    // The names of the variables it sets, never their values (a test's and a reader's view).
    #[must_use]
    pub fn vars(&self) -> Vec<&str> {
        self.env.iter().map(|(k, _)| k.as_str()).collect()
    }
}

impl std::fmt::Debug for Chosen {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Chosen({}, {:?})", self.name, self.vars())
    }
}

// The secrets file's path under the `HOME` of the runner's environment `env`; none where it names no home.
#[must_use]
pub fn path(env: &dyn Fn(&str) -> Option<String>) -> Option<PathBuf> {
    let home = env("HOME").filter(|h| !h.is_empty())?;
    Some(Path::new(&home).join(FILE))
}

// The `KEY=value` lines of `text`, a value's surrounding quotes dropped; comments and blank lines skipped.
#[must_use]
pub fn parse(text: &str) -> Vec<(String, String)> {
    text.lines()
        .map(str::trim)
        .filter(|l| !l.starts_with('#'))
        .filter_map(|l| l.split_once('='))
        .map(|(k, v)| {
            let v = v.trim();
            let v = v
                .strip_prefix('\'')
                .and_then(|x| x.strip_suffix('\''))
                .or_else(|| v.strip_prefix('"').and_then(|x| x.strip_suffix('"')))
                .unwrap_or(v);
            (k.trim().to_owned(), v.to_owned())
        })
        .collect()
}

// PROCESS: `BUILDER_ACCOUNT_BY_KNOB.spend_from_transcripts`
// The form of a `KARO_SPENT_BEFORE_<ACCOUNT>`: the month its dollars were spent in, then the dollars.
const BEFORE_FORM: &str = "<YYYY-MM>:<dollars>";

// The month and dollars of a value in [`BEFORE_FORM`]; none for any other, a bare amount among them.
fn before_of(value: &str) -> Option<(&str, f64)> {
    let (month, usd) = value.split_once(':')?;
    let (year, of_year) = month.split_once('-')?;
    let digits = |s: &str, n: usize| s.len() == n && s.bytes().all(|b| b.is_ascii_digit());
    let dated = digits(year, 4) && digits(of_year, 2) && ("01"..="12").contains(&of_year);
    let usd = usd.trim().parse::<f64>().ok()?;
    (dated && usd.is_finite() && usd >= 0.0).then_some((month, usd))
}

// One key account as the file gives it.
struct Key {
    secret: String,
    workspace: String,
    budget: f64,
    // What it spent in the month asked of that no launch records.
    before: f64,
}

// The variable of `account`'s field `field` (`KARO_<FIELD>_<ACCOUNT>`).
fn var(field: &str, account: &str) -> String {
    format!("KARO_{field}_{}", account.to_uppercase())
}

// A variable the file lacks: its name, and the form its value takes where that is not plain.
struct Lacks {
    name: String,
    form: &'static str,
}

impl Lacks {
    // It as the file has none of it.
    fn said(&self) -> String {
        if self.form.is_empty() {
            self.name.clone()
        } else {
            format!("{} of the form {}", self.name, self.form)
        }
    }

    // The line to add.
    fn line(&self) -> String {
        format!("{}={}", self.name, self.form)
    }
}

// Each of `lacks` in the words of `say`, joined by `by`.
fn told(lacks: &[Lacks], say: fn(&Lacks) -> String, by: &str) -> String {
    lacks.iter().map(say).collect::<Vec<_>>().join(by)
}

// `account`'s key, workspace, budget and spending before its launches in `month` from `vars`, or the variables it lacks: a
// spending before that names no month is one, since it cannot be told whether it counts.
fn key_of(vars: &[(String, String)], account: &str, month: &str) -> Result<Key, Vec<Lacks>> {
    let get = |f: &str| {
        let name = var(f, account);
        let v = vars
            .iter()
            .rev()
            .find(|(k, _)| *k == name)
            .map(|(_, v)| v.clone());
        (name, v.filter(|v| !v.is_empty()))
    };
    let (kn, key) = get("KEY");
    let (wn, workspace) = get("WORKSPACE");
    let (bn, budget) = get("BUDGET");
    let budget = budget.and_then(|b| b.parse::<f64>().ok());
    let (sn, before) = get("SPENT_BEFORE");
    let before = match before.as_deref().map(before_of) {
        None => Some(0.0),
        Some(given) => given.map(|(of, usd)| if of == month { usd } else { 0.0 }),
    };
    match (key, workspace, budget, before) {
        (Some(key), Some(workspace), Some(budget), Some(before)) => Ok(Key {
            secret: key,
            workspace,
            budget,
            before,
        }),
        (k, w, b, s) => Err([
            (kn, "", k.is_none()),
            (wn, "", w.is_none()),
            (bn, "", b.is_none()),
            (sn, BEFORE_FORM, s.is_none()),
        ]
        .into_iter()
        .filter_map(|(name, form, missing)| missing.then_some(Lacks { name, form }))
        .collect()),
    }
}

// The words a knob takes; none where it takes no words.
fn words_of(takes: karo_lane_facts::knobs::Takes) -> Vec<String> {
    match takes {
        karo_lane_facts::knobs::Takes::Words(w) => w,
        _ => Vec::new(),
    }
}

// PROCESS: `BUILDER_ACCOUNT_BY_KNOB.spent_key_passed_over`
// The accounts tried for `named` in the clone of `common`, in order: it, then the knob's other key accounts in their order.
#[must_use]
pub fn order(common: &Path, named: &str) -> Vec<String> {
    let clone = karo_lane_facts::knobs::clone_of(common);
    let words = karo_lane_facts::knobs::knob(&clone, karo_lane::tiers::BUILDER_ACCOUNT)
        .map(|k| words_of(k.takes))
        .unwrap_or_default();
    std::iter::once(named.to_owned())
        .chain(
            words
                .into_iter()
                .filter(|w| w != named && w != karo_lane::tiers::INHERIT),
        )
        .collect()
}

// One key account as it stands at a moment.
struct Standing {
    account: String,
    // Its dollars this month and its budget; none where the file lacks a line of it.
    dollars: Option<(f64, f64)>,
    // Why it is passed over; none where it is good.
    passed: Option<String>,
    lacks: Option<String>,
    key: Option<Key>,
}

// Each key account of `names` at `now`, by the secrets file's `text` read from `file` and the transcripts under `projects` ([`choose`]'s
// `spent`).
fn standings(
    common: &Path,
    (file, text): (&Path, &str),
    projects: Option<&Path>,
    names: Vec<String>,
    now: &str,
    spent: &dyn Fn(&str) -> f64,
) -> Vec<Standing> {
    let vars = parse(text);
    let margin = vars.iter().rev().find(|(k, _)| k == "KARO_MARGIN");
    let margin = margin.and_then(|(_, v)| v.parse::<f64>().ok());
    let margin = margin.unwrap_or(MARGIN);
    let each = |account: String| match key_of(&vars, &account, &month::of(now)) {
        Err(missing) => {
            let why = format!(
                "{account}'s key has no {}",
                told(&missing, Lacks::said, ", ")
            );
            let line = told(&missing, Lacks::line, " ");
            Standing {
                lacks: Some(format!("{why} - add {line} to {}", file.display())),
                passed: Some(why),
                dollars: None,
                key: None,
                account,
            }
        }
        Ok(key) => {
            let usd = spent(&account) + key.before;
            let budget = key.budget;
            // what the file says it spent, no launch records: it was before them all
            let served =
                |at: &str| key.before > 0.0 || spend::served(common, projects, &account, at);
            let passed = marks::standing(common, &account, now, &served).map_or_else(
                || {
                    (usd >= budget - margin).then(|| format!("{account}'s key has spent ${usd:.2} of ${budget:.2} this month (margin ${margin:.2})"))
                },
                |at| Some(format!("{account}'s key was refused for want of credit at {at}")),
            );
            Standing {
                dollars: Some((usd, budget)),
                passed,
                lacks: None,
                key: Some(key),
                account,
            }
        }
    };
    names.into_iter().map(each).collect()
}

// The secrets file under the `HOME` of `env` and its text, or what keeps it from being read and the mend.
fn secrets(env: &dyn Fn(&str) -> Option<String>) -> Result<(PathBuf, String), String> {
    let file = path(env).ok_or_else(|| {
        format!("the secrets file ~/{FILE} is not looked for, the runner's environment naming no HOME - start the runner with HOME set")
    })?;
    match std::fs::read_to_string(&file) {
        Ok(text) => Ok((file, text)),
        Err(e) => Err(format!("the secrets file {} does not read ({e}) - write it (mode 600) with KARO_KEY_<ACCOUNT>=, KARO_WORKSPACE_<ACCOUNT>= and KARO_BUDGET_<ACCOUNT>= for each", file.display())),
    }
}

// The account named at a start in the clone of `common`: the start's own ([`ONE`]), else the knob's.
fn named(common: &Path, env: &dyn Fn(&str) -> Option<String>) -> Result<String, String> {
    let one = env(ONE).filter(|a| !a.is_empty());
    one.map_or_else(|| karo_lane::tiers::builder_account(common), Ok)
}

// PROCESS: `BUILDER_ACCOUNT_BY_KNOB.login_after_the_keys`
// Chooses the account in the clone of `common` at `now` (see the module's comment), the secrets file read under the `HOME` of `env`;
// `spent` gives each key account's dollars so far in the keys' month ([`spend::spent`]).
//
// # Errors
//
// The words of a refused start: a setting that does not read or holds a word it does not take, which names no account to begin from.
// PROCESS: `BUILDER_ACCOUNT_BY_KNOB.refused_not_login`
pub fn choose(
    common: &Path,
    env: &dyn Fn(&str) -> Option<String>,
    now: &str,
    spent: &dyn Fn(&str) -> f64,
) -> Result<Chosen, String> {
    let named = named(common, env)?;
    let mut on = Chosen::inherit();
    if named == karo_lane::tiers::INHERIT {
        return Ok(on);
    }
    let (file, text) = match secrets(env) {
        Ok(read) => read,
        Err(why) => {
            on.passed.push(why.clone());
            on.lacks.push(why);
            return Ok(on);
        }
    };
    let (projects, names) = (spend::projects(env), order(common, &named));
    for s in standings(
        common,
        (&file, &text),
        projects.as_deref(),
        names,
        now,
        spent,
    ) {
        on.lacks.extend(s.lacks);
        match (s.passed, s.key) {
            (None, Some(key)) => {
                on.env = env_of(key);
                on.name = s.account;
                break;
            }
            (why, _) => on.passed.extend(why),
        }
    }
    Ok(on)
}

// The environment a builder on `key` is given.
fn env_of(key: Key) -> Vec<(String, String)> {
    let header = format!("anthropic-workspace-id: {}", key.workspace);
    vec![
        (KEY_VAR.to_owned(), key.secret),
        (HEADERS_VAR.to_owned(), header),
    ]
}

// The dollars of each account in the keys' month that `now` is in, by `env`'s transcripts; `unlisted` gathers the models priced as another.
fn dollars<'a>(
    common: &'a Path,
    env: &dyn Fn(&str) -> Option<String>,
    now: &str,
    unlisted: &'a RefCell<Unlisted>,
) -> impl Fn(&str) -> f64 + 'a {
    let projects = spend::projects(env);
    let month = month::of(now);
    move |a| {
        let spent = spend::spent(common, projects.as_deref(), a, &month);
        unlisted.borrow_mut().extend(spent.unlisted);
        spent.usd
    }
}

// The account a builder would start on now in the clone of `common`, `env` the runner's environment (its `HOME` naming the secrets file,
// it or `CLAUDE_CONFIG_DIR` the transcripts [`spend::spent`] reads). The last reason a key was passed over names each model that a key's
// dollars priced as another.
//
// # Errors
//
// [`choose`]'s.
pub fn now_on(common: &Path, env: &dyn Fn(&str) -> Option<String>) -> Result<Chosen, String> {
    let now = karo_gate_core::record::repo::utc_now();
    let unlisted = RefCell::new(Unlisted::new());
    let mut on = choose(common, env, &now, &dollars(common, env, &now, &unlisted))?;
    if let Some(last) = on.passed.last_mut() {
        last.push_str(&aside(&unlisted.into_inner()));
    }
    Ok(on)
}

// [`now_on`] at a dispatch: what the secrets file lacks is said, once for the same words in the keys' month, in a line that wakes the
// session, since the file is mended by hand and the builders go on meanwhile on another account.
//
// # Errors
//
// [`choose`]'s.
pub fn at_dispatch(common: &Path, env: &dyn Fn(&str) -> Option<String>) -> Result<Chosen, String> {
    let on = now_on(common, env)?;
    if !on.lacks.is_empty() {
        let now = karo_gate_core::record::repo::utc_now();
        let said = on.lacks.join("; ");
        let mv = serde_json::json!({"move": LACKS, "said": said, "month": month::of(&now)});
        let told = crate::log::read(common)
            .iter()
            .any(|l| l["move"] == LACKS && l["said"] == mv["said"] && l["month"] == mv["month"]);
        if !told {
            let line = format!(
                "lane: a key account is passed over, builders starting on {} - {said}",
                on.said()
            );
            let owed = serde_json::json!({"why": LACKS, "line": line});
            let _ = crate::log::written(common, &now, "owed", &owed);
            let _ = crate::log::written(common, &now, crate::moves::MOVE, &mv);
        }
    }
    Ok(on)
}

// What `make tiers` adds: the account builders start on now and why no other, then each key's dollars so far of its budget.
#[must_use]
pub fn shown(common: &Path, env: &dyn Fn(&str) -> Option<String>) -> String {
    let now = karo_gate_core::record::repo::utc_now();
    let mut out = match now_on(common, env) {
        Err(why) => format!("builders start on no account now: {why}\n"),
        Ok(on) => {
            let why = on.passed.join("; ");
            let why = if why.is_empty() {
                why
            } else {
                format!(" ({why})")
            };
            format!("builders start now on {}{why}\n", on.said())
        }
    };
    let Ok((file, text)) = secrets(env) else {
        return out;
    };
    let unlisted = RefCell::new(Unlisted::new());
    let spent = dollars(common, env, &now, &unlisted);
    let names = order(common, karo_lane::tiers::INHERIT).split_off(1);
    let projects = spend::projects(env);
    for s in standings(
        common,
        (&file, &text),
        projects.as_deref(),
        names,
        &now,
        &spent,
    ) {
        if let Some((usd, budget)) = s.dollars {
            let from = month::turn(&month::of(&now));
            out.push_str(&format!(
                "  {}'s key: ${usd:.2} of ${budget:.2} since {from}\n",
                s.account
            ));
        } else if let Some(why) = s.passed {
            out.push_str(&format!("  {why}\n"));
        }
    }
    out
}

#[cfg(test)]
mod tests;
