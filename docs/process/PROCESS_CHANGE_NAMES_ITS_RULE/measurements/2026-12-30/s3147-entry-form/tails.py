# S3147: of the finished builders shown WHERE TO WRITE, how many then ran `tail` on a decision's history page, by whether they were shown the form.
# usage: python3 -I tails.py <SINCE> <UNTIL> [<folder of transcripts>]   (UTC, as 2026-12-29T22:00Z; a session counts by its first line's time)
import glob, json, os, re, sys
since, until = sys.argv[1:3]
home = sys.argv[3] if len(sys.argv) > 3 else os.path.expanduser('~/.claude/projects')
PLACE, FORM = 'WHERE TO WRITE, with none of these pages', 'THE FORM OF AN ENTRY, so that no other'
# a `tail` whose own words, up to the end of that command, name a history page
TAIL = re.compile(r'\btail\b[^|;&\n]*\bhistory(?:\.md|/)')
seen = {False: [0, 0, 0], True: [0, 0, 0]}
for path in glob.glob(home + '/*worktrees-*/**/*.jsonl', recursive=True):
    if not re.search(r'worktrees-(b|light)\d', path): continue
    start, place, form, done, tails = '', False, False, False, 0
    for line in open(path, errors='replace'):
        try: d = json.loads(line)
        except ValueError: continue
        start = start or d.get('timestamp') or ''
        if start and not since <= start < until: break
        said = (d.get('message') or {}).get('content')
        for x in said if isinstance(said, list) else []:
            if not isinstance(x, dict): continue
            if x.get('type') == 'tool_result':
                text = json.dumps(x.get('content'))
                # a print of the block holds its first line's `- the entry`; the source of the tool does not
                if PLACE in text and '`cat >> docs/process/' in text:
                    place, form = True, form or FORM in text and '{ENTRY_FORM}' not in text
            if x.get('type') == 'tool_use' and x.get('name') == 'Bash':
                command = x['input'].get('command') or ''
                done = done or 'builder-done' in command
                tails += place and bool(TAIL.search(command))
    if place and done:
        row = seen[form]
        row[0] += 1; row[1] += tails > 0; row[2] += tails
for form, (n, who, tails) in seen.items():
    print(f"{'shown the form' if form else 'shown the place alone'}: {n} builders, {who} ran tail on a history ({100 * who / max(n, 1):.0f}%), {tails} calls")
