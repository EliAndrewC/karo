# Sets the times of a new list of slow tests against those of an older one, for the tests the older one has of one crate: against.py <crate> <older> <newer>
import statistics as s,sys
crate,*files=sys.argv[1:]
def rows(f): return {c[1]:float(c[2]) for c in (l.rstrip('\n').split('\t') for l in open(f)) if len(c)==6 and c[0]==crate}
old,new=map(rows,files)
both=[new[t]/old[t] for t in old if t in new]; gone=sorted(old[t] for t in old if t not in new)
print('rows before',len(old),'now',len(new),'| in both',len(both),'median',round(s.median(both),2),'quarters',[round(x,2) for x in s.quantiles(both,n=4)],'range',round(min(both),2),round(max(both),2))
print('now under 10 ms, or gone:',len(gone),'their times before',gone)
print('median of all, those gone taken as under every other:',round(s.median(both+[0]*len(gone)),2))
add=sorted(new[t] for t in new if t not in old); print('new rows',len(add),'under 15 ms',sum(x<15 for x in add),'median',s.median(add) if add else 0,'highest',add[-5:])
