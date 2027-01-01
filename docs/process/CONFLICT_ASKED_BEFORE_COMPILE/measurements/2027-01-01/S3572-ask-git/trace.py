# lists each git start of one GIT_TRACE2_EVENT file with its seconds and argv, children under parents
import json,sys
s={}
for l in open(sys.argv[1]):
    e=json.loads(l); k=e['sid']
    if e['event']=='start': s.setdefault(k,{})['argv']=e['argv']; s[k]['t']=e['time']
    if e['event']=='atexit': s.setdefault(k,{})['d']=e['t_abs']
tot=0
for k,v in sorted(s.items(),key=lambda x:x[1].get('t','')):
    d=v.get('d',-1)
    if '/' not in k: tot+=d
    print(f"{'  '*k.count('/')}{d:6.2f} {' '.join(v.get('argv',[]))[:170]}")
print(len(s),'starts; top-level',round(tot,2),'s')
