// `karo-gate rust lint --fix --crate DIR...`, behind `make lint-fix CRATE=<dir>`. The lane runs it on a red batch's red crates, in one call,
// before it asks a fix-up builder for that batch's lint or format reds, and commits what it changed as that builder's head start
// (`rust/gate/crates/lane_batch/src/run/fixup/head.rs`). WHY: builders do not lint while they work, so a batch is often red on lint at
// its first attempt, and many of those lints have a fix a machine can apply.
//
// Each crate in turn: every pass the lint runs ([`super::passes`]) with clippy's `--fix` (the machine-applicable suggestions only, by
// clippy's own rule), then the format `make format` writes (`assertline::format_crate`), then THE STRICT LINT, the gate's own passes
// under `-D warnings` ([`super::linted`]). Where that is red, the call mends what clippy's own fix cannot be trusted with or has none
// for: the unused imports (`imports.rs`) and two lints of `format!` (`rewrite.rs`). A step that fails ends that crate's fix, its later
// steps not run, and the reply is red and names it; the next crate is fixed all the same. A failure that broke the crate's build first
// undoes what the call wrote there, and no edit a builder made meanwhile ([`failed`], `undo.rs`).
//
// THE FIX PASSES DENY NO WARNING: under `-D warnings` a lint is an error, and cargo's fix backs out a file whose fixed build still
// errs. So their exit 0 says nothing of what clippy left, and the strict lint after the format is what does. A call's exit 0 therefore
// says that its crates lint clean and are formatted, which lets the lane take its commit as the whole fix-up, with no builder. A
// crate's own passes take the small lane, as any lint pass does (`lint.rs` has the memory it was measured at); a family's joined fix
// passes run under one wide slot (`joined.rs`).
//
// AFTER THE LINT, ON RED CRATES ALONE, AND SIDE BY SIDE (`ahead.rs`, 534 T27): of several crates, those whose lint is not known are linted
// first and a green one is not fixed, and the strict lints go several at once.
//
// EACH CRATE'S VERDICT ON A PHASE LINE: once a crate's verdict is known the call writes one `Phase` line, step [`STEP`], its span the
// crate's whole turn, its code the crate's and its `verdict` `clean`, `red`, `waits` or `kept` ([`verdict`]). `measure fixup-builders` reads it
// to tell a crate that came out clean inside a red run, and to see a skipped crate at all. The readers of a task's time book the step
// to no category.
//
// A CRATE WHOSE LINT STANDS GREEN IS NOT FIXED AGAIN: its plain lint's kept key (`kept.rs`, `Verdict`), the one `make crate-checks`'
// lint step asks, says nothing it reads has moved since a clean lint, so there is nothing to fix. The call says so and runs its format
// alone, and its strict lint where that format moved its files ([`standing`]). A crate the call leaves clean keeps its key, read after
// its fixes and format, so the next call and the next plain lint stand on it. A fresh run (`FRESH=1`) stands on nothing, as the lint's
// does.
//
// THE RED CRATES FIRST, A FAMILY A CALL: in the tree of a repair's builder, the crates whose lint the gate found red (`karo_lane`'s
// `red_lints`) are fixed before the others named. Each of the two groups first has its fixes, format and strict passes made in one
// cargo call a family and a pass (`joined.rs`); then each crate is linted strictly and judged in its turn.
//
// A CRATE BUILT ON A LIBRARY THAT DOES NOT COMPILE IS NOT FIXED (S3698): it is red, told as waiting on that library (`waiting.rs`), with no
// pass run, and in each group a crate comes after those it is built on, so that the library is met first. THE CALL WRITES AS IT GOES, so a
// name does not stand for the whole run as a lint's does: it is forgotten as that library's own turn begins, which finds it again where it
// is still so, and where a fix that broke the library is put back.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use super::super::own_writes::own;
use super::super::run::{cargo_fix, Ran};
use super::super::waiting::{after_those_below, waiting};
use super::super::{assertline, crates, shown, Kept, Reads, Verdict, World};
use super::ahead::{self, Judged};
use super::undo::{loud, sources, taken_back, Files, Wrote};
use crate::Reply;
use karo_project::answer::{told, End};

// What clippy is told beside each pass to make it fix: without the last two it refuses to edit a tree that an earlier pass or crate
// already changed.
pub(super) const FIX: [&str; 3] = ["--fix", "--allow-dirty", "--allow-staged"];

// THE LINTS HELD BACK (a knob, its value a guess): lints whose machine fix is not applied, each passed as `-A <lint>`, so that its
// suggestion is left to the builder. Every other machine-applicable suggestion is taken: a wrong one is caught by the batch's next gate
// like any other edit. A lint belongs here once its fix is seen to be wrong, as these were (534 D2):
//
// - `cmp_owned` turns `v.to_string() == o` into `*v == o`, which differs where `v`'s text is not its value (a JSON string has quotes);
// - `double_comparisons` turns `a > b || a < b` into `a != b`, which is true where a figure is NaN and the first is not;
// - `double_ended_iterator_last` turns `.last()` into `.next_back()`, which runs a closure that keeps a state on the last item alone;
// - `filter_map_bool_then` writes the closure's pattern twice, so each name one half does not use is a new finding (three at one site);
// - `let_and_return` makes a value the block's last expression, whose temporaries (a lock's guard) are dropped after the block's own
//   variables and no longer before them;
// - `must_use_candidate` keeps the behavior, but 76 marks it added made 100 new findings (S3163);
// - `unused_imports` and `wildcard_imports` judge an import by one build setup: the first takes out what the tests still use, and is
//   mended apart ([`super::imports`]), and the second writes out a glob's names as the library alone uses them.
//
// Tried the same way and still applied, as no case changed what the code did: `unnecessary_lazy_evaluations`, `redundant_closure` and
// `redundant_closure_for_method_calls`.
pub(super) const HELD_BACK: [&str; 8] = [
    "clippy::cmp_owned",
    "clippy::double_comparisons",
    "clippy::double_ended_iterator_last",
    "clippy::filter_map_bool_then",
    "clippy::let_and_return",
    "clippy::must_use_candidate",
    "clippy::wildcard_imports",
    "unused_imports",
];

// How often the unused imports of a crate are taken out before it is left as red as it is, since one gone can leave another unused: as
// many times as cargo's own fix tries a file.
const ROUNDS: usize = 4; // PROCESS: GUESS

// The words after `--` for a fix pass: each lint of `held` allowed.
pub(in crate::rustc) fn allowed(held: &[&str]) -> Vec<String> {
    held.iter()
        .flat_map(|l| ["-A".to_owned(), (*l).to_owned()])
        .collect()
}

// The words after `--` for every pass of one fix call: the lints held back, and a name of the call's own.
//
// WHY THE NAME (534 T27): cargo's fix builds the crates it is asked for anew, but for one it first met as another's dependency, which it
// takes as fresh where nothing it reads has changed. A library fixed is not byte for byte the one a plain build made, so those taken as
// fresh no longer fitted the ones built anew (`error[E0460]: found possibly newer version of crate`), and a family's joined fix after
// another family's ended 101 in 20 seconds. Clippy's words are among what cargo reads of a crate: a name no earlier call had makes every
// library an earlier one left stale, and cargo then builds them in their order. All the passes of one call share it.
pub(super) fn after() -> Vec<String> {
    let now = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH);
    let call = now.unwrap_or_default().as_nanos();
    let mut words = allowed(&HELD_BACK);
    words.push(format!("--cfg=karo_fix_{call}"));
    words
}

// The step of a crate's verdict line (the file's opening comment).
pub(in crate::rustc) const STEP: &str = "lint-fix";

// A crate's verdict: `kept` where its fix was skipped, else by its code, `clean` on 0 and on any other `waits` where its words `why` are a
// waiting crate's, else `red`.
pub(in crate::rustc) fn verdict(code: i32, kept: bool, why: &str) -> &'static str {
    match (kept, code) {
        (true, _) => "kept",
        (false, 0) => "clean",
        (false, _) if waiting(why) => "waits",
        (false, _) => "red",
    }
}

// A crate's verdict line: its turn from `began`, its code and its `verdict` ([`verdict`]).
pub(in crate::rustc) fn said(
    world: &World,
    manifest: &Path,
    began: SystemTime,
    code: i32,
    verdict: &str,
) {
    let mut fields = serde_json::Map::new();
    fields.insert("crates".into(), serde_json::json!([shown(world, manifest)]));
    fields.insert("verdict".into(), serde_json::json!(verdict));
    super::super::phase::wrote_with(world, STEP, (began, code), fields);
}

// A FIX THAT BROKE THE BUILD IS ROLLED BACK: `ran`'s words where its step failed, with each file the call `wrote` put back where its
// build broke. A build broke where a fix pass failed, which no `-D warnings` can have caused, or where the strict lint names
// a compiler error (`error[E`). WHY: the lane commits what the call leaves as a builder's head start, and clippy can break a build, as
// when its `--lib` pass takes out as unneeded a `mut` that a test still needs. Rolled back, the red reaches the builder as the gate
// named it. Where the strict lint names lints alone, the fixes stay. A library whose files were put back is not the one found broken.
fn failed(
    (world, manifest): (&World, &Path),
    ran: &Ran,
    step: &str,
    broke: bool,
    wrote: &Wrote,
) -> (i32, String) {
    let back = if broke || self::broke(ran) {
        let (undone, left) = wrote.back(&world.root);
        if undone > 0 || !left.is_empty() {
            world.broken.forget(manifest);
        }
        let sep = if left.is_empty() { "" } else { "; " };
        format!(
            ": its build broken, its fixes rolled back, {undone} file(s) as the call found them{sep}{left}"
        )
    } else {
        String::new()
    };
    (
        ran.code,
        format!(
            "{step}clippy exit {}{back})\n{}{}",
            ran.code, ran.stdout, ran.stderr
        ),
    )
}

// The crate's format, as `make format` writes it: its exit, and its words where it failed. A crate whose lint stands is formatted all
// the same, because the lane also asks `lint --fix` of a crate red in `format` alone, and a lint key reads code, not whitespace, so it
// does not see that red.
fn formatted(world: &World, manifest: &Path) -> (i32, String) {
    let ran = assertline::format_crate(world, manifest);
    let why = format!("format exit {})\n{}{}", ran.code, ran.stdout, ran.stderr);
    (ran.code, if ran.code == 0 { String::new() } else { why })
}

// [`formatted`], what it moved noted in `wrote`.
pub(super) fn format_noted(world: &World, manifest: &Path, wrote: &mut Wrote) -> (i32, String) {
    let at = manifest.parent().unwrap_or(&world.root);
    let before = sources(at);
    let done = formatted(world, manifest);
    wrote.rewrite(&before, at);
    done
}

// A crate whose lint stands: its format, then its strict lint where the format moved its files. Returns the exit and words of the first
// that failed, 0 where none did, and whether the skip holds, which is where the format left the files as `found` holds them. WHY THE
// SECOND LINT: the lane reads a call's exit 0 as every crate linting clean, so a crate the format moved cannot be passed on its old
// lint.
fn standing(world: &World, manifest: &Path, found: &Files) -> (i32, String, bool) {
    let mut wrote = Wrote::default();
    let (code, why) = own(world, || format_noted(world, manifest, &mut wrote));
    if code != 0 {
        return (code, why, false);
    }
    if sources(manifest.parent().unwrap_or(&world.root)) == *found {
        return (0, String::new(), true);
    }
    let (ran, _) = super::linted(world, manifest, None);
    if ran.code != 0 {
        let step = "still red under -D warnings after its format: ";
        let (code, why) = own(world, || {
            failed((world, manifest), &ran, step, false, &wrote)
        });
        return (code, why, false);
    }
    (0, String::new(), false)
}

// The call's rewrites undone, any file left standing named after `ran`'s words.
fn put_back(world: &World, wrote: &Wrote, ran: &mut Ran) {
    let (_, left) = wrote.back(&world.root);
    if !left.is_empty() {
        let _ = writeln!(ran.stderr, "the call's rewrites put back; {left}");
    }
}

// Whether a pass found the build broken.
fn broke(ran: &Ran) -> bool {
    format!("{}{}", ran.stdout, ran.stderr).contains("error[E")
}

// THE CALL'S OWN REWRITES of a crate whose strict lint `ran` is red and broke no build: what `rewrite` changes, told the crate's
// directory, then the format and the strict lint again. Returns the lint to judge the crate by and the count
// rewritten. A rewrite whose format fails, or whose lint finds a build error, is put back and `ran` stands, so a rewrite never hands on
// a worse red than the one it found; a file edited meanwhile is left and named after its words.
fn rewritten(
    world: &World,
    manifest: &Path,
    mut ran: Ran,
    rewrite: &mut dyn FnMut(&Path) -> usize,
) -> (Ran, usize) {
    let at = manifest.parent().unwrap_or(&world.root);
    let mut wrote = Wrote::default();
    let count = own(world, || {
        let before = sources(at);
        let count = rewrite(at);
        wrote.rewrite(&before, at);
        if count > 0 && format_noted(world, manifest, &mut wrote).0 != 0 {
            put_back(world, &wrote, &mut ran);
            return 0;
        }
        count
    });
    if count == 0 {
        return (ran, 0);
    }
    let (again, _) = super::linted(world, manifest, None);
    if broke(&again) {
        world.broken.forget(manifest);
        own(world, || put_back(world, &wrote, &mut ran));
        return (ran, 0);
    }
    (again, count)
}

// Each site of `format_push_string` or `format_collect` the red strict lint `ran` names, rewritten to `write!` ([`super::rewrite`]).
fn rewrites(world: &World, manifest: &Path, ran: Ran) -> (Ran, usize) {
    let found = super::rewrite::sites(&ran.stderr);
    if found.is_empty() || broke(&ran) {
        return (ran, 0);
    }
    rewritten(world, manifest, ran, &mut |at| {
        super::rewrite::rewrite(at, &found)
    })
}

// The imports every build setup calls unused, taken out of a crate whose strict lint `ran` is red ([`super::imports`]), and the count of
// files they went from. Asked only where `ran` names an unused import (534 T19): every pass of the strict lint runs past a red one, so an
// import no setup uses is named there, and the asking passes, whose other words after `--` compile the dependencies again, are spared.
fn imports(world: &World, manifest: &Path, mut ran: Ran) -> (Ran, usize) {
    let at = manifest.parent().unwrap_or(&world.root);
    let mut count = 0;
    for _ in 0..ROUNDS {
        if ran.code == 0 || broke(&ran) || !ran.stderr.contains("unused import") {
            break;
        }
        // read before the passes, so that a file edited while they compile is told and left
        let found = sources(at);
        let mut cuts = super::imports::unused(world, manifest);
        if cuts.is_empty() {
            break;
        }
        let (next, more) = rewritten(world, manifest, ran, &mut |_| {
            super::imports::cut(&found, std::mem::take(&mut cuts))
        });
        ran = next;
        if more == 0 {
            break;
        }
        count += more;
    }
    (ran, count)
}

// The fix passes, then the format, what each wrote noted in `wrote`: the exit and words of the first that failed, 0 where none did. A
// pass's files are read once it holds its slot, so an edit made while it waited is what it found. Each write is said to the kept output
// on its own, never the waits between them (`own_writes.rs`). A first pass that another crate's broken library stopped, whose error this
// run has told, is told as waiting on it.
fn machine(world: &World, manifest: &Path, wrote: &mut Wrote, say: &mut String) -> (i32, String) {
    let at = manifest.parent().unwrap_or(&world.root);
    let after = after();
    let after: Vec<&str> = after.iter().map(String::as_str).collect();
    for (i, words) in super::passes(manifest).into_iter().enumerate() {
        let all = [loud(words).as_slice(), &FIX].concat();
        let mut before = Files::new();
        let mut ran = cargo_fix(world, &all, manifest, &after, &mut || before = sources(at));
        wrote.pass(&before, at, &ran);
        taken_back(&ran.stderr, say);
        if i == 0 {
            let (marks, _) = world.broken.noted_lint(manifest, &ran);
            ran.stderr.push_str(&marks);
            if let Some(waits) = world.broken.repeated(world, manifest, &ran) {
                return (waits.code, waits.stderr);
            }
        }
        if ran.code != 0 {
            return own(world, || failed((world, manifest), &ran, "", true, wrote));
        }
    }
    own(world, || format_noted(world, manifest, wrote))
}

// What the call rewrote itself: the files an unused import was taken out of and the sites rewritten to `write!`.
#[derive(Default)]
struct Own {
    imports: usize,
    sites: usize,
}

// One crate's fix: its passes with `--fix`, its format, then its strict lint, and where that is red, the imports no setup uses taken out
// ([`imports`]) and the sites the call can rewrite rewritten ([`rewrites`]), the strict lint again after each. Returns the exit and words
// of the first that failed, 0 where none did, and the counts of both; a failure that broke the build undoes what the call wrote
// ([`failed`]). Where `joined`, the family's call has already made the fixes and the format, which `wrote` holds, so only the strict lint
// is left, which `known` gives where it is known already. A fix cargo took back is told in `say`.
fn fixed(
    world: &World,
    manifest: &Path,
    mut wrote: Wrote,
    joined: bool,
    (known, say): (&mut dyn FnMut() -> Option<Ran>, &mut String),
) -> (i32, String, Own) {
    if !joined {
        let (code, why) = machine(world, manifest, &mut wrote, say);
        if code != 0 {
            return (code, why, Own::default());
        }
    }
    // the strict lint says what the fix passes' exit cannot (the file's opening comment)
    let ran = known().unwrap_or_else(|| super::linted(world, manifest, None).0);
    let (ran, imports) = imports(world, manifest, ran);
    let (ran, sites) = rewrites(world, manifest, ran);
    let count = Own { imports, sites };
    if ran.code != 0 {
        let step = "still red under -D warnings after the fixes: ";
        let (code, why) = own(world, || {
            failed((world, manifest), &ran, step, false, &wrote)
        });
        return (code, why, count);
    }
    (0, String::new(), count)
}

// What a crate's fix says it did where it lints clean. `stands`: its lint stood green before its format moved its files. `count`:
// what the call rewrote itself.
fn done(stands: bool, count: &Own) -> String {
    if stands {
        return "lint unchanged before its format, which moved its files; formatted, and the crate lints clean".to_owned();
    }
    let mut own = String::new();
    if count.imports > 0 {
        let _ = write!(
            own,
            "the imports no build setup uses taken out of {} file(s), ",
            count.imports
        );
    }
    if count.sites > 0 {
        let _ = write!(
            own,
            "{} site(s) of format_push_string or format_collect rewritten to write!, ",
            count.sites
        );
    }
    format!("clippy's machine fixes applied, {own}then formatted, and the crate lints clean")
}

// `found` in the order the call takes it: the crates whose lint the gate of the held repair found red, then the others, each group in
// the order named, but for a crate named before one it is built on.
fn red_first(
    world: &World,
    found: &[PathBuf],
    named: impl Fn(&PathBuf) -> bool,
) -> [Vec<PathBuf>; 2] {
    let (first, rest) = found.iter().cloned().partition(named);
    let ordered = |group| after_those_below(world, group, |m: &PathBuf| m);
    [first, rest].map(ordered)
}

// What a call says and how many crates it left red.
#[derive(Default)]
struct Out {
    stdout: String,
    stderr: String,
    // how each crate ended, for the answer
    ends: Vec<(String, End)>,
    bad: usize,
}

// `lint --fix` over the crates `named`, the red ones first, each in its turn once its family's joined call is made.
pub(in crate::rustc) fn run(world: &World, named: &[String]) -> Reply {
    let found = crates(&world.root, named);
    let mut inputs = Kept::read(world, "lint", Reads::Source, &found);
    let mut out = Out::default();
    let red = karo_text::layout::common_dir(&world.root)
        .map(|common| karo_lane::lane_log::promotion::red_lints(&common, &world.root))
        .unwrap_or_default();
    let in_repair = |m: &PathBuf| red.contains(&shown(world, m));
    ahead::sorted(world, &found, in_repair, &inputs);
    for group in red_first(world, &found, in_repair) {
        let mut joined = super::joined::fixed(world, &group, &found, &mut inputs, &mut out.stderr);
        let fixed: Vec<PathBuf> = joined.keys().cloned().collect();
        let mut judged = ahead::judged(world, &fixed, &inputs);
        for manifest in &group {
            let pre = joined.remove(manifest);
            turn(
                world,
                manifest,
                (&found, pre, &mut judged),
                &mut inputs,
                &mut out,
            );
        }
    }
    let _ = writeln!(
        out.stdout,
        "rust-checks: lint --fix ran on {} crate(s), {} failed - what clippy cannot fix by machine is left for the builder",
        found.len(),
        out.bad
    );
    out.stdout.push_str(&told("lint-fix", &out.ends));
    Reply {
        stdout: out.stdout,
        stderr: out.stderr,
        code: i32::from(out.bad > 0),
    }
}

// The crates of the call, what a crate's family's joined call wrote in it where one fixed it, and the strict lints made before the turns.
type Found<'a> = (&'a [PathBuf], Option<Wrote>, &'a mut Judged);

// One crate's turn: passed over where its lint stands green, red with no pass run where it waits on a broken library, else fixed and judged, and its green kept where it is left clean. `pre` is
// what its family's joined call wrote in it, none where no such call fixed it. Where the turn moved the crate's files the
// tree's content ids (`inputs`, of every crate `found`) are read again, so a later crate built on it is asked by what it now reads.
// PROCESS: COMPILER_PLACES_SHARED.builds_joined_by_family
fn turn(
    world: &World,
    manifest: &Path,
    (found, pre, judged): Found<'_>,
    inputs: &mut Kept,
    out: &mut Out,
) {
    let dir = shown(world, manifest);
    let began = karo_event_log::guards::event_log_hooks::began();
    let at = manifest.parent().unwrap_or(&world.root);
    let before = sources(at);
    let stands = pre.is_none() && Verdict::ask(world, "lint", manifest, Some(inputs)).1;
    // a skip reads `kept` only where its format passed and moved nothing: a red format is a red crate, and one the format moved is
    // linted strictly again
    let (code, why, kept, count) = if stands {
        let (code, why, kept) = standing(world, manifest, &before);
        (code, why, kept, Own::default())
    } else if let Some(waits) = world.broken.waits(world, manifest) {
        (waits.code, waits.stderr, false, Own::default())
    } else {
        // what is known of this library is of before its turn: a pass of it says so again where it is still broken
        world.broken.forget(manifest);
        let (joined, wrote) = (pre.is_some(), pre.unwrap_or_default());
        let mut known = || {
            let asked = judged.of(world, manifest, inputs);
            // a fix that wrote nothing left the crate's red as it was
            let same = || (sources(at) == before).then(|| ahead::stood(world, manifest, inputs));
            let ran = asked.or_else(|| same().flatten())?;
            world.broken.noted_kept(manifest, &ran.stderr);
            Some(ran)
        };
        let say = (
            &mut known as &mut dyn FnMut() -> Option<Ran>,
            &mut out.stderr,
        );
        let (code, why, count) = fixed(world, manifest, wrote, joined, say);
        (code, why, false, count)
    };
    said(world, manifest, began, code, verdict(code, kept, &why));
    if sources(at) != before {
        judged.moved();
        *inputs = Kept::read(world, "lint", Reads::Source, found);
    }
    let done = done(stands, &count);
    let end = if code == 0 { End::Passed } else { End::Broke };
    out.ends.push((dir.clone(), end));
    if kept {
        let _ = writeln!(
            out.stdout,
            "rust-checks: lint --fix on {dir}: lint unchanged - its last green result stands, nothing to fix; formatted"
        );
    } else if code == 0 {
        Verdict::ask(world, "lint", manifest, Some(inputs)).0.keep();
        let _ = writeln!(out.stdout, "rust-checks: lint --fix on {dir}: {done}");
    } else {
        out.bad += 1;
        let sep = if waiting(&why) { "\n" } else { " (" };
        let _ = writeln!(
            out.stderr,
            "rust-checks: lint --fix FAILED on {dir}{sep}{why}"
        );
    }
}
