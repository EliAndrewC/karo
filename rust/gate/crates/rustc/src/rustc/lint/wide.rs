// VALIDATION'S LINT IN ONE WIDE SLOT: `rust lint --wide`, which `make static` asks (`scripts/gates/static-run.sh`), runs the passes
// of `MANY` or more owed crates side by side under ONE wide build slot, `WIDTH` at once; fewer owed take the small lane (on the
// critical path, its one place) one pass at a time. The builders' lints (`make crate-checks`, `BUILDER_LINT=1`, `make lint-changed`) ask no
// `--wide`. `make lint-fix` asks none either and lints so from 3 crates on (`ahead.rs`).
//
// WHAT IT IS FOR: a lint pass is nearly serial, so one at a time leaves most cores idle while validation waits on it, and over a
// large batch lint is its longest step (3.1 to 3.6 times the coverage beside it on 52 crates, 534 T04). Three cold passes at once
// still fit a wide slot's 2.0 GiB.
//
// WHY NOT FOR A SMALL BATCH: each place checks a changed dependency again. Measured on 2027-01-01
// (`specs/open/features/534-validation-back-on/measurements/2027-01-01/t21-lint-width/results.md`), three at once was faster in all
// three pairs on 24 crates (middle 295 s against 453) and in neither on 8, at about twice the processor seconds; 468 T231 found it
// slower on 2 to 7 crates.
//
// A TARGET DIRECTORY A PLACE (`lint-wide-<i>` under the tree's): cargo holds its build directory's lock for the whole of a call, so two
// passes in one directory would run one after the other whatever slot they hold. Each place keeps its own check units, warm from the
// passes it ran before, and the tree's own directory is left to the test builds that run beside the lint. The first wide lint in a tree
// compiles each place's dependencies cold. No place keeps a telling's key (`kept/alone.rs`): the keys tell of the tree's own directory,
// which these passes never build.
//
// A crate's answer is the lint's own (`super::joined`): every red pass's words in order, its count summed. A crate's `lint`
// line is written as its last pass ends, its span from its first pass's start, and its green is kept then (`said::early`).
//
// A CRATE LINTED BESIDE A BROKEN LIBRARY it is built on has said that library's error before the library's own lint could (S3693). To
// hold each crate back until those below it had their first pass would leave places idle on every green batch, so it runs, and is judged
// after the last crate: where the error was told under another crate, it is told as waiting and writes no line.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::SystemTime;

use super::super::cover::next;
use super::super::kept::{Kept, Verdict};
use super::super::once::owed_lints;
use super::super::waiting::{others, waiting};
use super::super::{cargo_call, phase, run_in, said, slot, Ran, World};
use super::{joined, named, passes, ASKED, STRICT};

// The flag that asks for it, the lint's alone.
pub(in crate::rustc) const FLAG: &str = "--wide";
// The knob: how many passes at once; `0` is the small lane, as without the flag.
const KNOB: &str = "KARO_LINT_WIDE";
// PROCESS: COMPILER_PLACES_SHARED.large_lint_side_by_side
// THE WIDTH (a knob: `KARO_LINT_WIDE`, which holds for any count of crates). Ask no width above 3: three cold passes take 1.74 GiB at
// the most measured, 0.58 each, under a wide slot's 2.0.
const WIDTH: usize = 3;
// PROCESS: COMPILER_PLACES_SHARED.large_lint_side_by_side
// THE FEWEST OWED CRATES that go side by side: the smallest batch measured as faster (8 was not; between them unmeasured, a GUESS).
const MANY: usize = 24;

// How many passes a run of `args` may run at once: none unless it is a lint asked `--wide`, then the knob's number, else `WIDTH`.
pub(in crate::rustc) fn width(world: &World, args: &[String]) -> usize {
    let asked = args.first().is_some_and(|c| c == "lint") && args.iter().any(|a| a == FLAG);
    if !asked {
        return 0;
    }
    at_once(world)
}

// The width itself, the knob's number or [`WIDTH`], as `lint --fix` takes it too (`ahead.rs`).
pub(super) fn at_once(world: &World) -> usize {
    world.root.var(KNOB).trim().parse().unwrap_or(WIDTH)
}

// Whether `owed` crates go side by side: `MANY` or more, or any number where the knob names a width.
pub(in crate::rustc) fn pays(world: &World, owed: usize) -> bool {
    owed >= MANY || world.root.var(KNOB).trim().parse::<usize>().is_ok()
}

// One pass in the place `dir`, under the slot its caller holds: it takes no slot, and the mark is set so that nothing under it takes
// one. It joins the jobserver the hold joined (`carried`, `slot/pool.rs`), so that it shares its tokens with the passes beside it.
fn pass(
    world: &World,
    words: &[&str],
    manifest: &Path,
    dir: &Path,
    carried: &[(String, String)],
) -> (Ran, phase::Compiled) {
    let counted = [words, &ASKED].concat();
    let (all, mut env) = cargo_call(world, &counted, manifest, &STRICT, None);
    env.insert("CARGO_TARGET_DIR".to_owned(), dir.display().to_string());
    env.insert(slot::MARK.to_owned(), "1".to_owned());
    env.extend(carried.iter().cloned());
    phase::pass(|| run_in(Some(&world.root), &world.cargo, &all, &env))
}

// A crate's passes, as far as they have ended: its first start, each pass's outcome in order, and the broken libraries its first one
// marked.
type Crate = (
    Option<SystemTime>,
    Vec<Option<(Ran, phase::Compiled)>>,
    String,
);

// A crate that another's broken library stopped, its place in the order first.
type Stopped = (usize, SystemTime, Ran, phase::Compiled);

// The lint of every crate of `owed` side by side, `width` passes at once under one wide slot: each crate's answer, its `lint` line
// written and its green kept. Every crate's first pass is queued before any crate's second.
pub(in crate::rustc) fn linted_side_by_side(
    world: &World,
    asked: &[(&PathBuf, (Verdict, bool))],
    (width, inputs): (usize, Option<&Kept>),
) -> BTreeMap<PathBuf, Ran> {
    let (owed, verdicts): (Vec<&PathBuf>, Vec<&Verdict>) =
        owed_lints(world, asked).into_iter().unzip();
    // nothing owed takes no slot and writes no mark, as the lint a crate at a time then makes no cargo call
    if owed.is_empty() {
        return BTreeMap::new();
    }
    let mut jobs: Vec<(usize, usize, &[&str])> = owed
        .iter()
        .enumerate()
        .flat_map(|(c, m)| {
            passes(m)
                .into_iter()
                .enumerate()
                .map(move |(p, words)| (c, p, words))
        })
        .collect();
    jobs.sort_by_key(|&(_, p, _)| p);
    let places: Vec<PathBuf> = (0..width.min(jobs.len()))
        .map(|i| world.target.join(format!("lint-wide-{i}")))
        .collect();
    let mut env = BTreeMap::new();
    if let Some(first) = places.first() {
        env.insert("CARGO_TARGET_DIR".to_owned(), first.display().to_string());
    }
    let words = vec!["clippy".to_owned(), "--quiet".to_owned()];
    // held to the scope's end, the passes under it
    let _held = slot::around_as(world, "lint", &owed, &words, &mut env);
    let crates: Mutex<Vec<Crate>> = Mutex::new(
        owed.iter()
            .map(|m| {
                (
                    None,
                    (0..passes(m).len()).map(|_| None).collect(),
                    String::new(),
                )
            })
            .collect(),
    );
    let answers = Mutex::new(BTreeMap::new());
    let stopped: Mutex<Vec<Stopped>> = Mutex::new(Vec::new());
    let queue = Mutex::new(jobs.into_iter());
    // a crate's `lint` line, its start and its answer given, and its result kept; a red lint names its lints on its line (`lint::named`)
    let ended = |c: usize, start: SystemTime, ran: &Ran, count: &phase::Compiled| {
        let lints = (ran.code != 0).then(|| named(&ran.stderr));
        phase::wrote_lint(world, owed[c], (start, ran.code), count, lints.as_ref());
        // kept now, not when the last crate ends: a run killed before then loses no crate that had passed (S3552)
        said::early(world, ("lint", owed[c]), verdicts[c].clone(), inputs, ran);
    };
    // the jobserver the take joined, shared among the passes
    let each = slot::jobs::carried(&env);
    std::thread::scope(|s| {
        for place in &places {
            let (crates, answers, queue, each) = (&crates, &answers, &queue, &each);
            let (stopped, ended) = (&stopped, &ended);
            let owed = &owed;
            s.spawn(move || {
                while let Some((c, p, words)) = next(queue) {
                    let began = karo_event_log::guards::event_log_hooks::began();
                    lock(crates)[c].0.get_or_insert(began);
                    let waits = world.broken.waits(world, owed[c]);
                    let done = waits.map_or_else(
                        || {
                            let _held = phase::opened(world, "lint", &[owed[c]], began);
                            pass(world, words, owed[c], place, each)
                        },
                        |ran| (ran, phase::Compiled::default()),
                    );
                    let mut all = lock(crates);
                    if p == 0 {
                        all[c].2 = world.broken.noted_lint(owed[c], &done.0).0;
                    }
                    all[c].1[p] = Some(done);
                    if all[c].1.iter().any(Option::is_none) {
                        continue;
                    }
                    let (start, outcomes, marks) = std::mem::take(&mut all[c]);
                    drop(all);
                    let (waited, ran): (Vec<_>, Vec<_>) = outcomes
                        .into_iter()
                        .flatten()
                        .partition(|(ran, _)| waiting(&ran.stderr));
                    let none_ran = ran.is_empty();
                    let (mut ran, count) = judged(waited, ran);
                    ran.stderr.push_str(&marks);
                    let start = start.unwrap_or(began);
                    if !others(owed[c], &marks).is_empty() {
                        lock(stopped).push((c, start, ran, count));
                        continue;
                    }
                    // a crate none of whose passes ran says what it waits on, and writes no line
                    if !none_ran {
                        ended(c, start, &ran, &count);
                    }
                    lock(answers).insert(owed[c].clone(), ran);
                }
            });
        }
    });
    // judged once every lint has ended, since the broken library's own may have run beside theirs and ended after them
    let mut stopped = std::mem::take(&mut *lock(&stopped));
    stopped.sort_by_key(|(c, ..)| *c);
    for (c, start, ran, count) in stopped {
        let waits = world.broken.repeated(world, owed[c], &ran);
        if waits.is_none() {
            ended(c, start, &ran, &count);
        }
        lock(&answers).insert(owed[c].clone(), waits.unwrap_or(ran));
    }
    answers
        .into_inner()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

// A crate's answer: its `ended` passes' ([`joined`]), and where none of them was red, or none ran, that it `waited`.
fn judged(
    mut waited: Vec<(Ran, phase::Compiled)>,
    ended: Vec<(Ran, phase::Compiled)>,
) -> (Ran, phase::Compiled) {
    if waited.is_empty() || ended.iter().any(|(ran, _)| ran.code != 0) {
        return joined(ended);
    }
    waited.remove(0)
}

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}
