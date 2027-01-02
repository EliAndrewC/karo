#!/usr/bin/env bash
# expected-suites.sh - WHAT EACH GUARD SUITE SHOULD TAKE, by what its cases must do and not by what it takes today (535 T21, plan D7).
#   expected-suites.sh ask [<suite>...]    has the suites estimated (none named: each that has no line), and writes expected-suites.tsv
#   expected-suites.sh sums [<suite>...]   <suite> <expected seconds>, a line each
#   expected-suites.sh table [<suite>...]  the same beside each suite's least green time, its times above and `past` or `within` its bar,
#                                          the suites with no expected time last; then how many are past: `make expected-suites [READ="<suite> ..."]`
# A suite is the name of its file without test- and .sh: `karo-gate.5`, `discard-hooks`.
#
# `ask` is two agents, ten suites to a call (a GUESS). The first reads the cases and writes what they test; the second sees those lines and the
# names of the kinds alone, and says what a case must do. No builder or session writes a need: they have seen the times. The count of cases alone is
# changed by hand, in the change that moves it: a new case of a kind its suite has raises that line's count by one, and a case taken out, or turned
# into an ask of a function, lowers it by one (or the suite is asked again).
# A new suite has its lines BEFORE its hand-in. A builder starts no agent (`builder-confine` refuses it, 535 T40), so its report
# says `NOT met`, and asks the session to run `make expected-suites SUITE=<suite>` in the builder's tree; the suite is handed in once the lines are there (535 T29).
# The lane's runner reads the ask by those words and sends no other builder till then (S3801).
#
# expected-suites.tsv, tabs between: suite, cases, what each case needs, what the group needs once, what the cases test. A need is `git 3, decision 1`
# by the names of expected-rates.tsv, or `-`. The sum: cases times each need, divided by the parts the suite runs side by side, and the once.
# KARO_EXPECTED_DIR: another directory for both files, a test's.
# PROCESS: HOOK_SUITES_RUN_BY_CHANGE.long_suite_split
# PROCESS: PROCESS_REVIEWED_DAILY.expected_time_blind
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
AT=${KARO_EXPECTED_DIR:-$HERE}
TSV="$AT/expected-suites.tsv"; RATES="$AT/expected-rates.tsv"
CHECKLIST="$ROOT/docs/process/question-lists/expected-times.md"
# PROCESS: GUESS - suites to a call, and calls at once
BATCH=10 CALLS=5

die() { echo "expected-suites: $1" >&2; exit 1; }
suites() { local f; for f in "$HERE"/test-*.sh; do f=${f##*/test-}; echo "${f%.sh}"; done; }
kinds() { grep -v '^#' "$RATES" | awk -F'\t' '$1 !~ /^bar-/'; }

# parts: <suite> <how many parts its cases run in side by side>, for each that has a run_parts or SUITE_PARTS line (batching-hooks deals its parts itself).
# The number is in that line, or the default of the setting it names. Every suite in one reading: a program a suite took 4 s for them all.
parts() {
  awk '
    function number(text) { return match(text, /[0-9]+/) ? substr(text, RSTART, RLENGTH) : 0 }
    FNR == 1 { s = FILENAME; sub(/.*\/test-/, "", s); sub(/\.sh$/, "", s) }
    match($0, /^ *[A-Z_]+=[$][{][A-Z_]+:-[0-9]+[}]/) { name = $0; sub(/^ */, "", name); sub(/=.*/, "", name); set[s, name] = number(substr($0, index($0, ":-"))); if (name == "SUITE_PARTS") n[s] = set[s, name] }
    /^ *run_parts / { n[s] = number($2); if (!n[s]) { name = $2; gsub(/[^A-Z_]/, "", name); n[s] = set[s, name] } }
    END { for (s in n) if (n[s]) print s, n[s] }' "$HERE"/test-*.sh
}

# sums [<suite>...]: a line that names no kind of the rates stops it, for a sum without it would be too small and look whole
sums() {
  [ -f "$TSV" ] || return 0
  { parts | sed 's/^/P\t/; s/ /\t/'
    kinds | sed 's/^/R\t/'; grep -v '^#' "$TSV" | sed 's/^/S\t/'; } | awk -F'\t' -v only=" $* " '
    function need(text,   i, n, part, word, sum) {
      if (text == "-") return 0
      n = split(text, part, / *, */)
      for (i = 1; i <= n; i++) {
        if (split(part[i], word, " ") != 2 || !(word[1] in rate) || word[2] !~ /^[0-9.]+$/) { print "expected-suites: " $2 " needs [" part[i] "], no kind of expected-rates.tsv and its count" > "/dev/stderr"; bad = 1; return 0 }
        sum += rate[word[1]] * word[2]
      }
      return sum
    }
    $1 == "P" { parts[$2] = $3; next }
    $1 == "R" { rate[$2] = $3; next }
    { if (!($2 in sum)) order[++m] = $2; sum[$2] += $3 * need($4) / (($2 in parts) ? parts[$2] : 1) + need($5) }
    END { if (bad) exit 1; for (i = 1; i <= m; i++) if (only == "  " || index(only, " " order[i] " ")) printf "%s %.2f\n", order[i], sum[order[i]] }'
}

# least: <suite> <seconds> of its fastest green runs: those that hookrun.sh keeps in the common git directory, and its own line of slow-suites.txt, which
# only goes down. On a loaded machine both are more than the suite takes alone. A suite may have a line of each.
least() {
  awk '!/^#/ && NF > 2 { print $1, $2 }' "$AT/slow-suites.txt" 2>/dev/null
  local kept; kept=${KARO_EXPECTED_GREENS:-$(git -C "$ROOT" rev-parse --path-format=absolute --git-common-dir)/hooks-test}
  awk 'FNR == 1 { s = FILENAME; sub(/.*\//, "", s); sub(/\.green$/, "", s); sub(/\.sh/, "", s) } NF { print s, $1 }' "$kept"/*.green
}

table() {
  local all; all=$(sums) || return 1
  { awk -F'\t' '$1 ~ /^bar-/ { print "B", $1, $2 }' "$RATES"; printf '%s\n' "$all" | sed 's/^/E /'; least | sed 's/^/L /'; suites | sed 's/^/N /'; } | awk -v only=" $* " '
    $1 == "B" { bar[$2] = $3 } $1 == "E" { want[$2] = $3 } $1 == "L" && (!($2 in took) || $3 + 0 < took[$2]) { took[$2] = $3 + 0 }
    $1 == "N" && (only == "  " || index(only, " " $2 " ")) { name[++n] = $2 }
    END {
      for (i = 1; i <= n; i++) {
        s = name[i]
        if (!(s in want)) { none = none s "\t-\t" ((s in took) ? took[s] : "-") "\t-\tno expected time\n"; continue }
        if (!(s in took)) { printf "%s\t%s\t-\t-\tnever timed\n", s, want[s]; continue }
        past = took[s] > bar["bar-times"] * want[s] && took[s] >= want[s] + bar["bar-over"]
        k += past; m++
        printf "%s\t%s\t%s\t%s\t%s\n", s, want[s], took[s], (want[s] > 0 ? sprintf("%.1f", took[s] / want[s]) : "-"), (past ? "past" : "within")
      }
      printf "%s", none
      printf "past their bar: %d of %d\n", k, m
    }'
}

# agent <name> <out>: the prompt on stdin, the agent's last message in <out>. Hooks are off, so that nothing but its own file and the prompt reaches it.
agent() {
  local file="$ROOT/.claude/agents/$1.md" program=${KARO_LANE_CLAUDE:-}
  [ -n "$program" ] || { [ -z "${KARO_TEST:-}" ] || die "a test names its stand-in for claude in KARO_LANE_CLAUDE"; program=claude; }
  ( cd "$ROOT" && timeout 1500 "$program" -p --agent "$1" --model "$(sed -n 's/^model: //p' "$file")" --effort "$(sed -n 's/^effort: //p' "$file")" \
    --permission-mode bypassPermissions --disable-slash-commands --strict-mcp-config --settings '{"disableAllHooks": true}' ) > "$2" 2> "$2.err" \
    || { echo "expected-suites: $1 ended on an error: $(head -c 300 "$2.err" "$2" | tr '\n' ' ')" >&2; return 1; }
}

# rows <reply> <cells>: the lines of a reply that have so many cells, tabs between
rows() { sed -E 's/^[- ]*//; s/`//g; s/ *\| */\t/g' "$1" | awk -F'\t' -v n="$2" 'NF == n && $1 != ""'; }

# A time in a sentence would hand the estimator the answer: a number with a unit, or a unit by itself.
TIMED='[0-9] ?(s|ms|sec|min|h)\b|\b(milliseconds?|seconds|minutes?|hours?)\b'

# batch <dir> <suite>...: both agents asked of these suites, the rows that hold in <dir>/rows
batch() {
  local d=$1 s try said; shift
  mkdir -p "$d"; : > "$d/cases"
  local left=("$@")
  for try in 1 2; do
    { echo "These are guard suites. Write what the cases of each test, as your instructions say under \"A guard suite's cases\":"; echo
      for s in "${left[@]}"; do echo "- \`$s\`: tests/hooks/test-$s.sh"; done
      [ "$try" = 1 ] || { echo; echo "You were asked before: these had no line, or a line with a time in it. Write them with none."; }; } | agent step-sentence "$d/said.$try" || return 1
    local next=()
    for s in "${left[@]}"; do
      said=$(rows "$d/said.$try" 3 | awk -F'\t' -v s="$s" '$1 == s && $2 ~ /^[1-9][0-9]*$/')
      if [ -z "$said" ] || grep -qiE "$TIMED" <<< "$(cut -f3 <<< "$said")"; then next+=("$s"); else printf '%s\n' "$said" >> "$d/cases"; fi
    done
    left=("${next[@]}"); [ "${#left[@]}" -gt 0 ] || break
  done
  [ "${#left[@]}" = 0 ] || echo "expected-suites: no sentences that hold for: ${left[*]}" >&2
  [ -s "$d/cases" ] || return 1
  awk -F'\t' '{ n[$1]++; printf "%s#%d\t%s\t%s\n", $1, n[$1], $2, $3 }' "$d/cases" > "$d/groups"
  # that one section, to the next heading whatever it is: the one after it may hold the rates
  { awk '/^## /{ on = /^## A guard suite, case by case/ } on' "$CHECKLIST"
    echo "# The kinds"; echo; kinds | awk -F'\t' '{ printf "- `%s`: %s\n", $1, $3 }'
    echo; echo "# The groups"; echo; awk -F'\t' '{ printf "- `%s` (cases: %s): %s\n", $1, $2, $3 }' "$d/groups"; } | tee "$d/prompt" | agent step-estimate "$d/needs" || return 1
  rows "$d/needs" 3 | awk -F'\t' -v kinds=" $(kinds | cut -f1 | tr '\n' ' ')" '
    function holds(text,   i, n, part, word) {
      if (text == "-") return 1
      n = split(text, part, / *, */)
      for (i = 1; i <= n; i++) if (split(part[i], word, " ") != 2 || !index(kinds, " " word[1] " ") || word[2] !~ /^[0-9.]+$/) return 0
      return 1
    }
    NR == FNR { if (holds($2) && holds($3)) { each[$1] = $2; once[$1] = $3 } next }
    { s = $1; sub(/#[0-9]+$/, "", s); if (!(s in seen)) { seen[s] = 1; order[++m] = s }
      if ($1 in each) text[s] = text[s] s "\t" $2 "\t" each[$1] "\t" once[$1] "\t" $3 "\n"; else lacks[s] = lacks[s] " " $1 }
    END { for (i = 1; i <= m; i++) if (order[i] in lacks) print "expected-suites: no needs that hold for" lacks[order[i]] > "/dev/stderr"; else printf "%s", text[order[i]] }
  ' - "$d/groups" > "$d/rows"
  # a suite is kept whole or not at all: short of a group, its sum would be too small and look right
  [ -s "$d/rows" ]
}

ask() {
  local s work k=0 i
  for s in "$@"; do [ -f "$HERE/test-$s.sh" ] || die "no suite tests/hooks/test-$s.sh"; done
  [ "$#" -gt 0 ] || { mapfile -t i < <(comm -23 <(suites | sort) <(grep -v '^#' "$TSV" 2>/dev/null | cut -f1 | sort -u)); set -- "${i[@]}"; }
  [ -n "${1:-}" ] || { echo "expected-suites: every suite has its line"; return 0; }
  work=${KARO_EXPECTED_WORK:-$(mktemp -d)}; mkdir -p "$work"
  while [ "$#" -gt 0 ]; do
    k=$((k + 1)); batch "$work/$k" "${@:1:BATCH}" &
    shift "$(($# < BATCH ? $# : BATCH))"
    [ "$(jobs -rp | wc -l)" -lt "$CALLS" ] || wait -n
  done
  wait
  cat "$work"/*/rows > "$work/new" 2>/dev/null
  [ -s "$work/new" ] || die "no suite was estimated; what the agents said: $work"
  { printf '# What the cases of each guard suite must do, written by two agents that were shown no time (expected-suites.sh, 535 plan D7). By hand, only a count\n# of cases: raised by who adds a case of that kind, lowered by who takes one out; anything else: make expected-suites SUITE=<suite>.\n# suite\tcases\teach case needs\tneeded once\twhat the cases test\n'
    { awk -F'\t' 'NR == FNR { new[$1] = 1; next } !/^#/ && !($1 in new)' "$work/new" "$TSV" 2>/dev/null || :; cat "$work/new"; } | sort -s -t "$(printf '\t')" -k1,1; } > "$work/tsv" && mv "$work/tsv" "$TSV" || return 1
  # shellcheck disable=SC2046
  table $(cut -f1 "$work/new" | sort -u)
  echo "what the agents were asked and said: $work"
}

case ${1:-} in
  ask|sums|table) verb=$1; shift; "$verb" "$@" ;;
  *) echo 'usage: expected-suites.sh ask|sums|table [<suite>...]   (make expected-suites [READ="<suite> ..." | SUITE="<suite> ..." | SUITE=new])' >&2; exit 2 ;;
esac
