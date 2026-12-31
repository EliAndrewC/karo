# S3299: replays the green hook-suite runs: how many a bound of max(floor, K x slowest of the last N greens) would have killed
import json,glob,datetime,collections
R=[]
for f in glob.glob('/karo/.git/karo-events/*.jsonl'):
    for l in open(f,errors='replace'):
        if '"step":"suite"' not in l: continue
        d=json.loads(l)
        p=lambda s:datetime.datetime.fromisoformat(s.replace('Z','+00:00')).timestamp()
        R.append((p(d['t0']),d.get('name',''),p(d['t1'])-p(d['t0']),d.get('code'),d.get('make')))
R.sort()
print(len(R),'runs', sum(1 for r in R if r[3]==0),'green')
print('names with shard ids', sorted({r[1] for r in R if 'karo-gate' in r[1]})[:30])
for since in ('2026-12-01',):
  t=datetime.datetime.fromisoformat(since+'T00:00:00+00:00').timestamp()
  for N in (5,20):
   for K in (3,5,8):
    for F in (60,90,120,180,300):
      H=collections.defaultdict(list);kill=[];n=0;bs=[]
      for t0,nm,dur,c,mk in R:
        if c!=0: continue
        h=H[nm]
        if h and t0>=t:
          b=min(1200,max(F,K*max(h[-N:])));n+=1;bs.append(b)
          if dur>b: kill.append((round(dur),round(b),nm))
        h.append(dur)
      bs.sort()
      print(N,K,F,'killed',len(kill),'of',n,'median bound',round(bs[len(bs)//2]),'p90',round(bs[int(len(bs)*.9)]))
print('--- the bound taken: K 5, N 20, by floor, runs since 2026-12-01')
for F in (120, 150, 180):
    H = collections.defaultdict(list)
    kill = []
    for t0, nm, dur, c, mk in R:
        if c != 0:
            continue
        h = H[nm]
        if h and t0 >= t and dur > min(1200, max(F, 5 * max(h[-20:]))):
            kill.append((round(dur), nm))
        h.append(dur)
    print(F, len(kill), kill)
