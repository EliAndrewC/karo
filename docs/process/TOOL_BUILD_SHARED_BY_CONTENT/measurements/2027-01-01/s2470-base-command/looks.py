# Counts, in the event logs since a UTC time, what builders' trees did for a command that their kept tool build lacked: python3 -I looks.py <from UTC>
# `needless`: compiled, the tool unchanged and no reason (develop held the command: its build had failed, or the launcher passed it by).
# `long waits`: waits for develop's shared build past 10 minutes. `taken`: waits, and compiles of a command that develop did not hold yet.
# PROCESS: TOOL_BUILD_SHARED_BY_CONTENT.unchanged_tool_not_built
import datetime, glob, json, sys
start = sys.argv[1][:19]
needless = long = taken = 0
secs = lambda t: datetime.datetime.fromisoformat(t.replace('Z', '+00:00')).timestamp()
for f in glob.glob('/karo/.git/karo-events/*.jsonl'):
    for l in open(f, errors='ignore'):
        if '"tool-build"' not in l and '"tool-wait"' not in l: continue
        try: r = json.loads(l)
        except ValueError: continue
        if r.get('ev') != 'Phase' or r.get('t0', '') < start or '/.worktrees/b' not in r.get('clone', ''): continue
        why = r.get('kept_why', '')
        if r.get('step') == 'tool-wait':
            taken += 1; long += secs(r['t1']) - secs(r['t0']) > 600
        elif why.startswith('the kept build has no') and '(tool unchanged' in why:
            needless += why.endswith('(tool unchanged)'); taken += ', built for: develop has no' in why
print('needless builds %d' % needless); print('long waits %d' % long); print('taken %d' % taken)
