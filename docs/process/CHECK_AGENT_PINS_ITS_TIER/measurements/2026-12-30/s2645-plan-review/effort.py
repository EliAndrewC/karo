import json,glob,os,collections
O='/ext/builds/scratch/standalone-s2645-trial/'
idx={os.path.basename(f)[:-6]:f for f in glob.glob(os.path.expanduser('~/.claude/projects/*/*.jsonl'))}
for f in sorted(glob.glob(O+'*/*/run-*.json')+glob.glob(O+'thrown/**/run-*.json',recursive=True)):
    try: r=json.load(open(f))
    except ValueError: print(f[len(O):],'unfinished'); continue
    t=idx.get(r['session_id'])
    if not t: print(f[len(O):],'no transcript'); continue
    e=collections.Counter()
    for l in open(t,errors='replace'):
        d=json.loads(l)
        if d.get('type')=='assistant' and d['message'].get('model')!='<synthetic>': e[(d['message']['model'],d.get('effort'))]+=1
    print(f[len(O):],dict(e))
