# Tells, for each reading of the processor's speed, the floor it gives a test of a known size, singly and as the least of three runs.
import statistics as st
L=.0118; R=[list(map(float,l.split())) for l in open(__file__[:-2] + 'txt') if len(l.split())==5]
print(len(R),'true',55*L)
F={'larger':max,'mean':lambda a,b:(a+b)/2,'smaller':min}
for k,f in F.items():
    v=[r[0]*L/f(r[1],r[2]) for r in R]
    m=[min(v[i:i+3]) for i in range(len(v)-2)]
    print(k,'single',*(round(q,2) for q in (min(v),st.median(v),max(v))),'least3',*(round(q,2) for q in (min(m),st.median(m),max(m))),'refused',sum(x>=.5 for x in m),'/',len(m), 'would refuse a true .33:',sum(x>=1.0 for x in m))
