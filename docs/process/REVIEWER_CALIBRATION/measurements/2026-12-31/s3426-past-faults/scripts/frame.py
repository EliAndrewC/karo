# finds closed or open fault tasks whose own words name a task that landed since 2026-12-27 and whose plan review can be replayed
import re,glob,os,subprocess,json
R='/karo/.worktrees/light2/'
cat=open('/tmp/standalone-s3426-cat.txt').read()
rev={}
for m in re.finditer(r'^(\S+)  (\S+\.jsonl)\n\s+prompt=\d+ reply=\d+\s+(.*)\n(.*)',cat,re.M):
    t=re.search(r'feature (\S+), task (\w+)',m[4])
    if t:
        k=t[2] if t[2][0]=='S' else t[1].split('-')[0]+' '+t[2]
        rev.setdefault(k,[]).append((m[1],m[3].split('=')[0].split()[0],m[2]))
log=subprocess.run(['git','-C',R,'log','--since=2026-12-27','--format=%h %ad %s','--date=format:%m-%dT%H:%M','develop'],capture_output=True,text=True).stdout
land={}
for l in log.splitlines():
    h,d,s=l.split(' ',2)
    for t in re.findall(r'\bS\d+\b|\b\d{3} T\d+\b',s.split(':')[0]): land[t]=(h,d,s)
out=[]
for f in glob.glob(R+'specs/**/*.md',recursive=True):
    b=os.path.basename(f)
    if not re.match(r'(S\d+|F\d{3}\.T\d+)\.md$',b): continue
    x=open(f).read(); head=x.split('\n---\n')[0]
    if 'bugfix: yes' not in head and 'regresses:' not in head: continue
    title=re.search(r'^title: (.*)',head,re.M); desc=re.search(r'^description: (.*)',head,re.M)
    body=x.split('\n---\n',1)[1] if '\n---\n' in x else ''
    det=body.split('\n### ')[0]
    txt=(title[1] if title else '')+' '+(desc[1] if desc else '')+' '+det+' '+''.join(re.findall(r'^regresses.*',head,re.M))
    me=b[:-3].replace('F','').replace('.',' ')
    for o in sorted({a.replace('F','').replace('.',' ') for a in re.findall(r'\bS\d+\b|\bF?\d{3}[ .]T\d+\b',txt)}):
        if o!=me and o in rev and o in land: out.append((me,o,f,land[o],[r[:2] for r in rev[o]],txt))
if __name__=='__main__':
    print(len(rev),len(land),len(out),len({o[0] for o in out}))
    for o in sorted(out):
        i=o[5].find(o[1].split()[-1]); print('##',o[0],'<-',o[1],o[3][:2],o[4]);print('   T:',o[5][:230].replace('\n',' '));print('   ..',o[5][max(0,i-130):i+130].replace('\n',' '))
