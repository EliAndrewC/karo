# the price of a launcher's start as a multiple of its program's alone, and whether it reads a library it asks nothing of: look.py (535 T32).
# A multiple, since the machine gives the same start 50 ms of processor in one minute and 170 in the next
import os,re,resource,statistics,subprocess
common=subprocess.run(['git','rev-parse','--path-format=absolute','--git-common-dir'],capture_output=True,text=True).stdout.strip()
gate=os.path.dirname(common)+'/.worktrees/coordinator/scripts/gates/karo-gate.sh'
env={k:v for k,v in os.environ.items() if not k.startswith('KARO_')}
program=subprocess.run([gate,'--version'],env=env|{'KARO_GATE_PRINT_FRESH':'1'},capture_output=True,text=True).stdout.split()[0]
def spent(command):
    a=resource.getrusage(resource.RUSAGE_CHILDREN); subprocess.run([command,'--version'],env=env,stdin=subprocess.DEVNULL,capture_output=True)
    b=resource.getrusage(resource.RUSAGE_CHILDREN); return b.ru_utime+b.ru_stime-a.ru_utime-a.ru_stime
pairs=[(spent(gate),spent(program)) for _ in range(40)]
start,alone=(statistics.median(x) for x in zip(*pairs))
traced=subprocess.run(['bash','-x',gate,'--version'],env=env|{'PS4':'+${BASH_SOURCE##*/}: '},capture_output=True,text=True).stderr
print(f'middle processor ms of a start: {1000*start:.0f}, of its program alone: {1000*alone:.0f}')
print(f'a start is this many times its program: {start/alone:.1f}')
print('libraries read and not asked:',len(set(re.findall(r'^\++(tool-(?:refresh|command)\.sh): ',traced,re.M))))
print('starts timed:',len(pairs))
