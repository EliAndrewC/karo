// THE FIX COMES AFTER THE LINT, ON ITS RED CRATES ALONE, AND LINTS SIDE BY SIDE (534 T27). Asked over 85 changed crates the fixer took 129
// minutes: it fixed every one, where 19 were red, and linted each strictly in turn
// (`specs/open/features/534-validation-back-on/measurements/2027-01-01/t25-practice-run/results.md`). So, of `SOME` crates or more:
//
// - those whose lint nobody knows are linted first ([`sorted`]), and a green one is not fixed. Known red are a crate whose kept red stands
//   (`kept/red.rs`), one the held repair names, and every one where the caller says so (`KNOWN_RED`, the lane's word);
// - after their joined fix the red ones are linted strictly `wide`'s width at once ([`judged`]), and each crate's turn takes its answer;
// - a crate the fix left as it was keeps its red, and is not linted again ([`stood`]).
//
// Fewer go as they did, in turn: for one or two crates side by side saves nothing. `KARO_LINT_WIDE=0` puts every lint in turn.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use super::super::{Kept, Ran, Verdict, World};
use super::wide;

// The fewest crates linted together (a GUESS): as many as go at once.
const SOME: usize = 3; // PROCESS: GUESS
                       // The caller's word that every crate it names is red, set to anything: the lane names a red gate's own crates, some red in format alone.
pub(in crate::rustc) const KNOWN_RED: &str = "KARO_LINT_KNOWN_RED";

// PROCESS: COMPILER_PLACES_SHARED.large_lint_side_by_side
// The lints of `of`, `SOME` or more, side by side, each kept as it ends; nothing where they are fewer, or nothing may be kept.
fn together(world: &World, of: &[PathBuf], inputs: &Kept) -> BTreeMap<PathBuf, Ran> {
    let width = wide::at_once(world);
    if of.len() < SOME || width == 0 || world.no_reuse || inputs.git_dir.is_empty() {
        return BTreeMap::new();
    }
    let asked: Vec<_> = of
        .iter()
        .map(|m| (m, Verdict::ask(world, "lint", m, Some(inputs))))
        .collect();
    wide::linted_side_by_side(world, &asked, (width, Some(inputs)))
}

// The crate's red, where nothing its lint reads has moved since.
pub(super) fn stood(world: &World, manifest: &Path, inputs: &Kept) -> Option<Ran> {
    let (mut verdict, stands) = Verdict::ask(world, "lint", manifest, Some(inputs));
    (!stands).then(|| verdict.kept_red(world)).flatten()
}

// Lints each crate of `found` that stands green on nothing and that is not known to be red (`named`: the held repair's), so that only the red
// ones are left to fix.
pub(super) fn sorted(
    world: &World,
    found: &[PathBuf],
    named: impl Fn(&PathBuf) -> bool,
    inputs: &Kept,
) {
    if !world.root.var(KNOWN_RED).is_empty() {
        return;
    }
    let green = |m: &PathBuf| Verdict::ask(world, "lint", m, Some(inputs)).1;
    let unknown = found
        .iter()
        .filter(|m| !named(m) && !green(m) && stood(world, m, inputs).is_none());
    together(world, &unknown.cloned().collect::<Vec<_>>(), inputs);
}

// The strict lints of the crates their families' joined calls fixed, made before their turns.
#[derive(Default)]
pub(super) struct Judged {
    answers: BTreeMap<PathBuf, Ran>,
    // whether a turn has written since: an answer is then of other code than the crate now builds on
    moved: bool,
}

// The strict lints of `fixed`, but for those whose red stands.
pub(super) fn judged(world: &World, fixed: &[PathBuf], inputs: &Kept) -> Judged {
    let (mut answers, mut owed) = (BTreeMap::new(), Vec::new());
    for m in fixed {
        match stood(world, m, inputs) {
            Some(red) => drop(answers.insert(m.clone(), red)),
            None => owed.push(m.clone()),
        }
    }
    answers.extend(together(world, &owed, inputs));
    Judged {
        answers,
        moved: false,
    }
}

impl Judged {
    // A turn has written in a crate.
    pub(super) fn moved(&mut self) {
        self.moved = true;
    }

    // The crate's answer, none where its turn is to lint it: it was not asked, or a turn has written since and it does not stand as green.
    pub(super) fn of(&mut self, world: &World, manifest: &Path, inputs: &Kept) -> Option<Ran> {
        let ran = self.answers.remove(manifest)?;
        let stands =
            !self.moved || ran.code == 0 && Verdict::ask(world, "lint", manifest, Some(inputs)).1;
        stands.then_some(ran)
    }
}
