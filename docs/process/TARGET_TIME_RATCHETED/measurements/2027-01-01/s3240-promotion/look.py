# Counts, over repairs handed in since a time, how many the usage log tells promotion's checks apart for, and any other task it does.
import json
import subprocess
import sys

common = subprocess.run(['git', 'rev-parse', '--path-format=absolute', '--git-common-dir'], capture_output=True, text=True).stdout.strip()
since = sys.argv[1]
told = untold = others = 0
for line in open(common + '/karo-events/usage/usage.jsonl', errors='replace'):
    try:
        row = json.loads(line)
    except ValueError:
        continue
    if row.get('after') or 'minutes' not in row or row.get('whole', row.get('utc', '')) < since:
        continue
    has = "promotion's checks" in row['minutes'].get('by', {})
    if row.get('feature') == 'main':
        told, untold = told + has, untold + (not has)
    else:
        others += has
print(f'UNTOLD {untold}\nOTHERS {others}\nTOLD {told}')
