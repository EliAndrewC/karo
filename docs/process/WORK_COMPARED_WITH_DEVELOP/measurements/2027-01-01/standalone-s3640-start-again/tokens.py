# What the builders spent between a conflict met at the hand-in and their done line, beside their whole task: model calls, tokens read from
# the cache, written to it and put out, from the transcripts of the trees (S3640).
# python3 tokens.py <folder of transcripts> <out.json of starts.py>   Reads only.
import sys, json, glob, os, datetime, statistics as st
ts = lambda s: datetime.datetime.fromisoformat(s.replace('Z', '+00:00')).timestamp()
P, d = sys.argv[1], json.load(open(sys.argv[2])); seen = {}
def calls(tree):  # {message id: (time, cached, created, fresh, out)} of a tree's transcripts
    if tree not in seen:
        seen[tree] = {}
        for f in glob.glob(f"{P}/{tree.replace('/', '-').replace('.', '-')}/**/*.jsonl", recursive=True):
            for l in open(f, errors='replace'):
                if '"usage"' not in l: continue
                try: x = json.loads(l)
                except ValueError: continue
                m = x.get('message') or {}; u = m.get('usage')
                if u and x.get('timestamp'): seen[tree].setdefault(m.get('id'), (ts(x['timestamp']), u.get('cache_read_input_tokens', 0), u.get('cache_creation_input_tokens', 0), u.get('input_tokens', 0), u.get('output_tokens', 0)))
    return seen[tree].values()
for w in ('spared', 'met anyway'):
    rows = []
    for r in d['conflicts']:
        if not r['verdict'].startswith(w) or r['to_done_min'] is None: continue
        a, c = ts(r['take']), ts(r['utc']); b = c + r['to_done_min'] * 60 + 5
        whole = [x for x in calls(r['tree']) if a <= x[0] <= b]; part = [x for x in whole if x[0] >= c]
        if whole: rows.append((len(part), sum(x[1] for x in part), sum(x[2] + x[3] for x in part), sum(x[4] for x in part), len(whole), sum(x[1] for x in whole)))
    if not rows: print(w, 'none found'); continue
    s = [sum(r[i] for r in rows) for i in range(6)]
    print(f'{w}: {len(rows)} conflicts, {s[0]} model calls (middle {st.median(r[0] for r in rows)}), {s[1]/1e6:.1f}M cached, {s[2]/1e6:.2f}M written or fresh, {s[3]/1e3:.0f}k out; their whole tasks {s[4]} calls, {s[5]/1e6:.1f}M cached')
