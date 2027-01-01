# S3437: the sync-ins, pushes and stops written in the case files of the suite of scripts/sync-with-main.sh; the rows of cases.tsv whose test, or case that stays, is no
# longer in the tree; and since a start (UTC, as the looks give it) the suite's green runs and their middle time. ARGS: the start, and for the
# count of another copy the folder of its case files
import glob, json, os, re, statistics, subprocess, sys
from datetime import datetime
start = sys.argv[1] if len(sys.argv) > 1 else ''
folder = sys.argv[2] if len(sys.argv) > 2 else 'tests/hooks'
shell = ''.join(open(f).read() for f in sorted(glob.glob(folder + '/sync-with-main-cases.*.sh')))
code = [l for l in shell.splitlines() if not re.match(r"\s*#", l)]
run = r'(?:syncmain "\$D"|hung "\$D" "\$c"|\((?:kept|older)|"\$SYNC"|scripts/sync-with-main\.sh") (?:sync-in|push|done)\b'
print('runs of the script written:', sum(len(re.findall(run, l)) for l in code))
lost = 0
for line in open(os.path.join(os.path.dirname(os.path.abspath(__file__)), 'cases.tsv')).read().splitlines()[1:]:
    _, _, held, name, _ = line.split('\t')
    text, form = (shell, rf'^{name}\(\)') if held == 'stays' else (open(held).read() if os.path.exists(held) else '', rf'\bfn {name}\b')
    lost += not re.search(form, text, re.M)
print('cases with no holder:', lost)
common = subprocess.run(['git', 'rev-parse', '--path-format=absolute', '--git-common-dir'], capture_output=True, text=True).stdout.strip()
at = lambda s: datetime.fromisoformat(s.replace('Z', '+00:00')).timestamp()
took = []
for f in glob.glob(common + '/karo-events/*.jsonl'):
    for line in open(f, errors='replace'):
        if '"step":"suite"' in line and '"sync-with-main.sh"' in line:
            d = json.loads(line)
            if d.get('code') == 0 and d['t0'] >= start:
                took.append(at(d['t1']) - at(d['t0']))
print('green runs:', len(took))
print(f'middle green run s: {statistics.median(took) if took else 0:.0f}')
