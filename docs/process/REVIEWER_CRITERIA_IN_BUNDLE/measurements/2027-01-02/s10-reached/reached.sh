# Counts the reviewer criteria that decisions declare, by how each reaches its agent: in a bundle, by the agent's own file, or neither.
# The same three things the check reads, asked here apart from it. Reads the tree, writes nothing.
cd "$(dirname "$0")/../../../../../.." || exit 2
bundled=$(grep -rhoE '^pub.* KEPT: &str = "docs/process/[A-Z_]+/criteria\.md"' rust/gate/crates/plan/src | grep -oE 'docs/[^"]+')
all=0 inb=0 own=0 none=0
while IFS=$'\t' read -r file agent what; do
  name=$(basename "$(dirname "$file")"); held="docs/process/$name/criteria.md"; brief=".claude/agents/$agent.md"
  text=$(awk -v h="## $what" '/^## /{on=($0==h);next} on' "$held")
  all=$((all + 1))
  if grep -qxF "$held" <<<"$bundled"; then inb=$((inb + 1)); how=bundle
  elif grep -qF "$brief" <<<"$text" && grep -qF "PROCESS: $name." "$brief"; then own=$((own + 1)); how="own file"
  else none=$((none + 1)); how=NEITHER; fi
  echo "$name | $agent | $how"
done < <(jq -r '.enforcement | if type=="array" then .[] else empty end | select(.kind=="reviewer") | [input_filename, .agent, .what] | @tsv' docs/process/*/ident.json)
echo "CRITERIA DECLARED $all"; echo "IN A BUNDLE $inb"; echo "BY THE AGENT'S OWN FILE $own"; echo "REACHING NEITHER $none"
