# S2953: what the successors of a stop at the cap spend before their first edit, with 95% ranges of 4,000 redraws. Read-only.
# usage: opening.py <runs.jsonl of ../../../../TASK_USAGE_LOGGED/measurements/2026-12-28/s2536-tokens/split.py>
import json,re,sys,random,statistics as st
random.seed(1)
B=sorted([r for r in map(json.loads,open(sys.argv[1])) if r['who']=='builder' and r['task']],key=lambda r:r['t0']);prev={};rows=[]
for r in B:
    k=tuple(r['task'][:2]);p=prev.get(k);prev[k]=r
    if not p: continue
    l=p['last']
    if 'REPAIR r' in r['first'] or (r['task'][2]=='closing-half' and p['task'][2]=='build-half') or re.search(r'light tree|keep/\S*light',l) or 'stopped before building' in l or max(s[1] for s in p['seq'])<295000 or 'handed in: ' in l: continue
    e=next((i for i,s in enumerate(r['seq']) if any(t[0]=='editing' for t in s[4])),r['n']-1)
    rows.append((r['price'],sum(s[3] for s in r['seq'][:e])))
sh=lambda x:sum(b for a,b in x)/sum(a for a,b in x)
bs=sorted(sh(random.choices(rows,k=len(rows))) for _ in range(4000));bm=sorted(st.median(a for a,_ in random.choices(rows,k=len(rows))) for _ in range(4000))
print(len(rows),'share before first edit %.1f%% (%.1f-%.1f)'%(100*sh(rows),100*bs[100],100*bs[3900]),'middle',st.median(a for a,_ in rows),bm[100],bm[3900],'chance above 900k %.2f'%(sum(m>9e5 for m in bm)/4000))
