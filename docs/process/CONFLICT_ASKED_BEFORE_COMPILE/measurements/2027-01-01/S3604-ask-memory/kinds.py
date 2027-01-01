# sums a callgrind file's own costs by kind of work, every instruction in one kind
import re,sys,collections
names={};own=collections.Counter();cur=None;call=False
def nm(s):
    m=re.match(r'\((\d+)\)(?: (.*))?$',s)
    if m.group(2):names[m.group(1)]=m.group(2)
    return m.group(1)
for l in open(sys.argv[1],errors='replace'):
    l=l.rstrip('\n')
    if l.startswith('fn='):cur=nm(l[3:])
    elif l.startswith('cfn='):nm(l[4:])
    elif l.startswith('calls='):call=True
    elif call:call=False
    elif cur and re.match(r'[+\-*\d]',l):own[cur]+=int(l.split()[-1])
K=[('digests (callgrind\'s own)','sha256'),('memory given, taken back and copied',r'malloc|^free|calloc|_int_|unlink_chunk|sysmalloc|memcpy|memmove|memset|raw_vec|__rdl|__rust_(al|de|re)|alloc_impl|finish_grow|mremap|drop_in_place|arena'),
('JSON read and written','serde_json|indexmap'),('patterns','regex|aho_corasick|memchr::'),('hashing for maps','sip|hashbrown|hash_one|hash'),
('lines and texts cut',r'plan_text|core::str|memchr|memcmp|strlen|Lines|trim|slice::|str::|bcmp'),('formatting','fmt::')]
t=collections.Counter();det=collections.defaultdict(collections.Counter)
for f,v in own.items():
    n=names.get(f,'?')
    k=next((k for k,p in K if re.search(p,n)),'the rest')
    t[k]+=v;det[k][n]+=v
T=sum(own.values());print(f'all {T/1e6:.0f}M')
for k,v in t.most_common():
    print(f'{v/1e6:7.0f}M {100*v/T:4.0f}% {k}')
    for n,c in det[k].most_common(int(sys.argv[2])): print(f'             {c/1e6:6.0f}M {n[-110:]}')
