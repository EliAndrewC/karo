# The hand-ins of a window by the code lines each changed, and the minutes from the take of its tree: S1831's hand_ins.py in one git process
# each for diffs and files, its rules for a code line unchanged. Usage: hand_ins.py <repository> <from UTC> <to UTC> <rows.json>
import collections, json, re, statistics, subprocess, sys
from datetime import datetime as D
repo, A, B, out = sys.argv[1:5]
f = lambda s: D.fromisoformat(s.replace('Z', '+00:00'))
q = lambda v, p: (lambda s, i: round(s[int(i)] + (s[min(int(i) + 1, len(s) - 1)] - s[int(i)]) * (i - int(i)), 1))(sorted(v), (len(v) - 1) * p)
log = []
for l in open(repo + '/.git/builder-pool.log'):
    try: log.append(json.loads(l))
    except ValueError: pass
take, rows = {}, []
for e in log:
    t, v = e.get('tree'), e['event']
    if v == 'take' or v == 'brief' and (t not in take or take[t]['detail'] != e['detail']): take[t] = dict(e)
    if v == 'brief': take[t]['kind'] = e.get('kind')
    if v == 'done' and e.get('handed_in') and e.get('commit') and A <= e['utc'] < B: rows.append((e, take.get(t)))
ids = list(dict.fromkeys(e['commit'] for e, _ in rows))
known = subprocess.run(['git', '-C', repo, 'cat-file', '--batch-check'], input='\n'.join(ids), capture_output=True, text=True).stdout.split('\n')
gone = {l.split()[0] for l in known if l.endswith('missing')}
d = subprocess.run(['git', '-C', repo, 'show', '--stdin', '--format=@@@%H', '-U0', '--no-renames', '--', '*.rs', '*.sh'],
                   input='\n'.join(c for c in ids if c not in gone), capture_output=True, text=True, errors='replace').stdout
cat = subprocess.Popen(['git', '-C', repo, 'cat-file', '--batch'], stdin=subprocess.PIPE, stdout=subprocess.PIPE)
def tests_from(name):
    cat.stdin.write((name + '\n').encode()); cat.stdin.flush()
    head = cat.stdout.readline().split()
    if head[-1] == b'missing': return None
    s = cat.stdout.read(int(head[2]) + 1).decode(errors='replace').split('\n')
    return next((i for i, x in enumerate(s) if x.strip().startswith('#[cfg(test)]')), None)
size = {}
c, skip, intest, fn = None, True, False, ''
for l in d.split('\n'):
    if l.startswith('@@@'): c, skip, intest, fn = l[3:], True, False, ''; continue
    if l.startswith('diff --git'):
        fn = l.split(' b/')[-1]; size.setdefault(c, [0, 0])
        skip = bool(re.search(r'(^|/)(tests?|benches)/|tests?\.(rs|sh)$|_test', fn)); k = 0
        intest = False
    elif l.startswith('@@'):
        if fn.endswith('.rs') and not skip:
            if k == 0: k = tests_from(c + ':' + fn)
            intest = k is not None and int(re.search(r'\+(\d+)', l).group(1)) > k + 1
    elif not skip and not intest and l[:1] in ('+', '-') and not l.startswith(('+++', '---')):
        x = l[1:].strip()
        if x and not x.startswith('//') and not (fn.endswith('.sh') and x.startswith('#')): size[c][l[0] == '-'] += 1
full = {i: next((s for s in size if s.startswith(i)), None) for i in ids}
R = []
for e, t in rows:
    n = size.get(full[e['commit']])
    same = t and t['detail'] == e['detail']
    R.append(dict(utc=e['utc'], task=e['detail'], commit=e['commit'], code=n is not None, n=max(n) if n else 0, tree=e['tree'],
                  m=(f(e['utc']) - f(t['utc'])).total_seconds() / 60 if same else None, take=t and t['utc'], kind=t and t.get('kind')))
json.dump(R, open(out, 'w'))
print(len(rows), 'hand-ins,', len(ids), 'commits,', len(gone), 'gone')
days = sorted({r['utc'][:10] for r in R})
print('| window | size | changes | timed | median min | nine tenths |\n|---|---|---|---|---|---|')
for w in ['all'] + days:
    for lab, lo, hi in (('1 to 4', 1, 5), ('1 to 9', 1, 10), ('1 to 49', 1, 50)):
        g = [r for r in R if r['code'] and lo <= r['n'] < hi and w in ('all', r['utc'][:10])]
        v = [r['m'] for r in g if r['m'] is not None]
        print(f"| {w} | {lab} | {len(g)} | {len(v)} | {v and q(v, .5)} | {v and q(v, .9)} |")
