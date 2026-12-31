import json
D='/karo/.git/karo-plan-reviews/'
for f in ('standalone-tasks','532-factory-own-project'):
    d=json.load(open(D+f+'.json'))
    print('##',f,'earlier type',{k:type(v).__name__ for k,v in d['earlier'].items()} if isinstance(d['earlier'],dict) else type(d['earlier']))
    for t,o in d['second_plan_reads'].items():
        def show(tag,r):
            print('  --',tag,r.get('section_sha256','')[:8],r.get('reviewed'),r.get('declared'),r.get('verdict'),len(r['decisions']),'dec',{k:v for k,v in r.items() if k not in('decisions','section_sha256','reviewed','declared','verdict') and len(json.dumps(v))<200})
            for x in r['decisions']:
                if x['class']!='within': print('      *',x['id'],'|',x['summary'],'|',x.get('ruling'),'| HARM:',x.get('harm'),'|',x['why'])
        print('=====',t); show('OPUS',o)
        cur=d['tasks'].get(t)
        if cur: show('CUR',cur)
        e=d['earlier'].get('tasks',{}).get(t) if isinstance(d['earlier'],dict) else None
        for r in (e if isinstance(e,list) else [e] if e else []): show('EARLIER',r)
