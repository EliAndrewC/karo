# Splits the day's work of timing slow new tests by the make command that ran it, from the event log: runs, tests told of and seconds read, of 2027-01-01.
import json,glob,collections
runs=collections.Counter();tests=collections.Counter();read=collections.Counter()
first,last='9',''
for f in glob.glob('/karo/.git/karo-events/*.jsonl'):
    for l in open(f,errors='replace'):
        if '"slow_new"' not in l and '"slow_spared"' not in l: continue
        try: r=json.loads(l)
        except ValueError: continue
        if r.get('step')!='test' or not r['t'].startswith('2027-01-01'): continue
        first,last=min(first,r['t']),max(last,r['t'])
        k=r.get('make'); runs[k]+=1
        told={s['test']:s['read'] for s in r.get('slow_spared',[])}
        names=set(told)|set(r.get('slow_new',[]))
        tests[k]+=len(names); read[k]+=sum(told.values())
print('from',first,'to',last)
for k in runs: print(k,'runs',runs[k],'tests',tests[k],'seconds read of those spared',round(read[k]))
