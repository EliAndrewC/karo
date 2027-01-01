// THE LOWEST CRATE OF A COVERAGE TASK GOES FIRST (538 T33). Each edit of a crate builds anew every one that is built on it. Trial 4 of 538
// ran `records` and `measure`, then edited `project` under both, and built them again: about 400 processor seconds. The page said
// the order in words (538 T22), and the builder took another. So in a tree held for a task marked `coverage: yes`, a coverage run over a crate
// that is built on another of that task's crates is refused until the lower one has run clean and stands as it ran.
//
// Two crates each built on the other (by their tests) have no order between them and go together. A crate the task does not name holds
// nothing up. The task's crates are those its file's header names.
// PROCESS: COVERAGE_FLOOR_FULL.own_lines_own_tests

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use karo_records::features::lookup::{path, At};
use karo_records::features::task_view::own_text;

use super::super::kept::depended;
use super::super::{crates, shown, World};

// The crates, by directory, that the header of a coverage task's file names; none for any other task.
fn named(root: &Path, text: &str) -> BTreeSet<String> {
    let mut parts = text.split("\n---\n");
    let head = parts.next().filter(|_| parts.next().is_some());
    let head = head.unwrap_or_default();
    if !head.lines().any(|l| l == "coverage: yes") {
        return BTreeSet::new();
    }
    head.split_whitespace()
        .map(|w| w.trim_matches(|c: char| !c.is_alphanumeric()))
        .filter(|w| w.starts_with("rust/") && root.join(w).join("Cargo.toml").is_file())
        .map(str::to_owned)
        .collect()
}

// The crates of the coverage tasks that the tree's `hold` names: its feature, then its tasks.
fn of_hold(root: &Path, hold: &str) -> BTreeSet<String> {
    let mut words = hold.split(' ');
    let feature = words.next().unwrap_or_default();
    let tasks = words.next().unwrap_or_default();
    let Ok(at) = path(At::Tree(root), feature) else {
        return BTreeSet::new();
    };
    let home = root.join(at);
    let texts = tasks.split(',').map(|t| own_text(&home, t));
    texts.flat_map(|text| named(root, &text)).collect()
}

// Each of `all`'s directories with those of `all` it is built on, by its library or its tests.
fn below(world: &World, all: &BTreeSet<String>) -> BTreeMap<String, BTreeSet<String>> {
    let every = crates(&world.root, &[]);
    let of = |dir: &String| {
        let manifest = world.root.join(dir).join("Cargo.toml");
        let under = depended(&world.root, &manifest, &every);
        let under = under.into_iter().map(|m| shown(world, m));
        (dir.clone(), under.filter(|d| all.contains(d)).collect())
    };
    all.iter().map(of).collect()
}

// The crates to run before `asked`: of those an asked one is built on and that are not `clean`, the ones that wait for no other.
fn first(
    below: &BTreeMap<String, BTreeSet<String>>,
    asked: &[String],
    clean: &dyn Fn(&str) -> bool,
) -> BTreeSet<String> {
    let on = |a: &str, b: &str| below.get(a).is_some_and(|under| under.contains(b));
    let waits = |a: &String| -> BTreeSet<String> {
        let under = below.get(a).into_iter().flatten();
        let under = under.filter(|b| !on(b, a) && !clean(b));
        under.cloned().collect()
    };
    let owed: BTreeSet<String> = asked.iter().flat_map(waits).collect();
    let lowest = |a: &&String| waits(a).is_empty();
    owed.iter().filter(lowest).cloned().collect()
}

// Why a coverage run over `asked` waits, in a tree held as `hold`; none where it may go.
pub(super) fn refused(
    world: &World,
    hold: &str,
    asked: &[String],
    clean: &dyn Fn(&str) -> bool,
) -> Option<String> {
    let all = of_hold(&world.root, hold);
    if all.len() < 2 {
        return None;
    }
    let first = first(&below(world, &all), asked, clean);
    if first.is_empty() {
        return None;
    }
    let first: Vec<String> = first.into_iter().collect();
    Some(format!(
        "rust-checks: cover not run - a crate asked for is built on others of this task that have not run clean as they stand, and each \
         edit of those builds it anew. Run them first, until they are clean:\n  timeout 170 make rust-recheck STEP=cover CRATE=\"{}\"\n\
         (COVER_OK=\"<reason>\" runs what you asked for now)\n",
        first.join(" ")
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn set(names: &[&str]) -> BTreeSet<String> {
        names.iter().map(|n| (*n).to_owned()).collect()
    }

    // The lowest unclean crate alone is named, a pair built on each other goes together, and clean ones hold nothing up. It would catch
    // an order that names a crate which is itself to wait, or two that wait for each other.
    // Asserts COVERAGE_FLOOR_FULL.own_lines_own_tests.
    #[test]
    fn the_lowest_crates_not_clean_go_first_and_no_two_wait_for_each_other() {
        // `low` and `pair` are built on each other, `mid` on both, `top` on all
        let below = BTreeMap::from([
            ("low".to_owned(), set(&["pair"])),
            ("pair".to_owned(), set(&["low"])),
            ("mid".to_owned(), set(&["low", "pair"])),
            ("top".to_owned(), set(&["low", "mid", "pair"])),
        ]);
        let table: [(&[&str], &[&str], &[&str]); 6] = [
            (&["top"], &[], &["low", "pair"]),
            (&["low", "top"], &["pair"], &["low"]),
            (&["top"], &["low", "pair"], &["mid"]),
            (&["top"], &["low", "pair", "mid"], &[]),
            (&["low", "pair"], &[], &[]),
            (&["another"], &[], &[]),
        ];
        for (asked, clean, want) in table {
            let asked: Vec<String> = set(asked).into_iter().collect();
            let got = first(&below, &asked, &|d| clean.contains(&d));
            assert_eq!(got, set(want), "{asked:?} {clean:?}");
        }
    }
}
