#!/usr/bin/env bash
# Tests for the make-only guard (rust/guard, replayed through its link). Feeds PreToolUse events and asserts which commands are blocked.
# Run: tests/hooks/test-make-only-hooks.sh   (exit 0 = all green)
#
# Here: one case of each kind and what only a run proves; the other forms are make_only_hooks/tests's (535 T11).
# TWO DIRECTIONS, ALWAYS (feature 127, FR-015 + FR-016). Section 1 proves the hook FIRES on every
# row of the threat model. Section 2 proves it STAYS QUIET on ordinary work - and that half is not a
# formality. A guard that fires on correct work teaches a session that the override is part of the
# normal routine, which is precisely how the documented-override workaround became habitual in the
# feature that motivated this one. A false positive here is a worse outcome than a false negative.
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/seen.sh"  # seen VAR <grep args>: a run's text grepped from a here-string, never a pipe (451 T253)
source "$(dirname "${BASH_SOURCE[0]}")/makefile.sh"  # makefile_text, makefile_copy: the Makefile with its pieces (S1813)
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
HOOK="$HERE/make-only-hooks.sh"
# GUARD_EDIT_OK: feature 164 - this guard RECORDS its firings now (feature 162's log), so the suite
# must write its fixtures to a throwaway directory. Without it the suite pollutes `make audit`, whose
# whole purpose is to price a guard from real firings: 24 fixture entries appeared there the first
# time these conversions ran their suites.
GUARD_LOG_ROOT=$(mktemp -d); export GUARD_LOG_DIR="$GUARD_LOG_ROOT"
# GUARD_EDIT_OK: 2026-09-26 - stderr is captured in a file of THIS run's own, not a fixed /tmp path that every
# concurrent hooks-test (one per session's gate) rewrote under the others (it failed the batching suite's greps).
HOOK_ERR=$(mktemp)
# the hook's answer, in a file of this run removed on exit: it was a fixed /tmp/mo.out, outside the suite's TMPDIR and so its leak
# check, left behind by every run (feature 449 T160)
MO_OUT=$(mktemp)
trap 'rm -rf "$GUARD_LOG_ROOT" "$HOOK_ERR" "$MO_OUT"' EXIT

PASS=0; FAIL=0

# where the commands start: this tree, or the main checkout where this is a builder's, whose own Makefile is asked its reason at the hand-in (S2541)
AT=$PWD
case $AT/ in */.worktrees/b[0-9]*/* | */.worktrees/light[0-9]*/*) AT=$(dirname "$(git rev-parse --path-format=absolute --git-common-dir)") ;; esac
ev() { jq -nc '{"session_id":"m1","tool_name":"Bash","cwd":$ARGS.positional[1],"tool_input":{"command":$ARGS.positional[0]}}' --args -- "$1" "$AT"; }
run() { ev "$1" | "$HOOK" pretool >"$MO_OUT" 2>"$HOOK_ERR"; echo $?; }

check() { # label expected(ok|blocked) command
  local rc; rc=$(run "$3")
  if { [ "$2" = ok ] && [ "$rc" -eq 0 ]; } || { [ "$2" = blocked ] && [ "$rc" -ne 0 ]; }; then
    echo "  ok      $1"; PASS=$((PASS+1))
  else
    echo "  FAIL    $1 (expected $2, rc=$rc)"; FAIL=$((FAIL+1))
  fi
}

names_a_target() { # the refusal must say what to run instead (FR-006)
  local rc; rc=$(run "$2")
  if [ "$rc" -ne 0 ] && grep -q "Run this instead" "$HOOK_ERR" && grep -q "make " "$HOOK_ERR"; then
    echo "  ok      $1"; PASS=$((PASS+1))
  else
    echo "  FAIL    $1 (refusal did not name a make target)"; FAIL=$((FAIL+1))
  fi
}

echo "1. IT FIRES - every row of the threat model (FR-015)"
# Asserts EVERYTHING_RUNS_THROUGH_MAKE.cargo_refused.
# Asserts EVERYTHING_RUNS_THROUGH_MAKE.prompt_answered.
# Asserts EVERYTHING_RUNS_THROUGH_MAKE.variable_once.
# Asserts EVERYTHING_RUNS_THROUGH_MAKE.makefile_own.
check "tier 1: a cohort run bare"              blocked "python3 -m l7r.diagram.tools.cohort_audit --count 48"
check "tier 1: the generator run bare"         blocked "python3 -m l7r.diagram.hamletgen --batch 24"
check "tier 1: a pool sweep run bare"          blocked "python3 -m l7r.diagram.pipeline.regen pool/hamlets/inashiro/inashiro.gen.py"
guard_named  # the cases above started the launcher; those below ask the guard alone (535 T10)
check "tier 1: a bare cargo test (feature 444)" blocked "cargo test --manifest-path rust/phases/Cargo.toml"   # GUARD_EDIT_OK: feature 444 T17 - the bare-cargo rule's cases
check "a bare rustfmt"                         blocked "rustfmt rust/guard/command_rules/src/lib.rs"
check "tier 2: the documented override"        blocked "make done FULL=1 REF_WHY=pre-push verification"
check "one variable set twice on a make call"   blocked "make quote-verbatim Q=0018 Q=0027"
check "tier 4: a forged makefile"              blocked "make -f /tmp/evil.mk probe"

echo
echo "2. IT STAYS QUIET - ordinary work must never be blocked (FR-016)"
# Asserts EVERYTHING_RUNS_THROUGH_MAKE.run_by_target.
# Asserts EVERYTHING_RUNS_THROUGH_MAKE.mention_passes.
# Asserts EVERYTHING_RUNS_THROUGH_MAKE.binary_refused.
check "the cheap check"                        ok "make quick"
check "git"                                    ok "git -C /gm-assistant/.worktrees/x status --porcelain"
names_a_target "the guards' binary run directly" "$HOME/.cache/l7r-cargo-target/x/release/karo-guard --only a PreToolUse"
echo
echo "2b. TIER 5 VIA BASH - a guard file written by shell rather than the Edit tool"
echo "   (the other forms are make_only_hooks/tests's, 535 T11)"
# Asserts GUARD_EDIT_STATES_REASON.shell_route.
check "heredoc python writing the Makefile"   blocked "python3 - <<PY
import pathlib; pathlib.Path('Makefile').write_text(x)
PY"
check "sed -i on a hook script"               blocked "sed -i 's/foo/bar/' scripts/hooks/gate-hooks.sh"
check "the escape, with a reason"             ok      "sed -i 's/a/b/' scripts/hooks/gate-hooks.sh  # GUARD_EDIT_OK: it fired on correct work"

echo
echo "3. THE REFUSAL IS USEFUL (FR-006) - it must name the target, not just say no"
# Asserts EVERYTHING_RUNS_THROUGH_MAKE.run_by_target.
names_a_target "a blocked cohort names a target"  "python3 -m l7r.diagram.tools.cohort_audit"
names_a_target "a forged makefile names a target" "make -f /tmp/evil.mk x"

rewritten() { # label, command, the exact rewritten command
  ev "$2" | "$HOOK" pretool >"$MO_OUT" 2>"$HOOK_ERR"; local rc=$?
  local got; got=$(jq -r '.hookSpecificOutput.updatedInput.command // empty' < "$MO_OUT" 2>/dev/null)
  if [ "$rc" -eq 0 ] && [ "$got" = "$3" ]; then
    echo "  ok      $1"; PASS=$((PASS+1))
  else
    echo "  FAIL    $1 (rc=$rc, got '${got:-<nothing>}', wanted '$3')"; FAIL=$((FAIL+1))
  fi
}
echo
echo "5. AN ENGINE ENTRY POINT A MAKE TARGET WRAPS IS REWRITTEN INTO IT (feature 212)"
# Asserts EVERYTHING_RUNS_THROUGH_MAKE.entry_point_rewritten.
# the switches are the one Python-shaped wrapper left in the real Makefile: render-sync, the last `$(RUN).<module>` recipe, runs the Rust
# since feature 449 T222 and `RUN` left the Makefile with it (GUARD_EDIT_OK: the stand-ins moved, nothing loosened). The `$(ARGS)`,
# `$(if ...)` and `$(or ...)` forms of a one-line `$(RUN)` recipe stay tested in make_only_hooks/tests.rs's fixture Makefile.
rewritten "a recipe's literal argument" "python3 -m l7r.diagram.switches show" "make switches"

echo
echo "6. FREE TEXT REACHES A RECIPE'S TOOL UNCHANGED, THE SHELL NEVER READING IT (feature 449 T186)"
# `make claims-bundle UNITS="...the required item is \`well\`"` ran `well`: the recipe put $(UNITS) inside a double-quoted shell
# word. The real Makefile (MAKEFILE_UNDER_TEST= runs this section on another copy, which is how its red was shown) is driven in a
# throwaway repository whose gate is a stub that writes the arguments and environment it was handed, one a line.
# A recipe that stopped before its last call is red: the hand-in's case once passed on the layout call's MSG alone, no hand-in reached.
MK=${MAKEFILE_UNDER_TEST:-}; [ -n "$MK" ] || { MK="$GUARD_LOG_ROOT/makefile-whole"; makefile_text "$HERE/../.." > "$MK"; }
FX="$GUARD_LOG_ROOT/make-fixture"; mkdir -p "$FX/scripts/gates" "$FX/.settings"; cp "$MK" "$FX/Makefile"; mkdir -p "$FX/.settings" && : > "$FX/.settings/switches.toml"
cat > "$FX/scripts/gates/karo-gate.sh" <<'STUB'
#!/usr/bin/env bash
case "${1:-} ${2:-}" in "log "*|"switches show"|"switches idle"|"switches state"|"measure trials") exit 0 ;; "layout switch-home"|"layout coordinator") git rev-parse --show-toplevel; exit 0 ;; "lane setting-filed") printf '%s\n' "${MSG-}" > "$(git rev-parse --show-toplevel)/.setting"; exit 0 ;; "switches set") printf '%s\n' "$@" > .settings/switches.toml ;; esac
{ printf '%s\n' "$@"; printf 'TICK_NOTE=%s\n' "${TICK_NOTE-}"; printf 'MSG=%s\n' "${MSG-}"; } > "$(git rev-parse --show-toplevel)/.argv"
STUB
chmod +x "$FX/scripts/gates/karo-gate.sh"
mkdir -p "$FX/http:/a.example"; touch "$FX/http:/a.example/p1"  # what http://a.example/p? and p* would glob to, were globbing on
export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@t GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@t
git -C "$FX" init -q && git -C "$FX" add -A && git -C "$FX" commit -qm fixture
# a backtick and a $( that would each create a file if the shell read them, a $ make or the shell would expand, both quotes
V='a`touch ran1`b $(touch ran2) $HOME $$x ${y} "dq" '"'"'sq'"'"' \z'
arrives() { # label expected-lines (consecutive, one argument a line) target VAR=value...
  local label=$1 want=$2; shift 2
  rm -f "$FX/.argv" "$FX/ran1" "$FX/ran2"
  local rc=0; ( cd "$FX" && make --no-print-directory "$@" ) >/dev/null 2>&1 || rc=$?
  if [ "$rc" = 0 ] && [ -f "$FX/.argv" ] && [[ $'\n'"$(cat "$FX/.argv")"$'\n' == *$'\n'"$want"$'\n'* ]] && [ ! -e "$FX/ran1" ] && [ ! -e "$FX/ran2" ]; then
    echo "  ok      $label"; PASS=$((PASS+1))
  else echo "  FAIL    $label: the value did not arrive unchanged (make's exit $rc)$([ -e "$FX/ran1" ] || [ -e "$FX/ran2" ] && echo ', and the shell RAN part of it') - the recipe must read it as \"\$\$NAME\", the name in FREE_TEXT"; FAIL=$((FAIL+1)); fi
}
arrives "a flag's value: make claims-bundle UNITS=" "$V" claims-bundle UNITS="$V"
arrives "an environment variable the gate reads: make tick NOTE= (TICK_NOTE)" "TICK_NOTE=$V" tick F=449 T=T1 NOTE="$V"
arrives "a required argument's check and two values: make check-closed SUBJECT= REASON=" "$V" check-closed SUBJECT="$V" REASON="$V"
arrives "through a sub-make: make claims-clean REASON= (the switch's --why)" "$V" claims-clean REASON="$V"
# the gate makes the switch's commit, its subject handed over in MSG (527 T31), so the stub keeps that subject
[ "$(cat "$FX/.setting" 2>/dev/null)" = "chore: claims clean - $V" ] && [ ! -e "$FX/ran1" ] \
  && { echo "  ok      ...and inside a longer word: the switch's commit message"; PASS=$((PASS+1)); } \
  || { echo "  FAIL    the switch's commit message is not \"chore: claims clean - <the reason>\""; FAIL=$((FAIL+1)); }
# A path regex's end anchor before an alternation: make read `$|` in `plan\.md$|x` as its own variable and dropped it, so
# `make reads NAME=` matched no file and printed "0 distinct lines known" with exit 0 (found by 472 T28).
R='(^|/)plan\.md$|archive/`>ran1`$(>ran2)'
arrives "a regex with \$| and the shell's own: make reads NAME= ALSO=" "--name"$'\n'"$R"$'\n'"--day"$'\n'"2026-11-29"$'\n'"--also"$'\n'"$R" reads NAME="$R" DAY=2026-11-29 ALSO="$R"
# A list of paths a reviewer is told to paste (S2066): a task's `touches` field held `research/site/q/<id>.html`, which three recipes took as
# $(FILES), so the shell read a redirection ("cannot open id: No such file") and the target never ran. It catches any of them pasting it again.
# Asserts PROCESS_CHANGE_NAMES_ITS_RULE.earlier_attempts_printed.
P1='research/site/q/<id>.html'; P2='http:/a.example/p?'; P3='a$b`>ran1`'; PS="$P1"$'\n'"$P2"$'\n'"$P3"
for s in land-tooling state-sync gates/review-tree; do printf '#!/bin/sh\n[ "$1" = push ] || exec "$(git rev-parse --show-toplevel)/scripts/gates/karo-gate.sh" "$@"\n' > "$FX/scripts/$s.sh"; chmod +x "$FX/scripts/$s.sh"; done
arrives "a list of paths: make rule-history FILES=" "$PS" rule-history RULE=A.one FILES="$P1 $P2 $P3"
arrives "a list of paths: make land-tooling FILES=" "$PS" land-tooling FILES="$P1 $P2 $P3"
arrives "a list of paths: make verify FILES=" "$PS" verify T=T1 F=9 FILES="$P1 $P2 $P3"
arrives "a list of paths as one argument: make arbiter-ask FILES=" "$P1 $P2 $P3" arbiter-ask SUBJECT=s WHY=w FILES="$P1 $P2 $P3"
# A multi-line MSG given as make's argument reaches the hand-in whole (464 T122: 461 T194's builder was refused "MSG ... required"
# by `MSG="$(printf ...)" make builder-done ... MSG="$MSG"`, where the shell expands $MSG before its prefix assignment holds, so
# make was given an EMPTY MSG on its command line, which masks the environment's): the refusal of an empty one names that trap.
# The hand-in is said to be held (500 T89), so the recipe runs here: else it starts over through last-run.sh, which the fixture lacks.
KARO_HAND_IN_HELD=1 arrives "a multi-line MSG as make's argument: make builder-done MSG=" "land"$'\n'"--hand-in"$'\n'"T1"$'\n'"9"$'\n'"TICK_NOTE="$'\n'"MSG=subject"$'\n'$'\n'"Decisions: none" builder-done T=T1 F=9 MSG="subject

Decisions: none"
o=$(cd "$FX" && MSG="from the environment" make --no-print-directory builder-done T=T1 F=9 MSG="" 2>&1)
[[ $o == *"MSG= was given EMPTY on make's command line"*"export MSG="* ]] \
  && { echo "  ok      an empty MSG= argument's refusal names the prefix-assignment trap and the export"; PASS=$((PASS+1)); } \
  || { echo "  FAIL    an empty MSG= argument's refusal does not name the trap: $o"; FAIL=$((FAIL+1)); }
o=$(cd "$FX" && make --no-print-directory builder-done T=T1 F=9 2>&1)
[[ $o == *"are required"*"export MSG="* && $o != *"given EMPTY"* ]] \
  && { echo "  ok      a missing MSG's refusal names the export for a multi-line one"; PASS=$((PASS+1)); } \
  || { echo "  FAIL    a missing MSG's refusal does not name the export: $o"; FAIL=$((FAIL+1)); }
# Every target, not only these: no recipe names a FREE_TEXT variable as $(NAME) outside an $(if ...) test, where make alone reads it.
hits=$(awk '
  /^FREE_TEXT[ \t]*:?=/ { inlist = 1; sub(/^FREE_TEXT[ \t]*:?=/, "") }
  inlist { n = split($0, w, /[ \t\\]+/); for (i = 1; i <= n; i++) if (w[i] != "") { free[w[i]] = 1; nfree++ }; if ($0 !~ /\\$/) inlist = 0; next }
  !/^\t/ && !/^[A-Z_][A-Z0-9_]*[ \t]*[:?+]?=/ { next }
  { s = $0; depth = 0
    for (i = 1; i <= length(s); i++) { c = substr(s, i, 1)
      if (c == "$" && substr(s, i + 1, 1) == "$") { i++; continue }
      if (c == "$" && substr(s, i + 1, 1) == "(") {
        if (match(substr(s, i + 2), /^[A-Z_][A-Z0-9_]*\)/)) {
          name = substr(s, i + 2, RLENGTH - 1); ok = 0; for (d = 1; d <= depth; d++) if (cond[d]) ok = 1
          if ((name in free) && !ok) print NR ": $(" name ")"
          i += RLENGTH + 1; continue }
        depth++; cond[depth] = (substr(s, i + 2, 3) == "if "); i++; continue }
      if (c == "(") { depth++; cond[depth] = 0; continue }
      if (c == ")" && depth > 0) { depth--; continue }
      if (c == "," && depth > 0 && cond[depth]) cond[depth] = 0 } }
  END { if (nfree < 8) print "no FREE_TEXT list of the free-text variables at the top of the Makefile" }' "$MK")
[ -z "$hits" ] && { echo "  ok      no recipe hands a FREE_TEXT variable to the shell as \$(NAME)"; PASS=$((PASS+1)); } \
  || { echo "  FAIL    a free-text variable reaches the shell through make - write it \"\$\$NAME\" (a list: set -f, then \$\$NAME unquoted or a loop over it; FREE_TEXT exports it):"; printf '%s\n' "$hits" | sed 's/^/          Makefile:/'; FAIL=$((FAIL+1)); }

echo
echo "7. WHAT A RECIPE RUNS EXISTS (feature 449 T218)"
# `make scatter-bases` ran scripts/reviews/scatter_bases.py, deleted in ea5638968; `make done FULL=1` ran `make perf-gate`, which no
# rule bears - and a .PHONY name with no rule answers "Nothing to be done" with exit 0, a phase that passes having run nothing;
# `make map` with no GEN rolled pool/hamlets/inashiro/inashiro.gen.py, gone since the hamlets became spec.json (feature 444).
# A recipe line naming a script the tree lacks (comments, `: "..."` notes and `##` help are prose, not run):
# (the suites' roster names the hooks of any project, and a recipe that tests for a project's own script by `[ -f` runs none that is missing)
gone=$(awk '/^\t/ && !/^\t[ \t]*(#|@?:[ \t])/ && !/for h in [$][$]root\/scripts\/hooks/ && !/\[ -f "[$][$]rt" \]/' "$MK" | grep -oE 'scripts/[A-Za-z0-9_/.-]+\.(py|sh)' | sort -u \
  | while read -r p; do [ -e "$HERE/../../$p" ] || echo "$p"; done)
[ -z "$gone" ] && { echo "  ok      no recipe runs a script the tree lacks"; PASS=$((PASS+1)); } \
  || { echo "  FAIL    a recipe runs a script the tree lacks - delete the target, or point it at what does the job now:"; printf '          %s\n' $gone; FAIL=$((FAIL+1)); }
# Every phase `make done` runs (its `for phase in` lists, the FULL and PORT ones included) has a rule:
lists=$(grep -E 'for phase in ' "$MK" | sed -E 's/.*for phase in (.*); do.*/\1/')
phases=$( { printf '%s\n' "$lists" | tr ' ' '\n' | grep -E '^[a-z][a-z0-9-]+$'; printf '%s\n' "$lists" | grep -oE ',[a-z][a-z0-9-]+,\)' | tr -d ',)'; } | sort -u)
ruleless=$(for t in $phases; do grep -qE "^$t[ ]*:([^=]|\$)" "$MK" || echo "$t"; done)
[ -n "$phases" ] && [ -z "$ruleless" ] && { echo "  ok      every phase make done runs has a rule ($(echo $phases))"; PASS=$((PASS+1)); } \
  || { echo "  FAIL    make done runs a phase no rule bears (a .PHONY name with no rule passes having run nothing) - remove the call, or point it at the target that does the job: ${ruleless:-no phase list found}"; FAIL=$((FAIL+1)); }
# Every .PHONY name has a rule (feature 449 T223): `make perf-review`, which sync-with-main.sh ran on every push, and `make
# cohort-landing`, which `make land` ran at the port switch's `integrated`, had lost theirs with the Python engine and answered
# "Nothing to be done" with exit 0 - each caller passing having checked nothing. A rule line is `name ...:` whose right side, its `##`
# help cut, holds no `=` (`done: export X := ...` is a target-specific variable, no rule). Read from the text, never by running make:
# a $(MAKE) line runs even under -n.
phony=$(awk '/^\.PHONY[ \t]*:/ { on = 1; sub(/^\.PHONY[ \t]*:/, "") }
  on { more = ($0 ~ /\\$/); n = split($0, w, /[ \t\\]+/); for (i = 1; i <= n; i++) if (w[i] != "") print w[i]; if (!more) on = 0 }' "$MK" | sort -u)
rules=$(awk '!/^[\t#.]/ && /^[^=]*[^:=]:([^=]|$)/ { s = $0; sub(/[ \t]*##.*/, "", s); i = index(s, ":")
  if (substr(s, i + 1) ~ /=/) next; n = split(substr(s, 1, i - 1), w, /[ \t]+/); for (j = 1; j <= n; j++) if (w[j] != "") print w[j] }' "$MK" | sort -u)
ruleless=$(comm -23 <(printf '%s\n' $phony) <(printf '%s\n' $rules) | tr '\n' ' ')
[ -n "$phony" ] && [ -z "$ruleless" ] && { echo "  ok      every .PHONY name has a rule ($(printf '%s\n' $phony | wc -l | tr -d ' ') names)"; PASS=$((PASS+1)); } \
  || { echo "  FAIL    a .PHONY name has no rule, so make answers 'Nothing to be done' with exit 0 and its caller passes having run nothing - give it the rule that does its job now, or remove the name from .PHONY with every call to it: ${ruleless:-no .PHONY list found}"; FAIL=$((FAIL+1)); }
# Every `make <name>` a guard or gate message tells the reader to run, and every one in an agent's instructions, names a rule (feature
# 449 T225). T223 removed the Python engine's targets, and their names lived on in tips: `make maps` in the pair guard, `make perf` in
# the measure guard's reminder, `make perf-fanout` in the work-budget bundle's refusal, `make rust-gate` in the cohort's note - each a
# message sending a session to a command that answers "No rule to make target". Read from the text, as the checks above: the Rust
# sources of rust/guard and rust/gate (a `tests.rs`, a `tests/` directory, a `#[cfg(test)]` tail and a `//` comment are not messages)
# and .claude/agents/*.md (a line that says the command is retired or gone, and a DORMANT agent whose banner says so of every
# command it names, are records). A glob (`make claims-*`) and English (`make sure`) are not names.
# The targets of the map project that the tools' text still names stand in `.settings/split/elsewhere.json` (S2936).
# Asserts MAP_DECISIONS_MARKED_APART.marked_stay_behind.
dead_make_names() {   # dead_make_names ROOT: "file:line: make NAME" for each name ROOT's Makefile has no rule for
  local r=$1 rl
  rl=$(awk '!/^[\t#.]/ && /^[^=]*[^:=]:([^=]|$)/ { s = $0; sub(/[ \t]*##.*/, "", s); i = index(s, ":")
    if (substr(s, i + 1) ~ /=/) next; n = split(substr(s, 1, i - 1), w, /[ \t]+/); for (j = 1; j <= n; j++) if (w[j] != "") print w[j] }' <(makefile_text "$r") | sort -u)
  rl+=$'\n'$(jq -r '.targets[]' "$r/.settings/split/elsewhere.json" 2>/dev/null)
  {
    ( cd "$r" && find rust/guard/src rust/gate/crates -name '*.rs' ! -name tests.rs ! -name '*_tests.rs' ! -path '*/tests/*' ! -path '*/target/*' | sort \
      | xargs awk 'FNR == 1 { off = 0 } /^[ \t]*#\[cfg\(test\)\]/ { off = 1 } off || /^[ \t]*\/\// { next } { print FILENAME ":" FNR ": " $0 }' )
    ( cd "$r" && ls .claude/agents/*.md ) | while read -r f; do
      grep -qE '^description: DORMANT' <<< "$(head -3 "$r/$f")" && continue
      grep -nEiv '(left with|retired|gone|deleted|dormant|removed|went with|no longer|has no rule|does not exist)' "$r/$f" | sed "s|^|$f:|"
    done
  } | grep -oE "^[^:]+:[0-9]+:|([\`\"']|run:? |then |try )make( +(-[A-Za-z-]+|[A-Z_]+=[^ ]*))* +[a-z][a-z0-9-]*([^a-z0-9*<-]|$)" \
    | awk '/^[^ ]+:[0-9]+:$/ { loc = $0; next } { n = split($0, w, " "); t = w[n]; sub(/[^a-z0-9-]+$/, "", t); print loc " make " t }' \
    | grep -vE ' make (the|other|target|sure|it|this|that|them|each|one|any|no|up)$' \
    | awk 'NR == FNR { rule[$0]; next } !($3 in rule) { print $1 " make " $3 }' <(printf '%s\n' "$rl") -
}
dead=$(dead_make_names "$HERE/../..")
[ -z "$dead" ] && { echo "  ok      every make NAME a guard or gate message or an agent file tells the reader to run has a rule"; PASS=$((PASS+1)); } \
  || { echo "  FAIL    a message names a make target with no rule - re-point it at the command that does the job now, or remove the instruction (a line saying it was retired is a record, and passes):"; printf '          %s\n' "$dead"; FAIL=$((FAIL+1)); }
# ...and it fires: a scratch tree whose Makefile has one rule and whose sources name a dead target in a message, a doc comment, a test
# module and an agent line (only the message and the agent line count), beside a live one and a retired one
S="$GUARD_LOG_ROOT/dead-names"; mkdir -p "$S/rust/guard/src" "$S/rust/gate/crates/x/src" "$S/.claude/agents"
printf 'live: ## a rule\n\t@true\n' > "$S/Makefile"
printf '%s\n' 'const A: &str = "run `make dead-one` now";' '// a doc comment naming `make dead-two`' 'const B: &str = "use `make live`";' \
  '#[cfg(test)]' 'const T: &str = "`make dead-three`";' > "$S/rust/guard/src/a.rs"
printf '%s\n' 'const C: &str = "make sure and `make claims-*`";' > "$S/rust/gate/crates/x/src/b.rs"
printf '%s\n' 'Run `make dead-four` first.' '`make dead-five` left with the Python engine.' > "$S/.claude/agents/a.md"
got=$(dead_make_names "$S" | sed 's/^[^ ]* //' | tr '\n' ' ')
[ "$got" = "make dead-one make dead-four " ] && { echo "  ok      the check fires on a message and an agent line, and passes a comment, a test tail, a retired line, a glob and English"; PASS=$((PASS+1)); } \
  || { echo "  FAIL    the dead-name check answered '$got' on its scratch tree (want: make dead-one make dead-four)"; FAIL=$((FAIL+1)); }
# a project with no review tree: `make verify` says so, and runs nothing (S2936); the fixture's stub is of the list of paths above
rm -f "$FX/scripts/gates/review-tree.sh"; out=$( cd "$FX" && make --no-print-directory verify T=T1 F=9 2>&1 ); rc=$?
[ "$rc" = 2 ] && [[ $out == *"this project has no review tree"* ]] \
  && { echo "  ok      make verify in a project with no review tree is refused, naming what does its job"; PASS=$((PASS+1)); } \
  || { echo "  FAIL    make verify with no review tree (exit $rc): $(printf '%s' "$out" | head -3)"; FAIL=$((FAIL+1)); }

# THE SETTING THAT COMPILES A TREE'S OWN TOOL, in a builder's tree (S1591): refused where the task has not changed that tool's code
# Asserts EVERYTHING_RUNS_THROUGH_MAKE.own_build_refused.
O="$GUARD_LOG_ROOT/own"; mkdir -p "$O/rust/gate/crates/plan" "$O/rust/guard/questions"; echo a | tee "$O/rust/gate/crates/plan/a.rs" > "$O/rust/guard/questions/a.rs"
git init -q -b develop "$O"; git -C "$O" add -A; git -C "$O" -c user.name=t -c user.email=t@t commit -qm one; git -C "$O" worktree add -q --detach "$O/.worktrees/b1"
names_a_target "the gate's own build, the gate unchanged"   "cd $O/.worktrees/b1 && KARO_GATE_OWN_BUILD=1 make decide"

echo
echo "passed $PASS, failed $FAIL"
[ "$FAIL" -eq 0 ]
