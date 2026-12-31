// The conditions the coordinator can wait on, as they are written: [`parse`] reads one, and `karo_lane::wait_for` asks whether it holds.

use std::fmt;

// The forms a condition takes, as a refusal names them.
pub static FORMS: karo_project::Kept<&str> = karo_project::Kept::new(|| {
    karo_project::text("on-develop:<feature> T<n>[,T<n>...] (each task finished on develop), landed:<feature> T<n>[,T<n>...] (each task's hand-in on origin/{branches.main}), ref:<ref> <commit> (the ref at or past the commit), batch:<lane batch> (the batch landed); landed:, batch: and a ref of main wait for main, and need MAIN_OK")
});

// The word that lets one wait on main past [`refusal`], with its reason.
// ESCAPE OWES NO RECORD: MAIN_OK - the word's own name, each guard that lets it through records it
pub const MAIN_OK: &str = "MAIN_OK";

// What is typed in place of a wait on main where no task or commit is known.
pub const INSTEAD: &str = "on-develop:<feature> T<n>, or ref:develop <commit>";

// The refusal of `what`, a wait on main: `instead` first, then the way past it.
// PROCESS: COORDINATOR_KEPT_AWAKE.nothing_waits_on_main
#[must_use]
pub fn refusal(what: &str, instead: &str) -> String {
    format!("{what} waits on main, which moves only when validation runs. Wait on develop:\n  {instead}\nOnly main will do? {MAIN_OK}=\"<why this one must wait for main and develop will not do>\"")
}

// A condition the waiter reads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Cond {
    // Each task is finished on `develop`: its line ticked there, or its file closed.
    OnDevelop { feature: String, tasks: Vec<String> },
    // Each task has a hand-in (a `done` line of the pool's log) that `origin/main` holds, or a `landed` line of the lane lists.
    Landed { feature: String, tasks: Vec<String> },
    // `name` is at or past `commit` (the commit is its ancestor, or it).
    Ref { name: String, commit: String },
    // The lane's batch landed (a `landed` line of the lane's log).
    Batch(String),
}

impl fmt::Display for Cond {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::OnDevelop { feature, tasks } => {
                write!(f, "on-develop:{feature} {}", tasks.join(","))
            }
            Self::Landed { feature, tasks } => write!(f, "landed:{feature} {}", tasks.join(",")),
            Self::Ref { name, commit } => write!(f, "ref:{name} {commit}"),
            Self::Batch(id) => write!(f, "batch:{id}"),
        }
    }
}

impl Cond {
    // Whether it holds only once main moves; a lane's batch lands on main.
    #[must_use]
    pub fn on_main(&self) -> bool {
        match self {
            Self::OnDevelop { .. } => false,
            Self::Landed { .. } | Self::Batch(_) => true,
            Self::Ref { name, .. } => {
                let branch = name.split(['~', '^', '@']).next().unwrap_or_default();
                // NAMES MAIN: asks whether a wait is on it
                branch.rsplit('/').next() == Some(karo_project::text("{branches.main}"))
            }
        }
    }

    // The same wait on `develop`; none for a batch, which names no task.
    #[must_use]
    pub fn on_develop(&self) -> Option<Self> {
        match self {
            Self::Landed { feature, tasks } => Some(Self::OnDevelop {
                feature: feature.clone(),
                tasks: tasks.clone(),
            }),
            Self::Ref { commit, .. } => Some(Self::Ref {
                name: karo_project::text("{branches.develop}").to_owned(),
                commit: commit.clone(),
            }),
            Self::OnDevelop { .. } => Some(self.clone()),
            Self::Batch(_) => None,
        }
    }
}

// `text` read as a condition: None where it opens with none of the forms' words (a date, or a trigger in words, which
// `make owe`'s `WHEN=` also takes); `Some(Err)` naming the forms where it opens with one and does not follow it.
#[must_use]
pub fn parse(text: &str) -> Option<Result<Cond, String>> {
    let text = text.trim();
    let (kind, rest) = text.split_once(':')?;
    let words: Vec<&str> = rest
        .split(|c: char| c.is_whitespace() || c == ',' || c == '/')
        .filter(|w| !w.is_empty())
        .collect();
    let bad = || Err(format!("`{text}` is no condition: {FORMS}", FORMS = *FORMS));
    let tasks = |words: &[&str]| -> Option<(String, Vec<String>)> {
        let (feature, ids) = words.split_first()?;
        let ok = karo_text::names::is_key(feature)
            && !ids.is_empty()
            && ids.iter().all(|t| karo_text::py_text::is_task(t));
        ok.then(|| {
            (
                (*feature).to_owned(),
                ids.iter().map(|t| (*t).to_owned()).collect(),
            )
        })
    };
    Some(match kind.trim() {
        "on-develop" => tasks(&words).map_or_else(bad, |(feature, tasks)| {
            Ok(Cond::OnDevelop { feature, tasks })
        }),
        "landed" => {
            tasks(&words).map_or_else(bad, |(feature, tasks)| Ok(Cond::Landed { feature, tasks }))
        }
        // a ref holds slashes (`refs/heads/develop`, `origin/main`), so its words split at whitespace alone
        "ref" => match rest.split_whitespace().collect::<Vec<_>>()[..] {
            [name, commit]
                if commit.bytes().all(|b| b.is_ascii_hexdigit()) && commit.len() >= 7 =>
            {
                Ok(Cond::Ref {
                    name: name.to_owned(),
                    commit: commit.to_owned(),
                })
            }
            _ => bad(),
        },
        "batch" => match words[..] {
            [id] => Ok(Cond::Batch(id.to_owned())),
            _ => bad(),
        },
        _ => return None,
    })
}

#[cfg(test)]
mod tests;
