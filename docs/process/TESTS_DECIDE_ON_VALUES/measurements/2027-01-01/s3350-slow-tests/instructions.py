# counts the instructions of each test S3322 left, run in a process of its own, which the machine's load does not change
import subprocess,glob,os,sys,re,tempfile
from concurrent.futures import ThreadPoolExecutor
R='/karo/.worktrees/b4/'
D=R+'docs/process/TESTS_DECIDE_ON_VALUES/measurements/2026-12-31/s3322-slow-tests/tests.tsv'
only=sys.argv[1:]; L={}
def binary(c,t):
  pk=open(f'{R}{c}/Cargo.toml').read().split('name = "')[1].split('"')[0].replace('-','_')
  b=[x for x in glob.glob(f'/ext/builds/b4/debug/deps/{pk}-*') if not x.endswith('.d') and os.access(x,os.X_OK)]
  for x in sorted(b,key=os.path.getmtime,reverse=True):
    if x not in L: L[x]=set(subprocess.run([x,'--list','--format','terse'],capture_output=True,text=True,cwd=R+c).stdout.split('\n'))
    if t+': test' in L[x]: return x
def one(r):
  c,t=r[0],r[1]; x=binary(c,t)
  if not x: return f'{c}\t{t}\tNO BINARY'
  with tempfile.TemporaryDirectory(prefix='standalone-s3350-') as d:
    try: p=subprocess.run(['valgrind','--tool=cachegrind','--cache-sim=no','--cachegrind-out-file=/dev/null',x,'--exact',t,'--test-threads=1'],capture_output=True,text=True,cwd=R+c,env={**os.environ,'TMPDIR':d},timeout=300)
    except subprocess.TimeoutExpired: return f'{c}\t{t}\tTIMEOUT'
  n=re.findall(r'I\s+refs:\s+([\d,]+)',p.stderr)
  return f"{c}\t{t}\t{sum(int(v.replace(',','')) for v in n)/1e6:.0f}\t{'ok' if '1 passed' in p.stdout else 'RED'}"
rows=[l.rstrip('\n').split('\t') for l in open(D)]
rows=[r for r in rows if r[0]!='crate' and r[4] in('left','under') and (not only or os.path.basename(r[0]) in only)]
with ThreadPoolExecutor(5) as e:
  for o in e.map(one,rows): print(o,flush=True)
