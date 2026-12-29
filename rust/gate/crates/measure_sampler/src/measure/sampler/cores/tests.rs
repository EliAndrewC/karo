use karo_os::tempdir::TempDir;
use serde_json::{json, Map, Value};

use super::super::tests::put;
use super::{line, sampled};

// Catches the wait for the disk counted as use, a guest's time counted twice, one core's line read for the whole's, and a figure its
// file does not give kept as a zero.
#[test]
fn a_sample_holds_the_containers_time_and_the_hosts_busy_and_idle_time() {
    let dir = TempDir::new("sampler-cores");
    let (proc, cgroup) = (dir.join("proc"), dir.join("cgroup"));
    assert_eq!(sampled(&proc, &cgroup), Map::new());
    put(&cgroup.join("cpu.stat"), "usage_usec 77\nuser_usec 70\n");
    put(&proc.join("stat"), "cpu  1 2\n");
    assert_eq!(Value::from(sampled(&proc, &cgroup)), json!({"cpu_us": 77}));
    put(
        &proc.join("stat"),
        "cpu  1 2 4 100 200 8 16 32 1000 1000\ncpu0 9 9 9 9 9 9 9 9 9 9\n",
    );
    assert_eq!(
        Value::from(sampled(&proc, &cgroup)),
        json!({"cpu_us": 77, "host_busy_us": 630_000, "host_idle_us": 3_000_000})
    );
}

fn said(rows: &[(f64, Value)]) -> String {
    let rows: Vec<(f64, &Map<String, Value>)> = rows
        .iter()
        .map(|(at, r)| (*at, r.as_object().unwrap()))
        .collect();
    line(&rows, 120.0, 20.0)
}

// Catches a share taken over the samples' clock and not the host's own time, a span over a gap or a restart counted, a mean of unlike
// spans taken as if they were alike, and a sample that lost its counters passed over in the share read.
// Asserts SETTING_CHANGED_WITHOUT_TASK.judged_by_kind.
#[test]
fn the_cores_in_use_are_told_for_the_container_and_the_host() {
    let old = || (0.0, json!({"load1": 3.0}));
    let at = |t: f64, own: u32, busy: u32, idle: u32| {
        let row = json!({"cpu_us": own, "host_busy_us": busy, "host_idle_us": idle});
        (t, row)
    };
    for none in [vec![], vec![old()], vec![old(), at(10.0, 1, 1, 1)]] {
        let got = said(&none);
        assert!(got.contains("not in these samples"), "{got}");
    }
    let got = said(&[
        old(),
        at(10.0, 0, 0, 0),
        // a quarter and a half of 100, though the clock says one second
        at(11.0, 25, 50, 50),
        // all of 300 in use, two thirds of it here
        at(21.0, 225, 350, 50),
        // the container started again, then a gap, then a sample without its counters
        at(31.0, 5, 400, 60),
        at(900.0, 900, 900, 900),
        (910.0, json!({"load1": 3.0})),
    ]);
    assert_eq!(
        got,
        "  cores in use, of 20, over 2 spans between samples: this container 11.2 at the mean, 56% (median 9.2, 5.0 to 13.3); the whole host 17.5 at the mean, 88% (median 15.0, 10.0 to 20.0). CORES READ 83% of the samples since the first that holds them\n"
    );
}
