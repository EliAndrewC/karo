# Counts, for the 122 slow tests that three days added, the builders' runs a day that had each among a crate's three slowest, and the seconds it took there.
import glob,json,collections,csv,datetime
slow={}
for l in open('docs/process/TESTS_DECIDE_ON_VALUES/measurements/2026-12-31/new-slow-tests/slow.tsv'):
    p=l.rstrip('\n').split('\t'); slow[tuple(p)]=p
print(list(slow)[:3])
names={q for p in slow for q in p if '::' in q}
runs=collections.Counter(); sec=collections.Counter(); first=last=None; rows=0; crates=collections.Counter()
for log in glob.glob('/karo/.git/karo-events/*.jsonl'):
    for line in open(log,errors='replace'):
        if '"step":"test"' not in line: continue
        try: r=json.loads(line)
        except ValueError: continue
        if r.get('make') not in ('builder-checks','rust-test'): continue
        t=r['t0']
        if t>'2026-12-28': crates.update(r.get('crates',[])) 
        if 'slowest' not in r: continue
        rows+=1; first=min(first or t,t); last=max(last or t,t)
        for s in r['slowest']:
            if s['name'] in names: runs[s['name']]+=1; sec[s['name']]+=s['secs']
print(first,last,rows,'names',len(names),'seen',len(runs),'runs',sum(runs.values()),'secs',round(sum(sec.values())))
print(runs.most_common(8)); print(len(crates),sum(crates.values()),crates.most_common(6))
