# S3440: whether features are still split now that no cap makes them: successors named by a feature still open, open tasks left in closed
# features, and the tasks that open features hold past their 99th. Read-only; run from the repository's root.
import glob
import os
import re


def features(shelf):
    return [d for d in glob.glob(f'specs/{shelf}/features/*') if os.path.isfile(d + '/spec.md')]


def successors(d):
    line = re.search(r'^\*\*Successors\*\*:(.*)$', open(d + '/spec.md', encoding='utf-8').read(), re.M)
    return re.findall(r'\d+', line[1]) if line else []


def tasks(d, where):
    return len(glob.glob(f'{d}/tasks/{where}F*.md'))


still = features('open')
past = [max(0, tasks(d, '') + tasks(d, 'closed/') - 99) for d in still]
print('successors of features still open:', sum(len(successors(d)) for d in still))
print('open tasks in closed features:', sum(tasks(d, '') for d in features('closed')))
print('tasks past the 99th of an open feature:', sum(past))
print('specs approved as an overflow:', sum('\n**Approved**: overflow of ' in open(d + '/spec.md', encoding='utf-8').read() for d in still + features('closed')))
