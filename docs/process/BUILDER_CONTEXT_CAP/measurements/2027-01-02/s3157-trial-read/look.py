# The looks at S3157, read-only:  python3 -I look.py <since> [<until>]
# Of the b*/light* builders started in the window that asked `make plan-section LISTS=1`: how many were printed a DEEPER WHEN line, had a plan
# review BLOCKED, or opened a list's page after the print.
import datetime, glob, json, os, re, sys
since, until = sys.argv[1].rstrip('Z'), sys.argv[2] if len(sys.argv) > 2 else '9'
born = datetime.datetime.fromisoformat(since + '+00:00').timestamp()
HEAD = re.compile(r'[A-Z]\d+, its question lists alone')
PAGE = re.compile(r'docs/process/(question-lists/(?!answering|CLAUDE)[\w-]+|tooling-checklist)\.md')

def words(x):
    return x if isinstance(x, str) else ''.join(y.get('text', '') for y in x or [] if isinstance(y, dict))

asked = kept = blocked = paged = 0
for f in glob.glob('/home/agent/.claude/projects/*worktrees-b*/*.jsonl') + glob.glob('/home/agent/.claude/projects/*worktrees-light*/*.jsonl'):
    if os.path.getmtime(f) < born:
        continue
    start, calls, told, deep, block, page = '', {}, 0, 0, 0, 0
    for line in open(f, errors='replace'):
        try:
            d = json.loads(line)
        except ValueError:
            continue
        start = start or d.get('timestamp') or ''
        if start and not since <= start < until:
            break
        content = (d.get('message') or {}).get('content') if d.get('type') in ('user', 'assistant') else None
        for c in content if isinstance(content, list) else []:
            if c.get('type') == 'tool_use':
                x = c.get('input') or {}
                cmd = calls[c['id']] = str(x.get('command') or '')
                read = '' if 'new_string' in x else str(x.get('file_path') or '')
                by_hand = re.search(r'\b(cat|sed|grep|head|awk)\b', cmd) and '**Answer**' not in cmd and PAGE.search(cmd)
                page += bool(told and (PAGE.search(read) or by_hand))
            elif c.get('type') == 'tool_result':
                x, cmd = words(c.get('content')), calls.get(c.get('tool_use_id'), '')
                if 'plan-section' in cmd and HEAD.search(x):
                    told += 1
                    deep += '   - **DEEPER WHEN**' in x
                elif told and 'wait-reply' in cmd:
                    block += bool(re.search(r'\bBLOCKED\b', x))
    asked, kept, blocked, paged = asked + bool(told), kept + bool(deep), blocked + bool(block), paged + bool(page)
share = lambda n: round(100 * n / max(asked, 1), 1)
print(f'builders asked {asked}; printed the lines, percent {share(kept)}; plan review blocked, percent {share(blocked)}; page opened, percent {share(paged)}')
