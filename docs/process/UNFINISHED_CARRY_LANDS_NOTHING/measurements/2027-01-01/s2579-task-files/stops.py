# How often a conflict in a task's own file alone stopped a hand-in, and whether the files settled by rule landed whole:
# python3 stops.py <start, ISO UTC> [<end>]. The three lines it ends with are the figures of S2579's looks. Reads the event log, the pool's log and git.
import collections,datetime,glob,json,os,re,subprocess,sys
R=os.path.abspath(__file__).split('/docs/process/')[0];since=sys.argv[1]
now=sys.argv[2] if len(sys.argv)>2 else datetime.datetime.now(datetime.timezone.utc).strftime('%Y-%m-%dT%H:%M:%SZ')
def git(*a): return subprocess.run(['git','-C',R,*a],capture_output=True,text=True,errors='replace')
common=git('rev-parse','--path-format=absolute','--git-common-dir').stdout.strip()
own=re.compile(r'specs/.*/?(?:tasks|standalone-tasks)/[^/]+\.md$')
rows={};done=collections.defaultdict(list)
for f in glob.glob(common+'/karo-events/*.jsonl'):
    for l in open(f,errors='ignore'):
        if '"overlap"' not in l: continue
        try:e=json.loads(l)
        except ValueError: continue
        if e.get('src')=='overlap' and e.get('form')=='no-commit' and since<=e['t']<now and e['outcome'] in('stopped','resolved'): rows[e['commit'],e['base']]=e
for l in open(common+'/builder-pool.log'):
    try:e=json.loads(l)
    except ValueError: continue
    if e.get('event')=='done' and e.get('handed_in'): done[e['detail'].split()[-1]].append((e['utc'],e['commit']))
alone=settled=lost=unread=0
def lines(t): return [l for l in re.sub(r'\A---\n.*?\n---\n','',t,flags=re.S).split('\n') if l.strip()]
flat=lambda t: ' '.join(t.replace('[description]',' ').split())
# PROCESS: UNFINISHED_CARRY_LANDS_NOTHING.task_file_by_id
# How often the task files that landing `at` added hold the note `l` of the task whose file is `p`: the tick takes a note folded in late out into S<n>a and
# names the host there (task_tick's late.rs), so the note is moved, not lost. Only its whole words with that name count: a new file's other lines are a form's.
def moved(l,p,at):
    if not l.startswith('      folded in: '): return 0
    note=flat(l.split('folded in: ',1)[1].split(' [late: ')[0]);host=os.path.basename(p)[:-3].split('.')[-1]
    new=git('show','--no-renames','--diff-filter=A','--name-only','--format=',at,'--','specs').stdout.split('\n')
    return sum(f' {note} (folded into {host} late, ' in flat(git('show',f'{at}:{q}').stdout) for q in new if own.match(q))
for (c,b),e in sorted(rows.items(),key=lambda r:r[1]['t']):
    paths=[p for ps in e['conflicts'].values() for p in ps];tasks=[p for p in paths if own.match(p)]
    if e['outcome']=='stopped':
        if tasks and len(tasks)==len(paths): alone+=1;print('stopped on task files alone:',e['t'][:16],e.get('task'),*tasks)
        continue
    for p in tasks:
        settled+=1;at=next((x for u,x in done[e.get('task','')] if u>=e['t'][:19]),None)
        # a task its own hand-in closes lands under specs/closed
        land=at and next((g.stdout for g in(git('show',f'{at}:{q}') for q in(p,p.replace('specs/open/','specs/closed/'))) if not g.returncode),None)
        s=[git('show',f'{r}:{p}') for r in(c+'^',b,c)]
        if land is None or any(x.returncode for x in s): unread+=1;continue
        was,ours,theirs=(lines(x.stdout) for x in s);have=collections.Counter(lines(land))
        was,ours,theirs=map(collections.Counter,(was,ours,theirs));gone=[]
        for l in set(ours)|set(theirs):
            # counted, as one of two like lines may be the one lost; a line both sides added is owed once
            o,t=ours[l]-was[l],theirs[l]-was[l]
            owed=was[l]+(max(o,t) if min(o,t)>0 else o+t)
            if max(o,t)>0 and have[l]<owed and have[l]+moved(l,p,at)<owed: gone.append(l)
        if gone: lost+=1;print('not in what landed:',e['t'][:16],e.get('task'),p,[l[:60] for l in gone[:3]])
stamp=lambda t: datetime.datetime.strptime(t[:19],'%Y-%m-%dT%H:%M:%S')
days=max(1,(stamp(now)-stamp(since)).total_seconds()/86400)
print(f'{alone} stopped in {days:.1f} days; task files settled and not found in what landed: {unread}')
print(f'hand-ins a day stopped on task files alone: {alone/days:.1f}')
print(f'task files settled by rule that lack a line one side wrote: {lost}')
print(f'task files settled by rule: {settled}')
