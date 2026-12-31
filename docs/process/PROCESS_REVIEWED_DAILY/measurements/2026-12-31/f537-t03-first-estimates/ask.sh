#!/bin/bash
# ask.sh <agent> <effort> <model> <prompt dir> <out dir>: each prompt file answered once by this tree's agent, four at a time; the reply and its price in <out dir>/<prompt>.json
# The hooks are off, so that nothing but the agent's own file and the prompt reaches it.
export A="$1" E="$2" M="$3" P="$4" O="$5"
mkdir -p "$O"
ls "$P" | xargs -P 4 -I{} sh -c 'timeout 1500 claude -p --agent "$A" --effort "$E" --model "$M" --output-format json --permission-mode bypassPermissions \
  --disable-slash-commands --strict-mcp-config --settings "{\"disableAllHooks\": true}" < "$P/{}" > "$O/{}.json" 2> "$O/{}.err"'
