// The guard that holds a feature to being worked until it is set down. It is a crate of its own above the queue, whose readings
// it asks, so that only the guard and the gate's crates that read what runs are built on it.

// A guard that takes its place in the guard's fixed order, which names each through its own `guards` module.
pub mod guards {
    pub mod set_down_hooks;
}

// the git in memory its tests ask through `karo_git_seam` (S2363)
#[cfg(test)]
use karo_held_git as _;

#[cfg(test)]
mod tests {
    // Catches a test of a crate built on the queue reading the machine's own process table.
    // Asserts TESTS_DECIDE_ON_VALUES.slow_test_rewritten.
    #[test]
    fn a_dependent_s_test_looks_where_no_process_is() {
        let at = karo_queue::handout::idle::proc();
        assert_eq!(at, std::path::Path::new("/proc/no-processes"));
    }
}
