// THE FOLDERS OF THIS PROJECT'S TRANSCRIPTS under `~/.claude/projects`, by each name they have had, and each transcript once. The one
// answer for whatever counts builders', tasks' or agents' transcripts over a stretch gone by.
//
// Claude Code names such a folder for the path a session ran in. The project's own path was renamed on 2026-12-29 (F532.T40), so what was
// written before stands under the old name, and what went on after was copied to the new: of the 1,597 transcripts then in both, every copy
// was the same or the beginning of the longer one (S2960).
//
// KEPT TEN DAYS after its last write, as every transcript is: from 2027-01-09 no old folder holds one, and [`FOLDERS`]' second name can go, with those
// of the usage log's `AT` (`measure_usage`'s `sources.rs`).

use std::collections::HashMap;
use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

// How a folder of the project's opens: the name it has now, then the one it had.
// PROCESS: GM_ESCALATIONS_FILTERED.complaint_proved
pub const FOLDERS: [&str; 2] = ["-karo", "-diagram"];
// A workflow's own record, which every workflow has by this name: no transcript, and never another's copy.
const JOURNAL: &str = "journal.jsonl";

// How long before its last word a transcript was begun at most, in seconds, where the disk does not say when.
// PROCESS: GUESS (no builder's nor reviewer's session of 2026-12 ran a day)
const LASTS_S: f64 = 86_400.0;

// When the transcript at `path` was begun and last written, in epoch seconds; none where it is gone. A copy bears the time of the last word of
// what it copies and was itself made after that (5,546 of 37,657 on 2026-12-31): it is given as begun [`LASTS_S`] before that word.
#[must_use]
pub fn life(path: &Path) -> Option<(f64, f64)> {
    let held = std::fs::metadata(path).ok()?;
    let secs = |at: std::io::Result<SystemTime>| {
        let at = at.ok()?.duration_since(UNIX_EPOCH).ok()?;
        Some(at.as_secs_f64())
    };
    let written = secs(held.modified())?;
    let begun = secs(held.created()).filter(|at| *at <= written);
    Some((begun.unwrap_or(written - LASTS_S), written))
}

// What stands after `folder` in `name`, where `name` is that folder or one of a path under it.
#[must_use]
pub fn after<'a>(name: &'a str, folder: &str) -> Option<&'a str> {
    name.strip_prefix(folder)
        .filter(|rest| rest.is_empty() || rest.starts_with('-'))
}

// Whether the folder `name` holds transcripts of this project: of its checkout or of a tree under it.
#[must_use]
pub fn ours(name: &str) -> bool {
    FOLDERS.iter().any(|f| after(name, f).is_some())
}

// The folder `name` of now by each name it has had, its own first; its own alone where it is none of the project's.
#[must_use]
pub fn every_name(name: &str) -> Vec<String> {
    let mut all = vec![name.to_owned()];
    let [now, before] = FOLDERS;
    all.extend(after(name, now).map(|rest| format!("{before}{rest}")));
    all
}

// The project's folders that stand under `projects`, in path order.
#[must_use]
pub fn folders(projects: &Path) -> Vec<PathBuf> {
    let all = std::fs::read_dir(projects).into_iter().flatten().flatten();
    let mut own: Vec<PathBuf> = all
        .filter(|d| ours(&d.file_name().to_string_lossy()))
        .map(|d| d.path())
        .collect();
    own.sort();
    own
}

// `paths` with each transcript once, in path order: of the copies by one name the longest, and of two as long the one last in path order,
// which is the name of now.
#[must_use]
pub fn once(mut paths: Vec<PathBuf>) -> Vec<PathBuf> {
    paths.sort();
    let long = |p: &Path| std::fs::metadata(p).map_or(0, |m| m.len());
    let mut kept: HashMap<&OsStr, (u64, &Path)> = HashMap::new();
    for path in &paths {
        let Some(name) = path.file_name().filter(|n| *n != JOURNAL) else {
            continue;
        };
        let len = long(path);
        let one = kept.entry(name).or_insert((len, path));
        if len >= one.0 {
            *one = (len, path);
        }
    }
    let stays = |p: &PathBuf| {
        let one = p.file_name().and_then(|n| kept.get(n));
        one.is_none_or(|(_, k)| *k == p.as_path())
    };
    let stay: Vec<bool> = paths.iter().map(stays).collect();
    let both = paths.into_iter().zip(stay);
    both.filter_map(|(p, stays)| stays.then_some(p)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    // Catches the folders of before the rename passed over, and another project's taken for ours by how its name opens.
    // Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
    #[test]
    fn a_folder_is_the_project_s_by_either_name() {
        let d = karo_os::tempdir::TempDir::new("facts-folders");
        for name in [
            "-karo",
            "-diagram",
            "-diagram--worktrees-b1",
            "-karolina",
            "-diagrams-x",
            "-ext",
        ] {
            std::fs::create_dir_all(d.join(name)).unwrap();
        }
        let want = ["-diagram", "-diagram--worktrees-b1", "-karo"].map(|n| d.join(n));
        assert_eq!(folders(&d), want);
        assert!(folders(&d.join("none")).is_empty());
        let both = ["-karo--worktrees-b1", "-diagram--worktrees-b1"];
        assert_eq!(every_name("-karo--worktrees-b1"), both);
        assert_eq!(every_name("-w-x"), ["-w-x"]);
    }

    // Catches a copy taken for one begun when it was copied, days after its last word.
    // Asserts TASK_USAGE_LOGGED.ttt_told_one_way.
    #[test]
    fn a_transcript_was_begun_before_its_last_word() {
        let d = karo_os::tempdir::TempDir::new("facts-life");
        let at = d.join("a.jsonl");
        std::fs::write(&at, "1").unwrap();
        let day = UNIX_EPOCH + std::time::Duration::from_secs(900_000);
        let file = std::fs::File::options().write(true).open(&at).unwrap();
        file.set_modified(day).unwrap();
        assert_eq!(life(&at), Some((900_000.0 - LASTS_S, 900_000.0)));
        file.set_modified(SystemTime::now() + std::time::Duration::from_secs(60))
            .unwrap();
        let (begun, written) = life(&at).unwrap();
        assert!((59.0..LASTS_S).contains(&(written - begun)));
        assert_eq!(life(&d.join("none")), None);
    }

    // Catches a transcript copied at the rename counted twice, the copy that went on lost for the one that did not, and a workflow's
    // journal taken for another's copy.
    // Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
    #[test]
    fn a_transcript_in_two_folders_is_taken_once_and_whole() {
        let d = karo_os::tempdir::TempDir::new("facts-once");
        let put = |at: &str, text: &str| {
            let path = d.join(at);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(&path, text).unwrap();
            path
        };
        let same = [put("-diagram/a.jsonl", "1"), put("-karo/a.jsonl", "1")];
        let on = [put("-diagram/b.jsonl", "1"), put("-karo/b.jsonl", "12")];
        let back = [put("-diagram/c.jsonl", "12"), put("-karo/c.jsonl", "1")];
        let journals = [
            put("-diagram/w1/journal.jsonl", "1"),
            put("-karo/w2/journal.jsonl", "12"),
        ];
        let all = [&same, &on, &back, &journals].map(|pair| pair.to_vec());
        let [[_, a], [_, b], [c, _], [j1, j2]] = [same, on, back, journals];
        assert_eq!(once(all.concat()), [c, j1, a, b, j2]);
    }
}
