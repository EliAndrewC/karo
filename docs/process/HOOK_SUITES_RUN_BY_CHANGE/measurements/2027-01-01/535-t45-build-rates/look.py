# 535 T45: how many groups of expected-suites.tsv name a kind of a building start, and how many name a kind the rates lack. ARGS: a start, unused
import re, subprocess
top = subprocess.run(['git', 'rev-parse', '--show-toplevel'], capture_output=True, text=True).stdout.strip()
def rows(name):
    return [l.rstrip('\n').split('\t') for l in open(f'{top}/tests/hooks/{name}') if l.strip() and not l.startswith('#')]
kinds = {r[0] for r in rows('expected-rates.tsv')}
building = unknown = 0
for row in rows('expected-suites.tsv'):
    named = set(re.findall(r'(?:^|, *)([a-z-]+) [0-9.]+', row[2])) | set(re.findall(r'(?:^|, *)([a-z-]+) [0-9.]+', row[3]))
    building += bool(named & {'build', 'stored-build'})
    unknown += bool(named - kinds)
print(f'groups naming a building start: {building}')
print(f'groups naming a kind the rates lack: {unknown}')
