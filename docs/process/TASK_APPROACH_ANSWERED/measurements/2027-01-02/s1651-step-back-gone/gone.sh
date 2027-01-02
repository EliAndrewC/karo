#!/usr/bin/env bash
# What of the hourly step-back S1651 deleted is still named by the tools, whether its files stayed deleted, and whether the clock that was
# kept still has every name the map project takes from it. Run from the root of a karo tree; it writes nothing.
# Left out of the first count: dated records (histories, measurements, the reviewer notes, audits, claims) and what is written of them by a tool.
# gone.sh [<commit>]: the same of that commit, for the figure before. The map project's checkout is read where there is one.
at=${1:-HEAD}
names='stepback_bundle|step-back\.toml|SESSION_STEPS_BACK_HOURLY|round-arbiter-hour|make step-back|measure step-back|reviews checkpoint|checkpoint-admitted|HOUR_TRIGGER|HOUR_RULINGS|step-back bundle|due at the .*hourly checkpoint'
left=$(git grep -cE "$names" "$at" -- rust scripts tests .settings .claude Makefile docs/instructions docs/process \
  ':!docs/process/*/history*' ':!docs/process/*/measurements/*' ':!docs/process/*/refs.json' ':!docs/process/*/ident.json' ':!docs/process/reviewer-notes*' \
  ':!docs/process/audits' ':!docs/process/claims-*')
echo "files that name the step-back: $(printf '%s' "$left" | grep -c .)"
printf '%s\n' "$left"
crates=rust/gate/crates gone=0
for f in $crates/checkpoint/src/checkpoint.rs $crates/measure_session/src/measure/stepback_bundle.rs \
  $crates/measure_session/src/measure/stepback_bundle/words.rs docs/process/reviews/round-arbiter-hour.md; do
  git cat-file -e "$at:$f" 2>/dev/null || gone=$((gone + 1))
done
echo "deleted files still deleted: $gone"
clock=$(git show "$at:$crates/checkpoint/src/feature_clock.rs" 2>/dev/null)
map=$(sed -n '/^\[projects\.diagram\]/,/^\[/s/^path = "\(.*\)"/\1/p' .settings/project/projects.toml)
missing=0 taken=0
for n in $(git -C "$map" grep -hoE 'feature_clock::(\{[^}]*\}|[A-Za-z_]+)' -- '*.rs' | sed 's/feature_clock:://' | tr -d '{} ' | tr ',' '\n' | sort -u); do
  taken=$((taken + 1))
  grep -qE "pub (fn|const|static|struct) $n\b" <<<"$clock" || { missing=$((missing + 1)); echo "  the clock lacks $n"; }
done
echo "names the map project takes from the clock: $taken"
echo "names the clock lacks: $missing"
