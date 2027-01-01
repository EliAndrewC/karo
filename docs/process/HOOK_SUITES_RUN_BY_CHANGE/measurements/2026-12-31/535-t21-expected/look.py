# 535 T21's three figures: suites with no expected time; red runs in a hundred of test-parts.1.sh, which holds the sum and its bar; and the suites
# in slow-suites.txt that have an expected time. ARGS: the start (an ISO time).
import glob, json, os, subprocess, sys
git = lambda *a: subprocess.run(['git', 'rev-parse', *a], capture_output=True, text=True).stdout.strip()
here = os.path.join(git('--show-toplevel'), 'tests/hooks')
of = lambda name, sep: {l.split(sep)[0] for l in open(f'{here}/{name}') if l.strip() and l[0] != '#'}
suites = {os.path.basename(f)[5:-3] for f in glob.glob(here + '/test-*.sh')}
want = of('expected-suites.tsv', '\t')
runs = {}
for f in glob.glob(git('--path-format=absolute', '--git-common-dir') + '/karo-events/*.jsonl'):
    for line in open(f, errors='replace'):
        if '"parts.sh.1"' in line and '"step":"suite"' in line:
            d = json.loads(line)
            if d['t0'] >= sys.argv[1]: runs[d['t0'], d.get('run')] = d.get('code')
print(f'suites with no expected time: {len(suites - want)}')
print(f'red runs in a hundred: {100 * sum(c != 0 for c in runs.values()) / max(1, len(runs)):.1f}')
print(f'slow suites with an expected time: {len(of("slow-suites.txt", None) & want)}')
