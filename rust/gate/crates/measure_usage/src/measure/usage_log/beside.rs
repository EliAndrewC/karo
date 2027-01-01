// WORK THAT CAN GO SIDE BY SIDE, for the reports over many transcripts: one file's or one task's answer never needs another's. On a busy machine most of
// such a report is spent waiting, for the disk and for a turn at a processor: the openings of 7,981 transcripts took 117 s one after another,
// 16 of them processor time (534 T14).

use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread::ScopedJoinHandle;

// How many at once: the machine's other builders want its processors too.
// PROCESS: GUESS (as many as the other readers of transcripts have, `bash_calls.rs`)
const THREADS: usize = 8;

// `f` of each of `items`, in their order. It runs on another thread, so it must lean on no thread's own state.
pub fn each<T: Sync, R: Send>(items: &[T], f: impl Fn(&T) -> R + Sync) -> Vec<R> {
    let next = AtomicUsize::new(0);
    // each thread takes the next as it is free: a few are far longer than the rest
    let take = || {
        let nexts = std::iter::repeat_with(|| next.fetch_add(1, Ordering::Relaxed));
        let of = nexts.map_while(|n| Some((n, f(items.get(n)?))));
        of.collect::<Vec<_>>()
    };
    let mut all: Vec<(usize, R)> = std::thread::scope(|s| {
        let threads = (0..THREADS.min(items.len())).map(|_| s.spawn(take));
        let threads: Vec<_> = threads.collect();
        threads.into_iter().flat_map(ended).collect()
    });
    all.sort_by_key(|(n, _)| *n);
    all.into_iter().map(|(_, r)| r).collect()
}

// What the thread `of` came to; its panic is the caller's.
pub fn ended<R>(of: ScopedJoinHandle<'_, R>) -> R {
    of.join().unwrap_or_else(|e| std::panic::resume_unwind(e))
}

#[cfg(test)]
mod tests {
    use super::each;

    // Would catch an answer given in another's place, and one lost.
    #[test]
    fn every_item_is_answered_in_its_own_place() {
        let items: Vec<u64> = (0..500).collect();
        let slow_first = |n: &u64| {
            std::thread::sleep(std::time::Duration::from_micros(500 - n));
            n * 2
        };
        let want: Vec<u64> = items.iter().map(|n| n * 2).collect();
        assert_eq!(each(&items, slow_first), want);
        assert!(each(&items[..0], slow_first).is_empty());
    }

    // Would catch a fault in one file passed over, its task missing from a report that says nothing of it.
    #[test]
    #[should_panic(expected = "file 7")]
    fn a_panic_over_one_is_the_caller_s() {
        each(&[1, 7, 9], |n| assert_ne!(*n, 7, "file 7"));
    }
}
