# 535 T18: the questions of a push still written as a launch of the gate each, in the tree as it stands; and since a start (UTC, as the
# looks give it) the red runs in a hundred of the three suites that run those scripts, and their green runs. ARGS: the start
import glob, json, re, subprocess, sys
start = sys.argv[1] if len(sys.argv) > 1 else ''
common = subprocess.run(['git', 'rev-parse', '--path-format=absolute', '--git-common-dir'], capture_output=True, text=True).stdout.strip()
ask = re.compile(r'"\$(?:TS/gates|RG_HERE|PG_HERE)/karo-gate\.sh" (?!push-checks|"\$@")[a-z]')
written = 0
for f in ('scripts/sync-with-main.sh', 'scripts/gates/review-gate.sh', 'scripts/gates/plan-gate.sh'):
    written += sum(len(ask.findall(line)) for line in open(f) if not line.lstrip().startswith('#'))
green = red = 0
for f in glob.glob(common + '/karo-events/*.jsonl'):
    for line in open(f, errors='replace'):
        if '"step":"suite"' in line and re.search(r'"(sync-with-main|review-gate|plan-gate)\.sh"', line):
            d = json.loads(line)
            if d['t0'] >= start:
                green, red = green + (d.get('code') == 0), red + (d.get('code') != 0)
print(f'asks written as a launch: {written}')
print(f'red runs in a hundred: {100 * red / (green + red) if green + red else 0:.0f}')
print(f'green runs: {green}')
