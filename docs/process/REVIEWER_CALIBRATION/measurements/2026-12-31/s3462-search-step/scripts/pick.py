# writes the new cases (ten faults, and the next sound candidates of S3426's order) with the transcript of each one's last review
import random
exec(open('/tmp/standalone-s3426-frame.py').read().split("if __name__")[0])
def last(k): return sorted(rev[k])[-1]
def has(k):
    q=re.search(r'/tmp/karo-check/[\w.-]+',open(last(k)[2]).readline()); return bool(q and os.path.exists(q[0]+'/blocks.md'))
P=[(a,b) for a,b,_,_ in json.load(open('/tmp/standalone-s3426-pairs.json'))]
P+=[('S2984','S2837'),('S3103','S2904'),('S3214','S3111'),('S3316','532 T48')]
P=sorted(set(P)); r=random.Random(3426); r.shuffle(P)
named={o[1] for o in out}|{b for a,b in P}
S=sorted(k for k in rev if k in land and k not in named and '12-28T20'<=land[k][1]<'12-30T20'); r.shuffle(S)
with open('/tmp/standalone-s3462-cases.tsv','w') as f:
    for k in ['S3059','S3108','S2942','S3111','S3061','S2918','S2914','S1091','S3347','S3017']: print('f',k,last(k)[0],last(k)[1],has(k),last(k)[2],sep='\t',file=f)
    n=0
    for k in S:
        if last(k)[1]=='CLEAR' and has(k) and k not in('533 T13','S2973','S2984','S3068') and n<8: n+=1; print('s',k.replace(' ','-'),last(k)[0],last(k)[1],has(k),last(k)[2],sep='\t',file=f)
