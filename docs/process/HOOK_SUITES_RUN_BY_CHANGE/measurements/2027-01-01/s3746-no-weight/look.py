# S3746: how many of two cases a `set -u` suite with no WEIGHT runs; and since a start (UTC, as the looks give it), the kept red logs where
# run_parts said a case did not run, and the green runs of the suites that deal by it. ARGS: the start
import glob, json, os, re, subprocess, sys
from datetime import datetime
start = sys.argv[1] if len(sys.argv) > 1 else ''
case = 'set -u; PASS=0 FAIL=0; . tests/hooks/parts.sh; case_a() { PASS=$((PASS+1)); }; case_b() { PASS=$((PASS+1)); }; CASES=(case_a case_b); run_parts 2; echo "$PASS"'
ran = subprocess.run(['bash', '-c', case], capture_output=True, text=True).stdout.split()
common = subprocess.run(['git', 'rev-parse', '--path-format=absolute', '--git-common-dir'], capture_output=True, text=True).stdout.strip()
since = datetime.fromisoformat(start.replace('Z', '+00:00')).timestamp() if start else 0
red = sum('FAIL  run_parts:' in open(f, errors='replace').read() for f in glob.glob(common + '/karo-hooks-failed/**/*', recursive=True) if os.path.isfile(f) and os.path.getmtime(f) >= since)
# a suite's job name: test-<guard>.<k>.sh runs as <guard>.sh.<k>
dealing = {re.sub(r'^test-(.*?)(\.\d+)?\.sh$', r'\1.sh\2', os.path.basename(f)) for f in glob.glob('tests/hooks/test-*.sh') if re.search(r'^\s*run_parts ', open(f).read(), re.M)}
green = 0
for f in glob.glob(common + '/karo-events/*.jsonl'):
    for line in open(f, errors='replace'):
        if '"step":"suite"' in line:
            d = json.loads(line)
            green += d.get('code') == 0 and d['t0'] >= start and d.get('name') in dealing
print(f'cases run of two: {ran[-1] if ran else 0}')
print(f'red logs naming an unrun case: {red}')
print(f'green runs of dealing suites: {green}')
