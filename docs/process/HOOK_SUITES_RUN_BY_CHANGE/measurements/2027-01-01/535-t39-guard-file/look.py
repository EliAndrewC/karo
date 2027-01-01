# 535 T39: how many lines of the guard-file-hooks suite start jq or sleep, how many of its 24 checks are gone, and, since a start (UTC, as the
# looks give it), how many green runs it had in the event log and the least time of them. ARGS: the start
import glob, json, re, subprocess, sys
from datetime import datetime
start = sys.argv[1] if len(sys.argv) > 1 else ''
common = subprocess.run(['git', 'rev-parse', '--path-format=absolute', '--git-common-dir'], capture_output=True, text=True).stdout.strip()
at = lambda s: datetime.fromisoformat(s.replace('Z', '+00:00')).timestamp()
took = []
for f in glob.glob(common + '/karo-events/*.jsonl'):
    for line in open(f, errors='replace'):
        if '"step":"suite"' in line and '"guard-file-hooks.sh"' in line:
            d = json.loads(line)
            if d.get('code') == 0 and d['t0'] >= start:
                took.append(at(d['t1']) - at(d['t0']))
text = open('tests/hooks/test-guard-file-hooks.sh').read()
# a call of one of the four helpers is a check, and so is each place that counts a pass itself, the helpers' own four apart
code = [l for l in text.splitlines() if not l.lstrip().startswith("#")]
checks = len(re.findall(r'^(?:check|hazard|case8|scripted) ', text, re.M)) + text.count('PASS=$((PASS+1))') - 4
print(f"lines that start jq or sleep: {sum(1 for l in code if re.search(r'(?:^|[;|({] *)(?:jq|sleep) ', l))}")
print(f'green runs: {len(took)}')
if took:
    print(f'least green run s: {min(took):.1f}')
print(f'checks fewer: {max(0, 24 - checks)}')
