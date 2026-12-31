# Counts the lines no test reaches in a coverage log, by crate and file, and lists other red output.
import re,sys,collections,os
files={}
other=[]
for l in open(sys.argv[1]):
    m=re.match(r'^(\S+?) - lines no test reaches: (.*)$',l.rstrip())
    if m:
        p=re.sub(r'^.*?/(rust/)',r'\1',m.group(1))
        files[p]=[int(x) for x in m.group(2).split(',')]
    elif re.search(r'FAILED|panicked|^error',l): other.append(l.rstrip())
def crate(p):
    d=os.path.dirname(p)
    while d and not os.path.exists(os.path.join(sys.argv[2],d,'Cargo.toml')): d=os.path.dirname(d)
    return d
by=collections.defaultdict(list)
for p,n in files.items(): by[crate(p)].append((p,n))
tot=sum(len(n) for n in files.values())
print(f"total {tot} lines, {len(files)} files, {len(by)} crates")
for c,v in sorted(by.items(),key=lambda kv:sum(len(n) for _,n in kv[1])):
    print(f"## {c} {sum(len(n) for _,n in v)}")
    for p,n in sorted(v): print(f"  {p} ({len(n)}): {', '.join(map(str,n))}")
print("OTHER");print('\n'.join(other[:200]))
