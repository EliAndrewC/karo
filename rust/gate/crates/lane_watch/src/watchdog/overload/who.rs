// WHO USES THE MACHINE: cores, memory and megabytes of disk a second over some seconds, by kind of work, by program and by task, from `/proc`.
//
// The table is read again and again, since a git or a shell lives for less than a second and is half the work at times: what ended between
// two looks is in no row, and is said as a figure of its own, the container's count less the rows'. What other containers and the host itself
// use is told the same way, the host's count less this container's.
//
// The kernel adds what a child had read and written to its parent once the parent has waited for it. So as a child ends, what it was last
// seen to have is taken off its parent, or a `make` would be shown to have read all that its compilers did.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use karo_os::proc_table as table;
use karo_text::builder_pool::Tree;

// GUESS: how many times the table is read and the seconds between two, so ten seconds in all.
// PROCESS: COORDINATOR_KEPT_AWAKE.overload_answered
const LOOKS: usize = 50;
// PROCESS: COORDINATOR_KEPT_AWAKE.overload_answered
const PAUSE_S: f64 = 0.2;
// How many rows of a table are shown.
// PROCESS: NONE - a line's length
const ROWS: usize = 5;
// Clock ticks a second, as `/proc/<pid>/stat` counts.
// PROCESS: NONE - the kernel's unit
const TICKS: f64 = 100.0;
// PROCESS: NONE - a unit
const GB: f64 = 1e9;
// PROCESS: NONE - a unit
const MB: f64 = 1e6;

const GUARD_SUITES: &str = "guard suites";
const COMPILERS: [&str; 12] = [
    "rustc",
    "clippy-driver",
    "rustdoc",
    "cargo",
    "cargo-clippy",
    "sccache",
    "cc",
    "ld",
    "ld.lld",
    "rust-lld",
    "collect2",
    "clang",
];
const SHELLS: [&str; 6] = ["bash", "sh", "make", "python3", "jq", "sleep"];

// Where the figures are read, and the time between two looks.
pub struct World<'a> {
    pub proc: &'a Path,
    pub cgroup: &'a Path,
    pub trees: &'a [Tree],
    pub pause: &'a dyn Fn(),
    pub clock: &'a dyn Fn() -> f64,
    pub looks: usize,
}

// What something used: seconds of processor, bytes of its own memory, and bytes read and written.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
struct Used {
    cpu: f64,
    memory: f64,
    disk: f64,
}

impl Used {
    fn add(&mut self, o: &Self) {
        self.cpu += o.cpu;
        self.memory += o.memory;
        self.disk += o.disk;
    }
}

// A process seen: what names it, its last readings, and what it used since the first look.
struct Seen {
    parent: u32,
    start: String,
    program: String,
    kind: String,
    place: Option<String>,
    cwd: String,
    ticks: f64,
    bytes: f64,
    used: Used,
}

// `/proc/<pid>/stat`'s program, and its fields from the state on.
fn stat(proc: &Path, pid: u32) -> Option<(String, Vec<String>)> {
    let text = table::read(proc, pid, "stat");
    let (head, rest) = text.rsplit_once(')')?;
    let name = head.split_once('(')?.1.to_owned();
    Some((name, rest.split_whitespace().map(str::to_owned).collect()))
}

// A file's figure on the line that opens with `key`.
fn figure(text: &str, key: &str) -> f64 {
    let line = text.lines().find_map(|l| l.strip_prefix(key));
    let word = line.and_then(|l| l.split_whitespace().next());
    word.and_then(|w| w.parse().ok()).unwrap_or_default()
}

// What kind of work the program `name` is, run as `args` in `cwd`.
fn kind(name: &str, args: &str, cwd: &str) -> String {
    let first = args.split(' ').next().unwrap_or_default();
    let version = || name.starts_with(|c: char| c.is_ascii_digit()) && name.contains('.');
    let what = if COMPILERS.contains(&name) {
        "compilers and linkers"
    } else if first.contains("/deps/") {
        "test runs"
    } else if cwd.contains("hooks-suite")
        || args.contains("/tests/hooks/")
        || args.contains("hooks-suite")
    {
        GUARD_SUITES
    } else if name == "git" {
        name
    } else if name.starts_with("karo") || first.contains("/proc/self/exe") {
        "our own tools"
    } else if name == "claude" || version() {
        "sessions and agents"
    } else if SHELLS.contains(&name) {
        "scripts and shells"
    } else {
        "other programs"
    };
    what.to_owned()
}

// Whose the folder `cwd` is, where it tells: the task that holds the tree, a tree of the lane's, or a scratch folder's name.
fn place(trees: &[Tree], cwd: &Path) -> Option<String> {
    if let Some(t) = trees.iter().find(|t| !t.free() && cwd.starts_with(&t.tree)) {
        return Some(t.holder());
    }
    let text = cwd.to_string_lossy();
    for (within, what) in [("/.worktrees/", "the tree"), ("/scratch/", "scratch")] {
        if let Some((_, rest)) = text.split_once(within) {
            return Some(format!("{what} {}", rest.split('/').next().unwrap_or(rest)));
        }
    }
    None
}

// The table read over the looks of a [`World`].
#[derive(Default)]
struct Watch {
    // Each process by its pid; one that ended stands in `ended`.
    live: BTreeMap<u32, Seen>,
    ended: Vec<Seen>,
}

impl Watch {
    fn look(&mut self, w: &World, first: bool) {
        let pids: BTreeSet<u32> = table::pids(w.proc).into_iter().collect();
        for pid in &pids {
            self.one(w, *pid, first);
        }
        let gone: Vec<u32> = self
            .live
            .keys()
            .copied()
            .filter(|p| !pids.contains(p))
            .collect();
        for pid in gone {
            self.end(pid);
        }
    }

    // One process read: what it used since the last look. All that one begun since the first has used is its own.
    fn one(&mut self, w: &World, pid: u32, first: bool) {
        let Some((name, fields)) = stat(w.proc, pid) else {
            return;
        };
        let at = |i: usize| fields.get(i).map_or("", String::as_str);
        let number = |i: usize| at(i).parse::<f64>().unwrap_or_default();
        let (ticks, start) = (number(11) + number(12), at(19).to_owned());
        let io = table::read(w.proc, pid, "io");
        let bytes = figure(&io, "read_bytes:") + figure(&io, "write_bytes:");
        // a pid given again is another process
        if self.live.get(&pid).is_some_and(|s| s.start != start) {
            self.end(pid);
        }
        let parent = at(1).parse().unwrap_or_default();
        let seen = self.live.entry(pid).or_insert_with(|| {
            let args = table::read(w.proc, pid, "cmdline").replace('\0', " ");
            let cwd = table::link(w.proc, pid, "cwd").unwrap_or_default();
            let text = cwd.to_string_lossy().into_owned();
            Seen {
                parent,
                start,
                kind: kind(&name, &args, &text),
                place: place(w.trees, &cwd),
                program: name,
                cwd: text,
                ticks: if first { ticks } else { 0.0 },
                bytes: if first { bytes } else { 0.0 },
                used: Used::default(),
            }
        });
        seen.parent = parent;
        seen.used.cpu += (ticks - seen.ticks).max(0.0) / TICKS;
        // below nothing where a child's share, taken off at its end, has not reached this one yet
        seen.used.disk += bytes - seen.bytes;
        (seen.ticks, seen.bytes) = (ticks, bytes);
    }

    fn end(&mut self, pid: u32) {
        let Some(gone) = self.live.remove(&pid) else {
            return;
        };
        if let Some(parent) = self.live.get_mut(&gone.parent) {
            parent.used.disk -= gone.bytes;
        }
        self.ended.push(gone);
    }

    // Whose the process `s` is: by its own folder, else by the nearest parent's that tells, else the folder itself.
    fn whose(&self, s: &Seen) -> String {
        let mut at = s;
        let mut passed = BTreeSet::new();
        loop {
            if let Some(place) = &at.place {
                return place.clone();
            }
            match self
                .live
                .get(&at.parent)
                .filter(|_| passed.insert(at.parent))
            {
                Some(parent) => at = parent,
                None => break,
            }
        }
        let parts: PathBuf = Path::new(&s.cwd).iter().take(4).collect();
        format!("in {}", parts.display())
    }
}

// Rows of a table, each its name and what it used, as `name cores, GB, MB/s`, the busiest first: by cores, or by memory for a name that no row
// of cores holds.
fn rows(all: &BTreeMap<String, Used>, secs: f64) -> String {
    let mut by: Vec<(&String, &Used)> = all.iter().collect();
    by.sort_by(|a, b| b.1.cpu.total_cmp(&a.1.cpu));
    let (shown, rest) = by.split_at(ROWS.min(by.len()));
    let most = |f: fn(&Used) -> f64| {
        rest.iter()
            .copied()
            .max_by(|a, b| f(a.1).total_cmp(&f(b.1)))
    };
    let mut shown = shown.to_vec();
    // the largest in memory and on the disk of those left out, which may be what the machine waits for
    for more in [most(|u| u.memory), most(|u| u.disk)].into_iter().flatten() {
        if !shown.iter().any(|s| s.0 == more.0) {
            shown.push(more);
        }
    }
    let each: Vec<String> = shown
        .iter()
        .map(|(name, u)| {
            format!(
                "{name} {:.1} cores, {:.1} GB, {:.0} MB/s",
                u.cpu / secs,
                u.memory / GB,
                u.disk.max(0.0) / secs / MB
            )
        })
        .collect();
    each.join("; ")
}

// The machine's processor seconds busy so far, and all of them, by `/proc/stat`'s first line.
fn host(proc: &Path) -> (f64, f64) {
    let text = std::fs::read_to_string(proc.join("stat")).unwrap_or_default();
    let line = text.lines().next().unwrap_or_default().to_owned();
    // guest time stands in user time already
    let fields = line.split_whitespace().skip(1).take(8);
    let ticks: Vec<f64> = fields.filter_map(|f| f.parse().ok()).collect();
    let all: f64 = ticks.iter().sum();
    let idle: f64 = ticks.iter().skip(3).take(2).sum();
    ((all - idle) / TICKS, all / TICKS)
}

// The container's processor seconds used so far.
fn own(cgroup: &Path) -> f64 {
    let text = std::fs::read_to_string(cgroup.join("cpu.stat")).unwrap_or_default();
    figure(&text, "usage_usec ") / 1e6
}

// Who used the machine over the looks of `w`, in one line.
#[must_use]
pub fn said(w: &World) -> String {
    let mut watch = Watch::default();
    let (from, host_from, own_from) = ((w.clock)(), host(w.proc), own(w.cgroup));
    watch.look(w, true);
    for _ in 1..w.looks {
        (w.pause)();
        watch.look(w, false);
    }
    let secs = ((w.clock)() - from).max(0.001);
    let (host_to, own_to) = (host(w.proc), own(w.cgroup));
    for (pid, s) in &mut watch.live {
        let status = table::read(w.proc, *pid, "status");
        s.used.memory = figure(&status, "RssAnon:") * 1024.0;
    }
    let (mut kinds, mut programs, mut places) = (BTreeMap::new(), BTreeMap::new(), BTreeMap::new());
    let mut sum = Used::default();
    for s in watch.live.values().chain(&watch.ended) {
        sum.add(&s.used);
        for (all, name) in [
            (&mut kinds, s.kind.clone()),
            (&mut programs, s.program.clone()),
            (&mut places, watch.whose(s)),
        ] {
            all.entry(name).or_insert_with(Used::default).add(&s.used);
        }
    }
    let (busy, ours) = (host_to.0 - host_from.0, own_to - own_from);
    let mut out = format!(
        "WHO USES IT, over {secs:.0} s. By kind: {}",
        rows(&kinds, secs)
    );
    let _ = write!(out, ". By program: {}", rows(&programs, secs));
    let _ = write!(out, ". By task or place: {}", rows(&places, secs));
    let _ = write!(
        out,
        ". In all: {:.1} of {:.0} cores busy, {:.1} of them this container's (ended too soon to be seen: {:.1}), {:.1} other containers' and the host's own",
        busy / secs,
        (host_to.1 - host_from.1) / secs,
        ours / secs,
        ((ours - sum.cpu) / secs).max(0.0),
        ((busy - ours) / secs).max(0.0)
    );
    out
}

// [`said`] of this machine, over ten seconds.
#[must_use]
pub fn live(common: &Path) -> String {
    said(&World {
        proc: &crate::real::proc(),
        cgroup: Path::new("/sys/fs/cgroup"),
        trees: &karo_text::builder_pool::read(common),
        pause: &|| crate::real::sleep(PAUSE_S),
        clock: &crate::real::now,
        looks: LOOKS,
    })
}

#[cfg(test)]
mod tests;
