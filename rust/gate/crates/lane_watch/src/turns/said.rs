// What the GM wrote to the session on some days, each message beside the session's own that it answers: how `make passed-over` asks
// whether a hold that cites them rests on words of theirs (S2683).

use std::path::Path;

use karo_gate_core::Reply;
use karo_os::transcript::norm;

use super::asked::Talk;
use super::screen::{read, Reads};

// A message of the GM's.
#[derive(Debug, Clone, PartialEq)]
pub struct Theirs {
    // epoch seconds
    pub at: f64,
    pub said: String,
    // the session's last message before it, in the same transcript and the same days; empty where there is none
    pub answers: String,
}

#[derive(Default)]
struct Days(Talk);

impl Reads for Days {
    // PROCESS: NONE
    const BACK_S: f64 = 0.0;

    fn line(&mut self, line: &str, inside: bool) {
        self.0.line(line, inside);
    }
}

// The GM's messages from `since` to `until`, in the order of each transcript; the refusal of `make passed-over` where one cannot be read.
pub fn theirs(common: &Path, asked: (&str, &str)) -> Result<Vec<Theirs>, Reply> {
    let (_, read) = read::<Days>(common, "passed-over", asked, asked.1)?;
    let mut out = Vec::new();
    for Days(mut talk) in read {
        // a copy that the project's new name began is read after the whole of the first
        talk.0.sort_by(|a, b| a.at.cmp(&b.at));
        let mut own = String::new();
        for l in talk.0 {
            let said = norm(&l.said);
            if l.gm {
                out.push(Theirs {
                    at: super::asked::seconds(&l.at),
                    said,
                    answers: own.clone(),
                });
            } else {
                own = said;
            }
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests;
