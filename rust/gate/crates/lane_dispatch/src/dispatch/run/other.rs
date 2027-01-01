// THE OTHER PROJECT'S BUILDERS, STARTED BY THE FACTORY'S SCHEDULER (`karo_lane::pair`). Two projects are worked at once under one builder
// count, and the factory's runner says which a free place goes to: the one with fewer builders at work, the factory at a tie, or the other
// where that one has nothing ready.
//
// A start in the other project is a command of its own there, `make run-handout` ([`one`]), by the running build. Its queue is then
// ranked, its brief made and its log written as its own runner would: names and settings are read once a process, from the tree it runs in.
// Its runner starts none itself ([`scheduled`]) but reads the ends, so the command sees that one runs.
//
// EACH PROJECT'S PROMOTION IS ITS OWN (532 T32): its branches, state, log and runner stand in its own git directory. So a factory whose
// runner is stopped or wound down leaves the other project's runner to start its own builders, and a start that hangs over there keeps no
// stop, and no move onto a newer build, of the factory's runner waiting.
//
// The next pick waits until that start holds a tree or has ended, as for the factory's own ([`super::several`]), so the count is never
// passed. A project with nothing ready is asked again after the time a refused brief waits, since each ask ranks its whole queue.
// PROCESS: `POOL_TREES_KEPT_BUSY.two_projects_one_scheduler`

use std::os::unix::process::CommandExt as _;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use karo_lane::pair::Pair;
use karo_os::signal::{Target, SIGKILL};
use karo_queue::builder_queue::at_work_in;
use karo_text::layout::Layout;
use serde_json::{json, Value};

use super::{places, soft_cap, Env, DISPATCHED, WHY};
use crate::ask::UNDER_WAY;
use crate::dispatch::builder::SHELL;
use crate::log;

// What the other project's command runs, and what it prints last: this and how many builders it started, then why no more.
const COMMAND: &str = "make -s --no-print-directory run-handout";
const STARTED: &str = "run-handout: started ";
// The time the other project last had nothing ready, in the lane's directory, then this where a light place alone was open to it.
const DRY: &str = "other-dry";
const LIGHT: &str = " light";
// How often the start's tree and end are looked for.
// PROCESS: NONE
const LOOK: Duration = Duration::from_millis(100);
// GUESS: the most a start may take. One that hung would hold the factory's own starts for good.
// PROCESS: GUESS
const START_S: Duration = Duration::from_secs(600);

// Whether the runner of the project `common` is to start no builder of its own queue: `common` is the other one of a pair, and the factory's
// runner is there to start its builders, or a pause of the factory's pool holds the starts of both. Where that runner is stopped, or its
// lane is wound down, it starts none for anybody, so this project's own goes on alone. The two may overlap by one start as the factory's
// comes back, for as long as a brief takes to hold its tree.
#[must_use]
pub fn scheduled(common: &Path, env: Env<'_>) -> bool {
    scheduled_in(common, karo_lane::pair::of(common).as_ref(), env)
}

fn scheduled_in(common: &Path, pair: Option<&Pair>, env: Env<'_>) -> bool {
    pair.filter(|p| karo_lane::pair::scheduled(common, p))
        .is_some_and(|p| {
            let factory = &p.factory;
            let works = crate::check_lock::holder(factory).is_some()
                && karo_lane::lane_hold::winding(factory).is_none();
            works || crate::offer::runner_pause(factory, soft_cap::passes(factory, env)).is_some()
        })
}

// A start under way: its command, the file it prints to, and whether a light place alone was open to it.
struct Start {
    child: Child,
    out: PathBuf,
    began: Instant,
    light: bool,
}

// The other project as one sweep of the factory's sees it.
pub struct Other<'a> {
    common: &'a Path,
    pair: Pair,
    shell: String,
    env: Env<'a>,
    stopping: &'a dyn Fn() -> bool,
    // the sweep's time, and the seconds a project with nothing ready is left alone
    at: (&'a str, f64),
    starts: Vec<Start>,
    made: usize,
}

impl<'a> Other<'a> {
    // None where `common` is not the factory of `pair`, and under a test that names no shell.
    pub fn of(
        common: &'a Path,
        pair: Option<Pair>,
        env: Env<'a>,
        at: (&'a str, f64),
        stopping: &'a dyn Fn() -> bool,
    ) -> Option<Self> {
        let pair = pair.filter(|p| !p.is_other(common))?;
        let shell = env(SHELL).or_else(|| crate::gate::exe().map(|_| "sh".to_owned()))?;
        Some(Self {
            common,
            pair,
            shell,
            env,
            stopping,
            at,
            starts: Vec::new(),
            made: 0,
        })
    }

    // Whether the next free place is the other project's to fill first: it has fewer builders at work.
    #[must_use]
    pub fn first(&self) -> bool {
        at_work_in(&self.pair.other) < places::at_work(self.common)
    }

    // How many of its starts are under way.
    #[must_use]
    pub fn under_way(&self) -> usize {
        self.starts.len()
    }

    fn dry(&self) -> PathBuf {
        self.common.join(log::DIR).join(DRY)
    }

    // Notes that it has nothing ready now, for a light place alone where `light`.
    fn rest(&self, light: bool) {
        let mark = if light { LIGHT } else { "" };
        let _ = std::fs::write(self.dry(), format!("{}{mark}", self.at.0));
    }

    // Whether it had nothing ready a moment ago. An answer given while a light place alone was open says nothing of its Rust tasks, so it
    // holds back only another ask for a light place (`light`).
    fn rests(&self, light: bool) -> bool {
        let at = std::fs::read_to_string(self.dry()).unwrap_or_default();
        let at = match at.strip_suffix(LIGHT) {
            Some(_) if !light => return false,
            Some(at) => at,
            None => &at,
        };
        let secs = |t: &str| karo_os::iso::parse(t.trim());
        let since = secs(self.at.0).zip(secs(at)).map(|(now, then)| now - then);
        since.is_some_and(|s| (0.0..self.at.1).contains(&s))
    }

    // Whether a place stands open, a light one where no builder's is (`light`), and no pause of the factory's pool holds the runner: a pause
    // stops the scheduler, so it holds the starts of both projects.
    fn may(&self, light: bool) -> bool {
        !(self.stopping)()
            && !self.rests(light)
            && (!light || places::lights_open(self.common) > 0)
            && crate::offer::runner_pause(self.common, soft_cap::passes(self.common, self.env))
                .is_none()
    }

    // The trees of its pool that are held, light ones too.
    fn held(&self) -> usize {
        let trees = karo_text::builder_pool::read(&self.pair.other);
        trees.iter().filter(|t| !t.free()).count()
    }

    // Starts one builder of its, `beside` of the factory's own being under way: whether the place asked for is taken. Not where it may not
    // ([`Other::may`]) or it has nothing ready now.
    pub fn start(&mut self, beside: usize) -> bool {
        self.settle();
        let light = places::open(self.common) == 0;
        if !self.may(light) {
            return false;
        }
        let had = self.held();
        let start = match self.asked(beside, light) {
            Ok(start) => start,
            Err(why) => {
                self.unanswered(&why, light);
                return false;
            }
        };
        self.starts.push(start);
        let made = self.made;
        // it holds its tree, or has ended
        loop {
            if self.held() > had {
                return true;
            }
            let under = self.starts.len();
            self.settle();
            if self.starts.len() < under {
                return self.made > made;
            }
            if (self.stopping)() {
                return false;
            }
            std::thread::sleep(LOOK);
        }
    }

    fn asked(&self, beside: usize, light: bool) -> Result<Start, String> {
        let home = Layout::from_common(&self.pair.other).coordinator();
        let dir = self.common.join(log::DIR);
        let out = dir.join(format!("other-{}-{}.out", std::process::id(), stamp()));
        let file = std::fs::create_dir_all(&dir).and_then(|()| std::fs::File::create(&out));
        let file = file.map_err(|e| format!("{}: {e}", out.display()))?;
        let mut c = Command::new(&self.shell);
        c.args(["-c", COMMAND]).current_dir(&home);
        crate::ask::no_caller_words(&mut c);
        karo_os::kept_build::under_make(&mut c, &home);
        // told of the factory's tree, it would work the factory's queue again
        for told in ["CLAUDE_PROJECT_DIR", "KARO_GATE_TREE", "KARO_PROJECT_TREE"] {
            c.env_remove(told);
        }
        c.env_remove(karo_gate_core::build::TREE)
            .env_remove(karo_lane_facts::agent::ENV)
            .env("KARO_GATE_STALE_OK", "1")
            .env(UNDER_WAY, (beside + self.starts.len()).to_string())
            .stdin(Stdio::null())
            .stdout(file)
            // a stop at once of the factory's runner ends that runner's group, and this start is the other project's
            .process_group(0);
        let child = c.spawn().map_err(|e| format!("{}: {e}", self.shell));
        Ok(Start {
            child: child.inspect_err(|_| drop(std::fs::remove_file(&out)))?,
            out,
            began: Instant::now(),
            light,
        })
    }

    // Takes in the starts that have ended, one past its time being ended here.
    fn settle(&mut self) {
        let mut going = Vec::new();
        for mut s in std::mem::take(&mut self.starts) {
            let over = s.began.elapsed() > START_S;
            if over {
                karo_os::signal::send(Target::Group(s.child.id()), SIGKILL);
                let _ = s.child.wait();
            }
            if !over && matches!(s.child.try_wait(), Ok(None)) {
                going.push(s);
                continue;
            }
            let said = std::fs::read_to_string(&s.out).unwrap_or_default();
            let _ = std::fs::remove_file(&s.out);
            match started(&said) {
                Some(0) => self.rest(s.light),
                Some(n) => self.made += n,
                None => {
                    let last = said.lines().rev().find(|l| !l.trim().is_empty());
                    self.unanswered(last.unwrap_or("it printed nothing"), s.light);
                }
            }
        }
        self.starts = going;
    }

    // Waits for the starts under way, as the sweep does for its own. Where the runner stops they are left to end by themselves: each is a
    // process of the other project's, which no end or `exec` of this one drops.
    pub fn wait(&mut self) {
        while !self.starts.is_empty() && !(self.stopping)() {
            self.settle();
            std::thread::sleep(LOOK);
        }
        for s in self.starts.drain(..) {
            let _ = std::fs::remove_file(&s.out);
        }
    }

    // A command that gave no answer is said once, or the other project's queue would stand with nobody told; it is asked again as one with
    // nothing ready is.
    fn unanswered(&self, why: &str, light: bool) {
        self.rest(light);
        let line = format!(
            "lane: no builder is started in the other project worked, {} - `make run-handout` in its coordinator's tree gave no answer: {why}; it is asked again each minute",
            self.pair.name
        );
        let said = log::read(self.common).iter().any(|l| l["line"] == line);
        if !said {
            let _ = log::append(
                self.common,
                self.at.0,
                "owed",
                &json!({"why": WHY, "line": line}),
            );
        }
    }
}

// A number no other start of this process has.
fn stamp() -> usize {
    // PROCESS: NONE
    static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
}

// How many builders the command `said` it started; none where it gave no answer.
fn started(said: &str) -> Option<usize> {
    let line = said.lines().rev().find_map(|l| l.strip_prefix(STARTED))?;
    line.split(':').next()?.trim().parse().ok()
}

// `make run-handout`'s answer: one builder started in the project of `common` by its own queue, where a place, memory and a task are there.
#[must_use]
pub fn one(common: &Path, env: Env<'_>, now: &str) -> String {
    let (made, why) = super::handed(common, env, now, &|| false, Some(1));
    let is = |l: &&Value| l["move"] == DISPATCHED;
    let n = made.iter().filter(is).count();
    format!("{STARTED}{n}: {why}\n")
}

#[cfg(test)]
mod tests;
