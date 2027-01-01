// The fixed compile a look reckons from the sampler's lines: its seconds on each side, and the builders over them.

use std::fmt::Write as _;

use karo_os::iso::epoch;

use super::settled::still;
use super::{sheet, World, DUE, SET};
use crate::measure::how_sure::stamp;

const BEFORE: &str = "2026-12-20T08:00:00Z..2026-12-20T12:00:00Z";
const AFTER: &str = "2026-12-20T12:30:00Z..2026-12-20T16:00:00Z";

// A sample a minute from 08:00 to 16:00. Before the set 6 builders, no wait and 2 GHz: 6.5 / 2 = 3.25 s. From it on 12 builders, a wait of 12
// per cent, which doubles a time, and 1.3 GHz: 6.5 * 2 / 1.3 = 10 s. So 3.08 times, 2.00 by the wait and 1.54 by the speed; 1.85 to 1.20.
// The power limit is 25 W before the set and `limit_after` from it on.
fn sampled(w: &World, limit_after: u32) {
    let mut out = "no sample\n".to_owned();
    for minute in 0..480 {
        let at = epoch("2026-12-20T08:00:00Z") + 60.0 * f64::from(minute);
        let (held, wait, ghz, limit) = if at < epoch(SET) {
            (6, 0, 2.0, 25)
        } else {
            (12, 12, 1.3, limit_after)
        };
        let held = vec!["\"S1\""; held].join(",");
        let _ = writeln!(out, "{{\"utc\":\"{}\",\"cpu_ghz\":{ghz},\"cpu_limit_w\":{limit},\"held\":[{held}],\"own\":{{\"cpu_some\":[90,{wait},90]}}}}", stamp(at));
        // one of before the speed was sampled counts on no side
        let _ = writeln!(
            out,
            "{{\"utc\":\"{}\",\"held\":[],\"own\":{{\"cpu_some\":[90,99,90]}}}}",
            stamp(at)
        );
    }
    let dir = w.place.common.join("karo-events/samples");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("mem-samples.jsonl"), out).unwrap();
}

const SAID: &str = "One fixed compile, reckoned from the samples: 3.2 s with 6.0 builders at 2.00 GHz and a power limit of 25 W before, 10.0 s with 12.0 builders at 1.30 GHz and a power limit of 18 W now, 3.08 times as long (2.00 by the wait for a processor, 1.54 by its speed, which falls with more cores at work as with a lower limit). Builders over that time, the work a minute can carry: 1.85 to 1.20. It explains and judges nothing.";

// Catches a figure reckoned wrong, one made up where a side has no samples, and hours that stood still counted in.
// Asserts SETTING_CHANGED_WITHOUT_TASK.trial_looked_at.
#[test]
fn a_fixed_compile_is_reckoned_over_any_hours_from_the_samples() {
    let mut w = still("fixed-asked");
    w.place.common = w.place.tree.join(".git");
    let ask = |before: &str| w.ask(DUE, &["fixed", "--before", before, "--after", AFTER]);
    assert!(ask(BEFORE)
        .stderr
        .starts_with("trials: under ten minutes of the sampler's lines"));
    sampled(&w, 18);
    // hand-ins every five minutes, so that no hour stands still
    let done = |n: u32| {
        format!(
            "{{\"utc\":\"{}\",\"event\":\"done\",\"tree\":\"b1\"}}\n",
            stamp(epoch("2026-12-20T07:50:00Z") + 300.0 * f64::from(n))
        )
    };
    let pool: String = (0..110).map(done).collect();
    std::fs::write(w.place.common.join("builder-pool.log"), pool).unwrap();
    let said = ask(BEFORE);
    assert_eq!(said.stdout, format!("{SAID}\nNo hours stood still.\n"));
    let stood = "2026-12-20T08:00:00Z..2026-12-20T11:55:00Z";
    w.ask(DUE, &["stood", "--stood", stood, "--why", "a move"]);
    assert_eq!(ask(BEFORE).code, 1);
    assert_eq!(ask("then").code, 1);
}

// Catches a look that leaves the figure out where the sheet asks for it, judges by it, or is counted as one that lacks it.
// Asserts SETTING_CHANGED_WITHOUT_TASK.trial_looked_at.
#[test]
fn the_look_tells_the_fixed_compile_where_its_sheet_asks() {
    let w = World::new("fixed-look");
    let row = "| a fixed compile | explains | `make fixed-compile BEFORE=<before> AFTER=<after>` | not measured |\n| waits | explains";
    let page = sheet("None.\n").replace("| waits | explains", row);
    w.put(".settings/sheets/builders.md", &page);
    w.squeezed();
    // one power cap: a trial over two is not judged
    sampled(&w, 25);
    w.set("builders", "12", SET, "");
    assert_eq!(w.ask(DUE, &["look"]).code, 0);
    let line = &w.kept()[0];
    assert!(line["word"]
        .as_str()
        .unwrap()
        .ends_with("a squeeze of compiled work"));
    assert!(line["tell"]
        .as_str()
        .unwrap()
        .ends_with(&SAID.replace("18 W", "25 W")));
    assert_eq!(line["fixed_compile"]["after"]["seconds"], 10.0);
    let listed = w.ask(DUE, &["list"]).stdout;
    assert!(
        listed.contains("\nFIXED COMPILE TOLD 1 FIXED COMPILE MISSING 0: "),
        "{listed}"
    );
}
