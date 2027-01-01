# 535 T08: runs guard suites alone as make builder-checks does and prints, a run a line: its seconds, its children's processor seconds, how many
# times slower than calm the machine was (the fixed piece of work of rust/guard/shared/os/src/calm.rs, before and after), and its seconds by that.
# ARGS: the times each is run, then the suites. Run in a tree of the repository.
import os, re, resource, subprocess, sys, tempfile, time
out = lambda *a: subprocess.run(a, capture_output=True, text=True).stdout.strip()
common = out('git', 'rev-parse', '--path-format=absolute', '--git-common-dir')
PIECE = 'i=0; while [ $i -lt 20000 ]; do i=$((i+1)); done; for n in 1 2 3 4 5 6 7 8 9 10; do /bin/true; done'
def piece():
    t = time.time(); subprocess.run(['/bin/sh', '-c', PIECE], stdin=subprocess.DEVNULL); return time.time() - t
least = float(open(common + '/hooks-test/calm').read().split()[0])
store = tempfile.mkdtemp(prefix='535-t08-store')
env = {k: v for k, v in os.environ.items() if k not in ('MAKEFLAGS', 'MFLAGS', 'MAKELEVEL', 'CRATE')}
env['KARO_SUITE_BUILD'] = 'kept'
spent = lambda: sum(resource.getrusage(resource.RUSAGE_CHILDREN)[:2])
print('suite\tseconds\tprocessor\tslower\tcalm\tload', flush=True)
for job in sys.argv[2:]:
    for _ in range(int(sys.argv[1])):
        a, c = piece(), spent()
        d = subprocess.run(['bash', 'tests/hooks/hookrun.sh', '--suite', common, store, job, 'builder-checks'], capture_output=True, text=True, env=env, stdin=subprocess.DEVNULL)
        c, b = spent() - c, piece()
        m = re.search(r'green \(([\d.]+) s\)', d.stdout)
        if not m: print(job, 'no green:', d.stdout[-300:].replace('\n', ' | '), flush=True); continue
        s, r = float(m[1]), max(max(a, b) / least, 1)
        print(f'{job}\t{s:.1f}\t{c:.1f}\t{r:.2f}\t{s / r:.2f}\t{os.getloadavg()[0]:.0f}', flush=True)
