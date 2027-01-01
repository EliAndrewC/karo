# times each test of one crate in its ordinary build and its coverage build, by turns, and gives the ratio of the least times
import subprocess,sys,re,os,tempfile,json
plain,cover,crate=sys.argv[1:4]; n=int(sys.argv[4])
best={}
for i in range(n):
    for kind,exe in (('p',plain),('c',cover)):
        with tempfile.TemporaryDirectory() as t:
            env=dict(os.environ,RUSTC_BOOTSTRAP='1',LLVM_PROFILE_FILE='/dev/null',TMPDIR=t,CARGO_MANIFEST_DIR=crate,CARGO='cargo')
            o=subprocess.run([exe,'-Z','unstable-options','--report-time','--test-threads=1'],cwd=crate,env=env,capture_output=True,text=True).stdout
        for m in re.finditer(r'^test (\S+) \.\.\. ok <([\d.]+)s>',o,re.M):
            d=best.setdefault(m[1],{}); d[kind]=min(d.get(kind,9e9),float(m[2]))
both={k:v for k,v in best.items() if len(v)==2}
for lo,hi in((.003,.01),(.01,.03),(.03,.1),(.1,9)):
    r=sorted(v['c']/v['p'] for v in both.values() if lo<=v['p']<hi)
    if r: print(lo,hi,len(r),'median %.2f p10 %.2f p90 %.2f max %.2f'%(r[len(r)//2],r[len(r)//10],r[len(r)*9//10],r[-1]))
print(len(both),'sum p %.2f c %.2f'%(sum(v['p'] for v in both.values()),sum(v['c'] for v in both.values())))
p=[k for k,v in both.items() if v['p']>=.01];c=[k for k,v in both.items() if v['c']>=.01]
print('past 10ms: plain',len(p),'cover',len(c)); print('past 100: ',sum(v['p']>=.1 for v in both.values()),sum(v['c']>=.1 for v in both.values()))
for bar in (.01,.1): print('bar',bar,'past it only in the coverage build:',sum(v['p']<bar<=v['c'] for v in both.values()),'; only in the ordinary:',sum(v['c']<bar<=v['p'] for v in both.values()))
