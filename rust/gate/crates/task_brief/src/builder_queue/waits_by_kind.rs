// `make queue`'s waits by the kind the queue's number gives each task (S3188): how long the open tasks of each kind have waited, counted in
// tasks finished, and how many tasks filed after them finished first. Below that, of the tasks filed since the number ordered the queue,
// how long those of each kind waited for their first start: the figures that S2451's marks are read by (critical bugs within 10 tasks
// finished at the middle, savings within 50, at 300 and 700 tasks finished).
//
// Read from `staging`'s history of the task files, from the day each task had its own file, and the pool's log of briefs. A task that
// stood already on that day counts as filed then, so its wait reads short.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::Path;

use karo_queue::builder_queue::policy::place::{Kind, Worth};
use karo_records::features::task_file::{self, Listed};
use karo_records::features::tasks::id_key;
use karo_records::features::{lookup, task_view};
use serde_json::Value;

static STAGING: karo_project::Kept<&str> =
    karo_project::Kept::new(|| karo_project::text("refs/heads/{branches.staging}"));
// The day a task got a file of its own.
const FROM: &str = "2026-12-24T00:00:00Z";
// When the number began to order the queue (S2451's commit).
const NUMBERED: &str = "2026-12-31T03:47:52Z";
// The wait in tasks finished that a saving is marked against.
// PROCESS: BUILDER_SCHEDULING_POLICY.perf_by_benefit
const SAVING_MARK: usize = 50;

// A task's life in the history: when it was filed, when it was finished, and the blob that last held it.
#[derive(Debug, Default, Clone)]
struct Life {
    filed: Option<f64>,
    gone: Option<f64>,
    closed: bool,
    blob: String,
}

impl Life {
    fn finished(&self) -> Option<f64> {
        self.gone.filter(|_| self.closed)
    }
}

// The task `path` is the file of, by its id.
fn task_of(path: &str) -> Option<&str> {
    let id = path.rsplit('/').next()?.strip_suffix(".md")?;
    lookup::is_task_id(id).then_some(id)
}

// The lives told by `git log --raw --reverse --format="C %ct"` of the task files.
fn lives(log: &str) -> BTreeMap<String, Life> {
    let mut out: BTreeMap<String, Life> = BTreeMap::new();
    for commit in log.split("C ").skip(1) {
        let mut lines = commit.lines();
        let at: f64 = lines
            .next()
            .and_then(|l| l.trim().parse().ok())
            .unwrap_or(0.0);
        let mut changes: Vec<(bool, &str, &str)> = lines
            .filter_map(|l| {
                let (head, path) = l.split_once('\t')?;
                let mut words = head.split(' ').skip(3);
                let (blob, how) = (words.next()?, words.next()?);
                Some((how != "D", blob, path))
            })
            .collect();
        // a file moved between two open folders is taken out before it is put in
        changes.sort_by_key(|c| c.0);
        for (there, blob, path) in changes {
            let Some(id) = task_of(path) else { continue };
            let open = path.starts_with("specs/open/") && !path.contains("/closed/");
            let life = out.entry(id.to_owned()).or_default();
            if there {
                blob.clone_into(&mut life.blob);
                if open {
                    life.filed.get_or_insert(at);
                    life.gone = None;
                    life.closed = false;
                } else {
                    life.closed = true;
                }
            } else if open {
                life.gone = Some(at);
            }
        }
    }
    out
}

// The id a task's file is named by, its number's leading zeros dropped.
fn file_id(key: &str, id: &str) -> String {
    if key == karo_text::names::STANDALONE {
        id_key(id)
    } else {
        format!("F{key}.{}", id_key(id))
    }
}

// The first brief of each task in the pool's log, `502 T61,T62` or `<batch> 502:T61,503:T4` its detail.
fn first_briefs(log: &str) -> BTreeMap<String, f64> {
    let mut out = BTreeMap::new();
    for line in log.lines().filter(|l| l.contains("\"event\":\"brief\"")) {
        let Ok(row) = serde_json::from_str::<Value>(line) else {
            continue;
        };
        let at = karo_os::iso::epoch(row["utc"].as_str().unwrap_or_default());
        let detail = row["detail"].as_str().unwrap_or_default();
        let Some((key, list)) = detail.split_once(' ') else {
            continue;
        };
        for word in list.split(',') {
            let (key, id) = word.trim().split_once(':').unwrap_or((key, word.trim()));
            out.entry(file_id(key, id)).or_insert(at);
        }
    }
    out
}

// The worth of the task `id` whose file holds `text`.
fn worth(id: &str, text: &str) -> Option<Worth> {
    let task = task_file::read(&format!("{id}.md"), text).ok()?;
    let types = task.work_type.clone().unwrap_or_default();
    let line = task_view::line(&Listed {
        path: format!("{id}.md"),
        open: true,
        task: Ok(task),
    });
    let title = line.split_once(id).map_or("", |(_, rest)| rest.trim());
    Some(Worth::of(title, &types, title.contains("[perf]")))
}

// The middle of `waits`, the mean of the two middle ones where there are two.
fn middle(waits: &mut [usize]) -> f64 {
    waits.sort_unstable();
    let n = waits.len();
    let at =
        |i: usize| f64::from(u32::try_from(waits.get(i).copied().unwrap_or(0)).unwrap_or(u32::MAX));
    f64::midpoint(at(n.saturating_sub(1) / 2), at(n / 2))
}

// The report of `tasks`, each with its kind and life, `started` the first briefs, at `now`.
fn report(tasks: &[(String, Kind, Life)], started: &BTreeMap<String, f64>, now: f64) -> String {
    // each finished task's finishing and filing
    let done: Vec<(f64, f64)> = tasks
        .iter()
        .filter_map(|(_, _, l)| Some((l.finished()?, l.filed?)))
        .collect();
    let between = |from: f64, to: f64| {
        done.iter()
            .filter(move |(end, _)| *end > from && *end <= to)
    };
    let numbered = karo_os::iso::epoch(NUMBERED);
    // by kind: the waiting tasks' waits and passes, then the waits of those filed since the number
    let mut waiting: BTreeMap<Kind, (Vec<usize>, Vec<usize>)> = BTreeMap::new();
    let mut since: BTreeMap<Kind, (Vec<usize>, usize, usize)> = BTreeMap::new();
    for (id, kind, life) in tasks {
        let Some(filed) = life.filed else { continue };
        let start = started.get(id).copied();
        let open = life.gone.is_none();
        // to the first brief; with none, to a finish made without one, else so far
        let waits = start.or(life.finished()).unwrap_or(now);
        let waited = between(filed, waits).count();
        if open && start.is_none() {
            let row = waiting.entry(*kind).or_default();
            row.0.push(waited);
            row.1
                .push(between(filed, now).filter(|(_, f)| *f > filed).count());
        }
        if filed >= numbered && (start.is_some() || open || life.finished().is_some()) {
            // a task still unstarted is in the middle with its wait so far, so that one stuck is not left out
            let row = since.entry(*kind).or_default();
            row.0.push(waited);
            row.1 += usize::from(waited > SAVING_MARK);
            row.2 += usize::from(start.is_some());
        }
    }
    if waiting.is_empty() && since.is_empty() {
        return String::new();
    }
    let mut out = "queue: waits by kind, in tasks finished since each was filed (newer: those of them filed after it; a task standing on 2026-12-24 counts as filed then)\n".to_owned();
    for (kind, (mut waits, mut newer)) in waiting {
        let passed = newer.iter().filter(|n| **n > 0).count();
        let _ = writeln!(
            out,
            "  {}: {} waiting, {} at the middle, {} longest; {passed} passed by newer, {} of them at the middle, {} at the most",
            kind.word(),
            waits.len(),
            middle(&mut waits),
            waits.last().copied().unwrap_or(0),
            middle(&mut newer),
            newer.last().copied().unwrap_or(0),
        );
    }
    let all = done.iter().filter(|(end, _)| *end >= numbered).count();
    let _ = writeln!(out, "queue: {all} tasks finished since the number ordered it ({NUMBERED}); of those filed since, the wait to a first start, or so far:");
    for (kind, (mut waits, over, started)) in since {
        let filed = waits.len();
        #[expect(clippy::cast_precision_loss, reason = "a few thousand tasks")]
        let share = 100.0 * over as f64 / filed.max(1) as f64;
        let _ = writeln!(
            out,
            "  {}: {filed} filed, {} started, {} at the middle; {over} waited over {SAVING_MARK}, started or not ({share:.0}%)",
            kind.word(),
            started,
            middle(&mut waits),
        );
    }
    out
}

// The section for the clone at `clone`, its common directory `common`, at `now`; empty where `staging` holds no history of task files.
pub fn section(clone: &Path, common: &Path, now: f64) -> String {
    let after = format!("--since={FROM}");
    let (code, log) = karo_gate_task_base::git(
        clone,
        &[
            "log",
            "--first-parent",
            "-m",
            "--raw",
            "--no-abbrev",
            "--no-renames",
            "--reverse",
            "--format=C %ct",
            &after,
            *STAGING,
            "--",
            "specs/open",
            "specs/closed",
        ],
    );
    if code != Some(0) {
        return String::new();
    }
    let all = lives(&String::from_utf8_lossy(&log));
    let blobs: BTreeSet<&str> = all.values().map(|l| l.blob.as_str()).collect();
    let names: String = blobs.iter().flat_map(|b| [*b, "\n"]).collect();
    let read = karo_os::objects::batch(common, names).unwrap_or_default();
    let texts = texts(&read, &blobs);
    let tasks: Vec<(String, Kind, Life)> = all
        .iter()
        .filter_map(|(id, life)| {
            let kind = worth(id, texts.get(life.blob.as_str())?)?.kind;
            let number = id
                .rsplit_once('.')
                .map_or_else(|| id_key(id), |(f, t)| format!("{f}.{}", id_key(t)));
            Some((number, kind, life.clone()))
        })
        .collect();
    let pool = std::fs::read(common.join(karo_text::names::POOL_LOG)).unwrap_or_default();
    report(&tasks, &first_briefs(&String::from_utf8_lossy(&pool)), now)
}

// What `git cat-file --batch` said of `asked`, in their order, each text by its blob.
fn texts<'a>(out: &[u8], asked: &BTreeSet<&'a str>) -> BTreeMap<&'a str, String> {
    let mut at = 0;
    let mut all = BTreeMap::new();
    for blob in asked {
        let head = out
            .get(at..)
            .unwrap_or_default()
            .split(|b| *b == b'\n')
            .next()
            .unwrap_or_default();
        at += head.len() + 1;
        let size = String::from_utf8_lossy(head)
            .rsplit_once(" blob ")
            .and_then(|(_, n)| n.parse::<usize>().ok());
        if let Some(n) = size {
            all.insert(
                *blob,
                String::from_utf8_lossy(out.get(at..at + n).unwrap_or_default()).into_owned(),
            );
            at += n + 1;
        }
    }
    all
}

#[cfg(test)]
mod tests;
