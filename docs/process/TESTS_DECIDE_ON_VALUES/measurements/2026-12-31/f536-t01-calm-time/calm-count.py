# Counts what builders' test runs were told of slow new tests since a time: those named at 100 ms or more, and those that a busy machine let by.
# calm-count.py [<days>, 3]: from the event log's `test` lines (`slow_new` and `slow_spared`, which rust/gate/crates/rustc/src/rustc/new_slow.rs gives).
import datetime
import glob
import json
import os
import subprocess
import sys

days = float(sys.argv[1]) if len(sys.argv) > 1 else 3.0
since = datetime.datetime.now(datetime.timezone.utc) - datetime.timedelta(days=days)
stamp = since.strftime("%Y-%m-%dT%H:%M:%S")
common = subprocess.run(["git", "rev-parse", "--path-format=absolute", "--git-common-dir"],
                        capture_output=True, text=True, check=True).stdout.strip()
# the tests that loaded.sh lends a crate: a trial, no builder's work
TRIAL = ("fast_", "half_work", "slow_work")
named, spared, unknown, under = 0, 0, 0, []
for log in glob.glob(os.path.join(common, "karo-events", "*.jsonl")):
    if os.path.getmtime(log) < since.timestamp():
        continue
    with open(log, errors="replace") as lines:
        for line in lines:
            if '"slow_new"' not in line and '"slow_spared"' not in line:
                continue
            try:
                row = json.loads(line)
            except ValueError:
                continue
            tests = [t for t in row.get("slow_new", []) if not t.startswith(TRIAL)]
            # one between the two bars is told too, and is no slow one missed
            let_by = [t for t in row.get("slow_spared", []) if not t["test"].startswith(TRIAL)]
            # past the refusal by the clock, and told for a lower bar once the load was taken out: too many show a check grown too lenient
            brought = [t for t in let_by if t.get("read", 0) >= 0.5 and (t["s"] < 0.1 or t["test"] in tests)]
            by = [t for t in let_by if t["s"] >= 0.1 and t["test"] not in tests]
            if row.get("t0", "") < stamp or row.get("make") not in ("builder-checks", "rust-test"):
                continue
            named += len(tests)
            spared += len(by)
            under += [(row.get("crate") or row.get("crates"), t["test"], t["s"], t["load"]) for t in brought]
            unknown += sum(t["load"] is None for t in by)
told = named + spared
print(f"TOLD {told}\nSPARED {spared}\nBROUGHT UNDER {len(under)}\nLOAD UNKNOWN {unknown}\nSPARED PERCENT {round(100 * spared / told) if told else 0}")
# each by name, to be timed again on a calmer machine (`make test-times`): one that takes 500 ms or more there was let by wrongly
for crate, test, calm, load in under:
    print(f"  under {crate} {test} {calm:.3f} s (load {load})")
