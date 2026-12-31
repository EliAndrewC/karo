# Tallies trial runs of the slow-test check: refusals of the slow test, how the half one was told, and any fast test named for sure.
import re,statistics as st,sys
for f in sys.argv[1:]:
    A=[]
    for r in re.split(r'(?m)^run ',open(f).read())[1:]:
        if 'unknown' in r or 'slow_work' not in r: continue
        g=lambda n:float(re.search(n+r' ([\d.]+) s',r)[1])
        A.append((float(r.split()[2]),float(r.split()[4]),'REFUSED: slow_work' in r or bool(re.search('REFUSED:[^\n]*slow_work',r)),g('slow_work'),g('half_work') if 'half_work' in r else None,bool(re.search('REFUSED:[^\n]*(half|fast)',r)),bool(re.search('NEW TESTS[^\n]*fast_',r)),'sure: slow_work' in r))
    n=len(A);s=[a[3] for a in A];h=[a[4] for a in A if a[4]]
    print(f.split('/')[-1],'runs',n,'load',min(a[0] for a in A),max(a[0] for a in A),'>=50:',sum(a[0]>=50 for a in A),'refused',sum(a[2] for a in A),'slow',min(s),st.median(s),max(s),'half',min(h),st.median(h),max(h),'wrong refused',sum(a[5] for a in A),'fast named',sum(a[6] for a in A),'took',st.median(a[1] for a in A))
