# of the tasks landed 2026-12-27 to 2026-12-30T20, by how their plan was judged, the share a later filed fault's mend blames
import json,re,glob,collections,os
exec(open('/tmp/standalone-s3426-frame.py').read().split("out=[]")[0])
A=json.load(open('/tmp/standalone-s3426-all.json')); by=collections.defaultdict(set)
for t,o,n,h in A: by[o].add(t)
k=collections.defaultdict(list)
for f in glob.glob(R+'specs/**/*.md',recursive=True):
    b=os.path.basename(f)
    if not re.match(r'(S\d+|F\d{3}\.T\d+)\.md$',b): continue
    t=b[:-3].replace('F','').replace('.',' ')
    if t not in land or not '12-27T00'<=land[t][1]<'12-30T20' or 'filed from' in land[t][2]: continue
    x=open(f).read()
    small=re.search(r'^\*\*Small change\.\*\*',x,re.M); chk=re.search(r'Filing checklist',x)
    c='small change' if small else 'filing checklist alone' if chk else 'reviewed' if t in rev else 'other'
    k[c].append(t)
for c,v in k.items():
    b=[t for t in v if t in by]; print(c,len(v),'blamed',len(b),f'{100*len(b)//len(v)}%')
