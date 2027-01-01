"""Each coverage run of lane_watch by itself since the UTC time given, beside the processor's clock as the sampler read it, and their median processor seconds."""
import datetime
import glob
import json
import statistics
import subprocess
import sys

since = sys.argv[1] if len(sys.argv) > 1 else "2026-12-29"
ask = ["git", "rev-parse", "--path-format=absolute", "--git-common-dir"]
common = subprocess.run(ask, capture_output=True, text=True).stdout.strip()


def at(utc):
    return datetime.datetime.fromisoformat(utc.replace("Z", "+00:00")).timestamp()


def rows(pattern, words):
    for log in glob.glob(common + pattern):
        for line in open(log, encoding="utf-8", errors="replace"):
            if all(w in line for w in words):
                try:
                    yield json.loads(line)
                except ValueError:
                    continue


runs = {
    (r["t0"], r["t1"], r["cpu"])
    for r in rows("/karo-events/*.jsonl", ('"cover-run"', 'lane_watch"'))
    if r.get("crates") == ["rust/gate/crates/lane_watch"] and r.get("t0", "") > since and r.get("cpu") and r.get("code") == 0
}
samples = [
    (at(r["utc"]), r["cpu_ghz"], r["load1"])
    for r in rows("/karo-events/samples/mem-samples*.jsonl", ('"cpu_ghz"',))
    if r.get("utc", "") > since
]
print("start\tclock s\tprocessor s\tmean GHz\tload")
for t0, t1, cpu in sorted(runs):
    near = [s for s in samples if at(t0) - 6 <= s[0] <= at(t1) + 6]
    mean = [f"{statistics.mean(s[i] for s in near):.2f}" if near else "-" for i in (1, 2)]
    print(t0, f"{at(t1) - at(t0):.1f}", cpu, *mean, sep="\t")
print(f"RUNS {len(runs)}")
print(f"MEDIAN PROCESSOR SECONDS {statistics.median(r[2] for r in runs) if runs else 0}")
