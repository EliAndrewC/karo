// THE COMMITS TAKEN OUT AGAIN, by what the reverts after them say. A landing that turned red is reverted and handed in again, most often as
// a repair that puts the whole change back, so a sum over the commits of its task holds each of its lines twice (S3795). Every report
// that adds up a task's or a feature's commits asks here which of them no longer stand.
//
// A revert is the lane's own (`eject: revert <feature> <tasks> (<sha>) ...`, with the line `Reverted with it, to be carried back: <sha>,
// ...`) or git's (`This reverts commit <sha>.`). One that was itself reverted took nothing out: what it names stands again.
//
// PROCESS: GATE_TIME_ATTRIBUTED.size_beside_time

// The words that ask git for the reverts, before the branches and a start.
pub const ASK: [&str; 4] = [
    "log",
    "-E",
    "--grep=^eject: revert |^This reverts commit ",
    "--format=%x1e%H%n%B",
];

// How each of the three lines opens.
const EJECT: &str = "eject: revert ";
const REVERTS: &str = "This reverts commit ";
const WITH_IT: &str = "Reverted with it, to be carried back: ";

// The fewest digits that name a commit: git's own shortest.
// PROCESS: NONE - what git prints
const SHORTEST: usize = 7;

// The reverts, each with its hash and the hashes it names, most of them cut short.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct TakenOut(Vec<(String, Vec<String>)>);

impl TakenOut {
    // What git printed for [`ASK`], read.
    #[must_use]
    pub fn read(text: &str) -> Self {
        let one = |said: &str| {
            let (sha, message) = said.split_once('\n')?;
            Some((sha.to_owned(), message.lines().flat_map(named).collect()))
        };
        Self(text.split('\u{1e}').filter_map(one).collect())
    }

    // Whether the commit `sha`, its hash whole or cut short, was taken out and not put back by a revert of that revert.
    #[must_use]
    pub fn holds(&self, sha: &str) -> bool {
        let one = |n: &String| {
            sha.starts_with(n.as_str()) || (sha.len() >= SHORTEST && n.starts_with(sha))
        };
        let names = |of: &[String]| of.iter().any(one);
        // ends, as a commit names none made after it
        let mut by = self.0.iter().filter(|(_, of)| names(of));
        by.any(|(revert, _)| !self.holds(revert))
    }

    // Those of one task's commits `own` that make up its change, `sha` giving the hash of one: all but the ones taken out. Where none that
    // is left is `built`, as one is that changes more than the task's text, all of them: the work came back in no commit that names the task, or
    // not at all.
    #[must_use]
    pub fn standing<T>(
        &self,
        mut own: Vec<T>,
        sha: impl Fn(&T) -> &str,
        built: impl Fn(&T) -> bool,
    ) -> Vec<T> {
        let stands = |c: &T| !self.holds(sha(c));
        if own.iter().any(|c| stands(c) && built(c)) {
            own.retain(stands);
        }
        own
    }
}

// The commits that a line of a revert's message names.
fn named(line: &str) -> Vec<String> {
    let said = if let Some(rest) = line.strip_prefix(EJECT) {
        rest.split_once('(').map_or("", |(_, sha)| sha)
    } else if let Some(all) = line.strip_prefix(WITH_IT) {
        return all.split(", ").filter_map(hash).collect();
    } else {
        line.strip_prefix(REVERTS).unwrap_or_default()
    };
    hash(said).into_iter().collect()
}

// The hash that `text` opens with.
fn hash(text: &str) -> Option<String> {
    let end = text.find(|c: char| !c.is_ascii_hexdigit());
    let sha = &text[..end.unwrap_or(text.len())];
    (sha.len() >= SHORTEST).then(|| sha.to_owned())
}

#[cfg(test)]
#[path = "taken_out/tests.rs"]
mod tests;
