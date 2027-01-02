# S3468: whether a moved task's rows in the plan it left still need a hand: rows left under the old id, rows naming a new id no header
# gives, and the feature tasks moved. Counts the moves after the 959 of the map that S1521 took away, made before the tool named the rows; the word
# `all` counts every move. Run from the repository's root.
import glob
import re
import subprocess
import sys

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


rows = list(moves())
if 'all' not in sys.argv[1:]:
    # the map as it was when its file went (S1521)
    had = subprocess.run(['git', 'show', '0e2777b6d02:specs/task-map.tsv'], capture_output=True, text=True, check=True).stdout
    had = {line.split('\t')[0] for line in had.splitlines()}
    rows = [(old, new) for old, new in rows if old not in had]
moved = {tuple(old.split()): new for old, new in rows if ' ' in old}
left, wrong, hand = [], [], []
for shelf in ('open', 'closed'):
    for d in glob.glob(f'specs/{shelf}/features/*/'):
        number = d.split('/')[-2].split('-')[0]
        for path in [d + 'plan.md', *glob.glob(d + 'plan/*.md')]:
            try:
                lines = open(path, encoding='utf-8').read().splitlines()
            except FileNotFoundError:
                continue
            for line in lines:
                old = re.match(r'\|\s*(T\d+[a-z]?)\b', line)
                new = re.match(r'\|\s*((?:\d+ )?[ST]\d+[a-z]?) \(was (T\d+[a-z]?)\)', line)
                if shelf == 'open' and old and (number, old[1]) in moved:
                    left.append(f'{number} {old[1]}')
                if new and (number, new[2]) in moved and moved[number, new[2]] != new[1]:
                    wrong.append(f'{number} {new[2]}')
                if shelf == 'open' and not line.startswith('|') and any(
                        n == number and re.search(rf'\b{t}\b.*\b{re.escape(to)}\b', line) for (n, t), to in moved.items()):
                    hand.append(number)
print('rows of moved tasks left under the old id:', len(left), *left)
print('rows naming a new id the map does not give:', len(wrong), *wrong)
print('tasks moved out of a feature:', len(moved))
print('lines written by hand of where a task went:', len(hand), *hand)
