# Counts the closed standalone bug tasks by how bad they were and how many were withdrawn with nothing built.
import glob,re,collections
c=collections.Counter(); n=0; w=0; wb=0; b=0
for f in glob.glob('specs/closed/standalone-tasks/S*.md'):
    s=open(f).read(); h=s.split('\n---',1)[0]; n+=1
    wd=bool(re.search(r'(?im)^(verify|status|withdrawn|closed)[^\n]*withdrawn|^withdrawn:',h)); w+=wd
    m=re.search(r'(?m)^severity: *(\w+)',h)
    bug=m or 'bugfix' in h
    if bug: b+=1; wb+=wd; c[(m.group(1) if m else 'unsaid')+(' withdrawn' if wd else '')]+=1
print(n,'closed',w,'withdrawn;',b,'bugs',wb,'withdrawn',dict(c))
