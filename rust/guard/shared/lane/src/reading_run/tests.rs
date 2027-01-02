use std::path::Path;

use super::{retry_wait, works_in};

fn argv(line: &str) -> Vec<String> {
    line.split(' ').map(str::to_owned).collect()
}

// The runner alone is the queue's. It would catch a shell or a reader that names the log taken for a live runner.
#[test]
fn only_the_runner_s_own_command_line_works_a_queue() {
    let log = Path::new("/c/run-1.log");
    let run = "/b/tool page-session --work /t/pages n [] [] /c/run-1.log";
    assert_eq!(works_in(&argv(run), log), Some("/t/pages"));
    let ended = [argv(run), vec![String::new()]].concat();
    assert_eq!(works_in(&ended, log), Some("/t/pages"));
    for other in [
        "bash -c x y z a b /c/run-1.log",
        "tail -f /c/run-1.log",
        "/b/tool page-session --work /t/pages n [] [] /c/run-2.log",
    ] {
        assert_eq!(works_in(&argv(other), log), None, "{other}");
    }
}

#[test]
fn a_retry_line_gives_its_minutes_and_no_other_line_does() {
    let line = "failed s1 rc=1 - waiting 15 min (reset in 15), then resuming it (no output)";
    assert_eq!(retry_wait(line), Some(15.0));
    assert_eq!(retry_wait("ended s1 rc=0"), None);
}
