# The main session's first turn after each summary since a time: its tokens, its summary's length, and whether the summary kept the limits
import json,subprocess,sys
since=sys.argv[1];path=sys.argv[2] if len(sys.argv)>2 else None
if not path:
    common=subprocess.check_output(['git','rev-parse','--path-format=absolute','--git-common-dir'],text=True).strip()
    path=json.load(open(common+'/karo-handover/session.json'))['transcript']
LIMITS=('outside services','builder-keys.env','github-credentials','rm -rf','never delete')
turns=[];sums=[];wait=None
for l in open(path,errors='replace'):
    if '"compact_boundary"' not in l and '"usage"' not in l and 'isCompactSummary' not in l:continue
    try:d=json.loads(l)
    except ValueError:continue
    if d.get('isSidechain') or d.get('timestamp','')<since:continue
    if d.get('subtype')=='compact_boundary':wait=d['timestamp']
    elif d.get('isCompactSummary'):
        c=d['message']['content'];t=c if isinstance(c,str) else ''.join(b.get('text','') for b in c)
        sums.append((len(t),[w for w in LIMITS if w not in t],'`in no file`' in t))
    elif wait and d.get('type')=='assistant' and 'usage' in d.get('message',{}):
        u=d['message']['usage'];n=sum(u.get(k) or 0 for k in('input_tokens','cache_read_input_tokens','cache_creation_input_tokens'))
        if n:turns.append(n);print(wait,n,'tokens');wait=None
for s in sums:print('summary',s[0],'characters, limits missing:',s[1] or 'none')
mean=lambda x:round(sum(x)/len(x)) if x else 0
print('first turn, mean tokens',mean(turns))
print('summary, mean characters',mean([s[0] for s in sums]))
print('summaries that lost a limit',sum(1 for s in sums if s[1]))
print('summaries by the new words',sum(1 for s in sums if s[2]))
