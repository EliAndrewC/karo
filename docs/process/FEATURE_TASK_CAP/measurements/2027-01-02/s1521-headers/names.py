# S1521: whether every old name of a moved task still leads to it by its file's header, or by its ticked line in a closed feature's list, held against the last map of moves: names the header
# lacks, names that lead elsewhere, and the tasks moved since the map went. Run from the repository's root.
import glob
import re
import subprocess

# the map as its last commit had it
MAP = '0e2777b6d02:specs/task-map.tsv'


def whole(name):
    return name if name.startswith('S') else 'F' + name.replace(' ', '.')


said = subprocess.run(['git', 'show', MAP], capture_output=True, text=True, check=True).stdout
was = {whole(line.split('\t')[0]): whole(line.split('\t')[1]) for line in said.splitlines()}
now, files = {}, set()
for shelf in ('open', 'closed'):
    for path in glob.glob(f'specs/{shelf}/**/*.md', recursive=True):
        own = re.fullmatch(r'(S\d+[a-z]?|F\d+\.T\d+[a-z]?)\.md', path.rsplit('/', 1)[1])
        if own:
            files.add(own[1])
            head = open(path, encoding='utf-8').read().split('\n---\n', 1)[0]
            names = re.search(r'^moved-from: (.*)$', head, re.M)
            now.update(dict.fromkeys(names[1].split(', '), own[1]) if names else {})

    # tasks ticked while a task was a line
    for path in glob.glob(f'specs/{shelf}/features/*/tasks*.md') + glob.glob(f'specs/{shelf}/features/*/archive/tasks-done/*.md'):
        number = re.search(r'/features/(\d+)', path)[1]
        for task, old in re.findall(r'^- \[.\] (T\d+[a-z]?) \(moved from (\d+ T\d+[a-z]?|S\d+)\)', open(path, encoding='utf-8').read(), re.M):
            files.add(f'F{number}.{task}')
            now[whole(old)] = f'F{number}.{task}'


def end(moves, name):
    while name in moves:
        name = moves[name]
    return name


lacking, elsewhere, gone = [], [], 0
for old in was:
    # a task moved again since the map went is followed on
    to = end(now, end(was, old))
    if to not in files:
        gone += 1
    elif old not in now:
        lacking.append(old)
    elif end(now, old) != to:
        elsewhere.append(old)
print('old names no header or line has:', len(lacking), *lacking)
print('old names that lead elsewhere than the map led:', len(elsewhere), *elsewhere)
print('tasks moved since the map went:', len([old for old in now if old not in was]))
print('old names of tasks not here:', gone)
