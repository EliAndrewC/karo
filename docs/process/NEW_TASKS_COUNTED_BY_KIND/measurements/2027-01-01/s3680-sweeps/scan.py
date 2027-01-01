# Lists each commit of the window with how many files, ranges and lines its blame would read, biggest first.
import subprocess,re,sys,json
def g(*a): return subprocess.run(["git",*a],capture_output=True,text=True,errors="replace").stdout
b="dc4ba6c7295fb08557584bc91c017f7ef5320f2c";t="7d56e389088031ab9eaafac745a7769ab32a3b0e"
P=subprocess.Popen(["git","log","--no-merges","--full-history","--format=@@C %H %s","-w","-M","-U0","-p",f"{b}..{t}","--",".",":(exclude)specs"],stdout=subprocess.PIPE,text=True,errors="replace")
rows=[];cur=None
for l in P.stdout:
    l=l.rstrip("\n")
    if l.startswith("@@C "):
        cur=[l[4:14],l[45:110],{}];rows.append(cur);p=""
    elif l.startswith("--- a/"): p=l[6:].rstrip("\t")
    elif (m:=re.match(r"@@ -(\d+)(?:,(\d+))? ",l)):
        n=int(m[2] or 1)
        if n: cur[2].setdefault(p,[]).append((int(m[1]),n))
rows=[(sum(len(x) for x in r[2].values()),len(r[2]),sum(n for x in r[2].values() for _,n in x),r[0],r[1]) for r in rows]
rows.sort(reverse=True)
print(len(rows),"ranges",sum(r[0] for r in rows),"files",sum(r[1] for r in rows))
for r in rows: print(*r)
