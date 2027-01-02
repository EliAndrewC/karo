// The other project's starts, its command a script that takes one more tree of its pool and says so.

use std::path::{Path, PathBuf};
use std::sync::Mutex;

use karo_lane::pair;
use karo_os::tempdir::TempDir;
use karo_text::builder_pool::{self, Tree};

use super::super::several::{fill, Filled, NO_PICK};
use super::super::tests::run_list;
use super::{started, Other};
use crate::dispatch::builder::SHELL;
use crate::log;

const NOW: &str = "2026-12-31T05:00:00Z";

struct Two {
    dir: TempDir,
    f: PathBuf,
    o: PathBuf,
}

fn pool(common: &Path, held: usize) {
    let trees: Vec<Tree> = (1..=6)
        .map(|n| Tree {
            tree: common.with_file_name(format!("b{n}")),
            feature: if n <= held { "900" } else { "" }.to_owned(),
            tasks: (n <= held).then(|| format!("T{n}")).into_iter().collect(),
            since: String::new(),
        })
        .collect();
    builder_pool::write(common, &trees).unwrap();
}

// The factory with `held.0` builders at work and the other project with `held.1`, `count` allowed for both and no light one.
fn two(tag: &str, held: (usize, usize), count: usize) -> Two {
    // neither folder is a repository, which the git in memory answers with no process started
    let dir = karo_gate_core::ci::fixtures::no_repo(tag);
    let put = |at: &str, text: &str| {
        let at = dir.path().join(at);
        std::fs::create_dir_all(at.parent().unwrap()).unwrap();
        std::fs::write(at, text).unwrap();
    };
    let row = |n: &str| {
        let at = dir.path().join(n);
        format!(
            "[projects.{n}]\npath = \"{}\"\nfolder = \"{n}\"\n",
            at.display()
        )
    };
    let list = format!(
        "shared = \"/host\"\nfactory = \"f\"\nother = \"o\"\n{}{}",
        row("f"),
        row("o")
    );
    put("f/.settings/project/projects.toml", &list);
    put(
        "f/.settings/switches.toml",
        &format!("[builders]\nstate = \"{count}\"\n[builders-light]\nstate = \"0\"\n"),
    );
    let [f, o] = ["f", "o"].map(|n| dir.path().join(n).join(".git"));
    for common in [&f, &o] {
        let home = karo_text::layout::Layout::from_common(common).coordinator();
        std::fs::create_dir_all(home).unwrap();
        std::fs::create_dir_all(common).unwrap();
    }
    run_list(&f, &["900 T1"], "2026-12-31T04:00:00Z");
    pool(&f, held.0);
    pool(&o, held.1);
    Two { dir, f, o }
}

// The factory's records with 4 builders and `count` light ones.
fn lights(w: &Two, count: usize) {
    let at = w.dir.path().join("f/.settings/switches.toml");
    let set = format!("[builders]\nstate = \"4\"\n[builders-light]\nstate = \"{count}\"\n");
    std::fs::write(at, set).unwrap();
}

impl Two {
    // The program run in the shell's place: each run is noted, then `does`.
    fn script(&self, does: &str) -> String {
        let at = self.dir.path().join("sh");
        let text = format!(
            "#!/bin/sh\necho \"$PWD $2 $LANE_RUN_UNDER_WAY\" >> {}/asked\n{does}\n",
            self.dir.path().display()
        );
        karo_gate_core::write_executable(&at, &text);
        at.to_string_lossy().into_owned()
    }

    // The words that take one more tree for the other project.
    fn takes(&self) -> String {
        let d = self.dir.path().display();
        let at = self.o.join(builder_pool::FILE);
        // the registry with each number of trees held, which the script puts in place
        let now = self.at_work();
        for n in 0..=6 {
            pool(&self.o, n);
            std::fs::copy(&at, self.dir.path().join(format!("held-{n}"))).unwrap();
        }
        pool(&self.o, now);
        let at = at.display();
        format!("n=$(wc -l < {d}/asked); n=$((n + 0)); cp {d}/held-$n {d}/next; mv {d}/next {at}; echo 'run-handout: started 1: no more'")
    }

    fn asked(&self) -> Vec<String> {
        let text = std::fs::read_to_string(self.dir.path().join("asked")).unwrap_or_default();
        text.lines().map(str::to_owned).collect()
    }

    fn at_work(&self) -> usize {
        super::at_work_in(&self.o)
    }

    // One sweep at `now`, the factory's own queue giving what `pick` gives.
    fn sweep(&self, does: &str, now: &str, pick: super::super::Picker<'_>) -> Filled {
        let sh = self.script(does);
        let env = move |k: &str| (k == SHELL).then(|| sh.clone());
        let pair = pair::of(&self.f);
        let other = Other::of(&self.f, pair, &env, (now, 60.0), &|| false);
        assert!(other.is_some());
        fill(&self.f, &env, (now, 60.0), &|b, _| pick(b), (9, other))
    }
}

// Asserts POOL_TREES_KEPT_BUSY.two_projects_one_scheduler.
// Catches places left empty while the other project has work, and builders past the one count of both.
// SLOW: each start is a real shell of the other project
#[test]
fn a_factory_with_nothing_ready_gives_its_places_to_the_other_project_up_to_the_one_count() {
    let w = two("other-fills", (2, 0), 4);
    let got = w.sweep(&w.takes(), NOW, &|_| None);
    assert_eq!((w.at_work(), got.why.as_str()), (2, NO_PICK));
    let asked = w.asked();
    let home = karo_text::layout::Layout::from_common(&w.o).coordinator();
    assert_eq!(asked.len(), 2);
    assert!(
        asked[0].starts_with(&format!("{} make ", home.display()))
            && asked[0].contains(" run-handout 0")
    );
    // what each printed is cleared away
    let left = std::fs::read_dir(w.f.join(log::DIR)).unwrap();
    let left: Vec<_> = left.flatten().collect();
    assert!(!format!("{left:?}").contains(".out\""), "{left:?}");
}

// Asserts POOL_TREES_KEPT_BUSY.two_projects_one_scheduler.
// Catches a place left empty at a tie, where the factory looks first and finds nothing.
// SLOW: each start is a real shell of the other project
#[test]
fn a_place_the_factory_finds_nothing_for_at_a_tie_goes_to_the_other_project() {
    let w = two("other-fills-tie", (1, 1), 3);
    let got = w.sweep(&w.takes(), NOW, &|_| None);
    assert_eq!((w.at_work(), got.why.as_str()), (2, NO_PICK));
}

// Asserts POOL_TREES_KEPT_BUSY.two_projects_one_scheduler.
// Catches the factory filling every place while the other project, with fewer at work, has tasks ready.
#[test]
fn a_free_place_goes_first_to_the_project_with_fewer_at_work() {
    // one place, so one start: at each the sweep looks over every process of the machine
    let w = two("other-turn", (1, 0), 2);
    let seen = Mutex::new(Vec::new());
    let _ = w.sweep(&w.takes(), NOW, &|_| {
        seen.lock().unwrap().push(w.at_work());
        None
    });
    // the factory is asked with the other project's start made
    assert_eq!(seen.lock().unwrap().first(), Some(&1));
}

// Asserts POOL_TREES_KEPT_BUSY.two_projects_one_scheduler.
// Catches a sweep whose starts are this project's own places alone: with one place that comes free again after each start, a pair of
// projects starts twice, and a project in no pair has its own places alone.
// SLOW: each start is a real shell of the other project
#[test]
fn the_other_project_s_places_are_among_the_sweep_s_starts() {
    let w = two("other-theirs", (0, 0), 1);
    let records = w.dir.path().join("f/.settings/switches.toml");
    let set = "[run-dispatch]\nstate = \"runner\"\n[builders]\nstate = \"1\"\n[builders-light]\nstate = \"0\"\n";
    std::fs::write(records, set).unwrap();
    let mut trees = builder_pool::read(&w.f);
    trees.truncate(1);
    builder_pool::write(&w.f, &trees).unwrap();
    // each builder started there has handed in by the time its start ends, so that no tree is held
    let sh = w.script("echo 'run-handout: started 1: no more'");
    let env = |k: &str| (k == SHELL).then(|| sh.clone());
    let _ = super::super::handouts_until(&w.f, &env, NOW, &|| false);
    assert_eq!(w.asked().len(), 2);
    assert_eq!([true, false].map(|p| super::super::theirs(p, 4)), [4, 0]);
}

// Asserts POOL_TREES_KEPT_BUSY.two_projects_one_scheduler.
// Catches a tie that gives the other project the first place, and the other project's own sweep starting the factory's builders.
#[test]
fn a_tie_is_the_factory_s_whose_sweep_alone_starts_both() {
    let level = two("other-tie", (1, 1), 6);
    let sh = |_: &str| Some("sh".to_owned());
    let other = Other::of(
        &level.f,
        pair::of(&level.f),
        &sh,
        (NOW, 60.0),
        &bool::default,
    );
    assert!(!other.unwrap().first());
    // a test that names no shell starts nothing there
    let none = |_: &str| None;
    let other = Other::of(
        &level.f,
        pair::of(&level.f),
        &none,
        (NOW, 60.0),
        &bool::default,
    );
    assert!(other.is_none());
    let pair = pair::of(&level.f);
    let theirs = Other::of(&level.o, pair, &sh, (NOW, 60.0), &bool::default);
    assert!(theirs.is_none());
}

// Asserts POOL_TREES_KEPT_BUSY.two_projects_one_scheduler.
// Catches the other project's whole queue ranked at every poll, and one with nothing ready holding the factory's own picks.
#[test]
fn a_project_with_nothing_ready_is_left_alone_a_while_and_the_factory_picks_on() {
    let picks = Mutex::new(0);
    let asked = nothing_ready_then("2026-12-31T05:00:30Z", &|_| {
        *picks.lock().unwrap() += 1;
        None
    });
    assert_eq!((asked, *picks.lock().unwrap()), (1, 2));
}

// Asserts POOL_TREES_KEPT_BUSY.two_projects_one_scheduler.
#[test]
fn a_project_with_nothing_ready_is_asked_again_once_a_minute_is_past() {
    let asked = nothing_ready_then("2026-12-31T05:01:01Z", &|_| None);
    assert_eq!(asked, 2);
}

// How often the other project is asked by a sweep that finds it with nothing ready and one `later`.
fn nothing_ready_then(later: &str, pick: super::super::Picker<'_>) -> usize {
    let w = two("other-dry", (2, 0), 4);
    for now in [NOW, later] {
        let _ = w.sweep("echo 'run-handout: started 0: no pick'", now, pick);
    }
    w.asked().len()
}

// Asserts POOL_TREES_KEPT_BUSY.two_projects_one_scheduler.
#[test]
fn a_full_count_asks_the_other_project_nothing() {
    let w = two("other-full", (4, 0), 4);
    let _ = w.sweep("echo 'run-handout: started 0: no pick'", NOW, &|_| None);
    assert!(w.asked().is_empty());
}

// Asserts POOL_TREES_KEPT_BUSY.two_projects_one_scheduler.
// Catches a running build with no such command, or a broken one, leaving the other project's queue standing with nobody told.
#[test]
fn a_command_that_gives_no_answer_is_said_once() {
    let w = two("other-mute", (1, 0), 4);
    for now in [NOW, "2026-12-31T05:02:00Z"] {
        let _ = w.sweep("echo 'make: no rule'; exit 2", now, &|_| None);
    }
    let lines = log::read(&w.f);
    let said: Vec<_> = lines.iter().filter_map(|l| l["line"].as_str()).collect();
    assert_eq!((w.asked().len(), said.len()), (2, 1));
    assert!(said[0].contains("other project worked, o") && said[0].contains("make: no rule"));
    // nor is one whose shell does not start
    let env = |k: &str| (k == SHELL).then(|| "/nowhere/sh".to_owned());
    let mut other = Other::of(
        &w.f,
        pair::of(&w.f),
        &env,
        ("2026-12-31T05:09:00Z", 60.0),
        &|| false,
    )
    .unwrap();
    assert!(!other.start(0) && other.under_way() == 0);
    assert_eq!(started("run-handout: started 2: x\nlane: up\n"), Some(2));
    assert_eq!(
        [started(""), started("run-handout: started x")],
        [None, None]
    );
}

// Asserts POOL_TREES_KEPT_BUSY.two_projects_one_scheduler.
// Catches the command answering in words its asker does not read, in a project whose runner starts no builders.
#[test]
fn the_command_says_how_many_it_started_and_why_no_more() {
    let dir = TempDir::new("other-one");
    let common = dir.path().join(".git");
    std::fs::create_dir_all(&common).unwrap();
    let said = super::one(&common, &|_| None, NOW);
    assert_eq!(started(&said), Some(0));
    assert!(said.contains("run-dispatch"), "{said}");
}

// Asserts POOL_TREES_KEPT_BUSY.two_projects_one_scheduler.
// Catches a start that hangs in the other project holding the factory's own starts for good.
#[test]
fn a_start_past_its_time_is_ended() {
    let w = two("other-hung", (1, 0), 4);
    let sh = w.script("exec sleep 60");
    let env = |k: &str| (k == SHELL).then(|| sh.clone());
    let mut other = Other::of(&w.f, pair::of(&w.f), &env, (NOW, 60.0), &|| false).unwrap();
    let mut start = other.asked(0, false).unwrap();
    let pid = start.child.id();
    let past = super::START_S + std::time::Duration::from_secs(1);
    start.began = start.began.checked_sub(past).unwrap();
    other.starts.push(start);
    other.wait();
    assert!(!Path::new(&format!("/proc/{pid}")).exists() && other.under_way() == 0);
    // a runner that stops asks for no more
    let stops = Other::of(
        &w.f,
        pair::of(&w.f),
        &env,
        ("2026-12-31T05:09:00Z", 60.0),
        &|| true,
    );
    assert!(!stops.unwrap().start(0));
}

// Asserts POOL_TREES_KEPT_BUSY.two_projects_one_scheduler.
// Catches a pause of the factory's pool leaving the other project's builders to start, in the places the factory frees.
#[test]
fn a_pause_of_the_factory_s_pool_holds_the_other_project_s_starts() {
    let w = two("other-paused", (2, 0), 4);
    let pause = karo_lane::pool_hold::Pause {
        start: Vec::new(),
        one_by_one: false,
        reason: "the GM stopped the run".to_owned(),
        utc: NOW.to_owned(),
        soft_cap: None,
    };
    karo_lane::pool_hold::pause_as(&w.f, &pause).unwrap();
    let sh = w.script(&w.takes());
    let env = |k: &str| (k == SHELL).then(|| sh.clone());
    let mut other = Other::of(&w.f, pair::of(&w.f), &env, (NOW, 60.0), &|| false).unwrap();
    assert!(!other.start(0) && w.asked().is_empty());
    // lifted, the same place is filled
    let _ = karo_lane::pool_hold::resume(&w.f);
    assert!(other.start(0));
    other.wait();
    assert_eq!((w.asked().len(), w.at_work()), (1, 1));
}

// Asserts POOL_TREES_KEPT_BUSY.two_projects_one_scheduler.
// Catches the other project's light tasks left waiting for a Rust place of the factory's while light places stand empty.
#[test]
fn a_light_place_is_offered_to_the_other_project_while_every_rust_place_is_full() {
    let w = two("other-light", (4, 0), 4);
    lights(&w, 1);
    let light = Tree {
        tree: w.dir.path().join("o/.worktrees/light1"),
        feature: "900".to_owned(),
        tasks: vec!["T9".to_owned()],
        since: String::new(),
    };
    let next = w.dir.path().join("lit");
    std::fs::create_dir_all(&next).unwrap();
    builder_pool::write(&next, &[light]).unwrap();
    let does = format!(
        "mv {} {}; echo 'run-handout: started 1: no more'",
        next.join(builder_pool::FILE).display(),
        w.o.join(builder_pool::FILE).display()
    );
    let _ = w.sweep(&does, NOW, &|_| None);
    // the one light place is taken, and nothing more asked
    assert_eq!((w.asked().len(), w.at_work()), (1, 0));
}

// Asserts POOL_TREES_KEPT_BUSY.two_projects_one_scheduler.
// Catches the other project, asked for a light place and having none ready, passed over when a Rust place frees a moment later.
#[test]
fn an_empty_answer_for_a_light_place_leaves_the_next_rust_place_to_be_offered() {
    let w = two("other-rest", (4, 0), 4);
    lights(&w, 1);
    let sh = w.script("echo 'run-handout: started 0: no pick'");
    let env = |k: &str| (k == SHELL).then(|| sh.clone());
    // the factory's builders at work, the time, and how often the other project has been asked by then
    let asks = [
        (4, "00", 1),
        (4, "10", 1),
        (3, "20", 2),
        (3, "30", 2),
        (4, "40", 2),
    ];
    for (held, secs, asked) in asks {
        pool(&w.f, held);
        let now = format!("2026-12-31T05:00:{secs}Z");
        let mut other =
            Other::of(&w.f, pair::of(&w.f), &env, (now.as_str(), 60.0), &|| false).unwrap();
        assert!(!other.start(0));
        other.wait();
        assert_eq!(w.asked().len(), asked, "{now}");
    }
}

// Asserts POOL_TREES_KEPT_BUSY.two_projects_one_scheduler.
// Catches the other project's queue standing, with no runner to start its builders, while the factory's is stopped or wound down; and two
// schedulers at once while it works, or builders started under a pause of both.
#[test]
fn the_other_project_s_runner_starts_its_own_builders_while_the_factory_s_cannot() {
    use karo_lane::lane_hold::{self, Hold};
    let w = two("other-alone", (0, 0), 4);
    let set = "[run-dispatch]\nstate = \"runner\"\n";
    std::fs::write(w.dir.path().join("f/.settings/switches.toml"), set).unwrap();
    let pair = pair::of(&w.f);
    let left_to_factory = |c: &Path| super::scheduled_in(c, pair.as_ref(), &|_| None);
    // no runner of the factory's lives
    assert!(!left_to_factory(&w.o));
    let lock = crate::check_lock::lock_path(&w.f);
    std::fs::create_dir_all(lock.parent().unwrap()).unwrap();
    let held = karo_os::tool::flock_within(&lock, 1.0).unwrap().unwrap();
    std::fs::write(&lock, std::process::id().to_string()).unwrap();
    assert!(left_to_factory(&w.o) && !left_to_factory(&w.f));
    let hold = |wind_down: bool| Hold {
        utc: NOW.to_owned(),
        reason: "a hand landing".to_owned(),
        who: "t".to_owned(),
        wind_down,
    };
    lane_hold::write(&w.f, &hold(false)).unwrap();
    assert!(left_to_factory(&w.o), "a plain hold stops no builder");
    lane_hold::write(&w.f, &hold(true)).unwrap();
    assert!(!left_to_factory(&w.o));
    // a pause holds both, whether or not the factory's runner lives
    let pause = karo_lane::pool_hold::Pause {
        start: Vec::new(),
        one_by_one: false,
        reason: "the GM stopped the run".to_owned(),
        utc: NOW.to_owned(),
        soft_cap: None,
    };
    karo_lane::pool_hold::pause_as(&w.f, &pause).unwrap();
    assert!(left_to_factory(&w.o));
    karo_os::tool::flock_released(&held);
    assert!(left_to_factory(&w.o));
    // and a project in no pair is its own runner's
    assert!(!super::scheduled(
        &w.dir.path().join("s/.git"),
        &karo_text::env::opt
    ));
}

// Asserts POOL_TREES_KEPT_BUSY.two_projects_one_scheduler.
// Catches a start that hangs in the other project keeping the factory's promotion runner from its stop or its newer build for ten minutes,
// and a stop at once of that runner, which ends its process group, ending the other project's start with it.
// SLOW: a real process of the other project is started and left
#[test]
fn a_start_that_hangs_over_there_keeps_no_stop_of_the_factory_s_runner_waiting() {
    let w = two("other-stop", (1, 0), 4);
    let sh = w.script("exec sleep 1200");
    let env = |k: &str| (k == SHELL).then(|| sh.clone());
    // the stop is asked once the start is under way
    let looks = std::cell::Cell::new(0);
    let stopping = || looks.replace(looks.get() + 1) > 0;
    let mut other = Other::of(&w.f, pair::of(&w.f), &env, (NOW, 60.0), &stopping).unwrap();
    let began = std::time::Instant::now();
    assert!(!other.start(0) && other.under_way() == 1);
    let pid = other.starts[0].child.id();
    other.wait();
    assert!(began.elapsed() < karo_base::poll::HUNG && other.under_way() == 0);
    // it goes on, in a group of its own, and leaves no file behind
    let stat = std::fs::read_to_string(format!("/proc/{pid}/stat")).unwrap();
    let group = stat.rsplit_once(") ").unwrap().1.split(' ').nth(2);
    assert_eq!(group, Some(pid.to_string().as_str()));
    let left = std::fs::read_dir(w.f.join(log::DIR)).unwrap();
    let left: Vec<_> = left.flatten().collect();
    assert!(!format!("{left:?}").contains(".out\""), "{left:?}");
    karo_os::signal::send(super::Target::Group(pid), super::SIGKILL);
}
