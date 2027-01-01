# S3468: whether a moved task's rows in the plan it left still need a hand: rows left under the old id, rows naming a new id the map does not
# give, and the feature tasks moved. Counts the moves after the map's first 959 lines, made before the tool named the rows; the word
# `all` counts every move. Run from the repository's root.
import glob
import re
import sys

rows = [l.split('\t') for l in open('specs/task-map.tsv', encoding='utf-8').read().splitlines()]
if 'all' not in sys.argv[1:]:
    rows = rows[959:]
moved = {tuple(old.split()): new for old, new, _ in rows if ' ' in old}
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
