# processor milliseconds (user and system, children in) of one command, the middle and the least of N runs; commands given as label=shell text, taken by turns
import resource,subprocess,sys,statistics
n=int(sys.argv[1]); cs=[a.split('=',1) for a in sys.argv[2:]]; r={l:[] for l,_ in cs}
def cpu():
    u=resource.getrusage(resource.RUSAGE_CHILDREN); return u.ru_utime+u.ru_stime
for _ in range(n):
    for l,c in cs:
        a=cpu(); subprocess.run(['bash','-c',c],stdin=subprocess.DEVNULL,stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL); r[l].append(cpu()-a)
for l,v in r.items(): print(f'{l}\tmiddle {1000*statistics.median(v):.0f} ms\tleast {1000*min(v):.0f} ms\truns {n}')
