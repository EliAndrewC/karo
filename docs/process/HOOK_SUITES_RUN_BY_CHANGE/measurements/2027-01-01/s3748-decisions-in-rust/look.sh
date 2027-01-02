#!/bin/bash
# Times one run of the makefile-layout suite, counts the checks that the builder-checks recipe asks by a name with no row in Rust (never
# asked then, and unsaid), and the recipe's asks of that table.
r=scripts/make/builder-checks.mk t=rust/gate/crates/rustc/src/rustc/start/asks.rs n=0
names=$({ grep -v "^#" "$r" | grep -oE "owes [a-z]+ \|\||owes [a-z]+;" | cut -d" " -f2 | tr -d ";"; grep -oE "judged \$\$\? [a-z]+" "$r" | cut -d" " -f3; } | sort -u)
for k in $names; do grep -qE "^ *\(?\"$k\"," "$t" || { n=$((n + 1)); echo "no row: $k"; }; done
echo "names looked at: $(wc -w <<< "$names")"
echo "names with no row: $n"
echo "asks of the table: $(grep -c 'rust base --asks "' "$r")"
TIMEFORMAT='%R %U %S'
read -r wall user sys < <({ time tests/hooks/test-makefile-layout.sh > /dev/null 2>&1; } 2>&1)
echo "suite wall s: $wall"
echo "suite processor s: $(awk "BEGIN { print $user + $sys }")"
