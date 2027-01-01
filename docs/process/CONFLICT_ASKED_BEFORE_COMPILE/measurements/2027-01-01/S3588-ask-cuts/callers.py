# lists, from a callgrind file, who calls each named function and the inclusive cost a caller
import re,sys,collections
names={};cost=collections.defaultdict(lambda:[0,0]);cur=None;callee=None;nextcall=None
def nm(s):
    m=re.match(r'\((\d+)\)(?: (.*))?$',s)
    if m.group(2):names[m.group(1)]=m.group(2)
    return m.group(1)
for l in open(sys.argv[1],errors='replace'):
    l=l.rstrip('\n')
    if l.startswith('fn='):cur=nm(l[3:])
    elif l.startswith('cfn='):callee=nm(l[4:])
    elif l.startswith('calls='):nextcall=int(l[6:].split()[0])
    elif nextcall is not None:
        c=cost[(callee,cur)];c[0]+=nextcall;c[1]+=int(l.split()[-1]);nextcall=None
for pat in sys.argv[2:]:
    print('##',pat)
    rows=[(v[1],v[0],names[k[0]],names[k[1]]) for k,v in cost.items() if re.search(pat,names[k[0]])]
    for r in sorted(rows,reverse=True)[:14]:print(f'{r[0]/1e6:8.1f}M {r[1]:6} {r[2][-70:]} <- {r[3][-110:]}')
