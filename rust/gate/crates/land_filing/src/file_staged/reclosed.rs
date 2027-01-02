// The open file of a task that has ended put back: taken out of the commit `staging` would take. A task added and closed on `staging`
// since the clone's merge base cancels out there, so a merge that joins the clone's line keeps the clone's open copy beside the closed
// file, and the runner would brief a builder on finished work. It is so for a standalone task and for a feature's, and for a task moved
// to another place, whose line stands in the task map (S3494). A closed one is taken only where the closed file has its title, and a moved
// one only where the task it became stands: another task under a used id is left for `taken_ids` to stop, so that none is lost.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use karo_records::features::moved::{follow, parse, Move, Reference, MAP};
use karo_text::names::STANDALONE;

use super::super::unfinished::{git, lines};
use super::must;

// The header's title of `path` at `rev`, none where it holds no such file.
fn title(tree: &Path, rev: &str, path: &str) -> Result<Option<String>, String> {
    let (rc, text) = git(tree, &["show", &format!("{rev}:{path}")])?;
    let title = text.lines().find_map(|l| l.strip_prefix("title:"));
    // one copy may have it quoted and the other, written before S3730, bare
    let title = title.map(|t| karo_records::features::task_file::unquoted(t.trim()));
    Ok(title.filter(|_| rc == 0).map(str::to_owned))
}

// A task's file: its feature's directory name ("" for a standalone task), its file's name, and whether it is the closed one.
fn task_of(path: &str) -> Option<(&str, &str, bool)> {
    let (home, rest) = path.strip_prefix("specs/")?.split_once('/')?;
    if let Some(name) = rest.strip_prefix("standalone-tasks/") {
        return (!name.contains('/')).then_some(("", name, home == "closed"));
    }
    let (feature, rest) = rest.strip_prefix("features/")?.split_once('/')?;
    let rest = rest.strip_prefix("tasks/")?;
    let closed = rest.strip_prefix("closed/");
    let name = closed.unwrap_or(rest);
    (!name.contains('/')).then_some((feature, name, closed.is_some()))
}

// The task a file named `name` holds, as the map names it: `F536.T05.md` is `536 T05`, `S20.md` is `S20`.
fn reference(name: &str) -> Option<Reference> {
    let id = name.strip_suffix(".md")?;
    Some(match id.strip_prefix('F').and_then(|r| r.split_once('.')) {
        Some((feature, task)) => (feature.to_owned(), task.to_owned()),
        None => (STANDALONE.to_owned(), id.to_owned()),
    })
}

// The name of the file that holds the task `of`.
fn file_of(of: &Reference) -> String {
    if of.0 == STANDALONE {
        format!("{}.md", of.1)
    } else {
        format!("F{}.{}.md", of.0, of.1)
    }
}

// The task map's moves at `rev`, none where it has no map or one that does not read.
fn moves(tree: &Path, rev: &str) -> Result<Vec<Move>, String> {
    let (rc, text) = git(tree, &["show", &format!("{rev}:{MAP}")])?;
    Ok(if rc == 0 {
        parse(&text).unwrap_or_default()
    } else {
        Vec::new()
    })
}

// The files of `rev` under `specs/`.
fn listed(tree: &Path, rev: &str) -> Result<Vec<String>, String> {
    let args = ["ls-tree", "-r", "--name-only", "--full-tree", rev, "--"];
    let args = [&args[..], &["specs/open", "specs/closed"]].concat();
    Ok(lines(&must(tree, &args)?))
}

// The closed tasks' files among `files`, each by its feature and its name.
fn closed(files: &[String]) -> BTreeMap<(&str, &str), &str> {
    let of = |p| task_of(p).filter(|(_, _, closed)| *closed);
    let each = files.iter().filter_map(|p| Some((of(p)?, p.as_str())));
    each.map(|((feature, name, _), p)| ((feature, name), p))
        .collect()
}

// The open task files of `of` whose task has ended: closed on `tip` under the same title, or moved by the map of either, the task it became
// standing in one of them. With `reopens`, one whose closed file `of` no longer has is left: the filing opens it again.
pub(super) fn ended(
    tree: &Path,
    tip: &str,
    of: &str,
    reopens: bool,
) -> Result<Vec<String>, String> {
    let (theirs, mine) = (listed(tree, tip)?, listed(tree, of)?);
    let mut map = moves(tree, tip)?;
    map.extend(moves(tree, of)?);
    let (closed, still) = (closed(&theirs), closed(&mine));
    let named: BTreeSet<&str> = mine
        .iter()
        .chain(&theirs)
        .filter_map(|p| Some(task_of(p)?.1))
        .collect();
    let mut out = Vec::new();
    for path in &mine {
        let Some((feature, name, false)) = task_of(path) else {
            continue;
        };
        let became = reference(name).and_then(|r| follow(&map, &r));
        let moved = became.is_some_and(|to| named.contains(file_of(&to).as_str()));
        let ends = match closed.get(&(feature, name)) {
            Some(_) if reopens && !still.contains_key(&(feature, name)) => false,
            Some(done) => {
                let was = title(tree, tip, done)?;
                was.is_some() && was == title(tree, of, path)?
            }
            None => false,
        };
        if moved || ends {
            out.push(path.clone());
        }
    }
    Ok(out)
}

// `to` less each open file of a task that has ended ([`ended`]): a commit of its own on `to` in the scratch tree `aside`, and the line that
// says it; `to` itself and no line where there is none. A task the filing opens again is kept, its closed file gone from `to`.
// PROCESS: FILING_REPLAYED_NEVER_MERGED.end_verified
// PROCESS: FILING_REPLAYED_NEVER_MERGED.old_copy_gives_way
pub(super) fn dropped(aside: &Path, tip: &str, to: &str) -> Result<(String, String), String> {
    let stale = ended(aside, tip, to, true)?;
    if stale.is_empty() {
        return Ok((to.to_owned(), String::new()));
    }
    must(aside, &["checkout", "-q", "--detach", to])?;
    let mut rm = vec!["rm", "-q", "--"];
    rm.extend(stale.iter().map(String::as_str));
    must(aside, &rm)?;
    let said = format!(
        "file-staged: the open file of a closed or moved task taken out: {}",
        stale.join(", ")
    );
    must(aside, &["commit", "-q", "-m", &said])?;
    Ok((must(aside, &["rev-parse", "HEAD"])?, format!("{said}\n")))
}

#[cfg(test)]
mod tests {
    // Would catch a feature's moved task looked for under a standalone task's file name, and the reverse.
    // Asserts FILING_REPLAYED_NEVER_MERGED.end_verified.
    #[test]
    fn a_task_s_file_is_named_by_whether_it_has_a_feature() {
        let of = |f: &str, t: &str| super::file_of(&(f.to_owned(), t.to_owned()));
        assert_eq!(of("451", "T05"), "F451.T05.md");
        assert_eq!(of(super::STANDALONE, "S20"), "S20.md");
    }
}
