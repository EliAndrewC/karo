// PROCESS: `BUILDER_ACCOUNT_BY_KNOB.refused_key_resumed`
// A BUILDER WHOSE KEY RAN OUT OF CREDIT, RESUMED ON THE NEXT ACCOUNT. A `claude -p` whose request is refused for want of credit ends, its
// work half done; one that a background run of its own holds open is ended by the runner (`finished::refused`). [`found`] reads that from
// the last turn of its transcript and marks the key ([`super::marks`]); [`Found::go`] starts the same command again in the same tree on the
// account [`super::choose`] now gives, with `--resume` and the session's id, so the builder keeps all it had read. Its callers, one for
// each record a builder's start is kept in, write the new process over the old: `run/switched.rs` and `builder/switched.rs`.
//
// What counts as want of credit ([`money`]) is the error's own word `billing_error` or one of its messages, never the status alone: an
// ordinary bad request is a 400 too, and a plain rate limit a 429. Seen on 2026-12-28: status 400, error `billing_error`, `Credit
// balance is too low`.

use std::path::{Path, PathBuf};

use serde_json::Value;

use super::{at_dispatch, marks, spend, Chosen, ONE};
use crate::dispatch::run::restart::At;
use crate::dispatch::{alone, finished, proc, prompt_of, reap, Sent};

// The messages of a key with no money left, in small letters: its credit gone, or a spending limit reached.
const MONEY: [&str; 5] = [
    "credit balance is too low",
    "credit balance too low",
    "reached your specified api usage limits",
    "reached your specified workspace api usage limits",
    "enforced_spend_limit_reached",
];

// Whether an API error of the kind `error` whose message is `text` says that the key has no money left.
#[must_use]
pub fn money(error: &str, text: &str) -> bool {
    let text = text.to_lowercase();
    error == "billing_error" || MONEY.iter().any(|m| text.contains(m))
}

// A builder found refused: what it takes to start it again.
pub struct Found {
    // The key it ran on.
    pub account: String,
    tree: PathBuf,
    marker: String,
    // Its command as first started, none where no record of it stands.
    cmd: Option<Vec<String>>,
    // Its session's id and when it was refused, as the transcript has it; none where no transcript is found, and its first prompt is
    // given again.
    session: Option<(String, String)>,
    prompt: PathBuf,
}

// The builder whose output is `out`, where it ran on a key that was refused for want of credit, its key marked; none for any other, and
// where the mark cannot be written, since the next start would take the same key.
#[must_use]
pub fn found(at: At<'_>, out: &str) -> Option<Found> {
    let record = karo_lane_facts::launched::path(at.common);
    let token = Value::from(out).to_string();
    let rows = karo_lane::lane_log::lines_with(&record, &[&token]);
    let row = rows.iter().rfind(|l| l["agent_log"] == out)?;
    let account = row["account"].as_str()?.to_owned();
    let (tree, utc) = (row["tree"].as_str()?, row["utc"].as_str()?);
    let session = spend::projects(at.env).and_then(|p| spend::session_of(&p, row));
    let (when, session) = if let Some(file) = session {
        let stamp = last_refused(&file, utc)?;
        // the refusal that ended the builder before it, which this one has written nothing after
        if row["after_refusal"] == stamp.as_str() {
            return None;
        }
        let id = file.file_stem()?.to_string_lossy().into_owned();
        (format!("{}Z", stamp.get(..19)?), Some((id, stamp)))
    } else {
        (printed(out)?, None)
    };
    marks::mark(at.common, &account, &when).ok()?;
    let log = Path::new(out);
    let cmd = std::fs::read_to_string(alone::cmd_of(log)).ok();
    Some(Found {
        account,
        tree: PathBuf::from(tree),
        marker: row["marker"].as_str().unwrap_or_default().to_owned(),
        cmd: cmd.and_then(|t| serde_json::from_str(&t).ok()),
        session,
        prompt: prompt_of(log),
    })
}

// When the last turn of the transcript `file`, written since `launched`, was refused for want of credit, as its line has the time; none
// where it was not.
fn last_refused(file: &Path, launched: &str) -> Option<String> {
    let text = finished::tail(file)?;
    let last = text
        .lines()
        .rev()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .find(|l| (l["type"] == "assistant" || l["type"] == "user") && l["isSidechain"] != true)?;
    let said = last["message"]["content"][0]["text"].as_str();
    let error = last["error"].as_str().unwrap_or_default();
    let refused = last["isApiErrorMessage"] == true && money(error, said.unwrap_or_default());
    let stamp = last["timestamp"].as_str()?;
    (refused && stamp.get(..19)? >= launched.get(..19)?).then(|| stamp.to_owned())
}

// When the output `out` was written, where it opens with such an error: a builder's own words never do, though they may quote one.
fn printed(out: &str) -> Option<String> {
    let text = std::fs::read_to_string(out).ok()?;
    let first = text.trim().lines().next()?.to_lowercase();
    let opens = ["credit balance", "api error", "you have reached"];
    let refused = opens.iter().any(|o| first.starts_with(o)) && money("", &first);
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a file's time, in whole seconds since 1970"
    )]
    let at = reap::written(out)? as u64;
    refused.then(|| karo_os::iso::utc(at))
}

// What a resumed builder is told.
fn told(was: &str, on: &str) -> String {
    format!("THE ACCOUNT CHANGED, NOTHING ELSE: {was}'s API key has no credit left, so the lane's runner resumed this session on {on}. Your tree, your task and all you read stand. Carry on from where you stopped. A call that was cut off may have done part of its work: look before you repeat it. An agent of yours that had not replied ended with the key: start it again.\n")
}

impl Found {
    // When it was refused, in epoch seconds, as its transcript has it; none where no transcript is found.
    pub(crate) fn since(&self) -> Option<f64> {
        let (_, stamp) = self.session.as_ref()?;
        karo_os::iso::parse(&format!("{}Z", stamp.get(..19)?))
    }

    // The builder started again on the next account, `one` the account it was given by name, where it was: its process and account.
    //
    // # Errors
    //
    // Why none started: no record of its command, a setting that does not read, or the start's own refusal.
    pub fn go(&self, at: At<'_>, one: Option<&str>) -> Result<(Sent, Chosen), String> {
        let cmd = self.cmd.as_ref().ok_or("its command is not on record")?;
        let env = |k: &str| {
            let named = one.filter(|_| k == ONE);
            named.map_or_else(|| (at.env)(k), |o| Some(o.to_owned()))
        };
        let on = at_dispatch(at.common, &env)?;
        let mut prompt = match &self.session {
            Some(_) => told(&self.account, &on.said()),
            None => std::fs::read_to_string(&self.prompt).map_err(crate::failed::said)?,
        };
        prompt.push_str(&finished::refused::kept(&proc(), &self.tree, &self.marker));
        let session = self.session.as_ref();
        let session = session.map(|(id, at)| (id.as_str(), at.as_str()));
        let to = (self.tree.as_path(), self.marker.as_str());
        let sent = alone::resume(at.common, to, (cmd, session), (&prompt, &on));
        Ok((sent.map_err(crate::failed::shown)?, on))
    }
}

#[cfg(test)]
pub(crate) mod described;
#[cfg(test)]
mod tests;
