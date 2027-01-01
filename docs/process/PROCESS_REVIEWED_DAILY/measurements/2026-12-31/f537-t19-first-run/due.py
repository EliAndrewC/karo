# Works out, as the runner's own test does, when the second daily review will be due
# PROCESS: PROCESS_REVIEWED_DAILY.run_after_a_days_tasks
import json,calendar,time
last={}
p=lambda u:calendar.timegm(time.strptime(u[:19],'%Y-%m-%dT%H:%M:%S'))
for l in open('/karo/.git/karo-lane/lane.jsonl'):
    try:j=json.loads(l)
    except:continue
    if j.get('move')=='run-ended' and j.get('owes') is False: last[j['task']]=p(j['utc'])
b=p('2026-12-31T23:54:17Z'); now=time.time()
new=sum(t>b for t in last.values())
d=sorted(sum(0<=now-t-k*86400<86400 for t in last.values()) for k in range(14))
print(time.strftime('%FT%TZ',time.gmtime()),'new',new,'median',d[7],d)
for h in(1,2,3,4): print(h,'h ago',sum(b<t<=now-h*3600 for t in last.values()))
