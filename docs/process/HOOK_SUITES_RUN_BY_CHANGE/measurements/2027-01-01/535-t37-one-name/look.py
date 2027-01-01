# 535 T37: how many records of a run hooks-test keeps under more than one name; how many of the tree's suites the runner refuses when asked
# by their own one name, and how many pairs of names it lets by; how many suites went green since a start (UTC, as the looks give it). ARGS: the start
import glob, os, subprocess, sys, tempfile
from datetime import datetime
start = sys.argv[1] if len(sys.argv) > 1 else ''
since = datetime.fromisoformat(start.replace('Z', '+00:00')).timestamp() if start else 0
common = subprocess.run(['git', 'rev-parse', '--path-format=absolute', '--git-common-dir'], capture_output=True, text=True).stdout.strip()
kept = glob.glob(common + '/hooks-test/*')
names = sorted(os.path.basename(f)[5:-3] for f in glob.glob('tests/hooks/test-*.sh'))
with tempfile.TemporaryDirectory() as d:
    # --stored reads the store alone, here an empty one, so no suite runs
    def refused(name):
        said = subprocess.run(['tests/hooks/hookrun.sh', '--stored', d + '/none', name, d + '/out'], capture_output=True, text=True).stderr
        return 'takes one guard' in said
    wrong = sum(refused(n) for n in names)
    by = sum(not refused(f'{a} {b}') for a, b in zip(names, names[1:]))
print(f'records under two names: {sum(" " in os.path.basename(f) for f in kept)}')
print(f'suites asked: {len(names)}')
print(f'single names refused and pairs let by: {wrong + by}')
print(f'suites gone green: {sum(f.endswith(".green") and os.path.getmtime(f) >= since for f in kept)}')
