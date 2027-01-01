"""Counts what the whole-tree `check process-idents` costs: the median processor seconds of five runs over those of five runs of
`check md-size`, a check nobody changed, by turns, so that a slower machine moves both. Also the problems it reports of a list's
`names` or of a task id, and the runs of the check logged since a time.

    python3 -I cpu.py <from UTC>
"""
import glob, json, resource, subprocess, sys
from datetime import datetime
from statistics import median


def at(text):
    return datetime.fromisoformat(text.replace("Z", "+00:00")).timestamp()


def run(check):
    before = resource.getrusage(resource.RUSAGE_CHILDREN)
    done = subprocess.run(["bash", "scripts/gates/karo-gate.sh", "check", check, "."], capture_output=True, text=True)
    after = resource.getrusage(resource.RUSAGE_CHILDREN)
    return after.ru_utime + after.ru_stime - before.ru_utime - before.ru_stime, done.stdout + done.stderr


ours, other, said = [], [], ""
for _ in range(5):
    cpu, said = run("process-idents")
    ours.append(cpu)
    other.append(run("md-size")[0])
print(f"process-idents {median(ours):.2f} processor seconds, md-size {median(other):.2f}")
print(f"times md-size {median(ours) / max(median(other), 0.01):.1f}")
print(f"names or id problems {sum('its names' in l or 'the task id' in l for l in said.splitlines())}")
common = subprocess.run(["git", "rev-parse", "--path-format=absolute", "--git-common-dir"], capture_output=True, text=True, check=True).stdout.strip()
runs = 0
for path in glob.glob(common + "/karo-events/*.jsonl"):
    for line in open(path, errors="replace"):
        if '"check:process-idents"' in line and '"Phase"' in line:
            row = json.loads(line)
            runs += at(row["t0"]) >= at(sys.argv[1])
print(f"runs {runs}")
