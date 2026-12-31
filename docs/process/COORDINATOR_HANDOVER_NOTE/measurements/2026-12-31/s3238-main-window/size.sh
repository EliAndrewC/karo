#!/bin/bash
# one start's size in tokens: name, settings json, further flags
n=$1; s=$2; shift 2
timeout 100 claude -p --model 'opus[1m]' --effort low --output-format stream-json --verbose --settings "$s" "$@" "Reply with: ok" </dev/null > /tmp/standalone-s3238-size-$n.jsonl 2>&1
python3 -I - "$n" <<'P'
import json,sys
i={};u={}
for l in open(f'/tmp/standalone-s3238-size-{sys.argv[1]}.jsonl'):
    try:d=json.loads(l)
    except Exception:continue
    if d.get('subtype')=='init':i=d
    if d.get('type')=='assistant' and not u:u=d['message']['usage']
print(sys.argv[1],sum(u.get(k,0) for k in('input_tokens','cache_read_input_tokens','cache_creation_input_tokens')),'tools',len(i.get('tools',[])),'skills',len(i.get('skills',[])),'agents',len(i.get('agents',[])))
P
