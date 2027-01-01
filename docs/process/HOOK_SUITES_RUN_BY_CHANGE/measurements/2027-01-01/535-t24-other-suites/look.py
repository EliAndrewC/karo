# 535 T24: since a start (UTC, as the looks give it), the middle times of the green runs of the suites given `guard_named` by this task, added up; the
# suites in tests/hooks/ that run a guard through the shim and do not ask it directly, but for `scratch-sweep-hooks`, which tries the launcher, and those of
# `guard-cases.sh`, which start it once or never; and how many green runs there were. ARGS: the start
import glob, json, os, re, statistics, subprocess, sys
from datetime import datetime
start = sys.argv[1] if len(sys.argv) > 1 else ''
common = subprocess.run(['git', 'rev-parse', '--path-format=absolute', '--git-common-dir'], capture_output=True, text=True).stdout.strip()
at = lambda s: datetime.fromisoformat(s.replace('Z', '+00:00')).timestamp()
names = '''agent-model agent-prefix agent-stall batching builder-brief builder-confine builder-memory builder-pool builder-stop checks clone-sync
conflict-marker discard event-log feature-approval foreground gate gate-write gm-tree idle-tests last-run ledger listed measure no-branch pool-idle
review-round set-down spec-commit stall-watchdog static-runs ttt-page wake-calls wakeup workflow'''.split()
took = {f'{n}-hooks.sh': [] for n in names}
for f in glob.glob(common + '/karo-events/*.jsonl'):
    for line in open(f, errors='replace'):
        if '"step":"suite"' in line:
            d = json.loads(line)
            for name in took:
                if f'"{name}"' in line and d.get('code') == 0 and d['t0'] >= start:
                    took[name].append(at(d['t1']) - at(d['t0']))
left = []
for link in glob.glob('tests/hooks/*-hooks.sh'):
    suite = f'tests/hooks/test-{os.path.basename(link)}'
    if os.path.islink(link) and os.path.exists(suite):
        code = re.sub(r'(^|\s)#.*', '', open(suite).read(), flags=re.M)
        # a call before `seen.sh` is read in is no call: the shell says so and the suite goes on, green, through the launcher
        read, call = re.search(r'^\s*(source|\.) .*/seen\.sh"', code, re.M), re.search(r'\bguard_named\b', code)
        asks = read and call and read.start() < call.start()
        if not asks and '/guard-cases.sh"' not in code and 'scratch-sweep' not in suite:
            left.append(suite)
print(f'green runs: {sum(map(len, took.values()))}')
print(f'middle green runs added s: {sum(statistics.median(v) for v in took.values() if v):.0f}')
print(f'suites that start the launcher at every case: {len(left)} {" ".join(left)}'.rstrip())
