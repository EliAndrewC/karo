# Would a narrower wait do for tasks that only serve one decision? How many of the pairs whose words do not meet stopped a hand-in, by whether
# both files say what they touch and whether both serve the very same rule: python3 narrower.py <start, ISO UTC>. Writes nothing.
import contextlib,io,os,sys
at=os.path.join(os.path.dirname(os.path.abspath(__file__)),'verbs.py')
src=open(at).read().replace('__file__',repr(at))
with contextlib.redirect_stdout(io.StringIO()): exec(src)
def rules(d): return set(re.findall(r'[A-Z][A-Z_]+\.[a-z_0-9]+',(re.search(r'^rule: (.*)$',open(root+'/'+where[d]).read(),re.M) or [0,''])[1]))
C=collections.defaultdict(collections.Counter)
for x,y in pairs:
    X,Y=T[x],T[y];shared=set(V[x])&set(V[y]);met=meet(say(X),say(Y))
    st=any(set(ps)&Y[5] for u,ps in conf[x]) or any(set(ps)&X[5] for u,ps in conf[y])
    if met: continue
    if not shared: k=['no decision in common']
    elif all(V[d][i]=='serves' for d in(x,y) for i in shared):
        k=['both serve it','both serve it, '+('both say what they touch' if X[2] and Y[2] else 'one says not'),'both serve it, '+('one rule' if rules(x)&rules(y) else 'two rules of it')]
        k.append('both serve it, '+('one feature' if x.split()[0]==y.split()[0]!='standalone' else 'not one feature'))
    else: k=['one writes it']
    for k in k: C[k]['pairs']+=1;C[k]['stopped']+=st
for k,c in sorted(C.items()): print(f"{k:45} {c['pairs']:5} pairs, {c['stopped']:4} stopped, {100*c['stopped']/c['pairs']:.0f}%")
