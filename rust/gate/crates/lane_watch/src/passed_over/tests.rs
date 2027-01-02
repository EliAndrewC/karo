use std::fmt::Write as _;
use std::path::Path;

use karo_os::tempdir::TempDir;
use serde_json::json;

use super::past::{Asks, Past};
use super::{cli, cli_in, filed, Reply};

const SINCE: &str = "2026-12-28T00:00:00Z";
const UNTIL: &str = "2026-12-28T10:00:00Z";

// A clone described by its files: those at the stretch's start, the changes after it, each at an hour of the day, and those of today.
#[derive(Default)]
struct Repo {
    first: Vec<(&'static str, String)>,
    later: Vec<(u32, &'static str, Option<String>)>,
    today: Vec<(&'static str, String)>,
    // the files of `first` that were filed otherwise
    filed: Vec<(&'static str, String)>,
    steps: String,
}

fn epoch(hour: u32) -> f64 {
    karo_os::iso::epoch(&format!("2026-12-28T{hour:02}:00:00Z"))
}

impl Repo {
    // every content, its place in the list its id
    fn contents(&self) -> Vec<&String> {
        let later = self.later.iter().filter_map(|(_, _, t)| t.as_ref());
        let filed = self.filed.iter().map(|(_, t)| t);
        let first = self.first.iter().map(|(_, t)| t);
        first.chain(later).chain(filed).collect()
    }
    fn id(&self, text: &String) -> String {
        let at = self.contents().iter().position(|t| *t == text).unwrap();
        format!("{:040}", at + 1)
    }
}

impl Asks for Repo {
    fn git(&self, args: &[&str]) -> Option<String> {
        let last = *args.last().unwrap();
        match args[0] {
            "rev-list" => Some("c1\n".to_owned()),
            "ls-tree" => Some(self.first.iter().fold(String::new(), |mut folded, (p, t)| {
                let _ = writeln!(folded, "100644 blob {}\t{p}", self.id(t));
                folded
            })),
            "log" if args.contains(&"--reverse") => Some(
                self.later
                    .iter()
                    .map(|(h, p, t)| {
                        let id = t.as_ref().map_or_else(|| "0".repeat(40), |t| self.id(t));
                        format!("C {}\n\n:1 1 {} {id} M\t{p}\n", epoch(*h), "0".repeat(40))
                    })
                    .collect(),
            ),
            // the commits that added each file, the newest first: one that stood there, as `filed` has it or as it stands, was filed two
            // days before and moved a day before, and one that came later was filed then
            "log" => {
                let day = 86_400.0;
                let mut all: Vec<(f64, &str, String)> = Vec::new();
                for (p, t) in &self.filed {
                    all.push((epoch(0) - 2.0 * day, p, self.id(t)));
                }
                for (p, t) in &self.first {
                    let was = self.filed.iter().any(|(own, _)| own == p);
                    let days = if was { 1.0 } else { 2.0 };
                    all.push((epoch(0) - days * day, p, self.id(t)));
                }
                for (h, p, t) in &self.later {
                    all.extend(t.as_ref().map(|t| (epoch(*h), *p, self.id(t))));
                }
                // one that stands under a new name came there after its filing
                let moved =
                    |p: &str| p == S3 && self.filed.iter().any(|(own, _)| own.contains("F502"));
                for a in &mut all {
                    a.0 += if moved(a.1) { day } else { 0.0 };
                }
                all.sort_by(|a, b| b.0.total_cmp(&a.0));
                let line =
                    |(at, p, id): &(f64, &str, String)| format!("C {at}\n\n:0 1 0 {id} A\t{p}\n");
                Some(all.iter().map(line).collect())
            }
            "show" if last.ends_with("task-map.tsv") => None,
            _ => Some(self.steps.clone()),
        }
    }
    fn batch(&self, names: String) -> Option<Vec<u8>> {
        let contents = self.contents();
        let of = |name: &str| {
            let today = self.today.iter().find(|(p, _)| name.ends_with(p));
            let by_id = || contents.get(name.parse::<usize>().ok()? - 1).copied();
            today.map(|(_, t)| t).or_else(by_id)
        };
        let said = names.lines().map(|n| {
            of(n).map_or_else(
                || format!("{n} missing\n"),
                |t| format!("{n} blob {}\n{t}\n", t.len()),
            )
        });
        Some(said.collect::<String>().into_bytes())
    }
}

fn task(id: &str, fields: &str, title: &str) -> String {
    format!("---\nid: {id}\ntitle: {title}\ntype: Check\n{fields}---\n")
}

// The session's transcript in `dir`: one message of the GM's, sent before the stretch began.
fn transcript(dir: &Path) {
    let lane = karo_text::names::lane_dir(dir);
    std::fs::create_dir_all(&lane).unwrap();
    let at = dir.join("s.jsonl");
    let said = json!({"type": "user", "origin": {"kind": "human"}, "message": {"content": "S3 can wait. Savings come first."}, "timestamp": "2026-12-27T20:00:00.000Z"});
    std::fs::write(&at, format!("{said}\n")).unwrap();
    let files = json!({at.display().to_string(): {"at": 0}});
    std::fs::write(lane.join("turns.json"), json!({"files": files}).to_string()).unwrap();
}

// `repo` counted over the pool's log of `briefs`, each an hour and what it started.
fn asked(repo: &Repo, briefs: &[(u32, &str)], hold: Option<(&str, &str)>) -> String {
    let dir = TempDir::new("passed-over");
    let log: String = briefs
        .iter()
        .enumerate()
        .map(|(n, (h, d))| {
            let row = json!({"utc": format!("2026-12-28T{h:02}:30:00Z"), "event": "brief", "tree": format!("b{n}"), "detail": d});
            format!("{row}\n")
        })
        .collect();
    std::fs::write(dir.join("builder-pool.log"), log).unwrap();
    transcript(&dir);
    if let Some((name, reason)) = hold {
        let row =
            json!({"tasks": [{"name": name, "reason": reason, "utc": SINCE, "on": ["session"]}]});
        std::fs::write(dir.join("pool-hold.json"), row.to_string()).unwrap();
    }
    let said: Reply = cli_in(&dir, (SINCE, UNTIL), "", repo);
    assert_eq!((said.code, said.stderr.as_str()), (0, ""));
    said.stdout
}

fn number(said: &str) -> &str {
    said.lines().last().unwrap()
}

const S1: &str = "specs/open/standalone-tasks/S1.md";
const S2: &str = "specs/open/standalone-tasks/S2.md";
const S3: &str = "specs/open/standalone-tasks/S3.md";

fn plain() -> Vec<(&'static str, String)> {
    vec![
        (S1, task("S1", "", "small")),
        (S2, task("S2", "", "small too")),
    ]
}

// Catches a weightier task that waits seen by its benefit alone: with none, its title, or the row of the step it takes out, tells it. A
// start before its filing passed nothing over, and with no such task waiting none is bad.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
// SLOW: four whole reports, each from files on the disk
#[test]
fn a_start_is_bad_where_a_weightier_task_stood_free_at_that_moment() {
    let briefs = [(1, "standalone S1"), (4, "standalone S2")];
    let mut repo = Repo {
        first: plain(),
        ..Repo::default()
    };
    let said = asked(&repo, &briefs, None);
    assert_eq!(number(&said), "NUMBER 0.0 WORK 2");
    assert!(
        said.contains("\n0 of the 2 tasks started") && said.contains("\n2 of the 2 tasks open")
    );
    repo.later = vec![(2, S3, Some(task("S3", "", "took 60 minutes on 2026-12-26")))];
    let said = asked(&repo, &briefs, None);
    assert_eq!(number(&said), "NUMBER 50.0 WORK 2");
    let line = "standalone S3: 60 min/day (its title: 60 min over 1.0 days); filed 2026-12-28T02:00:00Z, not started by 2026-12-28T10:00:00Z, 8.0 h of waiting; 1 starts went before it, 1 of them laid to it\n";
    assert!(said.starts_with(line));
    // told by nothing in its text, but by the row of a refused step
    repo.later = vec![(2, S3, Some(task("S3", "", "a step taken out")))];
    repo.steps =
        json!({"steps": [{"task": "S3", "minutes_day": 58.6, "judged": {"verdict": "refuse"}}]})
            .to_string();
    let said = asked(&repo, &briefs, None);
    assert!(said.starts_with("standalone S3: 59 min/day (the refused steps that name it)"));
    // closed again before the second start
    repo.later.push((3, S3, None));
    assert_eq!(number(&asked(&repo, &briefs, None)), "NUMBER 0.0 WORK 2");
}

// Catches a worth found out after the filing not held of the task, the weightiest not named first, and a start that is a repair, or is the
// weightier task itself, counted bad.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn a_start_is_laid_to_the_weightiest_task_alone() {
    let mut repo = Repo {
        first: plain(),
        ..Repo::default()
    };
    repo.first.push((S3, task("S3", "", "a step taken out")));
    repo.first.push((
        "specs/502-x/tasks.md",
        "- [ ] T4 [blocking] stops all\n".to_owned(),
    ));
    repo.today = vec![(
        "open/standalone-tasks/S3.md",
        task("S3", "benefit: 90 min/day, GUESS\n", "a step taken out"),
    )];
    let briefs = [
        (1, "main r7"),
        (2, "standalone S1"),
        (3, "502 T4"),
        (4, "standalone S2"),
        (5, "standalone S3"),
    ];
    let said = asked(&repo, &briefs, None);
    assert_eq!(number(&said), "NUMBER 40.0 WORK 5");
    assert!(said.contains("\nNUMBER 40.0 ± 18.70, with its standard error\n"));
    let lines: Vec<&str> = said.lines().collect();
    assert_eq!(lines[0], "standalone S3: 90 min/day (its benefit, GUESS); filed 2026-12-26T00:00:00Z, started 2026-12-28T05:30:00Z, 53.5 h of waiting; 2 starts went before it, 1 of them laid to it");
    assert_eq!(lines[1], "502 T4: it blocks other work; filed before 2026-12-28T00:00:00Z, started 2026-12-28T03:30:00Z, over 3.5 h of waiting; 1 starts went before it, 1 of them laid to it");
}

// Catches a bad start that was a bug nobody weighed, or a measurement, left unsaid: the number alone would read them as disorder.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn the_bad_starts_that_were_bugs_or_measurements_are_counted_apart() {
    let mut repo = Repo {
        first: plain(),
        ..Repo::default()
    };
    repo.first[0].1 = task("S1", "bugfix: yes\n", "two names are lost");
    // its type is read from its file as it is now
    let typed = task("S2", "", "a count").replace("type: Check", "type: Hook, Measurement");
    repo.today = vec![("open/standalone-tasks/S2.md", typed)];
    repo.first
        .push((S3, task("S3", "benefit: 90 min/day, GUESS\n", "a")));
    let briefs = [(1, "standalone S1"), (4, "standalone S2")];
    let said = asked(&repo, &briefs, None);
    assert_eq!(number(&said), "NUMBER 100.0 WORK 2");
    assert!(said.contains("\n1 of them are bugs with no word of their harm, so one that loses work is not seen as passed over; 1 of the bad starts were such a bug\n1 of the bad starts were measurements, "), "{said}");
}

// Catches a hold of the session's own that makes the figure good, and a task that could not start left unsaid.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
// SLOW: three whole reports, each from the holds and a transcript on the disk
#[test]
fn a_task_that_could_not_start_is_told_apart() {
    let mut repo = Repo {
        first: plain(),
        ..Repo::default()
    };
    repo.first[0].1 = task("S1", "touches: scripts/make/lane.mk\n", "small");
    repo.first.push((
        S3,
        task(
            "S3",
            "touches: scripts/make/lane.mk\nbenefit: 90 min/day, GUESS\n",
            "a",
        ),
    ));
    let briefs = [(1, "standalone S1"), (4, "standalone S2")];
    // free at the first start, its file in that builder's tree at the second
    let said = asked(&repo, &briefs, None);
    assert_eq!(number(&said), "NUMBER 50.0 WORK 2");
    assert!(said.contains("not counted: standalone S3 at 1 starts, a builder held its files\n"));
    // one that cites the GM and a day is the session's own all the same
    let reason = "after the savings the GM 2026-12-27 put first";
    let said = asked(&repo, &briefs, Some(("standalone S3", reason)));
    assert_eq!(number(&said), "NUMBER 50.0 WORK 2");
    assert!(said.contains("h of waiting, held by the session;"));
    let told = format!("said of standalone S3 at 2 starts: held {SINCE} for \"{reason}\": ");
    assert!(said.contains(&told), "{said}");
    let asks = "the GM, 2026-12-27: \"S3 can wait\"";
    let said = asked(&repo, &briefs, Some(("standalone S3", asks)));
    assert_eq!(number(&said), "NUMBER 0.0 WORK 2");
    assert!(said.contains("not counted: standalone S3 at 2 starts, the GM had put it off\n"));
    assert!(
        said.contains("\n1 holds on weighty tasks were asked for by the GM, 0 were not; 0 dates")
    );
    assert!(said.contains(": THE GM ASKED for it at 2026-12-27T20:00:00Z\n"));
}

// Catches a task read as it stands for as it was filed, so that a wait written on it since makes the figure good; one moved to another name, or only
// ever in a feature's list, believed in what was written on it then.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn a_task_is_known_as_it_was_filed() {
    let free = |id: &str| task(id, "", "a");
    let waits = |id: &str| task(id, "waits-on: S4\n", "a");
    let own = "specs/open/features/502-x/tasks/F502.T07.md";
    let repo = Repo {
        first: vec![
            (S1, waits("S1")),
            (S2, waits("S2")),
            (S3, waits("S3")),
            (
                "specs/502-x/tasks.md",
                "- [ ] T4 [waits-on: S4] a\n".to_owned(),
            ),
        ],
        // the first as it was, the third under the name it had
        filed: vec![(S1, free("S1")), (own, free("F502.T07"))],
        ..Repo::default()
    };
    let past = Past::read(&repo, SINCE, UNTIL).unwrap();
    let names = ["standalone S1", "standalone S2", "standalone S3", "502 T4"];
    let names = names.map(str::to_owned);
    assert!(names.iter().all(|n| past.lines[n].contains("waits-on")));
    let old = ["502 T7", "standalone S9"].map(|n| (n.to_owned(), names[2].clone()));
    let moved = old.into();
    let filed = filed(&repo, &past, &moved, &names.each_ref());
    let of = |n: &String| (filed[n].0, filed[n].1.contains("waits-on"));
    let before = Some(epoch(0) - 172_800.0);
    let want = [
        (before, false),
        (before, true),
        (before, false),
        (None, false),
    ];
    assert_eq!(names.each_ref().map(of), want);
    assert_eq!(filed["502 T4"].1, "");
    let none = super::filed(&repo, &past, &moved, &[&names[3]]);
    assert_eq!(none.len(), 1);
}

// Catches a stretch that cannot be read answered with a figure.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn what_cannot_be_read_is_refused_and_never_counted() {
    let dir = TempDir::new("passed-over-refused");
    let at: &Path = &dir;
    let refused = |since: &str, until: &str, why: &str| {
        let said = cli(at, (since, until), UNTIL);
        assert_eq!((said.code, said.stdout.as_str()), (2, ""));
        assert!(said.stderr.contains(why), "{}", said.stderr);
    };
    refused("", "", "is no stretch of time");
    refused(UNTIL, SINCE, "is no stretch of time");
    refused(SINCE, "", "builder-pool.log could not be read");
    std::fs::write(at.join("builder-pool.log"), "").unwrap();
    refused(SINCE, "", "staging could not be read");
    // git's own answer to a name, asked of a directory that is no repository
    assert!(super::Clone(at).batch("x\n".to_owned()).is_none());
}
