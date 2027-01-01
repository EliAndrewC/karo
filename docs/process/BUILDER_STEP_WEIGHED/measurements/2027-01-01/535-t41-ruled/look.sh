#!/bin/sh
# counts builder steps the GM ruled stay, those naming a task, and removals filed for their cost
list=rust/gate/crates/checks/builder-steps.json
ruled='.steps[] | select(.state != "out" and ((.returned // "") | test("the GM,? 20[0-9]{2}-"; "i")))'
filed=0
for step in $(jq -r "$ruled | .step | @base64" "$list"); do
    name=$(printf %s "$step" | base64 -d)
    n=$(git grep -lF "\"$name\" takes builders" -- specs | wc -l)
    filed=$((filed + n))
done
echo "ruled-removals-filed $filed"
echo "ruled-rows $(jq "[$ruled] | length" "$list")"
echo "ruled-rows-with-task $(jq "[$ruled | select((.task // \"\") != \"\")] | length" "$list")"
