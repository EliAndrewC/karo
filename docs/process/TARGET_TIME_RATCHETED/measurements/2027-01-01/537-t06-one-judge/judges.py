# counts the figures of .settings/pace.json that two agents' pages name, and since a time the ones asked of the wrong judge
import json, subprocess, sys
start = sys.argv[1] if len(sys.argv) > 1 else ''
git = subprocess.check_output(['git', 'rev-parse', '--path-format=absolute', '--git-common-dir'], text=True).strip()
at = {'pace-look': '.claude/agents/pace-look.md', 'review-tasks': 'docs/process/question-lists/review-tasks.md',
      'review-promotion': 'docs/process/question-lists/review-promotion.md'}
pages = {j: open(p).read() for j, p in at.items()}
limits = json.load(open('.settings/pace.json'))
judge = {l['name']: l.get('judge') for l in limits}
twice = [n for n, j in judge.items() if j not in pages or any('`%s`' % n in t for k, t in pages.items() if k != j)]
print('TWICE', len(twice), *twice)
rows = lambda f: [json.loads(l) for l in open(git + '/karo-lane/' + f) if l.strip()]
looks = [r for r in rows('pace.jsonl') if r.get('utc', '') > start]
wrong = [(r['utc'], n) for r in looks for n in r.get('past') or {} if judge.get(n, 'pace-look') != 'pace-look']
print('ASKED-OF-READER', len(wrong), *wrong[:5])
import glob, os
runs = sorted({r['run'] for r in rows('process-review.jsonl') if r.get('run', '') > start})
lacks = []
for run in runs:
    for p in glob.glob(git + '/karo-lane/process-review-' + run.replace(':', '') + '-*.txt'):
        if p.endswith(('-tasks.txt', '-promotion.txt')) and 'THE FIGURES WITH A LIMIT' not in open(p).read():
            lacks.append(os.path.basename(p))
print('RUNS', len(runs), 'RUNS-WITHOUT', len(lacks), *lacks[:5])
