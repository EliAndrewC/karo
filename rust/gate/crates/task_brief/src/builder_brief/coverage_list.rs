// PROCESS: COVERAGE_FLOOR_FULL.own_lines_own_tests
// A COVERAGE TASK'S LIST, TODAY'S (538 T28). A task whose file says `coverage: yes` names a list of unreached lines read days
// before. The brief reads it, carries each number from the commit the list says it was read at (a file the list's own commit mended: from
// that commit) to the tree's HEAD by `git diff`, and writes
// the lines with what stands there (`karo_gate_comments::unreached`) to a file the block names, so the builder spends no coverage
// run to renew it. No run is made here: an old list has no report, so it tells no closure as never called.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::Path;

use karo_gate_comments::unreached;

use super::rule::git;
use crate::tasks_of::feature_dir;

// The lines a list names, by file from the tree's root, for both forms: a measurement's `<path> (n): 1, 2` and a red's
// `<path> - lines no test reaches: 1, 2`, whose path may stand in another tree.
fn listed(list: &str) -> Vec<(String, Vec<u32>)> {
    let mut out = Vec::new();
    for line in list.lines() {
        let line = line.trim();
        let parts = line.split_once(" - lines no test reaches: ").or_else(|| {
            let (path, rest) = line.split_once(" (")?;
            Some((path, rest.split_once("): ")?.1))
        });
        let Some((path, numbers)) = parts else {
            continue;
        };
        let lines: Vec<u32> = numbers
            .split(',')
            .filter_map(|n| n.trim().parse().ok())
            .filter(|&n| n > 0)
            .collect();
        let path = match path.find("/rust/") {
            Some(at) if path.starts_with('/') => &path[at + 1..],
            _ => path,
        };
        if !lines.is_empty() && path.ends_with(".rs") {
            out.push((path.to_owned(), lines));
        }
    }
    out
}

// Where line `n` of the old file stands after the change `diff` (`git diff -U0`'s); none where the change replaced or deleted it.
fn carried(diff: &str, n: u32) -> Option<u32> {
    let mut by = 0_i64;
    for hunk in diff.lines().filter_map(|l| l.strip_prefix("@@ -")) {
        let mut sides = hunk.split(' ');
        let side = |s: Option<&str>| {
            let s = s.unwrap_or_default().trim_start_matches('+');
            let (from, count) = s.split_once(',').unwrap_or((s, "1"));
            (
                from.parse::<u32>().unwrap_or(0),
                count.parse::<u32>().unwrap_or(0),
            )
        };
        let (from, old) = side(sides.next());
        let (_, new) = side(sides.next());
        // a hunk that only adds names the line it adds after
        let past = if old == 0 { n > from } else { n >= from + old };
        if past {
            by += i64::from(new) - i64::from(old);
        } else if old > 0 && n >= from {
            return None;
        }
    }
    u32::try_from(i64::from(n) + by).ok()
}

// The commit a list says it was read at: the word after the first `at` of its first line that is a commit's.
fn read_at(list: &str) -> Option<&str> {
    let words: Vec<&str> = list.lines().next()?.split_whitespace().collect();
    words.windows(2).find_map(|pair| {
        let hash = pair[1].trim_end_matches([',', ':', '.']);
        let hex = hash.len() >= 7 && hash.chars().all(|c| c.is_ascii_hexdigit());
        (pair[0] == "at" && hex).then_some(hash)
    })
}

// The words of `text` that could name a path, their punctuation taken off.
fn words(text: &str) -> BTreeSet<&str> {
    text.split_whitespace()
        .map(|w| w.trim_matches(|c: char| !c.is_alphanumeric()))
        .collect()
}

// The text of task `task` of feature `key`'s own file in `tree`.
fn task_text(tree: &Path, key: &str, task: &str) -> Option<String> {
    let home = feature_dir(tree, key).map(|d| d.join(format!("tasks/F{key}.{task}.md")));
    let alone = tree.join(format!("specs/open/standalone-tasks/{task}.md"));
    home.into_iter()
        .chain([alone])
        .find_map(|p| std::fs::read_to_string(p).ok())
}

// The list of today for a task whose text is `text`: its entries, and how many listed lines a later commit changed. Only the files
// of the crates the task names are kept, where it names any. None where it names no list.
fn today(tree: &Path, text: &str) -> Option<(String, usize, usize)> {
    let named = words(text);
    let crates: Vec<&str> = named
        .iter()
        .copied()
        .filter(|w| w.starts_with("rust/") && tree.join(w).join("Cargo.toml").is_file())
        .collect();
    // a crate nested in a named one's folder owns its own lines
    let mine = |file: &str| {
        let home = Path::new(file)
            .ancestors()
            .skip(1)
            .find(|d| tree.join(d).join("Cargo.toml").is_file());
        crates.is_empty() || home.is_some_and(|h| crates.iter().any(|c| Path::new(c) == h))
    };
    let (mut out, mut kept, mut gone, mut read) = (String::new(), 0, 0, false);
    for list in &named {
        if !(list.ends_with(".txt") || list.ends_with(".log")) {
            continue;
        }
        let Ok(lines) = std::fs::read_to_string(tree.join(list)) else {
            continue;
        };
        let added = git(tree, &["log", "--format=%H", "--diff-filter=A", "--", list]);
        let added = added.lines().last().unwrap_or("HEAD").to_owned();
        // the numbers are the stated commit's, but for a file the list's own commit mended before it read them
        let stated = read_at(&lines).unwrap_or(&added).to_owned();
        let mended = git(tree, &["show", "--name-only", "--format=", &added]);
        for (file, numbers) in listed(&lines) {
            if !mine(&file) {
                continue;
            }
            read = true;
            let Ok(src) = std::fs::read_to_string(tree.join(&file)) else {
                gone += numbers.len();
                continue;
            };
            let at = if mended.lines().any(|f| f == file) {
                &added
            } else {
                &stated
            };
            let diff = git(tree, &["diff", "-U0", at, "HEAD", "--", &file]);
            let now: Vec<u32> = numbers.iter().filter_map(|&n| carried(&diff, n)).collect();
            gone += numbers.len() - now.len();
            kept += now.len();
            if !now.is_empty() {
                let entries = unreached::annotate(&src, &now, &BTreeSet::new());
                let _ = write!(out, "{}{file}\n{entries}", unreached::MARK);
            }
        }
    }
    read.then_some((out, kept, gone))
}

// The block's line for the coverage tasks among `tasks` (comma-separated) of feature `key`, each list written under the clone's
// common directory `common`; empty where none is coverage work with a list.
pub(super) fn line(tree: &Path, common: &Path, key: &str, tasks: &str) -> String {
    let mut out = String::new();
    for task in tasks.split(',').map(str::trim) {
        let Some(text) = task_text(tree, key, task).filter(|t| t.contains("\ncoverage: yes\n"))
        else {
            continue;
        };
        let Some((entries, kept, gone)) = today(tree, &text) else {
            continue;
        };
        let dir = common.join("karo-coverage");
        let file = dir.join(format!("{key}-{task}.md"));
        let head = format!("# The unreached lines of {task}, carried to this tree's HEAD: {kept} listed, {gone} dropped as changed or deleted since\n\n");
        let wrote =
            std::fs::create_dir_all(&dir).and_then(|()| std::fs::write(&file, head + &entries));
        let _ = match wrote {
            Ok(()) => writeln!(
                out,
                "LIST: {} - today's lines and code; start from it, no coverage run.",
                file.display()
            ),
            Err(why) => writeln!(out, "LIST: not written ({why}): read the task's list."),
        };
    }
    out
}
