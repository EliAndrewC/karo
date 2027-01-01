// THE STATUS LINE'S QUEUED COUNT, KEPT. The tasks queued for a builder ([`super::queued`]) are found by ranking every feature's work with
// no run list standing: 260 of the 420 MB a refresh of the line held, and most of its processor time (2026-12-24). A ranking is made
// again whenever a file it reads moved ([`super::kept`]), and the lane's logs move every few seconds, so nearly every refresh ranked. The
// count itself moves by a task or two in minutes. So whoever ranks (the pool-idle Stop, the lane's runner, the status line) writes it to
// [`FILE`], and the line shows it while it is no older than [`COUNT_KEPT_S`]. Only the line reads it: a handout asks the ranking.
//
// UNDER A RUN LIST OR `make designate` nothing is ranked, so the count is made again as soon as a tree is taken or given up, work is handed in or
// a hold is made or lifted ([`moved`]), and at the latest after [`LISTED_KEPT_S`], for what moves none of these files: a task held off, a time that
// comes. Kept 300 s whatever moved, the line said `1 designated queued` for five minutes after S3083 was let go and briefed again 22 s later.

use std::path::Path;

use super::Ranking;
use karo_lane::lane_wake::Reading;
use karo_lane::pool_hold;

// The kept count under the git common directory: `<seconds since the epoch> <count> <the time of the run list or of the
// designated work with what its files read, or ->`, and under it the names of the tasks counted, commas between, which
// [`names`] gives to what keeps a log of the line (S3098).
pub const FILE: &str = "karo-cache/queued-count";

// How old a kept count the status line still shows, in seconds. A GUESS, a knob: the count feeds one number of the line, and
// a refresh each ten seconds would else rank six times a minute.
// PROCESS: GUESS
pub const COUNT_KEPT_S: f64 = 300.0;

// How old a kept count of listed or designated work the line still shows, in seconds.
// PROCESS: GUESS
pub const LISTED_KEPT_S: f64 = 60.0;

// What a kept count is of where no list and no designated work stands.
const NO_LIST: &str = "-";

// What a kept count under `common` is of: the run list's time, or when the designated work was last changed, with how its files read
// ([`moved`]). Another, or none, is counted afresh.
fn list(common: &Path) -> String {
    let time = |r: pool_hold::run::Run| r.designated.map_or(r.utc, |d| d.changed);
    pool_hold::run::read(common).map_or_else(
        || NO_LIST.to_owned(),
        |r| format!("{} {}", time(r), moved(common)),
    )
}

// The size and time of the trees' registry and of the holds' file under `common`, and the mark of the pool's lines a queue is read from:
// every take, release, hand-in, brief, hold and lift moves one. The pool's log by its size would move too at each `priority` and
// `builder-ended` line, which change no count, and each had the whole queue ranked again (S3318).
fn moved(common: &Path) -> String {
    let of = |file: &str| {
        let m = std::fs::metadata(common.join(file)).ok()?;
        let at = m.modified().ok()?.duration_since(std::time::UNIX_EPOCH);
        Some(format!("{}:{}", m.len(), at.ok()?.as_nanos()))
    };
    let [trees, holds] =
        [karo_text::builder_pool::FILE, pool_hold::FILE].map(|f| of(f).unwrap_or_default());
    let pool = karo_lane::lane_log::kept::pool_mark(common);
    format!("{trees} {pool} {holds}")
}

// The count kept under `common`, where it is of the list `of` ([`list`]) and no older than its kind is kept at `now`.
pub(super) fn read(common: &Path, of: &str, now: f64) -> Option<usize> {
    let text = std::fs::read_to_string(common.join(FILE)).ok()?;
    let mut parts = text.lines().next()?.splitn(3, ' ');
    let at: f64 = parts.next()?.parse().ok()?;
    let count = parts.next()?.parse().ok()?;
    let kept = if of == NO_LIST {
        COUNT_KEPT_S
    } else {
        LISTED_KEPT_S
    };
    let young = (0.0..=kept).contains(&(now - at));
    (young && parts.next()? == of).then_some(count)
}

// The count of `tasks` kept under `common` as made at `now` of the list `of`, read before the count was made, in one step; a write that fails keeps nothing. The time is cut to
// its whole second, never rounded up: a count of a second still to come reads as no count.
pub(super) fn write(common: &Path, of: &str, tasks: &[String], now: f64) {
    let file = common.join(FILE);
    let row = format!(
        "{} {} {of}\n{}\n",
        now.floor(),
        tasks.len(),
        tasks.join(",")
    );
    let _ = std::fs::create_dir_all(common.join(karo_base::kept_file::CACHE))
        .and_then(|()| karo_os::file_swap::put(&file, row.as_bytes()));
}

// The ranking `r` just made: its count kept under `common` where no run list or designated work stands, since either
// counts by its own rule.
pub fn ranked(common: &Path, r: &Ranking) {
    if pool_hold::run::read(common).is_none() {
        write(common, NO_LIST, &super::queued::of(r), karo_os::iso::now());
    }
}

// How many tasks wait for a builder over the clone `clone`, for the status line: the count kept, else made ([`super::queued::queued`])
// over the logs' reading `logs` and kept.
#[must_use]
pub fn queued(clone: &Path, logs: &Reading) -> usize {
    let common = logs.common();
    // read first: what moves while the count is made is counted again at the next refresh
    let of = list(common);
    if let Some(n) = read(common, &of, karo_os::iso::now()) {
        return n;
    }
    let tasks = super::queued::queued(clone, logs);
    write(common, &of, &tasks, karo_os::iso::now());
    tasks.len()
}

// The tasks of the count kept under `common`, however old it is: those the line shows.
#[must_use]
pub fn names(common: &Path) -> Vec<String> {
    let text = std::fs::read_to_string(common.join(FILE)).unwrap_or_default();
    let named = text.lines().nth(1).unwrap_or_default();
    let named = named.split(',').filter(|n| !n.is_empty());
    named.map(str::to_owned).collect()
}
