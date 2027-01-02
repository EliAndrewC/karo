// THE COVERAGE RUNS OF ONE TASK (538 T27): the command holds the order of the work, since words did not. A piece of coverage work took
// 19 runs, one failing test 5 of them. So a held tree's coverage run that follows one with failing tests, with nothing changed since
// but those tests' own files and no test run that passed them, is answered with the `make rust-test` line for them and builds nothing;
// from the third run over a crate the reply says how many there were. Every run is a line of `cover-runs.jsonl` beside the event
// logs, with its task, for a count to be made.
// PROCESS: COVERAGE_FLOOR_FULL.own_lines_own_tests

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use karo_project::answer::End;
use karo_text::layout::log_path_in;
use serde_json::{json, Value};

use super::{cover_dir, kept_as, order, red};
use crate::rustc::{crates, own_writes, shown, World};
use crate::Reply;

// The words after which a run is run although it would be held: two words or more. A test's are its own, or the words given to a coverage
// run of this crate would pass the runs its tests hold (538 T16).
pub(in crate::rustc) fn escape() -> String {
    karo_text::env::var("COVER_OK")
}

// PROCESS: GUESS
// The third run over a crate is told.
const MANY: usize = 3;

// What a crate's last coverage run left failing: the tests, the crates that run took, and the sources as they stood.
#[derive(Default)]
struct Left {
    names: Vec<String>,
    with: Vec<String>,
    files: BTreeMap<String, u64>,
}

// What a held tree remembers of its task's coverage runs.
#[derive(Default)]
struct State {
    hold: String,
    // by crate directory
    failing: BTreeMap<String, Left>,
    // the crates of every run of this hold
    runs: Vec<Vec<String>>,
    // each crate whose last run was clean, with its own files as they stood
    clean: BTreeMap<String, BTreeMap<String, u64>>,
}

// Whose the tree is: its feature, tasks and handout time; none for a tree no builder holds.
fn hold(root: &Path) -> Option<String> {
    let common = karo_gate_core::codeid::common_git_dir(root)?;
    karo_text::builder_pool::read(&common)
        .into_iter()
        .find(|t| t.tree == root && !t.tasks.is_empty())
        .map(|t| format!("{} {} {}", t.feature, t.tasks.join(","), t.since))
}

fn at(world: &World) -> PathBuf {
    world.target.join("cover-tries.json")
}

// A value of the kept JSON, its default where it is missing or of another form.
fn words(v: &Value) -> Vec<String> {
    serde_json::from_value(v.clone()).unwrap_or_default()
}

fn state(world: &World, hold: &str) -> State {
    let text = std::fs::read_to_string(at(world)).unwrap_or_default();
    let v: Value = serde_json::from_str(&text).unwrap_or_default();
    let mut state = State {
        hold: hold.to_owned(),
        ..State::default()
    };
    if v["hold"] == hold {
        for (dir, left) in v["failing"].as_object().into_iter().flatten() {
            let left = Left {
                names: words(&left["names"]),
                with: words(&left["with"]),
                files: serde_json::from_value(left["files"].clone()).unwrap_or_default(),
            };
            state.failing.insert(dir.clone(), left);
        }
        state.runs = serde_json::from_value(v["runs"].clone()).unwrap_or_default();
        state.clean = serde_json::from_value(v["clean"].clone()).unwrap_or_default();
    }
    state
}

fn save(world: &World, state: &State) {
    let failing: serde_json::Map<String, Value> = state
        .failing
        .iter()
        .map(|(dir, l)| {
            (
                dir.clone(),
                json!({"names": l.names, "with": l.with, "files": l.files}),
            )
        })
        .collect();
    let v =
        json!({"hold": state.hold, "failing": failing, "runs": state.runs, "clean": state.clean});
    let _ = std::fs::create_dir_all(&world.target);
    let _ = std::fs::write(at(world), v.to_string());
}

fn marker(world: &World, manifest: &Path) -> PathBuf {
    cover_dir(world, manifest).join(format!("failing-{}", kept_as(manifest)))
}

// What a red run of a crate left: its failing tests' names, or `!` where the trouble was anything else.
pub(super) fn mark(world: &World, manifest: &Path, tests: bool, stdout: &str) {
    let failing = if tests {
        red::failing(stdout)
    } else {
        Vec::new()
    };
    let said = if failing.is_empty() {
        "!".to_owned()
    } else {
        failing.join("\n")
    };
    let _ = std::fs::write(marker(world, manifest), said);
}

fn hashed(path: &Path, root: &Path, into: &mut BTreeMap<String, u64>) {
    if path.is_dir() {
        for entry in std::fs::read_dir(path).into_iter().flatten().flatten() {
            hashed(&entry.path(), root, into);
        }
    } else {
        let mut hash = DefaultHasher::new();
        std::fs::read(path).unwrap_or_default().hash(&mut hash);
        let name = path.strip_prefix(root).unwrap_or(path);
        into.insert(name.display().to_string(), hash.finish());
    }
}

// The manifest and source files of the crate at `dir`.
fn files_in(world: &World, dir: &str) -> BTreeMap<String, u64> {
    let mut all = BTreeMap::new();
    let dir = world.root.join(dir);
    hashed(&dir.join("src"), &world.root, &mut all);
    hashed(&dir.join("Cargo.toml"), &world.root, &mut all);
    all
}

// Each manifest and source file of every crate of the tree, so that a mend in a crate another is built on is seen.
fn files(world: &World) -> BTreeMap<String, u64> {
    let mut all = BTreeMap::new();
    for manifest in crates(&world.root, &[]) {
        all.append(&mut files_in(world, &shown(world, &manifest)));
    }
    all
}

// The file the failing test `name` of the crate at `dir` stands in, where its module has one of its own. A test in a module inside a
// source file has none: a change of that file may be the mend, and the run goes.
pub(in crate::rustc) fn files_of(root: &Path, dir: &str, name: &str) -> Vec<String> {
    let mut modules: Vec<&str> = name.split("::").collect();
    modules.pop();
    let path = format!("{dir}/src/{}", modules.join("/"));
    [format!("{path}.rs"), format!("{path}/mod.rs")]
        .into_iter()
        .filter(|f| root.join(f).is_file())
        .collect()
}

// The `make rust-test` line of each crate with failing tests.
fn lines(failing: &BTreeMap<String, Vec<String>>) -> String {
    failing.iter().fold(String::new(), |mut all, (dir, names)| {
        let _ = writeln!(
            all,
            "  timeout 170 make rust-test CRATE={dir} ONLY=\"{}\"",
            names.join(" ")
        );
        all
    })
}

fn logged(
    world: &World,
    hold: &str,
    crates: &[String],
    failing: &BTreeMap<String, Vec<String>>,
    (refused, escaped): (bool, bool),
) {
    let log = log_path_in(&world.root, "", world.root.reader());
    let Some(dir) = log.parent() else { return };
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let task = hold.split(' ').take(2).collect::<Vec<_>>().join(" ");
    let line = json!({"at": now, "task": task, "tree": world.root.display().to_string(),
        "crates": crates, "failing": failing, "refused": refused, "escaped": escaped});
    let _ = std::fs::create_dir_all(dir);
    if let Ok(mut f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(dir.join("cover-runs.jsonl"))
    {
        let _ = writeln!(f, "{line}");
    }
}

fn dirs(world: &World, crates: &[PathBuf]) -> Vec<String> {
    crates.iter().map(|m| shown(world, m)).collect()
}

// The failing tests of `asked` that a run over it could tell nothing new of: a run that took all these crates left them, and no file
// has changed since but theirs.
fn held_back(world: &World, was: &State, asked: &[String]) -> BTreeMap<String, Vec<String>> {
    let mut held = BTreeMap::new();
    let mut now = None;
    for (dir, left) in &was.failing {
        if !asked.contains(dir) || !asked.iter().all(|c| left.with.contains(c)) {
            continue;
        }
        let now = now.get_or_insert_with(|| files(world));
        let tests: BTreeSet<String> = left
            .names
            .iter()
            .flat_map(|n| files_of(&world.root, dir, n))
            .collect();
        let only_tests = now
            .keys()
            .chain(left.files.keys())
            .all(|f| now.get(f) == left.files.get(f) || tests.contains(f));
        if only_tests {
            held.insert(dir.clone(), left.names.clone());
        }
    }
    held
}

// The escape taken, kept in the guard log.
// PROCESS: GUARD_ESCAPE_STATES_REASON.escape_recorded
fn record(why: &str) {
    let _ = karo_os::log::write(&karo_os::log::Entry {
        guard: "rust-cover",
        event: "escaped",
        detail: why,
        rule: "cover-ok",
        context: None,
        input: &serde_json::Value::Null,
        session_name: "",
    });
}

// A refused run's reply. What it turns on - a lower crate's clean run, a passed test - is not the code, so its output is not kept to
// answer the same command again (538 T45: a run freed since was refused from the kept output).
// PROCESS: COVERAGE_FLOOR_FULL.own_lines_own_tests
fn held_off(world: &World, stderr: String) -> Reply {
    own_writes::unkept(world);
    Reply {
        stdout: String::new(),
        stderr,
        code: 1,
    }
}

// Before a coverage run over `crates`: its refusal where it would tell nothing new, else whether the escape let it go, with the last
// run's marks cleared.
pub(in crate::rustc) fn begin(world: &World, crates: &[PathBuf], ok: &str) -> Result<bool, Reply> {
    let mut escaped = false;
    if let Some(hold) = hold(&world.root).filter(|_| !world.no_reuse) {
        let asked = dirs(world, crates);
        let was = state(world, &hold);
        let given = karo_base::escape::enough(ok);
        let held = held_back(world, &was, &asked);
        if !held.is_empty() {
            escaped = given;
            if !escaped {
                logged(world, &hold, &asked, &held, (true, false));
                return Err(held_off(
                    world,
                    format!(
                        "rust-checks: cover not run - these tests failed in the last coverage run, nothing but their own files has \
                         changed since, and no test run has passed them:\n{}Run that until they pass, then ask for coverage again; \
                         the lines the last run listed stand (COVER_OK=\"<reason>\" runs it now)\n",
                        lines(&held)
                    ),
                ));
            }
        }
        let clean = |dir: &str| {
            was.clean
                .get(dir)
                .is_some_and(|f| *f == files_in(world, dir))
        };
        if let Some(stderr) = order::refused(world, &hold, &asked, &clean) {
            escaped = given;
            if !escaped {
                logged(world, &hold, &asked, &BTreeMap::new(), (true, false));
                return Err(held_off(world, stderr));
            }
        }
    }
    for manifest in crates {
        let _ = std::fs::remove_file(marker(world, manifest));
    }
    if escaped {
        record(ok);
    }
    Ok(escaped)
}

// Whether a coverage run of the tree's present hold took a crate.
pub(in crate::rustc) fn covered(world: &World) -> impl Fn(&Path) -> bool + '_ {
    let runs = hold(&world.root).map_or_else(Vec::new, |hold| state(world, &hold).runs);
    move |m| runs.iter().any(|r| r.contains(&shown(world, m)))
}

// After a coverage run that left the crates `clean` of those it took: its state kept, its line logged, and what it says of the order of
// the work.
pub(in crate::rustc) fn ran(
    world: &World,
    crates: &[PathBuf],
    escaped: bool,
    clean: &[PathBuf],
) -> String {
    let asked = dirs(world, crates);
    let mut failing = BTreeMap::new();
    let mut other = false;
    for (manifest, dir) in crates.iter().zip(&asked) {
        if let Ok(said) = std::fs::read_to_string(marker(world, manifest)) {
            other |= said == "!";
            if said != "!" {
                failing.insert(dir.clone(), said.lines().map(str::to_owned).collect());
            }
        }
    }
    let hold = hold(&world.root);
    logged(
        world,
        hold.as_deref().unwrap_or_default(),
        &asked,
        &failing,
        (false, escaped),
    );
    let Some(hold) = hold else {
        return String::new();
    };
    let mut said = String::new();
    if !failing.is_empty() {
        let _ = write!(said, "rust-checks: mend the failing tests and see them pass BEFORE the next coverage run:\n{}", lines(&failing));
    }
    let mut now = state(world, &hold);
    now.runs.push(asked.clone());
    now.failing.retain(|dir, _| !asked.contains(dir));
    now.clean.retain(|dir, _| !asked.contains(dir));
    for dir in dirs(world, clean) {
        let as_ran = files_in(world, &dir);
        now.clean.insert(dir, as_ran);
    }
    if !other && !failing.is_empty() {
        let sources = files(world);
        for (dir, names) in failing {
            let left = Left {
                names,
                with: asked.clone(),
                files: sources.clone(),
            };
            now.failing.insert(dir, left);
        }
    }
    let over = now
        .runs
        .iter()
        .filter(|r| r.iter().any(|c| asked.contains(c)))
        .count();
    if over >= MANY {
        let open = now
            .failing
            .iter()
            .map(|(d, l)| (d.clone(), l.names.clone()))
            .collect();
        let _ = writeln!(said, "rust-checks: this is coverage run {over} of this task over these crates - mend EVERYTHING listed above, failures and lines, before the next one; every test still failing:\n{}", lines(&open));
    }
    save(world, &now);
    said
}

// A test run's passed crates: the failing tests its words took are failing no more.
pub(in crate::rustc) fn passed(world: &World, ends: &[(String, End)]) {
    let Some(hold) = hold(&world.root) else {
        return;
    };
    let mut now = state(world, &hold);
    for (dir, end) in ends {
        // a run of the named tests alone ends as a part, a whole run as passed
        if !matches!(end, End::Passed | End::Part) {
            continue;
        }
        let only = world.only_of(&world.root.join(dir).join("Cargo.toml"));
        if let Some(left) = now.failing.get_mut(dir) {
            left.names
                .retain(|n| !only.is_empty() && !only.iter().any(|w| n.contains(w.as_str())));
        }
    }
    now.failing.retain(|_, left| !left.names.is_empty());
    save(world, &now);
}
