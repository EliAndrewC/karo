# How often a task already at work ends before one started beside it does: python3 ends.py <start, ISO UTC>. Reads builder-pool.log, writes nothing
import json,re,statistics,subprocess,sys
from datetime import datetime
common=subprocess.run(['git','rev-parse','--path-format=absolute','--git-common-dir'],capture_output=True,text=True).stdout.strip()
at=lambda u:datetime.fromisoformat(u.replace('Z','+00:00')).timestamp()
open_={};runs=[]
for l in open(common+'/builder-pool.log',errors='replace'):
    if '"take"' not in l and '"release"' not in l: continue
    e=json.loads(l)
    if e.get('utc','')<sys.argv[1]: continue
    if e['event']=='take': open_[e['tree']]=at(e['utc'])
    if e['event']=='release' and e['tree'] in open_: runs.append((open_.pop(e['tree']),at(e['utc'])))
pairs=[(x,y) for x in runs for y in runs if y[0]<x[0]<y[1]]
print(f"{len(runs)} trees held, a median {statistics.median(b-a for a,b in runs)/60:.0f} min; what is left of one already at work: a median {statistics.median(y[1]-x[0] for x,y in pairs)/60:.0f} min")
print(f"the one at work ended before the one started beside it in {100*sum(y[1]<x[1] for x,y in pairs)/len(pairs):.0f}% of {len(pairs)} pairs")
