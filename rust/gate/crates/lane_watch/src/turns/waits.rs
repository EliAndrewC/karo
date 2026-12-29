// PROCESS: COORDINATOR_ONLY_ORCHESTRATES.long_calls_leave_turn
//
// How long the GM's messages waited: those they sent while the session was at work, from the transcript's queue lines (RN-081). A message
// typed to a session at rest never waits, and is in no such line.
//
// `enqueue` holds a message's words as it is sent. A wait ends in one of three ways: `remove` with the same words, taken up in the midst of a
// turn; `dequeue`, which names nothing, and then the turn it opens, whose record says `queued`; or `popAll`, taken back by the GM, who
// often writes it again: it was queued and not delivered till then, so that is a wait, and the message sent again has one of its own. A few of the GM's, and
// most of another session's and of the checks the session sets itself, are queued with no words: such a one is known by the turn it opens, or the
// words it is removed with. The answer comes after, and is not in it.

use karo_check_rounds::checks::arbiter::iso_seconds;
use serde_json::{json, Value};

// How what is no message of the GM's begins, in the same queue: a command's or a hook's notice, which always has its words, and another
// session's word or an agent's.
const NOTICE: &str = "<task-notification>";
const PEERS: [&str; 2] = ["<cross-session-message", "<agent-message"];

// The messages not taken up yet, each by the time it was sent and its words, "" where the queue has none.
// `read` is the time of the last queue line read: such a line has no id, so a copy of the transcript is told by it to hold nothing new (S2928).
pub(super) struct Queue {
    waiting: Vec<(String, String)>,
    read: String,
}

impl Queue {
    pub(super) fn of(kept: &Value) -> Self {
        Self {
            waiting: serde_json::from_value(kept["waiting"].clone()).unwrap_or_default(),
            read: kept["read"].as_str().unwrap_or_default().to_owned(),
        }
    }

    pub(super) fn kept(&self) -> Value {
        json!({"waiting": self.waiting, "read": self.read})
    }

    // Takes out the newest that has no words. The newest, so that one whose end no line tells makes no later wait too long.
    fn wordless(&mut self) -> Option<(String, String)> {
        let at = self
            .waiting
            .iter()
            .rposition(|(_, words)| words.is_empty())?;
        Some(self.waiting.remove(at))
    }

    // The messages whose wait `r` ends, each by the time it was sent, with its seconds.
    pub(super) fn after(&mut self, r: &Value) -> Vec<(String, f64)> {
        let now = r["timestamp"].as_str().unwrap_or_default();
        if r["type"] == "queue-operation" {
            // two lines may bear one time, so the last is read again
            if now < self.read.as_str() {
                return Vec::new();
            }
            now.clone_into(&mut self.read);
        }
        let mut taken = Vec::new();
        let said = r["content"].as_str().unwrap_or_default();
        let peer = PEERS.iter().any(|p| said.starts_with(p));
        match r["operation"].as_str() {
            Some("enqueue") if !peer && !said.starts_with(NOTICE) => {
                let sent = (now.to_owned(), said.to_owned());
                if !self.waiting.contains(&sent) {
                    self.waiting.push(sent);
                }
            }
            Some("remove") if peer => drop(self.wordless()),
            // the newest of the same words
            Some("remove") => {
                let at = self.waiting.iter().rposition(|(_, words)| words == said);
                taken.extend(at.map(|i| self.waiting.remove(i)));
            }
            // it stood queued till then; sent again, it waits anew
            Some("popAll") => {
                taken.extend(self.waiting.extract_if(.., |(_, words)| !words.is_empty()));
                if said.is_empty() {
                    taken.extend(self.wordless());
                }
            }
            // another session's word, or a check that the session set itself, queued like a message of the GM's
            _ if r["origin"]["kind"] == "peer" || r["scheduledTaskId"].is_string() => {
                let said = super::text(&r["message"]["content"]).unwrap_or_default();
                let before = self.waiting.len();
                self.waiting
                    .retain(|(_, words)| words.is_empty() || !said.contains(&**words));
                if self.waiting.len() == before {
                    self.wordless();
                }
            }
            _ if r["type"] == "user" && r["origin"]["kind"] == "human" => {
                let said = super::text(&r["message"]["content"]).unwrap_or_default();
                if r["promptSource"] == "queued" {
                    // one turn may take several
                    let in_it = |m: &mut (String, String)| !m.1.is_empty() && said.contains(&*m.1);
                    taken.extend(self.waiting.extract_if(.., in_it));
                    if taken.is_empty() {
                        taken.extend(self.wordless());
                    }
                } else {
                    // typed to a session at rest: nothing stood in the queue then. A later message's line may come before this one
                    self.waiting.retain(|(sent, _)| sent.as_str() > now);
                }
            }
            _ => {}
        }
        let waited =
            |(sent, _): (String, String)| Some((iso_seconds(now)? - iso_seconds(&sent)?, sent));
        let seconds = taken.into_iter().filter_map(waited);
        seconds
            .map(|(s, sent)| (sent, (s * 10.0).round() / 10.0))
            .collect()
    }
}

// The waits a day holds, by the time each message was sent: how many, their median and the longest; none where it holds none.
pub(super) fn of_day(waits: &Value) -> Option<(usize, f64, f64)> {
    let waits = waits.as_object().into_iter().flatten();
    let mut all: Vec<f64> = waits.filter_map(|(_, s)| s.as_f64()).collect();
    all.sort_by(f64::total_cmp);
    let longest = *all.last()?;
    let half = all.len() / 2;
    let median = f64::midpoint(all[half], all[(all.len() - 1) / 2]);
    Some((all.len(), median, longest))
}
