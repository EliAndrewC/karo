# prints, for the cases named, each replay's whole reply and the decisions of its verdict file, those passed too
import json,sys,glob,os,re
D='/ext/builds/scratch/standalone-s3426-trial/'
for c in sys.argv[1:]:
    for f in sorted(glob.glob(D+c+'/run-*.json')):
        if not os.path.getsize(f): continue
        r=json.load(open(f)); t=r['result']
        if c=='S2888' and f.endswith('2.json'): t=json.dumps(r.get('earlier_results'))[:9000]
        print('\n#####',c,f[-6]); print(re.sub(r'\n\s*\n','\n',t))
        for p in sorted(set(re.findall(r'/tmp/[\w./-]+\.json',t))): print('  file',p,os.path.exists(p) and os.path.getsize(p))
