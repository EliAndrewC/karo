// THE SHARE WITHDRAWN: how many of the tasks and the features filed in the window of `make task-time` were withdrawn or rejected since, and
// the same for the tasks a promise's ruling had filed. The GM, 2026-11-28, would distrust it at exactly zero, and where it is large; they
// set no bar, and none is set here (RN-028, RN-155).
//
// - WITHDRAWN is whatever the reason: not needed, built already, a copy, folded into another. A task's line says so as `withdrawn_box`
//   reads it, or under it as `verify: DONE. Withdrawn`, and a feature's spec by a status that opens with the word, or with `Rejected` or `Superseded`.
// - The count is as the tree stands now, so those still open are told beside it: they may be withdrawn yet, and a short window has most.
// - A task no longer found under its id was given another home, and is told apart.
// - NOT SEEN: a task filed and withdrawn between two commits of `HEAD`, which no filing is read for ([`super::filed_in`]); 7 of the 2,341
//   closed standalone tasks on 2027-01-01.

use std::collections::{HashMap, HashSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use karo_records::features::lookup::dir_named;
use karo_records::features::task_view::open_tasks;
use karo_records::features::tasks::done_text;
use karo_records::features::{task_diff, withdrawn_box};
use karo_text::layout::common_git_dir;
use serde_json::Value;

use super::super::events::{git, Raised};
use super::super::shared::iso_of;
use super::{feature_dir, key_of, number, Filed};

// What became of something filed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum End {
    Open,
    Finished,
    Withdrawn,
    Gone,
}

// The tasks a feature has, open and finished, as the lines of a list, by what names the feature: read once for all its tasks.
type Lists = HashMap<String, String>;

// What became of task `id` of the feature `key` names.
fn task_end(root: &Path, lists: &mut Lists, (key, id): (&str, &str)) -> End {
    let text = lists.entry(key.to_owned()).or_insert_with(|| {
        let all = |d: PathBuf| open_tasks(&d) + &done_text(&d).unwrap_or_default();
        feature_dir(root, key).map_or_else(String::new, all)
    });
    let (open, ticked) = (format!("- [ ] {id} "), format!("- [x] {id} "));
    let mut lines = text.lines().map(str::trim_start);
    let Some(own) = lines.find(|l| l.starts_with(&open) || l.starts_with(&ticked)) else {
        return End::Gone;
    };
    let mut under = lines.take_while(|l| !l.starts_with("- ["));
    let old = |l: &str| l.to_lowercase().starts_with("verify: done. withdrawn");
    if withdrawn_box(own) || under.any(old) {
        End::Withdrawn
    } else if own.starts_with(&open) {
        End::Open
    } else {
        End::Finished
    }
}

// What became of the feature whose directory is `name`, by the status of its spec.
fn feature_end(root: &Path, name: &str) -> End {
    let Some(d) = dir_named(root, name) else {
        return End::Gone;
    };
    let spec = std::fs::read_to_string(d.join("spec.md")).unwrap_or_default();
    let mut status = spec.lines().filter_map(|l| l.strip_prefix("**Status**:"));
    let status = status.next().unwrap_or_default().trim().to_lowercase();
    if ["withdrawn", "rejected", "superseded"]
        .iter()
        .any(|w| status.starts_with(w))
    {
        End::Withdrawn
    } else if d.components().any(|c| c.as_os_str() == "closed") {
        End::Finished
    } else {
        End::Open
    }
}

// The features filed inside `(lo, hi)`, by their directories' names: those whose spec came in then, and whose number stood nowhere before,
// as one that was only moved or closed did.
fn features_in(root: &Path, (lo, hi): (f64, f64)) -> Result<Vec<String>, Raised> {
    let (since, until) = (iso_of(lo), iso_of(hi));
    let (from, to) = (format!("--since={since}"), format!("--until={until}"));
    let words = "log HEAD --first-parent --diff-merges=first-parent --no-renames --diff-filter=A --name-only --format=";
    let mut args: Vec<&str> = words.split(' ').collect();
    args.extend([&from, &to, "--", "specs/*spec.md"]);
    let named = |path: &str| task_diff::list_of(path);
    let added = git(root, &args)?;
    let specs = added.lines().filter_map(named);
    let mut out: Vec<String> = specs
        .filter(|(_, f)| f == "spec.md")
        .map(|(n, _)| n)
        .collect();
    out.sort();
    out.dedup();
    let until = format!("--before={since}");
    let before = git(root, &["rev-list", "-1", "--first-parent", &until, "HEAD"])?;
    if !before.is_empty() {
        let args = [
            "ls-tree",
            "-r",
            "--name-only",
            before.trim(),
            "--",
            "specs/",
        ];
        let had = git(root, &args)?;
        let had: HashSet<String> = had
            .lines()
            .filter_map(named)
            .map(|(n, _)| number(&n).to_owned())
            .collect();
        out.retain(|n| !had.contains(number(n)));
    }
    Ok(out)
}

// The tasks that the rulings on promises kept in the clone had filed, each as (feature, id), and the day of the last.
fn promised(root: &Path) -> (Vec<(String, String)>, String) {
    let kept = common_git_dir(root).join("karo-promises.jsonl");
    let kept = std::fs::read_to_string(kept).unwrap_or_default();
    let rows = kept
        .lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok());
    let (mut out, mut last) = (Vec::new(), String::new());
    for row in rows.filter(|r| r["ruling"] == "FILE") {
        let named = row["named"].as_str().unwrap_or_default();
        if let Some((feature, id)) = named.split_once(' ') {
            out.push((feature.to_owned(), id.to_owned()));
            last = row["utc"]
                .as_str()
                .unwrap_or_default()
                .chars()
                .take(10)
                .collect();
        }
    }
    (out, last)
}

// `what`, and how many of `ends` were withdrawn.
fn share(what: &str, ends: &[End]) -> String {
    let n = |end: End| ends.iter().filter(|e| **e == end).count();
    let (all, withdrawn) = (ends.len(), n(End::Withdrawn));
    if all == 0 {
        return format!("- {what}: none filed\n");
    }
    #[expect(clippy::cast_precision_loss, reason = "counts of tasks")]
    let percent = 100.0 * withdrawn as f64 / all as f64;
    let mut out = format!(
        "- {what}: {withdrawn} of {all} ({percent:.1}%); still open {}, finished {}",
        n(End::Open),
        n(End::Finished)
    );
    if n(End::Gone) > 0 {
        let _ = write!(
            out,
            ", not found under the id it was filed with {}",
            n(End::Gone)
        );
    }
    if withdrawn == 0 {
        out.push_str(" - exactly none, which is a sign to look into");
    }
    out + "\n"
}

// The section of `make task-time`'s report, for the tasks `filed` in `window`. Asked of one feature (`only`), it tells its tasks alone.
//
// # Errors
//
// git's output is not UTF-8.
pub fn section(
    root: &Path,
    window: (f64, f64),
    only: &str,
    filed: &[Filed],
) -> Result<String, Raised> {
    let mut lists = Lists::new();
    let ends = filed.iter();
    let ends = ends.map(|f| task_end(root, &mut lists, (key_of(f), &f.id)));
    let mut out = String::from("\n## The share withdrawn (S1633): what was filed in the window and since withdrawn or rejected, for whatever reason; exactly none, or many, is to be distrusted, and no bar is set\n\n");
    out += &share("tasks", &ends.collect::<Vec<_>>());
    if only.is_empty() {
        let features = features_in(root, window)?;
        let ends = features.iter().map(|n| feature_end(root, n));
        out += &share("features", &ends.collect::<Vec<_>>());
        let (tasks, last) = promised(root);
        let ends = tasks
            .iter()
            .map(|(f, id)| task_end(root, &mut lists, (f, id)));
        let what = format!("tasks filed from a promise's ruling, in any window (the last ruled {last}; S2924 ended such rulings)");
        if !tasks.is_empty() {
            out += &share(&what, &ends.collect::<Vec<_>>());
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests;
