# lists every decision each replay refused, of both arms, from the verdict file it wrote, or its reply where that is gone
import json,glob,re,os,sys
B='/ext/builds/scratch/'; want=sys.argv[2:] ; arm=sys.argv[1]
g={'ow':'standalone-s3426-trial','w':'standalone-s3462-with','nw':'standalone-s3462-with-new','n':'standalone-s3462-without'}[arm]
def grab(s):
    i=s.find('"decisions"')
    while i>=0:
        j=s.rfind('{',0,i)
        try: return json.JSONDecoder().raw_decode(s[j:])[0]
        except Exception: i=s.find('"decisions"',i+5)
for f in sorted(glob.glob(B+g+'/*/run-*.json')):
    c=f.split('/')[-2]
    if want and c not in want: continue
    r=json.load(open(f)); k=glob.glob('/home/agent/.claude/projects/*/'+r['session_id']+'.jsonl'); best=None
    for l in (open(k[0]) if k else []):
        d=json.loads(l)
        if d.get('type')!='assistant': continue
        for b in d['message']['content']:
            if b.get('type')!='tool_use': continue
            for s in b['input'].values():
                if isinstance(s,str) and '"decisions"' in s:
                    x=grab(s)
                    if x: best=x
            for p in re.findall(r'/tmp/[\w./-]+\.json',json.dumps(b['input'])):
                if best is None and os.path.exists(p):
                    try: x=json.load(open(p))
                    except Exception: continue
                    if isinstance(x,dict) and 'decisions' in x: best=x
    print('##',arm,c,f[-6],'' if best else 'NO JSON')
    if not best: print(re.sub(r'\s*\n\s*',' / ',r['result'])[:1800]); continue
    for d in best['decisions']:
        if d.get('ruling')=='NOT LEGITIMATE':
            h=d.get('harm') or ''; o=[str(v) for q,v in d.items() if q not in('harm','ruling','class')]
            print(' X',' | '.join(o)[:430],'|| HARM '+h[:170] if h else '|| -')
