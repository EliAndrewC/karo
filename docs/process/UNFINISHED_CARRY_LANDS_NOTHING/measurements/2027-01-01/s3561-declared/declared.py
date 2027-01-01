# What the hand-ins of a time met in Rust sources that only declares (imports, modules, whole items added at one place): how many stopped
# on it, how many were settled, and what those lost or hold twice: python3 declared.py <start, ISO UTC>. The three lines it ends with are
# the figures of S3561's looks. Its rules are written here a second time, in short. Reads the event log, the pool's log and git; writes nothing that stays.
import collections,glob,json,os,re,subprocess,sys,tempfile
R=os.path.abspath(__file__).split('/docs/process/')[0];since=sys.argv[1]
def git(*a): return subprocess.run(['git','-C',R,*a],capture_output=True,text=True,errors='replace')
common=git('rev-parse','--path-format=absolute','--git-common-dir').stdout.strip()
VIS=r'(pub(?:\([^)]*\))? )?'
def collapse(t):
    # each `use` at column 0 on one line
    out=[];buf=None
    for l in t.split('\n'):
        if buf is None and re.match(VIS+r'use ',l) and not l.rstrip().endswith(';'): buf=l;continue
        if buf is not None:
            buf+=' '+l.strip()
            if l.rstrip().endswith(';'):
                b=re.sub(r'\{ ','{',buf);b=re.sub(r',? \}','}',b);out.append(b);buf=None
            continue
        out.append(l)
    if buf is not None: out.append(buf)
    return '\n'.join(out)
def leaves(p):
    p=p.strip();i=p.find('{')
    if i<0: return [p]
    pre=p[:i];body=p[i+1:p.rindex('}')];out=[];d=0;c=''
    for ch in body+',':
        if ch==',' and d==0:
            if c.strip(): out+= [pre+x for x in leaves(c)]
            c='';continue
        d+=(ch=='{')-(ch=='}');c+=ch
    return out
def items(s):
    "leaf set of uses and mods, or None"
    u=[]
    for l in s.split('\n')[:-1]:
        if not l.strip(): continue
        m=re.fullmatch(VIS+r'use ([^;]*);',l)
        if m: u+=[(m[1] or '','use',x) for x in leaves(m[2])];continue
        m=re.fullmatch(VIS+r'mod (\w+);',l)
        if m: u.append((m[1] or '','mod',m[2]));continue
        return None
    return u
def three(o,b,t):
    O,B,T=map(items,(o,b,t))
    if None in(O,B,T): return None
    O,B,T=map(set,(O,B,T))
    return (O&T)|((O|T)-B)
def merge(s):
    with tempfile.TemporaryDirectory() as d:
        for n,x in zip('obt',s): open(d+'/'+n,'w').write(x)
        return subprocess.run(['git','merge-file','-p','--diff3',*[d+'/'+n for n in 'obt']],capture_output=True,text=True).stdout
ITEM=re.compile(r'(?:pub(?:\([^)]*\))? )?(?:const |async |unsafe )*(fn|struct|enum|trait|type|const|static|mod)\s+(\w+)')
def whole(s):
    ls=s.split('\n')[:-1];names=[];openi=False;state='start'
    nb=[l for l in ls if l.strip()]
    if not nb: return None
    for l in nb:
        if l[0] in ' \t': 
            if state!='in': return None
            continue
        if state!='in':
            if l.startswith(('//','#[')): state='head';continue
            m=ITEM.match(l)
            if not m: return None
            names.append(m[2]);state='end' if l.endswith((';','}')) else 'in'
        else:
            if l in('}','};',');','];',')') or l.endswith((');','];','};')): state='end'
            elif l.startswith(')') or l.startswith('where') or l=='{' or l.startswith('}'): pass
            else: return None   # raw strings too
    return names if state=='end' else None
def solve(s):
    m=merge([collapse(x) for x in s]);kinds=[]
    for h in re.finditer(r'^<<<<<<<[^\n]*\n(.*?)^\|\|\|\|\|\|\|[^\n]*\n(.*?)^=======\n(.*?)^>>>>>>>[^\n]*\n',m,re.S|re.M):
        o,b,t=h.groups();r=three(o,b,t)
        if r is not None: kinds.append(('imports',r,o,b,t));continue
        if not b:
            x,y=whole(o),whole(t);before=m[:h.start()].endswith('\n\n') or h.start()==0
            if x and y and not set(x)&set(y) and (before or (o.startswith('\n') and t.startswith('\n'))): kinds.append(('items',(x,y),o,b,t));continue
        kinds.append(('stop',None,o,b,t))
    return kinds
def has(t):
    c=collections.Counter()
    for l in collapse(t).split('\n'): c.update(items(l+'\n') or [])
    c.update(('','fn',n) for n in re.findall(r'^(?:pub(?:\([^)]*\))? )?(?:const |async |unsafe )*fn (\w+)',t,re.M))
    return c
rows={};done=collections.defaultdict(list)
for f in glob.glob(common+'/karo-events/*.jsonl'):
    for l in open(f,errors='ignore'):
        if '"overlap"' not in l or '.rs"' not in l: continue
        try:e=json.loads(l)
        except: continue
        if e.get('src')=='overlap' and e.get('form')=='no-commit' and e['t']>=since and e['outcome'] in('stopped','resolved'): rows[e['commit'],e['base']]=e
for l in open(common+'/builder-pool.log'):
    try:e=json.loads(l)
    except: continue
    if e.get('event')=='done' and e.get('handed_in'): done[e['detail'].split()[-1]].append((e['utc'],e['commit']))
n=collections.Counter();lost=[]
for (c,b),e in sorted(rows.items(),key=lambda r:r[1]['t']):
    n[e['outcome']]+=1;hit=False
    for p in [p for ps in e['conflicts'].values() for p in ps if p.endswith('.rs')]:
        s=[git('show',f'{r}:{p}') for r in(b,c+'^',c)]
        if any(x.returncode for x in s): continue
        s=[x.stdout for x in s];k=solve(s)
        if not k or any(x[0]=='stop' for x in k): continue
        hit=True;n[e['outcome']+' file']+=1
        if e['outcome']=='stopped': print('stopped, though it only declares:',e['t'][:16],e['task'],p);continue
        land=next((x for u,x in done[e.get('task','')] if u>=e['t'][:19]),None)
        land=git('show',f'{land}:{p}') if land else None
        if land is None or land.returncode: n['not landed']+=1;continue
        o,w,t=map(has,s);now=has(land.stdout)
        bad=[x for x in set(o)|set(t) if (x not in w and x not in now) or now[x]>max(1,o[x],t[x])]
        if bad: lost.append((e['task'],p,bad));print('lost or twice:',e['task'],p,bad)
    n[e['outcome']+' on declarations']+=hit
print(f"stopped on a Rust source {n['stopped']}, {n['stopped on declarations']} of them on a file that only declares; files settled and not found landed {n['not landed']}")
print(f"hand-ins stopped on a Rust source that only declares, in %: {100*n['stopped on declarations']/max(1,n['stopped']):.1f}")
print(f"files settled that lost a name or hold one twice: {len(lost)}")
print(f"files of declarations settled: {n['resolved file']}")
