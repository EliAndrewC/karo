// The loops a command spells, written out, where one cannot be.

use super::{expand, loop_expansions, run_by_programs, DEPTH};

// Asserts GUARD_EDIT_STATES_REASON.shell_route.
#[test]
fn a_loop_that_cannot_be_written_out_adds_nothing() {
    let of = |cmd: &str, at: usize, level: usize| {
        let mut out = Vec::new();
        expand(cmd, at, level, &mut out);
        out
    };
    let one = "for v in x; do echo $v; done";
    assert!(of(one, 9, 0).is_empty());
    assert!(of("for v in x; do echo hi; done", 0, 0).is_empty());
    assert_eq!(of(one, 0, DEPTH).len(), 1);
    assert_eq!(of("for v in \"a'b\"; do echo $v; done", 0, 0).len(), 1);
}

// Would catch a loop after two others, or after one of no words, left unread.
// Asserts GUARD_EDIT_STATES_REASON.shell_route.
#[test]
fn a_loop_after_others_is_written_out() {
    let two = "for a in 1; do :; done; for b in 2; do :; done; for c in x y; do echo $c; done";
    assert!(loop_expansions(two).iter().any(|e| e.contains("echo y")));
    let none = "for a in ; do :; done; for b in x; do echo $b; done";
    assert!(loop_expansions(none).iter().any(|e| e.contains("echo x")));
}

// Asserts GUARD_EDIT_STATES_REASON.shell_route.
#[test]
fn a_program_s_run_from_an_unknown_place_is_read_at_the_place_given_for_lost() {
    let cmd = "cd \"$X\" && python3 -c 'import os; os.system(\"make x\")'";
    let known = "python3 -c \"import os; open('/tmp/x','w').write('a'); os.system('make x')\"";
    let read = run_by_programs(known, "/tmp", "/lost");
    assert_eq!(read, [("make x".to_owned(), "/tmp".to_owned())]);
    let run = run_by_programs(cmd, "/tmp", "/lost");
    assert!(run.iter().any(|(_, at)| at == "/lost"), "{run:?}");
    let perl = "cd \"$X\" && perl -e 'system(\"make x\")'";
    let run = run_by_programs(perl, "/tmp", "/lost");
    assert!(run.contains(&("make x".to_owned(), "/lost".to_owned())));
}
