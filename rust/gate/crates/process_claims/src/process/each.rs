// Many files read side by side, their answers in the files' order. A check that reads the whole tree spends its time in the regexes it
// runs over each file, one file's answer never needing another's; one after another they take ten seconds and more on a busy
// machine.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, PoisonError};

// The threads at most: past a few they wait for processors that the machine's other builders hold.
// PROCESS: GUESS
const THREADS: usize = 8;

// `f` of each of `items`, in their order. `f` runs on another thread, so it must not lean on a thread's own state (what
// `karo_base::untracked::held` keeps).
//
// # Panics
// Where `f` does.
pub fn each<T: Sync, R: Send>(items: &[T], f: impl Fn(&T) -> R + Sync) -> Vec<R> {
    let cores = std::thread::available_parallelism().map_or(1, std::num::NonZero::get);
    let next = AtomicUsize::new(0);
    // each thread takes the next item as it is free, since a few files hold most of the text
    let all = Mutex::new(Vec::with_capacity(items.len()));
    let take = || {
        while let Some((at, item)) = Some(next.fetch_add(1, Ordering::Relaxed))
            .and_then(|at| items.get(at).map(|item| (at, item)))
        {
            let answer = f(item);
            all.lock()
                .unwrap_or_else(PoisonError::into_inner)
                .push((at, answer));
        }
    };
    std::thread::scope(|s| {
        let threads: Vec<_> = (0..cores.min(THREADS).min(items.len()))
            .map(|_| s.spawn(take))
            .collect();
        for t in threads {
            raised(t.join());
        }
    });
    let mut all = all.into_inner().unwrap_or_else(PoisonError::into_inner);
    all.sort_by_key(|(at, _)| *at);
    all.into_iter().map(|(_, r)| r).collect()
}

// PROCESS: COVERAGE_FLOOR_FULL.own_lines_own_tests
// A thread's panic carried on in the caller. Apart from [`each`], which is compiled again for each caller's types.
fn raised(end: std::thread::Result<()>) {
    if let Err(e) = end {
        std::panic::resume_unwind(e);
    }
}

#[cfg(test)]
mod tests {
    use super::each;

    // One function type for every case, so that each runs the one copy of `each` that the others do.
    #[expect(
        clippy::trivially_copy_pass_by_ref,
        reason = "`each` hands its items by reference"
    )]
    fn double(n: &usize) -> usize {
        assert_ne!(*n, 7007, "file 7007");
        n * 2
    }

    const DOUBLE: fn(&usize) -> usize = double;

    #[test]
    fn every_item_is_answered_in_its_own_place() {
        let items: Vec<usize> = (0..500).collect();
        let want: Vec<usize> = items.iter().map(|n| n * 2).collect();
        assert_eq!(each(&items, DOUBLE), want);
        assert!(each(&items[..0], DOUBLE).is_empty());
    }

    #[test]
    #[should_panic(expected = "file 7007")]
    fn a_panic_over_one_file_is_the_caller_s() {
        each(&(7000..7020).collect::<Vec<usize>>(), DOUBLE);
    }
}
