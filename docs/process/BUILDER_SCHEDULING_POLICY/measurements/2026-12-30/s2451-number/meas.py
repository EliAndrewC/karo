# Where measurements stand. As the code counts: a task has the points of ONE kind, the highest it is, then its saving in proportion. (built.py added
# a measurement's points to those of its other kind.) Their own wait stands beside the figures of built.py.
import statistics as st
import replay2 as r,built
T=r.T
def key(m):
    def k(x,t):
        s=100 if x['sev']!='D' else 0
        if x['sev']=='B': s=400
        if x['saves']: s=max(s,300)
        if x['sev']=='C': s=max(s,200)
        if x['meas']: s=max(s,m)
        return (built.head(x),-(s+20*x['pct']+.1*x['text']),x['n'])
    return k
def wait(s,g): return sorted(r.F(s.get(i,r.T1))-r.F(x['f']) for i,x in T.items() if g(x)) or [0]
for m in (100,150,250,350):
    s,f=r.run(key(m))
    w={i:r.F(min(f.get(i,r.T1),r.T1))-r.F(x['f']) for i,x in T.items()}
    a=sum(w[i]*T[i]['text']/r.DAY/r.N*100 for i in built.mins); b=sum(w[i]*T[i]['pct']/built.week for i in built.tok)
    c=wait(s,lambda x:x['sev']=='B'); q=wait(s,lambda x:x['meas']); v=wait(s,lambda x:x['saves'] and x['sev']!='B')
    left=lambda g:sum(g(x) and i not in s for i,x in T.items())
    print('MEAS',m,'| minutes %.0f tokens %.2f | critical mid %s longest %s | measurements %d mid %s not started %d | savings mid %s not started %d | other bugs not started %d | theoretical %d | rest %d'%(a,b,st.median(c),c[-1],len(q),st.median(q),left(lambda x:x['meas']),st.median(v),left(lambda x:x['saves']),left(lambda x:x['sev']=='C' and not x['saves']),left(lambda x:x['sev']=='D' and not x['saves']),left(lambda x:not x['sev'] and not x['saves'] and not x['meas'])),'| S2277 S2278',[r.F(s[i])-r.F(T[i]['f']) if i in s else '-' for i in('S2277','S2278') if i in T])
    if m==350: print('MEAS 350 against the five classes: minutes',built.rng and (lambda W:(W.__setitem__('m',(s,w)),built.rng(built.mins,lambda i:T[i]['text'],'m'),built.rng(built.tok,lambda i:T[i]['pct'],'m') if built.tok else '-')[1:])(built.W))
