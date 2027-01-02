# The compilers and the places held in each phase of load.sh's looks, and when the count came to 4 after the limit was lowered. argv: its output.
import sys,collections
rows=[l.split() for l in open(sys.argv[1]) if len(l.split())==4]
for phase in ('full','lowered','raised'):
    w=[(int(s),int(n),int(t)) for p,s,n,t in rows if p==phase]
    for lo,hi in ((0,10),(10,20),(20,999)):
        g=[r for r in w if lo<=r[0]<hi]
        if g: print(f"{phase} {lo}-{min(hi,w[-1][0]+1)} s: {len(g)} looks, compilers median {sorted(r[1] for r in g)[len(g)//2]} most {max(r[1] for r in g)}, places held most {max(r[2] for r in g)}")
late=[r for r in rows if r[0]=='lowered' and int(r[2])>4]
print('last look over 4 compilers after the lowering:',(late[-1][1]+' s') if late else 'none')
