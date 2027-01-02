# Lays the points that `make usage-report` shares out beside those that `make week-usage` counts, over one stretch, and times `make work-price`.
# look.py <since> [<until>]. Prints REPORT <points> WEEK <points> APART <points between them> SECONDS <of one look at every price>; a figure
# that a command does not know prints as `unknown`, with that command's last line.
import os, re, subprocess, sys, time
from datetime import datetime, timezone


def make(*words):
    env = {**os.environ, "LAST_RUN_OK": "a figure read by the look at S3794"}
    done = subprocess.run(["make", *words], capture_output=True, text=True, env=env)
    return done.stdout + done.stderr


def figure(pattern, text):
    found = re.search(pattern, text, re.M)
    if not found:
        print("unknown:", (text.strip().splitlines() or ["no output"])[-1][:300])
    return float(found[1]) if found else None


now = datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")
since, until = sys.argv[1], sys.argv[2] if len(sys.argv) > 2 else now
report = figure(r"h, ([0-9.]+) points of the week", make("usage-report", f"SINCE={since}", f"UNTIL={until}"))
week = make("week-usage", f"SINCE={since}", f"UNTIL={until}")
rate, hours = figure(r"^NUMBER ([0-9.]+)", week), figure(r"points an hour over ([0-9.]+) hours", week)
if None not in (report, rate, hours):
    print(f"REPORT {report:.1f} WEEK {rate * hours:.1f} APART {abs(report - rate * hours):.1f}")
began = time.time()
make("work-price")
print(f"SECONDS {time.time() - began:.0f}")
