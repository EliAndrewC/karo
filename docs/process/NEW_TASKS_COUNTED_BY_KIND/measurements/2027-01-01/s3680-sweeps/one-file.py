# Times git blame of single files as bug-origins asks it, with and without -C and the ignored commits, in processor seconds.
import subprocess,re,sys,time,resource
def g(*a): return subprocess.run(["git",*a],capture_output=True,text=True,errors="replace").stdout
T="7d56e389088031ab9eaafac745a7769ab32a3b0e"
ej=[];names=[];shas=[]
for l in g("log",T,"--format=%H%x09%s").splitlines():
    h,s=l.split("\t",1);shas.append(h)
    if s.startswith("eject: revert"):
        ej.append(h)
        m=re.search(r"\(([^)]*)\)",s)
        if m and len(m[1])>6: names.append(m[1])
ns=tuple(names); und=sorted(ej+[h for h in shas if h.startswith(ns)])
print("ignored",len(und))
def cpu(a,lim=100):
    r0=resource.getrusage(resource.RUSAGE_CHILDREN)
    t=time.time()
    try: p=subprocess.run(["timeout",str(lim),"git",*a],capture_output=True,text=True,errors="replace");n=p.returncode
    except Exception as e: n=e
    r=resource.getrusage(resource.RUSAGE_CHILDREN)
    return "%.1fcpu %.1fs rc%s"%(r.ru_utime+r.ru_stime-r0.ru_utime-r0.ru_stime,time.time()-t,n),p.stdout
ig=["--ignore-rev="+x for x in und]
sha=sys.argv[1]; skip=int(sys.argv[2]); nf=int(sys.argv[3])
files={};p=""
for l in g("-c","core.quotepath=off","diff","-w","-M","-U0",sha+"^",sha,"--",".",":(exclude)specs").splitlines():
    if l.startswith("--- a/"): p=l[6:].rstrip("\t")
    elif (m:=re.match(r"@@ -(\d+)(?:,(\d+))? ",l)):
        n=int(m[2] or 1)
        if n: files.setdefault(p,[]).append((int(m[1]),int(m[1])+n-1))
for p in list(files)[skip::max(1,len(files)//nf)][:nf]:
    L=[f"-L{a},{b}" for a,b in files[p]]
    o=[p,len(L)]
    outs=[]
    for fl in (["-w"],["-w","-M"],["-w","-M","-C"]):
        for i in ([],ig):
            s,t=cpu(["blame",*fl,"--line-porcelain",*L,*i,sha+"^","--",p],30)
            o.append(s);outs.append(re.findall(r"^([0-9a-f]{40}) \d+ (\d+)",t,re.M))
    base=outs[-1]
    print(*o,"| same as full, by variant:",[sum(x==y for x,y in zip(q,base)) for q in outs],"of",len(base),flush=True)
