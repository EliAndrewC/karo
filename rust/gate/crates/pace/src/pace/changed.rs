// THE LINES THAT GIVEN TASKS CHANGED, by commit, for `make busy-spend` (S2823) and `make ttt` (S2888), of which the first sets work done beside what it cost. A task's commits are
// those that [`Done::owns`] finds and their lines those of [`code_lines`], code and tests both.
//
// UNKNOWN IS TOLD APART FROM NOTHING CHANGED: a task whose commits hold documents alone changed 0 lines, and one with no commit of its work has
// none to read. The commit that filed a task names it too and is no work of it, so a task is known by the commit that closed it, or by one of its
// own that changed a file outside `specs/`.
//
// A landing taken out and handed in again counts once (S3795): a commit that a revert names is left out where another of the task's stands.
// PROCESS: GM_ESCALATIONS_FILTERED.complaint_proved
// PROCESS: GATE_TIME_ATTRIBUTED.size_beside_time

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use karo_gate_core::measure::sized::crate_of;

use super::finished::{branch, closings, commits, taken_out, Done, Owners};
use super::minutes::{file_rows, lines_of, new_place, Lines};

// A task: its feature and its ids, several where they were handed in as one.
pub type Key = (String, Vec<String>);
// The commits of a task, each with the lines it changed; none where no commit of its work is found.
pub type Own = Option<Vec<(String, usize)>>;

// The size of a task's change, for `make ttt`: the crates it touched, the lines of code, of tests and of everything else, and the files of code and of tests,
// each once however many commits change it.
pub type Size = Option<[usize; 6]>;

// The size of each of `tasks`, over all its commits made since `since`.
//
// # Errors
// Git's own words.
// PROCESS: TASK_USAGE_LOGGED.ttt_told_one_way
pub fn sizes(common: &Path, since: &str, tasks: &[Key]) -> Result<Vec<Size>, String> {
    let (own, rows) = found(common, since, tasks)?;
    let size = |commits: &Vec<String>| {
        let (mut crates, mut all, mut of) = (BTreeSet::new(), 0, Lines::default());
        let (mut code, mut tests) = (BTreeSet::new(), BTreeSet::new());
        for rows in commits.iter().filter_map(|hash| rows.get(hash)) {
            of = of.plus(lines_of(rows));
            for row in rows {
                let cells: Vec<&str> = row.splitn(3, '\t').collect();
                let count = |n: usize| cells.get(n).and_then(|c| c.parse::<usize>().ok());
                all += count(0).unwrap_or(0) + count(1).unwrap_or(0);
                let path = new_place(cells.last().copied().unwrap_or_default());
                crates.extend(crate_of(&path).map(str::to_owned));
                // a file of neither code nor tests has no lines of them, and one renamed alone changed none
                let its = lines_of(std::slice::from_ref(row));
                if its.code > 0 {
                    code.insert(path);
                } else if its.tests() > 0 {
                    tests.insert(path);
                }
            }
        }
        [
            crates.len(),
            of.code,
            of.tests(),
            all.saturating_sub(of.code + of.tests()),
            code.len(),
            tests.len(),
        ]
    };
    Ok(own.iter().map(|o| o.as_ref().map(size)).collect())
}

// Whether the commits of each of `tasks` made since `since` changed a file of Rust, for `make format-repeats` (S3107); none where no commit of its
// work is found.
//
// # Errors
// Git's own words.
// PROCESS: GM_ESCALATIONS_FILTERED.complaint_proved
pub fn rust(common: &Path, since: &str, tasks: &[Key]) -> Result<Vec<Option<bool>>, String> {
    let (own, rows) = found(common, since, tasks)?;
    let in_rust = |commits: &Vec<String>| {
        let mut rows = commits.iter().filter_map(|hash| rows.get(hash)).flatten();
        rows.any(|r| new_place(r.rsplit('\t').next().unwrap_or_default()).ends_with(".rs"))
    };
    Ok(own.iter().map(|o| o.as_ref().map(in_rust)).collect())
}

// The commits of each of `tasks`, in their order, among those made since `since`.
//
// # Errors
// Git's own words.
pub fn changed(common: &Path, since: &str, tasks: &[Key]) -> Result<Vec<Own>, String> {
    let (own, rows) = found(common, since, tasks)?;
    let size = |hash: String| {
        let lines = rows.get(&hash).map(|r| lines_of(r)).unwrap_or_default();
        (hash, lines.code + lines.tests())
    };
    let of = |own: Option<Vec<String>>| own.map(|o| o.into_iter().map(size).collect());
    Ok(own.into_iter().map(of).collect())
}

// The hashes of the commits of each task, none where no commit of its work is found; and what each of them changed, a row a file.
type Found = (Vec<Option<Vec<String>>>, BTreeMap<String, Vec<String>>);

// The commits of each of `tasks` with what they changed, which git is asked once: three times over the same commits took 75 s of `make ttt` (534 T13).
fn found(common: &Path, since: &str, tasks: &[Key]) -> Result<Found, String> {
    let done = |(feature, tasks): &Key| Done {
        feature: feature.clone(),
        tasks: tasks.clone(),
        utc: String::new(),
        turns: 0.0,
        tokens: None,
        of_builders: None,
        clock: None,
    };
    let done: Vec<Done> = tasks.iter().map(done).collect();
    let rev = branch(common);
    let on = (rev.as_str(), since);
    let closings = closings(common, on)?;
    let all = commits(common, on, (&done, &closings))?;
    let hashes: Vec<&str> = all.iter().map(|c| c.0.as_str()).collect();
    let rows = file_rows(common, &hashes)?;
    let out = taken_out(common, &rev)?;
    // of each task its commits, each with whether it is its work
    let mut own: Vec<Vec<(String, bool)>> = vec![Vec::new(); done.len()];
    let owners = Owners::of(&done);
    for (hash, subject, files) in &all {
        let code = files.iter().any(|f| !f.starts_with("specs/"));
        for n in owners.owning((hash, subject), &closings) {
            let work = code || done[n].closed_by(hash, &closings);
            own[n].push((hash.clone(), work));
        }
    }
    let of = |own: Vec<(String, bool)>| {
        let own = out.standing(own, |c| &c.0, |c| c.1);
        let known = own.iter().any(|c| c.1);
        known.then(|| own.into_iter().map(|c| c.0).collect())
    };
    Ok((own.into_iter().map(of).collect(), rows))
}
