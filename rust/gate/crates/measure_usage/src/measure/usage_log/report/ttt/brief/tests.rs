// Would catch: a builder given the brief of another tree, of the builder before it or of hours ago; the run of another brief; and a brief whose run no
// log has told as done at once.

use super::*;

const NONE: f64 = f64::NEG_INFINITY;

fn briefs(pool: &[(f64, &str)], runs: &[(f64, f64)]) -> Briefs {
    Briefs {
        pool: pool.iter().map(|(t, of)| (*t, (*of).to_owned())).collect(),
        runs: runs.to_vec(),
    }
}

// Asserts TASK_USAGE_LOGGED.ttt_line_clear_alone.
#[test]
fn a_builder_has_the_last_brief_of_its_tree_and_the_run_that_made_it() {
    let pool = [(1000.0, "b1"), (1002.0, "b2"), (2000.0, "b1")];
    // each run logs two lines, and one ran in another tree meanwhile
    let runs = [
        (999.5, 999.8),
        (999.503, 1012.0),
        (1001.4, 1009.0),
        (1999.9, 2003.0),
    ];
    let all = briefs(&pool, &runs);
    let of = |from, done| {
        let done = Some(done);
        Some(Brief { from, done })
    };
    assert_eq!(all.of("b1", 1013.0, NONE), of(999.503, 1012.0));
    assert_eq!(all.of("b2", 1011.0, NONE), of(1001.4, 1009.0));
    assert_eq!(all.of("b1", 2004.0, 1013.0), of(1999.9, 2003.0));
    // begun again in its tree with no brief of its own, one from long after, and a tree with none
    assert_eq!(all.of("b1", 1100.0, 1013.0), None);
    assert_eq!(all.of("b2", 1400.0, NONE), None);
    assert_eq!(all.of("b3", 1013.0, NONE), None);
    // a run that went on past the first word is told up to it
    assert_eq!(all.of("b1", 2002.0, 1013.0), of(1999.9, 2002.0));
}

// Asserts TASK_USAGE_LOGGED.ttt_line_clear_alone.
#[test]
fn the_steps_lie_end_to_end_up_to_the_first_word() {
    let spans = |brief: Brief| -> Vec<(Kind, (f64, f64))> {
        let each = told(brief, 1013.0).into_iter();
        each.map(|s| (s.kind, s.span)).collect()
    };
    let all = briefs(&[(1000.0, "b1")], &[(999.0, 1012.0)]);
    let two = vec![
        (Kind::Brief, (999.0, 1012.0)),
        (Kind::Start, (1012.0, 1013.0)),
    ];
    assert_eq!(spans(all.of("b1", 1013.0, NONE).unwrap()), two);
    // no log of its run: the pool's line is the start, and the two are one
    let old = briefs(&[(1000.0, "b1")], &[(900.0, 990.0)]);
    let one = vec![(Kind::Ready, (1000.0, 1013.0))];
    assert_eq!(spans(old.of("b1", 1013.0, NONE).unwrap()), one);
}

// Asserts TASK_USAGE_LOGGED.ttt_line_clear_alone.
#[test]
fn a_run_is_read_from_its_own_line_alone() {
    let line = |step: &str, make: &str| {
        format!("{{\"ev\":\"Phase\",\"step\":\"{step}\",\"make\":\"{make}\",\"t0\":\"1970-01-01T00:00:01Z\",\"t1\":\"1970-01-01T00:00:03Z\"}}")
    };
    let one = line("run", "builder-brief");
    assert!(is_run(&one) && !is_run(&line("run", "decide")));
    assert_eq!(run(&one), Some((1.0, 3.0)));
    assert_eq!(run(&line("build", "builder-brief")), None);
    assert_eq!(run("cut \"builder-brief\" \"Phase\""), None);
}

// Would catch the shorter of a run's two lines taken for the run.
// Asserts TASK_USAGE_LOGGED.ttt_line_clear_alone.
#[test]
fn of_a_run_s_two_lines_the_longer_is_its_end() {
    let all = briefs(&[(1000.0, "b1")], &[(999.5, 1001.0), (999.503, 1012.0)]);
    assert_eq!(all.of("b1", 1013.0, NONE).unwrap().done, Some(1012.0));
}
