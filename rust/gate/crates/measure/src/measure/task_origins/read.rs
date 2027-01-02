// The record the report is made from: each task file `develop` holds, when it was filed and when it ended by git, where it comes from and what
// it follows.
//
// A task's times are those of the commits that first put its file among the open ones and among the closed ones. A commit that adds more
// than [`LISTS`] tasks at once turned lists into files, and is no one's filing or end. A task moved (`moved-from`) has the filing of its old name.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::Path;

use karo_gate_core::checks::git_text;
use karo_gate_core::origin::{self, Origin};
use karo_gate_core::regresses::{self, Target};
use karo_lane_facts::knobs;
use karo_records::features::task_file::HEADER_LINES;
use karo_records::features::task_view::{BUILT_INSIDE, MOVED_FROM, ORIGIN, WITHDRAWN};
use karo_text::py_text::{is_feature_task, is_standalone};
use serde_json::Value;

use super::super::bug_origins::{self, fixes};

// A fault is a recent one, and not one of long standing, where the task that brought it was finished so many days before it was filed at
// most. Of 48 mends with a known cause 32 were filed within 14 days of it, the last months later.
// PROCESS: GUESS
pub const RECENT: i64 = 30;
// PROCESS: GUESS
const LISTS: usize = 300;

// How a task stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum End {
    Open,
    Done,
    // withdrawn, or built inside another
    Apart,
}

// Where a task comes from, as it is counted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum From {
    New,
    Old,
    Recent,
    Unfinished,
    Standard,
    Seam,
    Other,
    Untold,
}

impl From {
    // Each with its words.
    pub const ALL: [(Self, &'static str); 8] = [
        (Self::New, "new work decided on"),
        (Self::Old, "a fault of long standing"),
        (Self::Recent, "a fault a recent task brought in"),
        (Self::Unfinished, "left half done by a task"),
        (Self::Standard, "a standard raised"),
        (Self::Seam, "parts that do not fit together"),
        (Self::Other, "of no grouping here"),
        (Self::Untold, "not told"),
    ];
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Task {
    // its file's name: `S12`, `F529.T14`
    pub id: String,
    pub title: String,
    pub kind: String,
    pub bug: bool,
    pub filed: Option<i64>,
    pub ended: Option<i64>,
    pub end: End,
    // does its file hold the field `origin`, which an older one does not
    pub asked: bool,
    // what its file says of its origin, by that field or by a regression's tag
    pub said: Option<Origin>,
    // the tasks that its file names as what it follows
    pub follows: Vec<String>,
    // does it only split a file past the line bar
    pub split: bool,
}

impl Task {
    // Was it open at `at`? One closed at a time not known was closed before.
    pub fn open_at(&self, at: i64) -> bool {
        let filed = self.filed.is_none_or(|f| f <= at);
        filed && (self.end == End::Open || self.ended.is_some_and(|e| e > at))
    }
}

pub struct Record {
    pub rev: String,
    pub read_to: String,
    pub tasks: Vec<Task>,
    // for each task, the tasks that it follows, and whether it is what they left half done
    causes: HashMap<String, (Vec<String>, bool)>,
    // the bugs whose cause blame knows, and the recent tasks among what brought them
    blamed: HashMap<String, Vec<String>>,
    // the mends that `make bug-origins` answered with a grouping in place of a commit
    pub instead: HashMap<String, Origin>,
    crates: HashMap<String, BTreeSet<String>>,
    // the splits of a file past the line bar, left out of every figure of bugs while the bar is asked at validation
    pub splits: usize,
}

impl Record {
    // The record of the project of `root`.
    pub fn read(root: &Path) -> Result<Self, String> {
        let common = karo_text::layout::common_dir(root).ok_or("this is no git repository")?;
        let develop = karo_project::text("{branches.develop}").to_owned();
        let known = !git_text(root, &["rev-parse", "--verify", "-q", &develop]).is_empty();
        let rev = if known { develop } else { "HEAD".to_owned() };
        let log = "log --reverse --no-renames --diff-filter=A --name-only --format=@@%ct";
        let log: Vec<&str> = log.split(' ').chain([&*rev, "--", "specs/"]).collect();
        let times = times(&git_text(root, &log));
        let fields = format!(
            "^(title|kind|rule|bugfix|regresses|{ORIGIN}|{WITHDRAWN}|{BUILT_INSIDE}|{MOVED_FROM}):"
        );
        let fields = git_text(root, &["grep", "-n", "-E", &fields, &rev, "--", "specs/"]);
        let subject = |sha: &str| git_text(root, &["log", "-1", "--format=%s", sha, "--"]);
        let mut tasks = tasks(&fields, &times, &subject);
        let mut kept = kept(&common.join(bug_origins::DIR));
        let at = knobs::value(&knobs::clone_of(&common), "line-bar-at");
        let later = at.map_or(true, |at| at == "validation");
        let splits = if later {
            set_apart(&mut tasks, &mut kept)
        } else {
            0
        };
        let named = "log --no-merges --since=30.days --name-only --format=@@%s";
        let named: Vec<&str> = named.split(' ').chain([&*rev, "--", "rust/"]).collect();
        let crates = crates(&git_text(root, &named));
        let read_to = bug_origins::last_of(&common.join(bug_origins::DIR));
        let read_to = read_to.map_or_else(|| "no day yet".to_owned(), |p| p.utc);
        let mut record = Self::of((rev, read_to), tasks, (kept, crates));
        record.instead = instead(&common.join(bug_origins::DIR));
        record.splits = splits;
        Ok(record)
    }

    fn of(
        (rev, read_to): (String, String),
        tasks: Vec<Task>,
        (kept, crates): (
            HashMap<String, Vec<String>>,
            HashMap<String, BTreeSet<String>>,
        ),
    ) -> Self {
        let ended: HashMap<&str, i64> = tasks
            .iter()
            .filter_map(|t| Some((t.id.as_str(), t.ended?)))
            .collect();
        let (mut causes, mut blamed) = (HashMap::new(), HashMap::new());
        for task in &tasks {
            let at = |cause: &&String| ended.get(cause.as_str()).copied().zip(task.filed);
            let recent = |cause: &&String| {
                at(cause).is_some_and(|(e, f)| e <= f && f <= e + RECENT * super::DAY)
            };
            // what was finished after the filing did not bring what was filed: the work under the task met another fault, and its origin is not told
            let later = |cause: &&String| at(cause).is_some_and(|(e, f)| e > f);
            let by = kept
                .get(&task.id)
                .filter(|by| by.iter().any(|c| recent(&c)) || !by.iter().any(|c| later(&c)));
            let by: Option<Vec<String>> = by.map(|by| by.iter().filter(recent).cloned().collect());
            if !task.follows.is_empty() {
                let half = matches!(task.said, Some(Origin::Unfinished(_)));
                causes.insert(task.id.clone(), (task.follows.clone(), half));
            } else if let Some(by) = by.as_ref().filter(|by| !by.is_empty() && task.untold()) {
                causes.insert(task.id.clone(), (by.clone(), false));
            }
            if let Some(by) = by.filter(|_| task.bug) {
                blamed.insert(task.id.clone(), by);
            }
        }
        Self {
            rev,
            read_to,
            tasks,
            causes,
            blamed,
            instead: HashMap::new(),
            crates,
            splits: 0,
        }
    }

    // The tasks finished.
    pub fn done(&self) -> impl Iterator<Item = &Task> {
        self.tasks.iter().filter(|t| t.end == End::Done)
    }

    // The tasks filed up to `until` that follow `task`, each with whether it is what `task` left half done.
    pub fn followed(&self, task: &Task, until: i64) -> Vec<(&str, bool)> {
        let follows = |t: &&Task| t.id != task.id && t.filed.is_some_and(|f| f <= until);
        let of = self.tasks.iter().filter(follows).filter_map(|t| {
            let (causes, half) = self.causes.get(&t.id)?;
            causes.contains(&task.id).then_some((t.id.as_str(), *half))
        });
        of.collect()
    }

    // Where `task` comes from: what its file says, and else what blame found.
    pub fn from(&self, task: &Task) -> From {
        match self.origin_of(task) {
            Some(Origin::New) => From::New,
            Some(Origin::Old) => From::Old,
            Some(Origin::Recent(_)) => From::Recent,
            Some(Origin::Unfinished(_)) => From::Unfinished,
            Some(Origin::Standard(_)) => From::Standard,
            Some(Origin::Seam(_)) => From::Seam,
            Some(Origin::Other(_)) => From::Other,
            Some(Origin::Unknown) | None => match self.blamed.get(&task.id) {
                Some(by) if by.is_empty() => From::Old,
                Some(_) => From::Recent,
                None => From::Untold,
            },
        }
    }

    // What the file of `task` says of its origin, and where it leaves that open, the grouping the reader gave in place of a commit.
    pub fn origin_of<'a>(&'a self, task: &'a Task) -> Option<&'a Origin> {
        let read = || self.instead.get(&task.id).filter(|_| task.untold());
        read().or(task.said.as_ref())
    }

    // Was `task` filed as an old fault, which blame lays to a recent task?
    pub fn said_old_and_is_not(&self, task: &Task) -> bool {
        task.said == Some(Origin::Old) && self.blamed.get(&task.id).is_some_and(|by| !by.is_empty())
    }

    // The crates that the commits of `task` changed, or the word for none.
    pub fn crates_of(&self, task: &Task) -> BTreeSet<String> {
        let none = || BTreeSet::from(["no crate".to_owned()]);
        self.crates.get(&task.id).cloned().unwrap_or_else(none)
    }
}

impl Task {
    // Does its file leave its origin open?
    fn untold(&self) -> bool {
        matches!(self.said, None | Some(Origin::Unknown))
    }
}

// The task whose file is at `path`, by the file's name.
fn id_at(path: &str) -> Option<&str> {
    let name = path.rsplit('/').next()?.strip_suffix(".md")?;
    let of_feature = |n: &str| {
        n.strip_prefix('F')
            .and_then(|n| n.split_once('.'))
            .is_some_and(|(_, id)| is_feature_task(id))
    };
    (is_standalone(name) || of_feature(name)).then_some(name)
}

// A task named as `bug_origins` names it, `529 T14`, by its file's name.
fn whole(name: &str) -> String {
    fixes::file_of(name).trim_end_matches(".md").to_owned()
}

// The task that `target`, named in the file of `own`, is.
fn named(target: &Target, own: &str, subject: &dyn Fn(&str) -> String) -> Vec<String> {
    match target {
        Target::Commit(sha) => fixes::tasks_of(&subject(sha))
            .iter()
            .map(|t| whole(t))
            .collect(),
        Target::Task(_, id) if is_standalone(id) => vec![id.clone()],
        Target::Task(Some(feature), id) => vec![format!("F{feature}.{id}")],
        Target::Task(None, id) => own
            .split_once('.')
            .map(|(f, _)| format!("{f}.{id}"))
            .into_iter()
            .collect(),
    }
}

// When each task was filed and when it was closed, by the log of the files added.
fn times(log: &str) -> HashMap<String, (Option<i64>, Option<i64>)> {
    let mut commits: Vec<(i64, Vec<&str>)> = Vec::new();
    for line in log.lines().filter(|l| !l.is_empty()) {
        if let Some(at) = line.strip_prefix("@@") {
            commits.push((at.parse().unwrap_or(0), Vec::new()));
        } else if let Some((_, paths)) = commits.last_mut() {
            paths.extend(id_at(line).map(|_| line));
        }
    }
    commits.sort_by_key(|(at, _)| *at);
    let mut out: HashMap<String, (Option<i64>, Option<i64>)> = HashMap::new();
    for (at, paths) in commits {
        let at = Some(at).filter(|_| paths.len() <= LISTS);
        for path in paths {
            let closed = path.contains("/closed/");
            let id = id_at(path).unwrap_or_default().to_owned();
            let ended = at.filter(|_| closed);
            out.entry(id)
                // one closed at first sight of it has the one commit for both
                .and_modify(|(_, end)| *end = if closed { end.or(ended) } else { None })
                .or_insert((at, ended));
        }
    }
    out
}

// The tasks, from the lines of their headers that `git grep -n` found: `<rev>:<path>:<line>:<field>: <value>`.
fn tasks(
    fields: &str,
    times: &HashMap<String, (Option<i64>, Option<i64>)>,
    subject: &dyn Fn(&str) -> String,
) -> Vec<Task> {
    let mut all: BTreeMap<String, (bool, HashMap<&str, &str>)> = BTreeMap::new();
    for line in fields.lines() {
        let mut parts = line.splitn(5, ':');
        let mut next = || parts.next().unwrap_or_default();
        let (_, path, at, key, value) = (next(), next(), next(), next(), next());
        let Some(id) = id_at(path).filter(|_| at.parse::<usize>().is_ok_and(|n| n <= HEADER_LINES))
        else {
            continue;
        };
        let (closed, own) = all.entry(id.to_owned()).or_default();
        *closed = path.contains("/closed/");
        let value = karo_records::features::task_file::unquoted(value.trim());
        own.entry(key).or_insert(value);
    }
    let task = |(id, (closed, own)): (String, (bool, HashMap<&str, &str>))| {
        let of = |key: &str| own.get(key).copied();
        let (mut filed, ended) = times.get(&id).copied().unwrap_or_default();
        if let Some(old) = of(MOVED_FROM) {
            filed = old
                .split_whitespace()
                .next()
                .and_then(|old| times.get(old)?.0);
        }
        let end = match (closed, of(WITHDRAWN).or(of(BUILT_INSIDE))) {
            (false, _) => End::Open,
            (true, None) => End::Done,
            (true, Some(_)) => End::Apart,
        };
        let cause = of("regresses").and_then(|r| regresses::parse(r).ok());
        let said = of(ORIGIN).and_then(|o| origin::parse(o).ok());
        let said = said.or_else(|| cause.map(Origin::Recent));
        let follows = match &said {
            Some(Origin::Recent(t) | Origin::Unfinished(t)) => named(t, &id, subject),
            _ => Vec::new(),
        };
        Task {
            title: of("title").unwrap_or_default().chars().take(80).collect(),
            kind: of("kind").unwrap_or("no kind").to_owned(),
            bug: of("bugfix").is_some(),
            asked: of(ORIGIN).is_some(),
            ended: ended.filter(|_| closed),
            id,
            filed,
            end,
            said,
            follows,
            split: splits(
                of("title").unwrap_or_default(),
                of("rule").unwrap_or_default(),
            ),
        }
    };
    all.into_iter().map(task).collect()
}

// Whether a task of this title and `rule` field only splits a file past the line bar.
fn splits(title: &str, rule: &str) -> bool {
    let has = |words: &str| title.contains(words);
    // both ways a title has named the bar
    let bar = has("1,000-line bar") || has("bar of 1,000");
    rule.contains("FILE_LINE_CAP.split_into_directory")
        || (bar && (has("split") || has("past the")))
        || (has("check file-scale") && has(" red"))
}

// The splits of `tasks` made no bugs and no follow-ups of any task, with what blame kept of them; how many were filed as bugs. A file past
// a bar that is asked only at validation is no fault before it.
// PROCESS: FILE_LINE_CAP.place_is_a_setting
fn set_apart(tasks: &mut [Task], kept: &mut HashMap<String, Vec<String>>) -> usize {
    let mut bugs = 0;
    for task in tasks.iter_mut().filter(|t| t.split) {
        bugs += usize::from(task.bug);
        task.bug = false;
        task.follows.clear();
        kept.remove(&task.id);
    }
    bugs
}

// What `make bug-origins` kept under `home`: for each mend, the tasks that brought its bug, none where it cannot tell.
fn kept(home: &Path) -> HashMap<String, Vec<String>> {
    let mut out = HashMap::new();
    for mend in mends(home) {
        let brought = mend["brought_by"].as_array().into_iter().flatten();
        let subjects: Vec<&str> = brought.filter_map(|b| b["subject"].as_str()).collect();
        if let Some(task) = mend["task"].as_str().filter(|_| !subjects.is_empty()) {
            let by = subjects.iter().flat_map(|s| fixes::tasks_of(s));
            out.insert(whole(task), by.map(|t| whole(&t)).collect());
        }
    }
    out
}

// The mends it answered with a grouping in place of a commit.
fn instead(home: &Path) -> HashMap<String, Origin> {
    mends(home)
        .iter()
        .filter_map(|mend| {
            let said = origin::instead_of_a_commit(mend["instead"].as_str()?)?;
            Some((whole(mend["task"].as_str()?), said))
        })
        .collect()
}

// The record of each mend kept under `home`.
fn mends(home: &Path) -> Vec<Value> {
    let under = |dir: &Path| {
        std::fs::read_dir(dir)
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.path())
    };
    under(home)
        .flat_map(|day| under(&day).collect::<Vec<_>>())
        .filter_map(|path| serde_json::from_str(&std::fs::read_to_string(path).ok()?).ok())
        .collect()
}

// The crates each task's commits changed, by the log of the files under `rust/`.
fn crates(log: &str) -> HashMap<String, BTreeSet<String>> {
    let (mut out, mut of) = (HashMap::<String, BTreeSet<String>>::new(), Vec::new());
    for line in log.lines() {
        if let Some(subject) = line.strip_prefix("@@") {
            of = fixes::tasks_of(subject).iter().map(|t| whole(t)).collect();
        } else if let Some((krate, _)) = line.split_once("/src/") {
            for task in &of {
                out.entry(task.clone())
                    .or_default()
                    .insert(krate.to_owned());
            }
        }
    }
    out
}

#[cfg(test)]
pub mod tests {
    use super::*;

    // A record of `tasks`, with what blame kept.
    pub fn record(tasks: Vec<Task>, kept: &[(&str, &[&str])]) -> Record {
        let list = |by: &&[&str]| by.iter().map(|b| (*b).to_owned()).collect();
        let kept = kept
            .iter()
            .map(|(id, by)| ((*id).to_owned(), list(by)))
            .collect();
        let crates = HashMap::from([("S1".to_owned(), BTreeSet::from(["rust/a".to_owned()]))]);
        Record::of(
            ("develop".to_owned(), "a day".to_owned()),
            tasks,
            (kept, crates),
        )
    }

    // The header lines of some files as git greps them, and when each was added.
    pub fn read_of(fields: &str, log: &str) -> Vec<Task> {
        tasks(fields, &times(log), &|sha| format!("F529.T14: {sha}"))
    }

    // Catches a feature's close taken for its tasks' end, a list turned into files taken for a day of filings, a moved task filed anew, and
    // a body's line read as the header's.
    // Asserts NEW_TASKS_COUNTED_BY_KIND.kinds_apart.
    #[test]
    fn a_task_s_times_are_its_own_filing_and_end() {
        let turned: String = (0..=LISTS)
            .map(|n| format!("specs/open/standalone-tasks/S{}.md\n", n + 100))
            .collect();
        let log = format!(
            "@@50\n\nspecs/closed/features/5-x/tasks/F5.T1.md\n@@10\n\nspecs/open/features/5-x/tasks/F5.T1.md\nspecs/open/features/5-x/tasks/F5.T2.md\nspecs/open/features/5-x/plan.md\n@@20\n\nspecs/open/features/5-x/tasks/closed/F5.T1.md\n@@30\n\n{turned}@@40\n\nspecs/open/standalone-tasks/S9.md\n"
        );
        let fields = "develop:specs/closed/features/5-x/tasks/F5.T1.md:3:title: 'one: and more'\n\
             develop:specs/closed/features/5-x/tasks/F5.T1.md:4:bugfix: yes\n\
             develop:specs/closed/features/5-x/tasks/F5.T1.md:30:bugfix: no\n\
             develop:specs/open/standalone-tasks/S9.md:3:moved-from: F5.T2\n\
             develop:specs/open/standalone-tasks/S9.md:4:origin: unfinished F5.T1\n\
             develop:specs/open/standalone-tasks/S9.md:5:regresses: abc1234\n\
             develop:specs/open/standalone-tasks/S9.md:99:withdrawn: no\n\
             develop:specs/open/standalone-tasks/S100.md:3:title: turned\n\
             develop:specs/closed/standalone-tasks/S100.md:4:regresses: abc1234\n\
             develop:specs/closed/standalone-tasks/S100.md:5:withdrawn: a copy\n\
             develop:specs/open/features/5-x/plan.md:3:title: a plan\n";
        let all = read_of(fields, &log);
        let of = |id: &str| all.iter().find(|t| t.id == id).unwrap();
        assert_eq!(all.len(), 3);
        let one = of("F5.T1");
        assert_eq!(
            (one.filed, one.ended, one.end, one.bug),
            (Some(10), Some(20), End::Done, true)
        );
        assert_eq!(one.title, "one: and more");
        assert_eq!((of("S9").filed, of("S9").end), (Some(10), End::Open));
        assert_eq!(of("S9").follows, ["F5.T1"]);
        assert!(matches!(of("S9").said, Some(Origin::Unfinished(_))));
        assert!(of("S9").asked && !one.asked);
        assert_eq!(of("S100").filed, None);
        assert_eq!(of("S100").end, End::Apart);
        assert_eq!(of("S100").follows, ["F529.T14"]);
        assert!(!one.open_at(20) && one.open_at(19));
    }

    // Would catch a split of a long file counted as a bug or a follow-up, and a fault of the check itself left out with the splits.
    // Asserts FILE_LINE_CAP.place_is_a_setting.
    #[test]
    fn a_split_of_a_long_file_is_no_bug_while_the_bar_is_asked_at_validation() {
        let of = |id: &str, title: &str, rule: &str| {
            let at = format!("develop:specs/open/standalone-tasks/{id}.md");
            format!("{at}:3:title: {title}\n{at}:4:bugfix: yes\n{at}:5:origin: unfinished S1\n{at}:6:rule: {rule}\n")
        };
        let fields = of(
            "S2",
            "split a.rs, 1,008 lines, past the 1,000-line bar",
            "none",
        ) + &of("S3", "check file-scale is red on b.rs", "none")
            + &of(
                "S4",
                "c.rs is long",
                "serves FILE_LINE_CAP.split_into_directory",
            )
            + &of(
                "S5",
                "check file-scale reads no .pl file",
                "serves FILE_LINE_CAP.over_bar_refused",
            )
            + &of("S6", "d.sh is split: five over the bar of 1,000", "none")
            + &of("S7", "e.sh is past the bar of 1,000 lines", "none")
            + &of("S8", "the bar of 1,000 is read off by one", "none");
        let mut all = read_of(&fields, "");
        let mut kept = HashMap::from(["S2", "S5"].map(|id| (id.to_owned(), vec!["S1".to_owned()])));
        assert_eq!(set_apart(&mut all, &mut kept), 5);
        let bugs: Vec<&str> = all
            .iter()
            .filter(|t| t.bug)
            .map(|t| t.id.as_str())
            .collect();
        assert_eq!(bugs, ["S5", "S8"]);
        assert_eq!(all.iter().filter(|t| t.follows.is_empty()).count(), 5);
        assert_eq!(kept.into_keys().collect::<Vec<_>>(), ["S5"]);
    }

    // Catches a follow-up's task read under another name than its file's, so that it is counted for nobody.
    // Asserts NEW_TASKS_COUNTED_BY_KIND.kinds_apart.
    #[test]
    fn what_a_task_follows_is_named_by_its_file() {
        let of = |given: &str, own: &str| {
            named(&regresses::parse(given).unwrap(), own, &|_| {
                "S3 and S4: x".to_owned()
            })
        };
        assert_eq!(of("529 T14", "S1"), ["F529.T14"]);
        assert_eq!(of("S7", "F5.T1"), ["S7"]);
        assert_eq!(of("T2", "F5.T1"), ["F5.T2"]);
        assert_eq!(of("abc1234", "S1"), ["S3", "S4"]);
        assert!(of("T2", "S1").is_empty());
        let by = crates("@@S1: a\n\nrust/gate/crates/plan/src/a.rs\nrust/README\n@@a word: b\n\nrust/x/src/b.rs\n");
        assert_eq!(
            by,
            HashMap::from([(
                "S1".to_owned(),
                BTreeSet::from(["rust/gate/crates/plan".to_owned()])
            )])
        );
    }
}
