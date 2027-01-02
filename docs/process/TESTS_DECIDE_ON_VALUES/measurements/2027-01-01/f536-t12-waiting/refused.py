# Counts, over passes of made tests, those that the check would refuse with the limit on the whole ratio and with it on the waiting alone.
import csv,sys
n={k:{'old':0,'new':0,'old unsure':0,'new unsure':0} for k in('fast','half','slow')}; tests={k:0 for k in n}; high={'old':0,'new':0}; halfhigh={'old':0,'new':0}; names=[]; big=0; ratios=[]
for f in sys.argv[1:]:
    T={}
    for r in csv.DictReader(open(f),delimiter='\t'): T.setdefault((r['pass'],r['test']),[]).append({k:float(v) for k,v in r.items() if k!='test'})
    for (_,t),v in T.items():
        k=t.split('_')[0]; tests[k]+=1
        def over(r,bar,new):
            ratio=max(1,r['clock_before'],r['clock_after']); slower=min(r['cpu_before'],r['cpu_after'])
            wait=max(1,r['clock_before']/r['cpu_before'],r['clock_after']/r['cpu_after'])
            floor=min(r['read_ms'],max(0,r['cpu_ms']/slower-20)); calm=max(r['read_ms']/ratio,floor)
            by=2 if (wait if new else ratio)>3 else 1
            return calm>=by*bar or floor>=bar, calm>=bar
        ratios+=[max(r['clock_before'],r['clock_after']) for r in v]; big+=sum(max(r['clock_before']/r['cpu_before'],r['clock_after']/r['cpu_after'])>3 for r in v)
        for w in('old','new'):
            o=[over(r,10,w=='new') for r in v]
            if all(a for a,_ in o):
                n[k][w]+=1
                if k=='fast' and w=='new': names.append((t,[(r['read_ms'],r['clock_before'],r['clock_after']) for r in v]))
            elif all(b for _,b in o): n[k][w+' unsure']+=1
            if all(over(r,100,w=='new')[0] for r in v):
                if k=='slow': high[w]+=1
                if k=='half': halfhigh[w]+=1
print('tests',tests,'readings',len(ratios),'whole ratio over 3:',sum(x>3 for x in ratios),'waiting over 3:',big)
for k in n: print(k,'refused at 10 ms',n[k])
print('slow refused at 100 ms',high,'half refused at 100 ms',halfhigh); print(names)
