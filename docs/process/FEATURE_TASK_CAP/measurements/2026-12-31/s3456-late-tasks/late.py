# S3456: whether a feature still hangs open for what comes much later: open features with nothing left to work now, tasks split out by the tool
# and since put back, tasks split out, and the open features nine tenths done with one task open. Run from the repository's root.
import glob
import re
import subprocess

SPLIT = re.compile(r'^Of feature F\d+, and filed apart from it: ', re.M)
# the first standalone task moved out after the tool learned to: those before it were moved by hand
FIRST = 3459


def text(path):
    return open(path, encoding='utf-8').read()


def files(pattern):
    return [f for shelf in ('open', 'closed') for f in glob.glob(f'specs/{shelf}/{pattern}', recursive=True)]


def moves():
    """Every move the headers of the tasks' files say: the old name and the new, as `477 T5` or `S9`, the earliest first."""
    said = lambda w: w[1:].replace('.', ' ') if w[0] == 'F' else w
    for shelf in ('open', 'closed'):
        for path in glob.glob(f'specs/{shelf}/**/*.md', recursive=True):
            own = re.fullmatch(r'(S\d+[a-z]?|F\d+\.T\d+[a-z]?)\.md', path.rsplit('/', 1)[1])
            head = own and open(path, encoding='utf-8').read().split('\n---\n', 1)[0]
            names = re.search(r'^moved-from: (.*)$', head, re.M) if head else None
            for name in reversed(names[1].split(', ')) if names else ():
                yield said(name), said(own[1])


listed = subprocess.run(['make', '-s', 'open-features'], capture_output=True, text=True, check=True).stdout
idle = re.search(r'NOTHING LEFT TO WORK NOW \((\d+)\)', listed)
alone = files('standalone-tasks/**/S*.md')
split = {f for f in alone if SPLIT.search(text(f))}
rows = list(moves())
out = {new for old, new in rows if re.fullmatch(r'S\d+', new) and not old.startswith('S') and int(new[1:]) >= FIRST}
back = {old for old, new in rows if old in out and not new.startswith('S')}
back_filed = [f for f in files('features/*/tasks/**/F*.md') if SPLIT.search(text(f))]
nearly = []
for d in glob.glob('specs/open/features/*'):
    still, done = len(glob.glob(d + '/tasks/F*.md')), len(glob.glob(d + '/tasks/closed/F*.md'))
    if still == 1 and done >= 9:
        nearly.append(d.rsplit('/', 1)[1])
print('open features with nothing left to work now:', idle[1] if idle else 0)
print('tasks split out and put back:', len(back) + len(back_filed))
print('tasks split out of a feature:', len(split) + len(out) + len(back_filed))
print('open features nine tenths done with one task open:', len(nearly), *sorted(nearly))
