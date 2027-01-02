// What as much work took before, and the savings taken off it, on tasks written here.

use karo_os::iso::{parse, utc};
use karo_os::tempdir::TempDir;
use serde_json::json;

use super::super::super::tests::{put, NOW};
use super::*;

const PAGE: &str = "docs/measured.md";

fn end() -> f64 {
    parse(&utc(NOW)).unwrap()
}

// `n` tasks of 200 lines, each finished an hour before the end, with `share` of what as much work took.
fn tasks(n: usize, share: [f64; 2]) -> Vec<Done> {
    let one = || Done {
        at: end() - HOUR,
        lines: 200,
        work: [670_000.0 * share[0], 150_000.0 * share[1]],
    };
    (0..n).map(|_| one()).collect()
}

// The commits of each task: one, named for it.
#[expect(
    clippy::unnecessary_wraps,
    reason = "the shape of the reader `held` takes"
)]
fn by_id(_: &str, tasks: &[Key]) -> Commits {
    let own = |(_, ids): &Key| (ids[0] != "S404").then(|| vec![(format!("{}abcdef", ids[0]), 9)]);
    Ok(tasks.iter().map(own).collect())
}

// Whether a stretch of `hours` with `tasks` is believed.
fn believed(root: &Path, hours: f64, tasks: &[Done]) -> bool {
    let span = (end() - hours * HOUR, end());
    held(root, &by_id, tasks, span).unwrap().1.is_none()
}

// Catches a bar that a cut to a sixth passes at any length, one that an honest stretch falls under, and the other agents' tokens not asked of.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn a_stretch_is_asked_for_more_of_what_was_usual_the_longer_it_is() {
    let dir = TempDir::new("as-before");
    // hours, the builders' share and the others', and whether it is believed
    let cases = [
        (24.0, [0.71, 0.28], true),
        (23.0, [0.59, 1.0], false),
        (23.0, [1.0, 0.1], false),
        (11.0, [0.68, 0.24], true),
        (6.0, [0.59, 0.19], true),
        (5.0, [0.45, 0.0], true),
        (5.0, [0.43, 1.0], false),
        (1.0, [0.37, 0.0], true),
        (1.0, [0.17, 0.1], false),
        (48.0, [0.17, 0.1], false),
    ];
    for (hours, share, good) in cases {
        let got = believed(&dir, hours, &tasks(9, share));
        assert_eq!(got, good, "{hours} {share:?}");
    }
    assert!(believed(&dir, 24.0, &[]));
    // a large change is asked for more than a small one
    let of = |lines: usize| Done {
        at: end(),
        lines,
        work: [0.0, 0.0],
    };
    let asked = [0, 1, 50, 150, 300, 700, 1500].map(|n| before(&[of(n)], &[])[0]);
    assert!(asked.is_sorted_by(|a, b| a < b), "{asked:?}");
}

// Catches a real saving that can never show, one taken on a bare word, and one taken off tasks finished before it landed.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn a_saving_counts_where_its_commit_and_its_measurement_are_there() {
    let dir = TempDir::new("as-before-saved");
    put(&dir.join(PAGE), "how\n");
    let low = tasks(9, [0.4, 1.0]);
    let row = |key: &str, v: Value| {
        let mut row = json!({"task": "standalone S7", "commit": "S7abcdef", "landed": utc(NOW - 7200), "whose": "builders",
            "before": 800_000, "after": 400_000, "measured": PAGE});
        row[key] = v;
        put(&dir.join(SAVINGS), &json!({"savings": [row]}).to_string());
        held(&dir, &by_id, &low, (end() - 24.0 * HOUR, end())).unwrap()
    };
    let (out, why) = row("after", json!(400_000));
    assert_eq!(why, None, "{out}");
    assert!(out.contains("S7, commit S7abcdef"), "{out}");
    let held_2 = out.contains("are 2.41 million, where as many with as many lines took 3.02");
    assert!(held_2, "{out}");
    let refused = [
        ("whose", json!("all"), "whose tokens"),
        ("commit", json!("S7"), "no such commit"),
        ("commit", json!("0123456789"), "no such commit"),
        ("task", json!("standalone S404"), "no such commit"),
        ("measured", json!("docs/none.md"), "the page of its"),
        ("measured", json!(""), "the page of its"),
        ("after", json!(900_000), "show no saving"),
        ("after", json!(0), "show no saving"),
        ("before", json!("much"), "show no saving"),
        ("landed", json!("lately"), "when it landed"),
    ];
    for (key, v, said) in refused {
        let (out, why) = row(key, v);
        assert!(why.is_some(), "{key}: {out}");
        let told = out.contains("NOT taken") && out.contains(said);
        assert!(told, "{key}: {out}");
    }
    // landed after the tasks were finished, and after the stretch
    let (out, why) = row("landed", json!(utc(NOW - 60)));
    assert!(why.is_some() && out.contains("A saving taken off"));
    let (out, why) = row("landed", json!(utc(NOW + 60)));
    assert!(why.is_some() && !out.contains("saving"), "{out}");
    // git's own words where the commits cannot be read
    row("landed", json!(utc(NOW - 7200)));
    let fails = |_: &str, _: &[Key]| -> Commits { Err("git: gone".to_owned()) };
    let got = held(&dir, &fails, &low, (end() - HOUR, end()));
    assert!(got.unwrap_err().ends_with("cannot be read: git: gone"));
}
