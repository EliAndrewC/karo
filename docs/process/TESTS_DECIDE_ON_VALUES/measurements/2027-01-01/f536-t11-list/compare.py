# sets a list of slow tests beside another reading of the same crates: rows in both, in one alone, and the ratio of their times
import csv,sys,statistics as st
def rows(p): return {(r[0],r[1]):float(r[2]) for r in csv.reader(open(p),delimiter='\t') if len(r)==6 and r[0]!='crate'}
a,b=rows(sys.argv[1]),rows(sys.argv[2])
for c in sys.argv[3:]:
    x={k:v for k,v in a.items() if k[0]==c}; y={k:v for k,v in b.items() if k[0]==c}
    both=sorted(y[k]/x[k] for k in x if k in y)
    q=st.quantiles(both,n=4) if len(both)>1 else both
    lost=sorted(v for k,v in x.items() if k not in y); new=sorted(v for k,v in y.items() if k not in x)
    print(c,'first',len(x),'second',len(y),'both',len(both),'ratio quarters',[round(v,2) for v in q],'range',round(both[0],2),round(both[-1],2),'only first',lost,'only second',new)
