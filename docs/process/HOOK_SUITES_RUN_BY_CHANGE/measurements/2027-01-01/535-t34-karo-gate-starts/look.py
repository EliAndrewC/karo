# 535 T34: the places in test-karo-gate.6.sh that start the launcher (a loop's is one), the moved cases of cases.tsv no longer in their suite, and the
# green runs of karo-gate.6 since a start (UTC, as the looks give it). ARGS: the start, and for a count of another copy its path
import glob, json, os, re, subprocess, sys
start = sys.argv[1] if len(sys.argv) > 1 else ''
suite = sys.argv[2] if len(sys.argv) > 2 else 'tests/hooks/test-karo-gate.6.sh'
code = [l for l in open(suite) if not l.lstrip().startswith('#') and not re.match(r'(lgate|cgate|said|both|why|refresh|wrapped|kept_said)\(\)', l)]
code = [re.sub(r'is "(\\.|[^"])*"', '', l) for l in code]
print('starts written:', sum(len(re.findall(r'(?<![\w./-])(?:lgate|cgate|said|both|why|refresh|wrapped|kept_said)(?![\w./:-])', l)) for l in code))
lost = 0
for row in open(os.path.join(os.path.dirname(os.path.abspath(__file__)), 'cases.tsv')).read().splitlines()[1:]:
    shard, label, _ = row.split('\t')
    lost += label not in open(f'tests/hooks/test-{shard}.sh').read()
print('moved cases with no holder:', lost)
common = subprocess.run(['git', 'rev-parse', '--path-format=absolute', '--git-common-dir'], capture_output=True, text=True).stdout.strip()
green = 0
for f in glob.glob(common + '/karo-events/*.jsonl'):
    for line in open(f, errors='replace'):
        if '"karo-gate.sh.6"' in line and '"step":"suite"' in line:
            d = json.loads(line)
            green += d.get('code') == 0 and d['t0'] >= start
print('green runs:', green)
