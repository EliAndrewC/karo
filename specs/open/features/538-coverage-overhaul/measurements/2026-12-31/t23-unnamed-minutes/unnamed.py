# counts the share of the builders' checks' seconds that no line names, and, whatever command ran them, the coverage reports' readings left on no line, over the runs begun between two times
import sys, json, glob, datetime as d
def t(s): return d.datetime.fromisoformat(s.replace('Z', '+00:00')).timestamp()
lo = t(sys.argv[1]); hi = t(sys.argv[2]) if len(sys.argv) > 2 else float('inf')
CHECKS = {'builder-checks', 'crate-checks', 'rust-test', 'rust-recheck'}
KINDS = {'slot-wait', 'lock-wait', 'build', 'cover-build', 'tool-build', 'check', 'test', 'cover-run', 'lint', 'format'}
# `own_step` of where_time/columns.rs, its steps of the sources `rust` and `gate`; any of `check` is one
OWN = {'run-start', 'make-start', 'tool-start', 'run-keep', 'green-tree', 'meets-staging', 'base', 'unwired', 'reach-pick', 'own-pick',
       'slot-tell', 'kept-read', 'times-back', 'times-kept', 'shared-began', 'shared-back', 'cache-stop', 'cover-read'}
runs, seen = {}, set()
for f in glob.glob('/karo/.git/karo-events/*.jsonl'):
    for l in open(f, errors='replace'):
        if '"Phase"' not in l: continue
        try: r = json.loads(l)
        except ValueError: continue
        if r.get('run') is None or 't0' not in r or 't1' not in r: continue
        a, z = t(r['t0']), t(r['t1'])
        key = (r['run'], r['step'], a, z, str(r.get('crates')))
        if a < lo or a >= hi or key in seen: continue
        seen.add(key)
        runs.setdefault((r['run'], r.get('clone'), r.get('make')), []).append((a, z, r['step'], r.get('src')))
def union(spans):
    n, end = 0.0, float('-inf')
    for a, z in sorted(spans):
        n += max(0.0, z - max(a, end)); end = max(end, z)
    return n
whole = before = after = 0.0
long = reads = 0
checks = [x for k, x in runs.items() if k[2] in CHECKS]
for lines in checks:
    whole += max(x[1] for x in lines) - min(x[0] for x in lines)
    before += union([x[:2] for x in lines if x[2] in KINDS])
    after += union([x[:2] for x in lines if x[2] in KINDS | OWN or x[3] == 'check'])
for lines in runs.values():
    reads += sum(x[2] == 'cover-read' for x in lines)
    ran = [x[1] for x in lines if x[2] == 'cover-run']
    if ran:
        nxt = [x[0] for x in lines if x[0] >= max(ran) and x[2] != 'cover-run']
        long += bool(nxt) and min(nxt) - max(ran) > 10
print('runs: %d, minutes: %.1f' % (len(checks), whole / 60))
print('no kind before, percent: %.1f' % (100 * (whole - before) / whole if whole else 0))
print('no kind, percent: %.1f' % (100 * (whole - after) / whole if whole else 0))
print('coverage runs with over 10 s on no line after the tests: %d' % long)
print('coverage reports read, lines: %d' % reads)
