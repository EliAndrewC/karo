# draws the pairs of a fault and the reviewed task that may have brought it, in one random order, and the changes no fault was laid to
import json,random
exec(open('/tmp/standalone-s3426-frame.py').read().split("if __name__")[0])
P=[(a,b) for a,b,_,_ in json.load(open('/tmp/standalone-s3426-pairs.json'))]
P+=[('S2984','S2837'),('S3103','S2904'),('S3214','S3111'),('S3316','532 T48')]
P=sorted(set(P)); r=random.Random(3426); r.shuffle(P)
print(len(P),'pairs',len({b for a,b in P}),'origins')
for i,p in enumerate(P): print(i+1,p[0],'<-',p[1])
named={o[1] for o in out}|{b for a,b in P}
S=sorted(k for k in rev if k in land and k not in named and '12-28T20'<=land[k][1]<'12-30T20'); r.shuffle(S)
print('sound pool',len(S),S[:12])
