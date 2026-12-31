# Collects from the event logs every logged run of the steps read by hand, 2026-12-28 to 30, and saves them to one file
import json,glob
W={('check-tier','build'),('builder-checks','build'),('rust','tool-build'),('check-tier','run'),('check-tier','suite'),('check-tier','shared-fill'),('rust','slot-wait'),('rust-test','build'),('guard-messages','slot-wait'),('check-tier','test'),('builder-done','end'),('builder-done','keep'),('builder-done','write'),('watchdog','task-add:start'),('task-add','task-add:holds'),('task-add','task-add:checks'),('split-count','split-count:ties'),('builder-checks','slot-wait'),('rust-test','test')}
out=open('/tmp/537-t05-lines.jsonl','w');ex={}
for f in glob.glob('/karo/.git/karo-events/*.jsonl'):
    for l in open(f,errors='replace'):
        if '2026-12-' not in l[:400]: continue
        try:d=json.loads(l)
        except: continue
        u=d.get('t') or ''
        if not '2026-12-28'<=u[:10]<='2026-12-30': continue
        k=(d.get('make') or d.get('src'),d.get('step'))
        if d.get('ev')!='Phase': continue
        if k in W: out.write(l if l.endswith('\n') else l+'\n'); ex.setdefault(k,l[:700])
for k,v in ex.items(): print(k,v)
