# prints every decision of each counted replay's verdict file, those passed too, in short
import json,sys,glob,os,re
D='/ext/builds/scratch/standalone-s3426-trial/'
for c in sys.argv[1:]:
    for f in sorted(glob.glob(D+c+'/run-*.json')):
        if not os.path.getsize(f): continue
        r=json.load(open(f)); k=glob.glob('/home/agent/.claude/projects/*/'+r['session_id']+'.jsonl')
        x=open(k[0]).read() if k else ''
        ps=[p for p in sorted(set(re.findall(r'/tmp/[\w./-]+\.json',x))) if os.path.exists(p)]
        print('\n#####',c,f[-6],ps, bool(x))
        for p in ps:
            try: j=json.load(open(p))
            except Exception as e: print(p,e); continue
            if 'decisions' not in j: continue
            for d in j['decisions']: print('-',' | '.join(str(v)[:420] for v in d.values()))
