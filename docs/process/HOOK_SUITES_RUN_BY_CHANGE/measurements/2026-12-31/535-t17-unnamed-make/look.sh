#!/usr/bin/env bash
# Counts the suites that start a make on the tree's own root, found by grep alone, and those of them that an edit of the Makefile does not pick.
# Usage: look.sh [<start>, not read] ; KARO_LOOK_GUARD=<a karo-guard> asks another guard than this tree's.
cd "$(git rev-parse --show-toplevel)" || exit 1
guard=${KARO_LOOK_GUARD:-scripts/hooks/karo-guard.sh}
list=$(mktemp); trap 'rm -f "$list"' EXIT; echo Makefile > "$list"
roster=$(for f in tests/hooks/test-*.sh; do basename "$f"; done | sed -E 's/^test-//; s/(\.[0-9]+)?\.sh$/.sh/' | sort -u)
# shellcheck disable=SC2086 # one word a guard
picked=$("$guard" deps --own "$list" $roster) || exit 1
found=0 missed=0
for f in tests/hooks/test-*.sh; do
  roots=$(grep -oE '\b[A-Za-z_]+="?\$\(cd "[^;]*/\.\./\.\."? && pwd\)' "$f" | sed 's/=.*//' | sort -u | paste -sd'|')
  [ -n "$roots" ] && grep -vE '^ *#' "$f" | grep -qE "make [^;|]*-C \"?\\$\{?($roots)\b|cd \"?\\$\{?($roots)\}?\"? *(&&|;).*\bmake " || continue
  found=$((found+1)); g=$(basename "$f" | sed -E 's/^test-//; s/(\.[0-9]+)?\.sh$/.sh/')
  grep -qxF "$g" <<< "$picked" || { missed=$((missed+1)); echo "not picked: $f"; }
done
echo "suites that run the tree's make: $found; not picked by a Makefile edit: $missed; picked in all: $(wc -l <<< "$picked")"
