# Finds how much of each day can be judged, and how far the load strays, when guard runs are counted by slots of 1, 10 and 60 minutes
cat /karo/.git/karo-events/samples/mem-samples* | grep -ao '^{"utc":"[^"]*"\|"own":{[^}]*"cpu_some":\[[^]]*' | sed 's/.*"utc":"\([^"]*\)"/U \1/; s/.*"cpu_some":\[/C /' | awk '
/^U/{u=$2;next} {split($2,a,","); m=substr(u,1,16); s[m]+=a[2]; n[m]++}
END{for(m in s){d=substr(m,1,10); l=1+s[m]/n[m]/12; M[m]=l; D[d]++; if(l<=2.24)J1[d]++; t=substr(m,1,15); h=substr(m,1,13); T[t]+=l;TN[t]++; H[h]+=l;HN[h]++}
for(m in M){d=substr(m,1,10);t=substr(m,1,15);h=substr(m,1,13); x=T[t]/TN[t]; y=H[h]/HN[h]; if(x<=2.24){J10[d]++; r=M[m]/x; if(r>1.5||r<1/1.5)B10[d]++} if(y<=2.24){J60[d]++; r=M[m]/y; if(r>1.5||r<1/1.5)B60[d]++}}
print "day minutes judged1 judged10 off10 judged60 off60"; for(d in D) print d,D[d],J1[d]+0,J10[d]+0,B10[d]+0,J60[d]+0,B60[d]+0}' | sort
