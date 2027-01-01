# S3709: the asks of a sync-in's scripts and of its merge drivers still written as a launch of the gate each, in the tree as it stands; and since a
# start (UTC, as the looks give it) the red runs in a hundred of the two suites that run those scripts, and their green runs. ARGS: the start
import glob, json, re, subprocess, sys
start = sys.argv[1] if len(sys.argv) > 1 else ''
common = subprocess.run(['git', 'rev-parse', '--path-format=absolute', '--git-common-dir'], capture_output=True, text=True).stdout.strip()
# the launcher called with no asker before it; the token's ask is of a push in the background alone
ask = re.compile(r'''(?<!gate_ask )(?<!"\$KARO_ASK" )"\$(?:HERE|KARO_SCRIPTS"?)/gates/karo-gate\.sh"? (?!github-token)[a-z]|\['bash', gate, ''')
written = 0
for f in ('scripts/sync-with-main.sh', 'scripts/take-tip.sh', 'scripts/state-sync.sh'):
    written += sum(len(ask.findall(line)) for line in open(f) if not line.lstrip().startswith('#'))
green = red = 0
for f in glob.glob(common + '/karo-events/*.jsonl'):
    for line in open(f, errors='replace'):
        if '"step":"suite"' in line and re.search(r'"(sync-with-main|state-sync)\.sh"', line):
            d = json.loads(line)
            if d['t0'] >= start:
                green, red = green + (d.get('code') == 0), red + (d.get('code') != 0)
print(f'asks written as a launch: {written}')
print(f'red runs in a hundred: {100 * red / (green + red) if green + red else 0:.0f}')
print(f'green runs: {green}')
