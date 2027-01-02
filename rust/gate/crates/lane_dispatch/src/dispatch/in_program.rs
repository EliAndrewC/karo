// WHAT STANDS IN FOR A NAME NOT GIVEN, in the gate's own program alone: a shell, the container's cgroup, the lane's launcher. One choice on
// values for every site, as a closure that only that program runs is reached by no test.

// What `named` says, else `own` where this is the gate's program (`gates`, by `crate::gate::exe`): under a test that names nothing there
// is none, and nothing of the machine's is started or read.
pub(crate) fn in_program(named: Option<String>, gates: bool, own: &str) -> Option<String> {
    named.or_else(|| gates.then(|| own.to_owned()))
}

#[cfg(test)]
mod tests {
    use super::in_program;

    // Catches the gate's own program left with no shell, launcher or cgroup of its own, a test that starts the machine's, and a name
    // given that either passes over.
    #[test]
    fn what_nobody_names_is_the_program_s_own_and_nothing_in_a_test() {
        let sh = || Some("sh".to_owned());
        assert_eq!(in_program(None, true, "sh"), sh());
        assert_eq!(in_program(None, false, "sh"), None);
        for gates in [true, false] {
            assert_eq!(in_program(sh(), gates, "other"), sh());
        }
    }
}
