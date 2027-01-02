#!/usr/bin/env bash
# test-tool-counts.sh - WHAT A LANDED SPEED-UP SAVED, COUNTED ON DEVELOP'S TWO KEPT BUILDS (scripts/hooks/lib/tool-counts.sh, S3793), over stand-in
# programs and a stand-in valgrind that writes a profile from the program's own words.
# Asserts HOOK_AND_GUARD_BRANCH.kept_builds_counted: red where a change that landed a count is not counted, or is counted on other builds than the two
# around it, where a change that saved nothing reads as a gain, or where a count that could not be made reads as either.
set -uo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
. "$(dirname "${BASH_SOURCE[0]}")/scratch.sh"  # its folders, and the repository read-only to it (S3724)
scratch TMP; trap 'rm -rf "$TMP"' EXIT
FAILED=0
is() { if [ "$2" = "$3" ]; then printf 'ok    %s\n' "$1"; else printf 'FAIL  %s\n      wanted [%s]\n      got    [%s]\n' "$1" "$2" "$3"; FAILED=1; fi; }
for v in $(compgen -e | grep -E '^KARO_|^MAKE|^MFLAGS$'); do unset "$v"; done
export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@t GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@t
export KARO_TOOLS_DIR="$TMP/tools" PATH="$TMP/bin:$PATH"
COUNTER="$ROOT/scripts/hooks/lib/tool-counts.sh"
mkdir -p "$TMP/bin" "$TMP/tools"
# the program's second line is its instructions; the function's stand in the annotated list
cat > "$TMP/bin/valgrind" <<'EOS'
#!/usr/bin/env bash
out=${2#--callgrind-out-file=}; { read -r _; read -r _ n; } < "$3"; IFS= read -r given; echo "$4 $given" >> "$KARO_TOOLS_DIR/asked"
[ "$n" = broken ] || printf 'summary: %s\n' "$n" > "$out"
EOS
cat > "$TMP/bin/callgrind_annotate" <<'EOS'
#!/usr/bin/env bash
read -r _ n < "${!#}"; printf '9,000 (90.0%%)  ???:main [x]\n8,000 (80.0%%)  ???:karo_x::read_all [x]\n7,000 (70.0%%)  ???:my::karo_x::read [x]\n1,%s (10.0%%)  src/x.rs:karo_x::read [x]\n' "$n"
EOS
chmod +x "$TMP/bin/"*
# until_there <file>...: waits till each stands, 20 s at most
until_there() { local f; for _ in $(seq 400); do for f in "$@"; do [ -e "$f" ] || { sleep 0.05; continue 2; }; done; return; done; }
R="$TMP/repo"; git init -q "$R"; git -C "$R" commit -q --allow-empty -m base; before=$(git -C "$R" rev-parse HEAD)
M="$R/docs/process/X/measurements/2027-01-02"; mkdir -p "$M"/S{1,2,3,4,5,6} "$M/../S7"
land() { # <task> <line>...: a count file of a change
  local d="$M/$1"; echo '{"a": 1}' > "$d/call.json"
  printf 'task %s\n' "$1" > "$d/kept-count"; shift; printf '%s\n' "$@" >> "$d/kept-count"
}
land S1 'program karo-gate' 'command look x' 'least 10' 'input call.json'
land S2 'program karo-gate' 'command look x' 'least 60'
land S3 'program karo-gate' 'command look x' 'function karo_x::read'
land S4 'program karo-gate' 'command look x' 'function karo_x::gone'
land S5 'program karo-guard' 'command PreToolUse'
land S6 'program karo-rust' 'command x'
land ../S7 'program karo-gate' 'command x'
git -C "$R" add -A; git -C "$R" commit -qm change; after=$(git -C "$R" rev-parse HEAD)
build() { # <commit> <gate's instructions> <rust's>
  local d="$TMP/tools/good.$1"; mkdir -p "$d"
  printf '#!/bin/sh\n# %s\n' "$2" > "$d/karo-gate"; printf '#!/bin/sh\n# 5\n' > "$d/karo-guard"; printf '#!/bin/sh\n# %s\n' "$3" > "$d/karo-rust"; chmod +x "$d"/karo-*
}
build "$before" 800 7; build "$after" 400 broken
"$COUNTER" lay "$R" "$before" "$after" > "$TMP/said" 2>&1
rm -rf "$TMP/tools"/good.*  # both pruned at once: the count has its own
until_there "$TMP"/tools/counts/S{1,2,3,4,5,6}/result
ALL=$("$COUNTER" show)
told() { local l; while IFS= read -r l; do case $l in "$1 "*) echo "${l%%;*}"; return ;; esac; done <<< "${2:-$ALL}"; }  # <task> [<what show said>]
is "the whole run, half of it gone: saved" "S1 SAVED: 50.0% of the instructions of the whole run left, 800 before, 400 after (at least 10% was to go)" "$(told S1)"
is "...given the file it names on stdin" 2 "$(grep -c '^look {"a": 1}' "$TMP/tools/asked")"
is "less gone than it was to save: no gain" "S2 NO GAIN" "$(l=$(told S2); echo "${l%%:*}")"
is "one function's own count, by its whole name: not read_all's, nor another path's" "S3 SAVED: 77.8% of the instructions of karo_x::read left, 1800 before, 1400 after (at least 1% was to go)" "$(told S3)"
is "a function in neither build: no number, and no gain claimed" "S4 UNREAD: no instructions of karo_x::gone in the build before: " "$(told S4)"
is "two builds of one program: unread" "S5 UNREAD: the two builds hold the same karo-guard" "$(told S5)"
is "a program that callgrind could not count: unread" "S6 UNREAD: no instructions of the run in the build after: " "$(told S6)"
is "a file that names no task by its id: said, and nothing laid" "1 6" "$(grep -c 'names no task' "$TMP/said") $(ls -d "$TMP"/tools/counts/*/ | wc -l)"
is "the programs are given back once counted" 0 "$(find "$TMP/tools/counts" -name 'karo-*' | wc -l)"
is "the sums" "KEPT COUNTS: 2 saved, 1 with no gain (each is taken out again), 3 unread, 0 not yet counted" "${ALL##*$'\n'}"
# a count cut short: the next refresh starts it, and makes none again that has its result
: > "$TMP/tools/asked"; d="$TMP/tools/counts/S1"; rm "$d/result"; mkdir "$d/before" "$d/after"
printf '#!/bin/sh\n# 10\n' > "$d/before/karo-gate"; printf '#!/bin/sh\n# 9\n' > "$d/after/karo-gate"; chmod +x "$d"/*/karo-gate
is "one under way is said to be owed" "S1 NOT YET COUNTED" "$(told S1 "$("$COUNTER" show S1)")"
"$COUNTER" lay "$R" "$after" "$after"; until_there "$d/result"
is "a count cut short is made at the next refresh, and that one alone" "S1 SAVED: 90.0% 2" "$(told S1 "$("$COUNTER" show S1)" | cut -d' ' -f1-3) $(wc -l < "$TMP/tools/asked")"
exit "$FAILED"
