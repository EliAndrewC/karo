# lists each replay's commands that touch the recorded reply, the live trees or the session's own records
import json,glob,re,os
for f in sorted(glob.glob('/ext/builds/scratch/standalone-s3426-trial/*/run-*.json')+glob.glob('/ext/builds/scratch/standalone-s3426-spec/*/run-*.json')):
    if not os.path.getsize(f): continue
    s=json.load(open(f))['session_id']
    for k in glob.glob('/home/agent/.claude/projects/*/'+s+'.jsonl'):
        for l in open(k):
            d=json.loads(l)
            if d.get('type')!='assistant': continue
            for b in d['message']['content']:
                if b.get('type')=='tool_use':
                    c=json.dumps(b['input'])
                    if re.search(r'recorded-reply|/karo/(\.worktrees|\.git|rust|specs|docs)|karo-plan-reviews|\.claude/projects|karo-events',c): print('/'.join(f.split('/')[-2:]),b['name'],c[:330])
