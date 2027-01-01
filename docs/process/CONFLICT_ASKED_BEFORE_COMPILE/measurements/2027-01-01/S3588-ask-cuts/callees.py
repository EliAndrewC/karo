# lists what each named function calls and the inclusive cost of each call, from a callgrind file
import re,sys,collections
names={};cost=collections.Counter();own=collections.Counter();cur=callee=None;nc=None
def nm(s):
    m=re.match(r'\((\d+)\)(?: (.*))?$',s)
    if m.group(2):names[m.group(1)]=m.group(2)
    return m.group(1)
for l in open(sys.argv[1],errors='replace'):
    l=l.rstrip('\n')
    if l.startswith('fn='):cur=nm(l[3:])
    elif l.startswith('cfn='):callee=nm(l[4:])
    elif l.startswith('calls='):nc=1
    elif nc: cost[(cur,callee)]+=int(l.split()[-1]);nc=None
    elif cur and re.match(r'[+\-*\d]',l): own[cur]+=int(l.split()[-1])
for pat in sys.argv[2:]:
    print('##',pat)
    for (a,b),v in cost.most_common():
        if re.search(pat,names[a]) and v>12e6 and a!=b:print(f'{v/1e6:8.1f}M -> {names[b][-110:]}')
