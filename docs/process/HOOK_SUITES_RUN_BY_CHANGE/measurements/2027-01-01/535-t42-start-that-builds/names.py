# counts the programs of a suite's cpulog, with their processor seconds, by name and first words
import sys,re,collections
last={};n=collections.Counter();m=collections.Counter()
for l in open(sys.argv[1],errors='replace'):
    t,k,p,pp,own,ch,c=(l.rstrip('\n').split('\t')+[''])[:7]
    if k in 'EF': last[p]=re.sub(r'/tmp/\S*/','',re.sub(r'\d+','#',c))[:64] if k=='E' else '(fork)'
    if k=='X': n[last.get(p)]+=1;m[last.get(p)]+=int(own)/1e9
print(sys.argv[1],sum(n.values()),round(sum(m.values()),1))
for c,x in m.most_common(28): print('%6.2f %4d %s'%(x,n[c],c))
