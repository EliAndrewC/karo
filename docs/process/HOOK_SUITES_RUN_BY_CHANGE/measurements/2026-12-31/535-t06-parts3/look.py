# 535 T06: the `make guard-messages` runs parts.3 makes, the moved cases whose holder is gone, and the green runs of parts.3 since a start. ARGS: the start
import glob, json, subprocess, sys
start = sys.argv[1] if len(sys.argv) > 1 else ''
common = subprocess.run(['git', 'rev-parse', '--path-format=absolute', '--git-common-dir'], capture_output=True, text=True).stdout.strip()
suite = open('tests/hooks/test-parts.3.sh').read()
rust = open('rust/guard/src/suite_tools/messages/tests.rs').read()
runs = 0
for f in glob.glob(common + '/karo-events/*.jsonl'):
    for line in open(f, errors='replace'):
        if '"step":"suite"' in line and '"parts.sh.3"' in line:
            d = json.loads(line)
            runs += d.get('code') == 0 and d['t0'] >= start
lost = ('fn a_recorded_wording_no_suite_renders_is_named_and_pruned' not in rust) + ('hookrun.sh --stored' not in suite)
print(f'make runs of guard-messages: {suite.count("mk " + chr(34) + "$A" + chr(34) + " guard-messages")}')
print(f'moved cases with no holder: {lost}')
print(f'green runs: {runs}')
