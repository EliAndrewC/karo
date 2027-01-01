# Counts how many tests each builder's run of 2027-01-01 was told of, and how many runs were told of any, from the transcripts: the work the lone timing did.
import glob,re,os,collections
pat=re.compile(r'rust-checks: SLOW (NEW |CHANGED |)TESTS of (\S+), ([^:"\\]+): (.*?) - rewrite')
seen=collections.defaultdict(set)
for f in glob.glob('/home/agent/.claude/projects/-karo--worktrees-b*/**/*.jsonl',recursive=True):
    if os.path.getmtime(f)<1798750000: continue
    for line in open(f,errors='replace'):
        if 'rust-checks: SLOW' not in line or '"toolUseResult"' not in line: continue
        ts=re.search(r'"timestamp":"(2027-01-01T[^"]+)"',line)
        if not ts: continue
        for kind,crate,bar,tests in pat.findall(line):
            for t,s,l in re.findall(r'(\S+) ([\d.]+) s \(load ([\d.]*)',tests): seen[f,crate].add((t,s,l,kind))
n=sum(map(len,seen.values())); new=sum(1 for v in seen.values() for t in v if t[3]=='NEW ')
secs=sum(float(s)*float(l or 1) for v in seen.values() for _,s,l,_ in v)
print('distinct timings',n,'of new',new,'seconds read, one run each',round(secs))
