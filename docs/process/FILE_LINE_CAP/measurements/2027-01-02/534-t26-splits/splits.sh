# splits.sh [<date or time>]: what a look at 534 T26's splits counts - source files past 1,000 lines, tests in the six places split, commits on the new parts since then.
usage=rust/gate/crates/measure_usage/src/measure/usage_log/report/ttt/story
trial=rust/gate/crates/trials/src/measure/model_trial/tests
walk=rust/guard/shared/tree_walk/src/tree
confine=rust/guard/builders/src/guards/builder_confine_hooks/tests
hold=rust/guard/shared/check_rounds/src/checks/planhold/tests
policy=rust/guard/shared/queue/src/builder_queue/policy
over=$(git ls-files -co --exclude-standard -- "rust/*.rs" | xargs wc -l | awk '$1 > 1000 && $2 != "total" { n++ } END { print n + 0 }')
echo "FILES PAST THE BAR $over"
places=()
for p in "$usage" "$trial" "$walk" "$confine" "$hold" "$policy"; do places+=("$p.rs" "$p/"); done
echo "TESTS $(git ls-files -co --exclude-standard -- "${places[@]}" | xargs grep -hE '^ *#\[test\]' | wc -l)"
echo "COMMITS ON THE PARTS $(git log --oneline ${1:+--since="$1"} -- "$usage/" "$trial/prepare.rs" "$trial/runs.rs" "$walk/env.rs" "$walk/known.rs" "$walk/file_tools.rs" "$confine/background.rs" "$confine/plan.rs" "$confine/scratch.rs" "$hold/" "$policy/record.rs" "$policy/gather.rs" | wc -l)"
