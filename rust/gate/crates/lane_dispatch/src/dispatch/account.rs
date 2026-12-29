// PROCESS: `BUILDER_ACCOUNT_BY_KNOB.account_by_knob`
// The account a builder runs on. The clone's knob `builder-account` (`karo_lane::tiers::builder_account`: `inherit`, `julie`,
// `eli`) is read at each builder dispatch, the run list's (`super::run`) and a fix-up's or repair's (`super::builder::send_as`),
// before its brief takes a tree. At `inherit` the runner's environment passes through, the login with it. At a key account the
// builder is given `ANTHROPIC_API_KEY` and `ANTHROPIC_CUSTOM_HEADERS: anthropic-workspace-id: <id>` from the secrets file
// [`FILE`], and the login's token (`CLAUDE_CODE_OAUTH_TOKEN`) is taken out of its environment. The header is needed because the
// keys are not scoped to a workspace, and a request without it is refused with a 400.
//
// The budget guard: each key's month-to-date spend ([`spend`], its builders' transcripts at API prices) is held against its
// budget less the margin. A key past that is passed over for the next key account of the knob. With every key past it no builder
// starts, and none falls back to the login. Where the account named lacks its key, workspace or budget, the start is refused,
// naming the line to add.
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
// The dollars kept back where the file names no `KARO_MARGIN`, for builders still running when a start is decided.
// PROCESS: `BUILDER_ACCOUNT_BY_KNOB.spent_key_passed_over`
pub const MARGIN: f64 = 30.0;
// PROCESS: `BUILDER_ACCOUNT_BY_KNOB.named_start_own_account`
// The account of one start, in place of the knob's: set by `make builders-start ACCOUNT=` and by the resume of a builder it
// started, inside this program alone.
pub const ONE: &str = "KARO_START_ACCOUNT";
// The dispatch line's field that keeps it for a resume.
pub const FIELD: &str = "account";

// The account a builder is started on: its name and, for a key account, the environment it is given. `Debug` is written by hand
// below, because a derived one would print the key.
#[derive(Clone, PartialEq)]
pub struct Chosen {
    pub name: String,
    env: Vec<(String, String)>,
}

impl Chosen {
    // The logged-in account: the environment passed through.
    #[must_use]
    pub fn inherit() -> Self {
        Self {
            name: karo_lane::tiers::INHERIT.to_owned(),
            env: Vec::new(),
        }
    }

    // Whether it runs on an API key.
    #[must_use]
    pub fn keyed(&self) -> bool {
        !self.env.is_empty()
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

// PROCESS: `BUILDER_ACCOUNT_BY_KNOB.refused_not_login`
// Chooses the account in the clone of `common` (see the module's comment), the secrets file read under the `HOME` of `env`; `spent`
// gives each key account's dollars so far in `month`, `YYYY-MM` ([`spend::spent`]).
//
// # Errors
//
// The words of a refused start, with its fix: a setting that does not read or holds a word it does not take, no `HOME`, no secrets file, the account named missing a variable (each named), or no key with
// budget left (why each was passed over).
pub fn choose(
    common: &Path,
    env: &dyn Fn(&str) -> Option<String>,
    month: &str,
    spent: &dyn Fn(&str) -> f64,
) -> Result<Chosen, String> {
    let one = env(ONE).filter(|a| !a.is_empty());
    let named = one.map_or_else(|| karo_lane::tiers::builder_account(common), Ok)?;
    if named == karo_lane::tiers::INHERIT {
        return Ok(Chosen::inherit());
    }
    let inherit = "or make tiers SET=builder-account=inherit REASON=\"<why>\" to run builders on the logged-in account";
    let file = path(env).ok_or_else(|| {
        format!("builder-account is {named} but its secrets file ~/{FILE} is not looked for, the runner's environment naming no HOME - no builder started; start the runner with HOME set, {inherit}")
    })?;
    let text = std::fs::read_to_string(&file).map_err(|e| {
        format!("builder-account is {named} but its secrets file {} does not read ({e}) - no builder started; write it (mode 600) with KARO_KEY_{}=, KARO_WORKSPACE_{}= and KARO_BUDGET_{}=, {inherit}", file.display(), named.to_uppercase(), named.to_uppercase(), named.to_uppercase())
    })?;
    let vars = parse(&text);
    let margin = vars
        .iter()
        .rev()
        .find(|(k, _)| k == "KARO_MARGIN")
        .and_then(|(_, v)| v.parse::<f64>().ok())
        .unwrap_or(MARGIN);
    let mut passed = Vec::new();
    for account in order(common, &named) {
        let key = match key_of(&vars, &account, month) {
            Ok(key) => key,
            Err(missing) if account == named => {
                return Err(format!("builder-account is {named} but {} has no {} - no builder started; add {} to it, {inherit}", file.display(), told(&missing, Lacks::said, ", "), told(&missing, Lacks::line, " ")));
            }
            Err(missing) => {
                passed.push(format!(
                    "{account}'s key has no {}",
                    told(&missing, Lacks::said, ", ")
                ));
                continue;
            }
        };
        let usd = spent(&account) + key.before;
        if usd < key.budget - margin {
            return Ok(keyed(account, key));
        }
        passed.push(format!(
            "{account}'s key has spent ${usd:.2} of ${:.2} this month (margin ${margin:.2})",
            key.budget
        ));
    }
    Err(format!("builder-account is {named} but no API key has budget left - {} - no builder started; raise KARO_BUDGET_<ACCOUNT> in {}, {inherit}", passed.join("; "), file.display()))
}

// The chosen key account `account` given `key`.
fn keyed(account: String, key: Key) -> Chosen {
    Chosen {
        name: account,
        env: vec![
            (KEY_VAR.to_owned(), key.secret),
            (
                HEADERS_VAR.to_owned(),
                format!("anthropic-workspace-id: {}", key.workspace),
            ),
        ],
    }
}

// [`choose`] at a dispatch in the clone of `common`, `env` the runner's environment (its `HOME` naming the secrets
// file, it or `CLAUDE_CONFIG_DIR` the transcripts [`spend::spent`] reads), this month's spend.
//
// # Errors
//
// [`choose`]'s, and after its words each model that a key's dollars priced as another.
pub fn at_dispatch(common: &Path, env: &dyn Fn(&str) -> Option<String>) -> Result<Chosen, String> {
    let projects = spend::projects(env);
    let month = karo_gate_core::record::repo::utc_now()[..7].to_owned();
    let unlisted = RefCell::new(Unlisted::new());
    let chosen = choose(common, env, &month, &|a| {
        let spent = spend::spent(common, projects.as_deref(), a, &month);
        unlisted.borrow_mut().extend(spent.unlisted);
        spent.usd
    });
    chosen.map_err(|why| why + &aside(&unlisted.into_inner()))
}

#[cfg(test)]
mod tests;
