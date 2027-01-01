# 535 T08: runs suites alone and prints each one's seconds, those it only waited (looks 20 ms apart), the machine's slowness and the calm time
# ARGS: the times each is run, then the suites. Run in a tree of the repository.
import os, re, subprocess, sys, time
out=lambda *a: subprocess.run(a,capture_output=True,text=True).stdout.strip()
c=out('git','rev-parse','--path-format=absolute','--git-common-dir')
PIECE='i=0; while [ $i -lt 20000 ]; do i=$((i+1)); done; for n in 1 2 3 4 5 6 7 8 9 10; do /bin/true; done'
def piece():
    t=time.time(); subprocess.run(['/bin/sh','-c',PIECE]); return time.time()-t
least=float(open(c+'/hooks-test/calm').read().split()[0])
def look(pid,of):
    todo=list(pid); s=set(); w=False; th=False
    while todo:
        q=todo.pop()
        if q in s: continue
        try:
            th|=of in open(f'/proc/{q}/cmdline').read()
            for t in os.listdir(f'/proc/{q}/task'):
                b=f'/proc/{q}/task/{t}/'; st=open(b+'stat').read().rsplit(') ',1)[1][0]
                if st in 'ZX': continue
                s.add(q); w|=st in 'RD'; todo+=map(int,open(b+'children').read().split())
        except OSError: pass
    return s,w,th
env={k:v for k,v in os.environ.items() if k not in('MAKEFLAGS','MFLAGS','MAKELEVEL','CRATE')}; env['KARO_SUITE_BUILD']='kept'
os.makedirs('/tmp/535-t08-store',exist_ok=True)
print('suite\tseconds\twaited\tslower\tcalm\tload',flush=True)
for job in sys.argv[2:]:
    for _ in range(int(sys.argv[1])):
        a=piece(); p=subprocess.Popen(['bash','tests/hooks/hookrun.sh','--suite',c,'/tmp/535-t08-store',job,'builder-checks'],env=env,stdout=subprocess.PIPE,stderr=subprocess.DEVNULL,stdin=subprocess.DEVNULL)
        was=look({p.pid},f'/test-{job}.sh'); at=time.time(); w=0
        while p.poll() is None:
            time.sleep(.02); n=look(was[0]|{p.pid},f'/test-{job}.sh'); t=time.time()
            if n[2] and was[2] and not n[1] and not was[1] and n[0]==was[0]: w+=t-at
            was,at=n,t
        o=p.stdout.read().decode(); r=max(max(a,piece())/least,1); m=re.search(r'green \(([\d.]+) s\)',o)
        if not m: print(job,'no green',flush=True); continue
        s=float(m[1]); w=min(w,s); print(f'{job}\t{s}\t{w:.2f}\t{r:.2f}\t{w+(s-w)/r:.2f}\t{os.getloadavg()[0]:.0f}',flush=True)
