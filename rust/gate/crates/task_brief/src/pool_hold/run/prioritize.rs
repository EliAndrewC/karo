// `karo-gate prioritize`: a priority the tools carry, so that nobody has to remember it, look up what the task waits on, or set the run
// list again by hand to keep it first.
//
// `make prioritize T=<task> F=<feature>` puts the task on the priority's list with what it waits on ([`Reader::block`]), each of
// those with its own waits in turn. What a wait is read
// from: `karo_queue::builder_queue::policy::ahead`. The list is then put in its order, the GM's own names first and the rest by their number,
// what a name waits on ahead of it ([`super::order`]).
//
// Its open follow-ups (a line naming itself `<task>'s follow-up`, in its own feature or one the run list, the priority or the block
// holds) go onto the list with it, each in its own place. A wait that has no open box is said and not pulled, so none is left to memory.
//
// With a run list standing (`make pool-run`) the prioritized names stand at the list's head, the rest kept in order and every record of the run kept
// (depths, follow-ups joined, kinds). The block's names are recorded as prioritized (`karo_lane::pool_hold::run::Run::priority`): under
// `FOLLOW=1` a follow-up filed later by a prioritized task's builder joins beside it and not at the end, and `make pool-run TASKS=`
// keeps the prioritized names it lists at its head, saying any it drops ([`kept_first`]).
//
// With none standing the block is written into the pool's priority (`karo_lane::pool_hold::run::PRIORITY_FILE`). The scheduling policy ranks it first after an owed repair and blocking work, and everything else behind in its own order, passing
// nothing over (`policy::run::prioritized`), and a run list set later takes the names it lists as its own prioritized head. `CLEAR=1`
// ends this priority.
//
// `NAMED="<the GM's words>"` marks a task the GM called a priority in words (`karo_lane::pool_hold::named`), and moves nothing: the
// coordinator's watchdog says a marked task that stands still an hour, on the list or off it. `T=` and `F=` with `CLEAR=1` take the
// mark off, and the task off the priority's list; a run list keeps it, no longer prioritized.
//
// Each change of the list leaves the list before it in the pool's log (`karo_lane::pool_hold::run::was`), so one ended by mistake can be
// put back.
//
// A task may be put on the list as it is filed ([`filed`], `make task-add PRIORITY=`), before any branch read here holds its box.
//
// Where the GM named the task, the priority is the go on its block ([`lift`]): each name `make pool-hold` holds is lifted, said. A task that
// waits for the GM ([`gm_wait`]) is not put first at all, by this command or a filing. One held off because its
// builder stopped before building is passed over still, its reason standing whatever its place, and that is said ([`super::super::held_off`]).

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::Regex;
use karo_gate_core::Reply;
use karo_lane::pool_hold::{self, named, run::Run};
use karo_lane::tiers;
use karo_queue::builder_queue::called_out;
use karo_queue::builder_queue::memo::Scope;
use karo_queue::builder_queue::policy::ahead::{names, Lines, Load};
use karo_queue::builder_queue::policy::early;
use karo_queue::builder_queue::policy::run::{feature, mark, Mark};
use karo_records::features::tasks::id_key;

use super::order::Order;
use crate::builder_tree::{feature_key, pool, refused, Pool};
use crate::reply;

fn re(pattern: &str) -> Regex {
    karo_text::regex::build(pattern).unwrap_or_else(|e| unreachable!("{e}"))
}

// A line naming itself a task's follow-up (`(477 T416's follow-up)`), its feature's number or none.
static FOLLOW_UP: LazyLock<Regex> =
    LazyLock::new(|| re(r"\b(?:F?(\d+)[ .])?([ST]\d+[a-z]?)'s follow-up"));

// `karo-gate prioritize` from `cwd`, its words read from `PRIORITIZE_T`, `PRIORITIZE_F` and `PRIORITIZE_CLEAR` (the Makefile's `T=`,
// `F=` and `CLEAR=`), and `PRIORITIZE_NAMED` (its `NAMED=`).
#[must_use]
pub fn cli(cwd: &Path) -> Reply {
    let var = |k: &str| std::env::var(format!("PRIORITIZE_{k}")).unwrap_or_default();
    asked(
        cwd,
        (&var("T"), &var("F"), !var("CLEAR").is_empty()),
        &var("NAMED"),
        &karo_gate_core::record::repo::utc_now(),
    )
}

// The mark ([`marked`]) where the GM's `words` are given, or a task beside `clear`; the priority ([`run`]) otherwise.
pub(super) fn asked(cwd: &Path, given: (&str, &str, bool), words: &str, utc: &str) -> Reply {
    if !words.trim().is_empty() || (given.2 && !given.0.trim().is_empty()) {
        return marked(cwd, given, words, utc);
    }
    run(cwd, given, utc)
}

// The mark of `task` of `feature` made with the GM's `words` at `utc`, or with `clear` taken off, its place on the priority's list with it (the module's doc).
fn marked(
    cwd: &Path,
    (task, feature_word, clear): (&str, &str, bool),
    words: &str,
    utc: &str,
) -> Reply {
    let (task, feature_word, words) = (task.trim(), feature_word.trim(), words.trim());
    let p = match pool(cwd) {
        Ok(p) => p,
        Err(no) => return refused(format!("prioritize: {no}\n")),
    };
    if task.is_empty() || feature_word.is_empty() {
        return refused("prioritize: usage: make prioritize T=<task> F=<feature> NAMED=\"<the GM's words>\" | T=<task> F=<feature> CLEAR=1\n".to_owned());
    }
    let name = format!("{} {task}", feature_key(feature_word));
    let unwritten = |e: String| reply(String::new(), format!("prioritize: not written - {e}\n"), 1);
    if clear {
        let left = |n: &str| (n != name).then(|| n.to_owned());
        let off = named::clear(&p.common, &name)
            .and_then(|mark| Ok((mark, pool_hold::run::turned(&p.common, &left, utc)?)));
        let what = match off {
            Ok((true, true)) => "is off the priority's list and no longer marked as named by the GM",
            Ok((true, false)) => "is no longer marked as named by the GM",
            Ok((false, true)) => "is off the priority's list",
            Ok((false, false)) => return refused(format!("prioritize: {name} is neither on the priority's list nor marked; nothing changed (CLEAR=1 with no T= ends the pool's priority)\n")),
            Err(e) => return unwritten(e),
        };
        return reply(format!("prioritize: {name} {what}\n"), String::new(), 0);
    }
    let unfiled = match mark(&p.clone, &name) {
        Mark::Ticked => {
            return refused(format!(
                "prioritize: {name} is ticked - nothing to mark; nothing set\n"
            ));
        }
        // marked all the same: a task just filed waits for its filing to reach staging, one of the waits the mark is for
        Mark::Absent => {
            " No open box of it is on the branch read yet: check the id if it was not just filed."
        }
        Mark::Open => "",
    };
    if let Err(e) = named::set(&p.common, &name, words, utc) {
        return unwritten(e);
    }
    let said = format!(
        "prioritize: {name} marked as named by the GM (\"{words}\"): the watchdog says it once it has stood still an hour.{unfiled} Its place is unchanged; make prioritize T={task} F={feature_word} puts it first, among his own\n"
    );
    reply(said, String::new(), 0)
}

// The verb over the clone of `cwd`: `task` of `feature` put first at `utc`, or with `clear` the priority with no run ended (the
// module's doc).
#[must_use]
pub fn run(cwd: &Path, (task, feature_word, clear): (&str, &str, bool), utc: &str) -> Reply {
    let (task, feature_word) = (task.trim(), feature_word.trim());
    let p = match pool(cwd) {
        Ok(p) => p,
        Err(no) => return refused(format!("prioritize: {no}\n")),
    };
    if clear {
        let was = pool_hold::run::standing_priority(&p.common);
        if let Err(e) = pool_hold::run::write_priority(&p.common, &[], utc) {
            return reply(String::new(), format!("prioritize: not written - {e}\n"), 1);
        }
        let said = if was.is_empty() {
            "prioritize: no priority stands with no run list - nothing to end (a run list's own ends with it)\n".to_owned()
        } else {
            format!("prioritize: the priority ended ({}) - the scheduling policy's order again; a run list's own priority ends with it\n", was.join(", "))
        };
        return reply(said, String::new(), 0);
    }
    if task.is_empty() || feature_word.is_empty() {
        return refused("prioritize: usage: make prioritize T=<task> F=<feature> - the task put first, what it waits on pulled ahead of it | CLEAR=1\n".to_owned());
    }
    let key = feature_key(feature_word);
    let name = format!("{key} {task}");
    let standing = pool_hold::run::worked(&p.common);
    match mark(&p.clone, &name) {
        Mark::Ticked => {
            return refused(format!("prioritize: {name} is ticked - nothing to put first (a lane repair of it is offered by make builder-next); nothing set\n"));
        }
        Mark::Absent if standing.as_ref().is_none_or(|r| r.place(&name).is_none()) => {
            return refused(format!("prioritize: {name} - no open box in its feature's tasks and not on the run list (a wrong id or feature); nothing set\n"));
        }
        Mark::Open | Mark::Absent => {}
    }
    first(
        &p,
        (&key, task),
        &|k| feature(&p.clone, k),
        (None, false),
        utc,
    )
}

// The task `task` of the feature keyed `key`, just filed from the tree at `cwd` with the box `line` (or folded into, `line` then empty), put on the
// list at `utc` as `make prioritize` puts it, or with `last` alone and as none of the GM's own, whatever its line quotes: its filing says that his
// words do not put it first. One folded into that stands on the list already is then unmoved.
// Its box may stand in the filing tree alone, so `line` is read in its place where no box is.
#[must_use]
pub fn filed(cwd: &Path, (key, task, line): (&str, &str, &str), last: bool, utc: &str) -> Reply {
    filing(cwd, (key, task, line), (last, false), utc)
}

// [`filed`] put first by a program's filing (the lane's, the look's): it takes the place, and is no naming of the GM's, so no hold is lifted.
#[must_use]
pub fn found(cwd: &Path, by: (&str, &str, &str), utc: &str) -> Reply {
    filing(cwd, by, (false, true), utc)
}

fn filing(
    cwd: &Path,
    (key, task, line): (&str, &str, &str),
    (last, program): (bool, bool),
    utc: &str,
) -> Reply {
    let p = match pool(cwd) {
        Ok(p) => p,
        Err(no) => return refused(format!("prioritize: {no}\n")),
    };
    let load = |k: &str| {
        let read = feature(&p.clone, k);
        if k != key {
            return read;
        }
        let mut open = read.unwrap_or_default();
        if !open.iter().any(|(id, _)| id_key(id) == id_key(task)) {
            open.push((task.to_owned(), line.to_owned()));
        }
        Some(open)
    };
    if last {
        return at_end(&p, format!("{key} {task}"), (&load, cwd, line), utc);
    }
    first(&p, (key, task), &load, (Some(cwd), program), utc)
}

// Whether `name` stands on the priority of the clone of `cwd`, for a filing that asks for no place and may have joined it as a follow-up.
#[must_use]
pub fn stands(cwd: &Path, name: &str) -> bool {
    pool(cwd).is_ok_and(|p| pool_hold::run::stands(&p.common, name).is_ok())
}

// The names of the priority of `p`'s clone: the run list's own where one is worked, else the standing one.
fn names_of(p: &Pool) -> Vec<String> {
    pool_hold::run::worked(&p.common).map_or_else(
        || pool_hold::run::standing_priority(&p.common),
        |r| r.priority,
    )
}

// `name` put on the list of `p`'s clone, its line read through `load`; where it was just
// filed, from the tree at `cwd` with the box `line`, as none of the GM's own.
fn at_end(p: &Pool, name: String, (load, cwd, line): (Load<'_>, &Path, &str), utc: &str) -> Reply {
    if let Some(why) = gm_wait(p, &name) {
        return not_first(&name, &why, true);
    }
    let mut names: BTreeSet<String> = names_of(p).into_iter().collect();
    let put = if names.contains(&name) && line.is_empty() {
        let at = names_of(p).iter().take_while(|n| **n != name).count() + 1;
        Ok((at, "where it stood".to_owned()))
    } else {
        let off = if called_out::quoted(line).is_empty() {
            Ok(())
        } else {
            named::set(&p.common, &name, named::PUT_OFF, utc)
        };
        names.insert(name.clone());
        let memo = Scope::begin();
        let order = Order::read(p, &mut Lines::new(load), &names, Some((cwd, &name)));
        drop(memo);
        off.and_then(|()| pool_hold::run::last(&p.common, &name, (&|l| order.of(l), utc)))
            .map(|at| (at, order.said(&name)))
    };
    match put.and_then(|at| pool_hold::run::stands(&p.common, &name).map(|()| at)) {
        Ok((at, why)) => {
            let mut out =
                format!("prioritize: {name} stands at place {at} of the priority's list ({why})\n");
            lift(p, &name, std::slice::from_ref(&name), &mut out);
            reply(out, String::new(), 0)
        }
        Err(e) => reply(String::new(), format!("prioritize: not written - {e}\n"), 1),
    }
}

// `task` of the feature keyed `key` put on the list of `p`'s clone with its block, the features read through `load`; `from` is the tree it was just
// filed in, where it was.
fn first(
    p: &Pool,
    (key, task): (&str, &str),
    load: Load<'_>,
    (from, program): (Option<&Path>, bool),
    utc: &str,
) -> Reply {
    let name = format!("{key} {task}");
    // before the mark: a task that is not put first is not written down as put first either
    if let Some(why) = gm_wait(p, &name) {
        return not_first(&name, &why, from.is_some());
    }
    // `PRIORITY=first` says that the GM's words call it a priority; and a filing that said they do not is answered anew by who puts it first now
    let his = named::read(&p.common).iter().any(|n| n.name == name);
    // a program's filing takes no mark of theirs off the task
    let theirs = program && named::filed(&p.common, named::FILED_FIRST).contains(&name);
    let mark_as = if program {
        named::BY_PROGRAM
    } else {
        named::FILED_FIRST
    };
    let said = if from.is_some() && !his && !theirs {
        named::set(&p.common, &name, mark_as, utc)
    } else if named::filed(&p.common, named::PUT_OFF).contains(&name) {
        named::clear(&p.common, &name).map(|_| ())
    } else {
        Ok(())
    };
    if let Err(e) = said {
        return reply(String::new(), format!("prioritize: not written - {e}\n"), 1);
    }
    let memo = Scope::begin();
    let standing = pool_hold::run::worked(&p.common);
    // the features whose lines may name the task's follow-ups: its own, the run list's and the priority's
    let earlier = pool_hold::run::standing_priority(&p.common);
    let mut keys: BTreeSet<String> = standing
        .iter()
        .flat_map(|r| r.tasks.iter())
        .chain(&earlier)
        .filter_map(|n| n.split_once(' ').map(|(k, _)| k.to_owned()))
        .collect();
    keys.insert(key.to_owned());
    let mut reader = Reader::new(load);
    let mut out = String::new();
    let mut ids = reader.block(key, task, &keys, &mut out);
    ids.retain(|n| {
        let why = gm_wait(p, n);
        if let Some(why) = &why {
            let _ = writeln!(out, "prioritize: {n} not pulled - it waits for the GM ({why}): no program puts it first or lifts its hold");
        }
        why.is_none()
    });
    let knob = |n: &str| tiers::whole(&p.common, n);
    let (depth, cap) = match (knob(tiers::RUN_FOLLOW_DEPTH), knob(tiers::RUN_FOLLOW_CAP)) {
        (Ok(d), Ok(c)) => (d, c),
        (Err(e), _) | (_, Err(e)) => return refused(format!("prioritize: {e}\n")),
    };
    let names: Vec<(String, Option<u64>)> = ids.iter().map(|n| (n.clone(), None)).collect();
    let all = ids.join(", ");
    let pulled = ids.len() - 1;
    let every: BTreeSet<String> = names_of(p).into_iter().chain(ids.iter().cloned()).collect();
    let order = Order::read(p, &mut reader.lines, &every, from.map(|f| (f, &*name)));
    // before the writes: one to the pool's log is read afresh
    drop(memo);
    let by = |l: Vec<String>| order.of(l);
    let at = |list: &[String]| list.iter().take_while(|n| **n != name).count() + 1;
    if standing.is_none() {
        // with no run standing the block goes ahead of any earlier priority still open
        // which of them are ticked is looked up before the list is locked, since git takes seconds under load
        let ticked: BTreeSet<String> = earlier
            .into_iter()
            .filter(|n| !ids.contains(n) && mark(&p.clone, n) == Mark::Ticked)
            .collect();
        let put = pool_hold::run::put_first(&p.common, &ids, &ticked, (&by, utc));
        let list = match put.and_then(|l| pool_hold::run::stands(&p.common, &name).map(|()| l)) {
            Ok(l) => l,
            Err(e) => return reply(String::new(), format!("prioritize: not written - {e}\n"), 1),
        };
        let head = format!("prioritize: {name} stands at place {} of the priority's list ({}), {pulled} pulled with it - {all}; no run list stands, so nothing is passed over: an owed repair first, then the priority ({}), then the policy's order (make builder-next names the pick); make prioritize CLEAR=1 ends it\n", at(&list), order.said(&name), list.join(", "));
        lift(p, &name, &ids, &mut out);
        return reply(format!("{head}{out}"), String::new(), 0);
    }
    let (given, kinds) = super::kinded(&p.clone, &names, (depth, cap));
    let given: Vec<(String, u64)> = given
        .into_iter()
        .map(|(n, d)| (n, d.unwrap_or(depth)))
        .collect();
    let put = pool_hold::run::prioritize(&p.common, &given, &kinds, &by);
    if let Err(e) = put.and_then(|_| pool_hold::run::stands(&p.common, &name)) {
        return reply(String::new(), format!("prioritize: not written - {e}\n"), 1);
    }
    let head = format!(
        "prioritize: {name} stands at place {} of the run list ({}), {pulled} pulled with it - {all}; the names not prioritized keep their order behind, and make pool-run TASKS= keeps it at the head (make pool-run lists it)\n",
        at(&names_of(p)),
        order.said(&name)
    );
    lift(p, &name, &ids, &mut out);
    reply(format!("{head}{out}"), String::new(), 0)
}

// Why the task `name` waits for the GM in `p`'s clone, by its hold or by its builder's stop; none where it does not.
fn gm_wait(p: &Pool, name: &str) -> Option<String> {
    let held = pool_hold::read(&p.common);
    if let Some(h) = pool_hold::waits_for_gm(&held, name) {
        return Some(h.reason.clone());
    }
    let off = early::standing(&p.common, &p.clone, karo_os::iso::now());
    off.into_iter()
        .find(|e| e.gm && e.name == name)
        .map(|e| e.why)
}

// `name`, which waits for the GM for `why`, left where it is: a refusal of the command, and of a filing (`filing`) only a line, its task filed.
fn not_first(name: &str, why: &str, filing: bool) -> Reply {
    let said = format!("prioritize: {name} not put first - it waits for the GM ({why}): no program puts it first or lifts its hold; once the GM has answered, make pool-hold CLEAR=1 TASKS=\"{name}\", then make prioritize\n");
    if filing {
        reply(said, String::new(), 0)
    } else {
        refused(said)
    }
}

// A PRIORITY THE GM NAMED IS THE GO: where they named `head` (`NAMED=`, `PRIORITY=first`, `pool-start`), each of `ids` that `make
// pool-hold`'s hold in `p`'s clone holds is lifted, and said on `out` with the reason it was held for. Put first by anything else, as a
// program does for a figure past its limit, a held task stays held and that is said. None of `ids` waits for the GM ([`gm_wait`]).
fn lift(p: &Pool, head: &str, ids: &[String], out: &mut String) {
    let his = named::filed(&p.common, named::FILED_FIRST)
        .iter()
        .any(|n| n == head)
        || named::read(&p.common).iter().any(|n| n.name == head);
    let held = pool_hold::read(&p.common);
    let take: &[String] = if his { ids } else { &[] };
    for name in ids.iter().filter(|_| !his) {
        if let Some(h) = pool_hold::holding(&held, name) {
            let _ = writeln!(out, "prioritize: {name} stays held ({}) - the GM did not name {head}: make prioritize NAMED=\"<their words>\" marks it, or make pool-hold CLEAR=1 TASKS=\"{name}\"", h.reason);
        }
    }
    let lifted = pool_hold::clear(&p.common, take, "make prioritize").unwrap_or_else(|e| {
        let _ = writeln!(out, "prioritize: no hold lifted - {e}");
        Vec::new()
    });
    for name in lifted {
        let why = pool_hold::holding(&held, &name).map_or("", |h| h.reason.as_str());
        let _ = writeln!(
            out,
            "prioritize: {name} lifted from make pool-hold's hold ({why}) - prioritized, its go given"
        );
    }
    super::super::held_off(p, ids, out);
}

// The waits and follow-ups of tasks read across features, each feature read once through `load` (its open boxes,
// none where no such feature is).
struct Reader<'a> {
    lines: Lines<'a>,
    // The id keys visited, `<feature> <id key>`.
    seen: BTreeSet<String>,
    ids: Vec<String>,
}

impl<'a> Reader<'a> {
    fn new(load: Load<'a>) -> Self {
        Reader {
            lines: Lines::new(load),
            seen: BTreeSet::new(),
            ids: Vec::new(),
        }
    }

    // THE BLOCK put on the list: what `key`'s `id` waits on, each with its own waits ahead of it ([`Self::visit`]), then itself, then its
    // open follow-ups in the features `keys` ([`Self::follow_ups`]) with their waits ahead of each; as `<feature> <id>` names. Each
    // name pulled, and each wait named with no open box, is said on `out`. Never loops: a name is visited once.
    fn block(
        &mut self,
        key: &str,
        id: &str,
        keys: &BTreeSet<String>,
        out: &mut String,
    ) -> Vec<String> {
        self.lines.keys.clone_from(keys);
        self.visit(key, id, out);
        // and the features its waits were pulled from
        let mut keys = keys.clone();
        keys.extend(
            self.ids
                .iter()
                .filter_map(|n| n.split_once(' ').map(|(k, _)| k.to_owned())),
        );
        self.lines.keys.clone_from(&keys);
        for (k, f) in self.follow_ups(key, id, &keys) {
            if !self.seen.contains(&format!("{k} {}", id_key(&f))) {
                let _ = writeln!(
                    out,
                    "prioritize: {k} {f} with it - a follow-up of {key} {id}"
                );
            }
            self.visit(&k, &f, out);
        }
        std::mem::take(&mut self.ids)
    }

    // `key`'s `id` pushed after what it waits on, each visited once.
    fn visit(&mut self, key: &str, id: &str, out: &mut String) {
        if !self.seen.insert(format!("{key} {}", id_key(id))) {
            return;
        }
        for (k, w, why) in self.lines.ahead(key, id) {
            if self.seen.contains(&format!("{k} {}", id_key(&w))) {
                continue;
            }
            match self.lines.boxed(&k, &w) {
                Some((open, _)) => {
                    let _ = writeln!(
                        out,
                        "prioritize: {k} {open} ahead - {key} {id} waits on it ({why})"
                    );
                    self.visit(&k, &open, out);
                }
                None => {
                    let _ = writeln!(out, "prioritize: {k} {w} named as a wait of {key} {id} ({why}) - no open box (ticked, or no such task), not pulled");
                }
            }
        }
        self.ids.push(format!("{key} {id}"));
    }

    // The open tasks of the features `keys` whose line names itself `key`'s `id`'s follow-up: in `key` with or without its number,
    // elsewhere only with it.
    fn follow_ups(
        &mut self,
        key: &str,
        id: &str,
        keys: &BTreeSet<String>,
    ) -> Vec<(String, String)> {
        let mut out = Vec::new();
        for k in keys {
            for (o, t) in self.lines.open(k) {
                let names = FOLLOW_UP
                    .captures_iter(t)
                    .map_while(Result::ok)
                    .any(|c| names(&c, (k, key, id)));
                if names && !(k == key && id_key(o) == id_key(id)) {
                    out.push((k.clone(), o.clone()));
                }
            }
        }
        out
    }
}

// A list set again keeps the priority: of `names`, those prioritized (by the standing run `was`, or with none by the priority
// `standing` set with no run) are moved to the head in that order, the rest kept in theirs. It is said on `out` where any is, and each
// name the run held prioritized that `names` leaves out is said as dropped.
pub(super) fn kept_first(
    names: Vec<(String, Option<u64>)>,
    was: Option<&Run>,
    standing: &[String],
    out: &mut String,
) -> Vec<(String, Option<u64>)> {
    let first = was.map_or(standing, |w| w.priority.as_slice());
    if let Some(w) = was {
        let dropped: Vec<&str> = w
            .priority
            .iter()
            .filter(|p| !names.iter().any(|(n, _)| n == *p))
            .map(String::as_str)
            .collect();
        if !dropped.is_empty() {
            let _ = writeln!(out, "pool-run: {} prioritized and left off the new list - their priority ends with this re-set (make prioritize puts one first again)", dropped.join(", "));
        }
    }
    let (mut ahead, rest): (Vec<_>, Vec<_>) =
        names.into_iter().partition(|(n, _)| first.contains(n));
    if ahead.is_empty() {
        return rest;
    }
    ahead.sort_by_key(|(n, _)| first.iter().position(|p| p == n));
    let said: Vec<&str> = ahead.iter().map(|(n, _)| n.as_str()).collect();
    let _ = writeln!(
        out,
        "pool-run: {} kept at the head - prioritized (make prioritize)",
        said.join(", ")
    );
    ahead.into_iter().chain(rest).collect()
}
