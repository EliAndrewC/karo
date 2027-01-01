# 535 T36: the places in test-karo-gate.5.sh that run a whole fake build and in test-karo-gate.6.sh that start the launcher (a loop's is one), the cases of
# cases.tsv and starts.tsv no longer in their suite, and the green runs of both since a start (UTC, as the looks give it). ARGS: the start
import glob, json, os, re, subprocess, sys
start = sys.argv[1] if len(sys.argv) > 1 else ''
here = os.path.dirname(os.path.abspath(__file__))
def places(suite, names):
    code = [l for l in open(suite) if not l.lstrip().startswith('#') and not re.match(rf'({names})\(\)', l)]
    code = [re.sub(r'is "(\\.|[^"])*"', '', l) for l in code]
    return sum(len(re.findall(rf'(?<![\w./-])(?:{names})(?![\w./:-])', l)) for l in code)
builds = places('tests/hooks/test-karo-gate.5.sh', 'slotted|gate')
starts = places('tests/hooks/test-karo-gate.6.sh', 'lgate|cgate|said|both|why|refresh|wrapped|kept_said|asks|own60')
print(f'fake builds written in .5: {builds}, starts written in .6: {starts}')
print('builds and starts written:', builds + starts)
rows = [r.split('\t') for r in open(here + '/cases.tsv').read().splitlines()[1:]]
rows += [['karo-gate.6', r.split('\t')[0]] for r in open(here + '/starts.tsv').read().splitlines()[1:]]
print('cases with no holder:', sum(r[1] not in open(f'tests/hooks/test-{r[0]}.sh').read() for r in rows))
common = subprocess.run(['git', 'rev-parse', '--path-format=absolute', '--git-common-dir'], capture_output=True, text=True).stdout.strip()
green = 0
for f in glob.glob(common + '/karo-events/*.jsonl'):
    for line in open(f, errors='replace'):
        if ('"karo-gate.sh.5"' in line or '"karo-gate.sh.6"' in line) and '"step":"suite"' in line:
            d = json.loads(line)
            green += d.get('code') == 0 and d['t0'] >= start
print('green runs:', green)
