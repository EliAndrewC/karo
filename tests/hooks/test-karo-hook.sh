#!/usr/bin/env bash
# test-karo-hook.sh - the hooks' shell from develop's kept build (docs/process/HOOK_AND_GUARD_BRANCH/): what `tools_shell`
# (scripts/hooks/lib/tool-refresh.sh) keeps beside a tools build, how the launcher scripts/hooks/karo-hook runs it, and THE LOCKOUT
# GUARANTEE - a kept copy that is broken in any way never blocks a call: the main checkout's copy answers, then the tree's own.
# Everything runs over a scratch repository, tools directory and home; the real launcher, dispatcher and gate launcher are copied in,
# and the guard is a stand-in. The rest of the launcher and the dispatcher is tests/hooks/test-karo-guard.sh's.
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
. "$(dirname "${BASH_SOURCE[0]}")/scratch.sh"  # its folders, and the repository read-only to it (S3724)
scratch SUITE; trap 'rm -rf "$SUITE"' EXIT
. "$HERE/parts.sh"  # the cases side by side, each in a world of its own (534 T38)
PASS=0 FAIL=0
is() { # label wanted got
  if [ "$2" = "$3" ]; then printf 'ok    %s\n' "$1"; PASS=$((PASS + 1)); else printf 'FAIL  %s\n      wanted [%s]\n      got    [%s]\n' "$1" "$2" "$3"; FAIL=$((FAIL + 1)); fi
}
has() { case "$3" in *"$2"*) printf 'ok    %s\n' "$1"; PASS=$((PASS + 1)) ;; *) printf 'FAIL  %s\n      wanted a part [%s]\n      got    [%s]\n' "$1" "$2" "$3"; FAIL=$((FAIL + 1)) ;; esac; }
for v in $(compgen -e | grep -E '^KARO_|^CLONE_MAIN$|^SETUP_'); do unset "$v"; done
export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@t GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@t

# PROCESS: HOOK_SUITES_RUN_BY_CHANGE.long_suite_split
# world: a scratch repository, tools directory and home for the one case that asks, ended by `gone_world`; the functions after it name them as they then are
world() {
scratch -p "$SUITE" TMP; export HOME="$TMP/home"
mkdir -p "$HOME"; cd "$TMP" || exit 1
# the repository: M its main checkout, whose dispatcher and setup are stubs that say `main`; C the coordinator's tree, whose commit
# holds the real scripts
M="$TMP/m" C="$TMP/m/.worktrees/coordinator" TOOLS="$TMP/tools"
git init -q "$M"; git -C "$M" commit -q --allow-empty -m base
git -C "$M" worktree add -q --detach "$C"
mkdir -p "$C/scripts/gates" "$C/scripts/container" "$C/research"
cp -r "$ROOT/scripts/hooks" "$C/scripts/"; cp "$ROOT/scripts/gates/karo-gate.sh" "$C/scripts/gates/"
cp "$ROOT"/scripts/{sync-with-main,land-tooling,state-sync,take-tip,git-askpass-token}.sh "$C/scripts/"
echo "echo another" > "$C/scripts/gates/another.sh"
printf '#!/bin/bash\necho "develop-setup $*"\n' > "$C/scripts/container/setup-dev-env.sh"
echo 'all:' > "$C/Makefile"; mkdir -p "$C/scripts/make"; echo 'piece:' > "$C/scripts/make/x.mk"; mkdir -p "$C/tests/hooks"; echo '# helper' > "$C/tests/hooks/seen.sh"; ln -s seen.sh "$C/tests/hooks/linked.sh"
# a program the project lists, kept as the search program is (F532.T24)
mkdir -p "$C/.settings/project"; echo 'stock = "scripts/gates/karo-gate.sh project rust/shop/stock"' > "$C/.settings/project/checks.toml"
mkdir -p "$C/.claude/agents" "$C/docs/instructions" "$C/rust"; echo agent > "$C/.claude/agents/a.md"; echo guide > "$C/docs/instructions/g.md"; echo rust > "$C/rust/r.rs"; ln -s r.rs "$C/rust/l.rs"
# what the tools' crates compile in from outside `rust/`: the files `tools_outside` writes out, and those the kept programs' rows name (S3280)
mapfile -t OUTSIDE < <(grep -P 'TOOLS_OUTSIDE\+=\("\$1/[^$]' "$ROOT/scripts/hooks/lib/tool-command.sh" | grep -oP '"\$1/\K[^"$]+(?=")'
  . "$ROOT/scripts/hooks/lib/engines.sh"; kept_all "$ROOT"; for b in "${KEPT_BINS[@]}"; do kept_by_bin "$b" "$ROOT" && printf '%s\n' "${KEPT_PATHS[@]:1}"; done)
for f in "${OUTSIDE[@]}"; do mkdir -p "$C/${f%/*}"; [ -e "$C/$f" ] || echo in > "$C/$f"; done
cp "$ROOT/.settings/project/names.toml" "$C/.settings/project/"  # the programs the launcher runs by a word
S1=$(commit scripts)
stub "$M/scripts/hooks/karo-guard.sh" main; stub "$M/scripts/container/setup-dev-env.sh" main-setup
# T the tree a session works in: the real launcher, its own dispatcher a stub that says `tree`
T="$TMP/t"; stub "$T/scripts/hooks/karo-guard.sh" tree; cp "$ROOT/scripts/hooks/karo-hook" "$T/scripts/hooks/"
}
gone_world() { cd "$ROOT"; rm -rf "$TMP"; }
commit() { git -C "$C" add -A && git -C "$C" commit -qm "$1" && git -C "$C" rev-parse HEAD; }
stub() { mkdir -p "${1%/*}"; printf '#!/usr/bin/env bash\nprintf "%s %%s|%%s" "$*" "$(cat)"; exit ${STUB_RC:-0}\n' "$2" > "$1"; chmod +x "$1"; }

# a kept build: programs that say what they were asked, and the scripts of <sha> by the real tools_shell
. "$ROOT/scripts/hooks/lib/tool-refresh.sh"
exec 9> /dev/null
programs() { # <directory>
  mkdir -p "$1"
  printf '#!/usr/bin/env bash\n[ -z "${GUARD_SAID:-}" ] || cat "$GUARD_SAID" >&2\nprintf "develop %%s|%%s|%%s" "$*" "$(cat)" "$KARO_GUARD_TREE"; exit ${GUARD_RC:-0}\n' > "$1/karo-guard"
  printf '#!/usr/bin/env bash\necho "gate $* tree=$KARO_GATE_TREE build=$KARO_GATE_BUILD"\n' > "$1/karo-gate"
  printf '#!/usr/bin/env bash\necho "rust $*"\n' > "$1/karo-rust"
  chmod +x "$1"/karo-*; echo id > "$1/karo-gate.build.json"; echo "$C" > "$1/clone"
}
keep() { # <sha>: its kept build made the good one
  programs "$TOOLS/good.$1"; tools_shell "$C" "$1" "$TOOLS/good.$1" > "$TMP/kept.log" 2>&1; KEPT=$?
  ln -sfn "good.$1" "$TOOLS/good"; echo "$C" > "$TOOLS/on"
}
# passed <command>...: the command with the scripts it keeps taken as passed, for a case that asks what comes after: what a pass asks (eight calls each) is
# asked by `case_kept`, `case_refused` and `case_running`. kept <sha>: `keep` so
passed() { local was; was=$(declare -f tools_shell_passes); tools_shell_passes() { :; }; "$@"; eval "$was"; }
kept() { passed keep "$1"; }
IN='{"tool_name": "Bash", "tool_input": {"command": "echo $HOME `x` \\ é"}}'
hook() { # <event>: the launcher called as the harness calls it, OUT, RC and ERR what came of it
  OUT=$(printf '%s' "$IN" | KARO_TOOLS_DIR="$TOOLS" CLONE_MAIN="$M" "$T/scripts/hooks/karo-hook" "$@" 2> "$TMP/err"); RC=$?; ERR=$(cat "$TMP/err")
}

# what the running build's cases share. Each of them has two builds kept, S1's and S2's, a commit on, S2 develop's tip and newest
running() { KARO_TOOLS_DIR="$TOOLS" "$ROOT/scripts/hooks/lib/tool-running.sh" "$@" 2>&1; }
at() { readlink "$TOOLS/running" 2>/dev/null; }
tools_first() { TOOLS_LINE=; [ -r "$1" ] && read -r TOOLS_LINE < "$1"; return 0; }
two_builds() {
  local s
  echo '# two' >> "$C/scripts/hooks/lib/guardlog.sh"; S2=$(commit two); kept "$S1"; kept "$S2"; git -C "$C" checkout -q "$S1" 2>/dev/null
  git -C "$C" branch -f develop "$S2"; echo "$C" > "$TOOLS/on"
  for s in "$S1" "$S2"; do
    programs "$TOOLS/good.$s"; echo "$s" > "$TOOLS/good.$s/commit"
    printf '#!/usr/bin/env bash\nprintf "%s %%s|%%s" "$*" "$KARO_GUARD_TREE"; exit ${GUARD_RC:-0}\n' "${s:0:10}" > "$TOOLS/good.$s/karo-guard"
  done
  ln -sfn "good.$S2" "$TOOLS/good"
}
# sides: for each of two programs kept beside the tools, one of S1 and one of S2, S2's in use
sides() {
  local b s
  for b in l7r-embed karo-shop-stock; do
    for s in "$S1" "$S2"; do mkdir -p "$TOOLS/side/$b.$s"; cp "$TOOLS/good/karo-rust" "$TOOLS/side/$b.$s/$b"; echo "$C" > "$TOOLS/side/$b.$s/clone"; done
    ln -sfn "$b.$S2" "$TOOLS/side/$b"
  done
}

case_kept() {
echo "1. the scripts are kept with the build, and a hook runs them"
world
keep "$S1"; G="$TOOLS/good.$S1"
is "tools_shell keeps them" "0|$M" "$KEPT|$(cat "$G/main-checkout" 2>/dev/null)"
is "what a guard reads is there" "yes" "$([ -x "$G/scripts/hooks/lib/writer-alive.sh" ] && [ -x "$G/scripts/gates/karo-gate.sh" ] && [ -e "$G/scripts/gates/another.sh" ] && [ -e "$G/Makefile" ] && [ -e "$G/scripts/make/x.mk" ] && [ -e "$G/tests/hooks/seen.sh" ] && echo yes)"
# red where the kept scripts ask a checkout's older names: a launcher given a new table knew none of its words until the checkout moved (S3256)
is "...and the names the scripts ask, those of the same commit, alone of the settings" "names.toml" "$(cmp -s <(git -C "$C" show "$S1:.settings/project/names.toml") "$G/.settings/project/names.toml" && ls "$G/.settings/project")"
# Asserts HOOK_AND_GUARD_BRANCH.shell_from_develop: red where a symbolic link in the commit stops the copy, as `tar` did here from S2839 on (S3212)
is "...a symbolic link as a link, a program as one that runs, and nothing said" "seen.sh yes " \
  "$(readlink "$G/tests/hooks/linked.sh") $([ -x "$G/scripts/hooks/karo-guard.sh" ] && [ ! -x "$G/Makefile" ] && echo yes) $(cat "$TMP/kept.log")"
# a project's own Makefile starts these from the running build, holding no scripts/ (S2838)
is "...and the scripts the recipes start" "yes" "$(for f in sync-with-main land-tooling state-sync take-tip git-askpass-token; do [ -x "$G/scripts/$f.sh" ] || { echo "no $f"; exit; }; done; echo yes)"
hook PreToolUse
is "a hook's call: develop's guard, given the whole input and the main checkout as its tree" "develop PreToolUse|$IN|$M 0" "$OUT $RC"
GUARD_RC=2 hook PreToolUse
is "a block is its answer" "develop PreToolUse|$IN|$M 2" "$OUT $RC"
hook Idle; is "the idle check" "develop --idle-check|$IN|$M 0" "$OUT $RC"
hook Watchdog; is "the watchdog" "develop --watchdog-start|$IN|$M 0" "$OUT $RC"
hook WatchdogGuard; is "the watchdog's guard" "develop --watchdog-guard|$IN|$M 0" "$OUT $RC"
hook setup; is "the container's setup" "develop-setup --ensure" "$OUT"
is "a call that is no hook's gets the guard itself, its exit untouched" "develop --finished-run alive /x||$M 7" \
  "$(GUARD_RC=7 "$TOOLS/good/scripts/hooks/karo-guard.sh" --finished-run alive /x < /dev/null; echo " $?")"

echo "2. what the guards ask of the kept gate launcher: the programs beside it, nothing built"
gate() { env -u KARO_TOOLS_DIR "$TOOLS/good/scripts/gates/karo-gate.sh" "$@"; }
is "a verb" "gate check x tree=$C build=id" "$(gate check x)"
is "the Rust checks" "rust test" "$(gate rust test)"
is "print-fresh" "$TOOLS/good/karo-gate" "$(KARO_GATE_PRINT_FRESH=1 gate check)"
is "a clone that is gone: the main checkout" "gate check tree=$M build=id" "$(echo /gone > "$G/clone"; gate check; echo "$C" > "$G/clone")"
stub "$C/scripts/gates/karo-gate.sh" clone-launcher
is "an engine is the tree's own launcher's" "clone-launcher browser lit|" "$(gate browser lit < /dev/null)"
engine=hamlet; is "the other engine too" "clone-launcher $engine x|" "$(gate "$engine" x < /dev/null)"
is "the embedder too" "clone-launcher embed x|" "$(gate embed x < /dev/null)"
git -C "$C" checkout -q -- .
is "the guard log's entry names the main checkout" "guard-tree=$M" "$(
  printf '#!/usr/bin/env bash\necho "guard-tree=$KARO_GUARD_TREE" > "%s"\n' "$TMP/logged" > "$G/karo-gate"
  ( . "$TOOLS/good/scripts/hooks/lib/guardlog.sh"; guard_log a b c ); cat "$TMP/logged")"

gone_world
}

case_lockout() {
echo "3. THE LOCKOUT GUARANTEE: the kept copy broken, no call is blocked by it"
world; kept "$S1"; G="$TOOLS/good.$S1"
D="$G/scripts/hooks/karo-kept.sh"; cp "$D" "$TMP/whole"
# PROCESS: HOOK_SUITES_RUN_BY_CHANGE.long_suite_split
# The launcher picks no copy by the event, so the first break is asked of all eight and each later one of a call that can block and of Stop (535 T14)
EVENTS="SessionStart UserPromptSubmit PreToolUse PostToolUse PostToolUseFailure SubagentStart SubagentStop Stop"
broken() { # <label>: every event of EVENTS answered by main's copy with the input whole and its own exit, and the break said
  local ev bad=
  for ev in $EVENTS; do
    hook "$ev"; [ "$OUT $RC" = "main $ev|$IN 0" ] || bad="$bad $ev:$OUT $RC"
  done
  is "$1: main's copy answers ${EVENTS// /, }" "" "$bad"
  has "$1: said on stderr" "develop's scripts in $TOOLS/good/scripts failed on Stop" "$ERR"
}
printf 'if then fi ((\n' > "$D"; sh "$D" < /dev/null 2> /dev/null
is "(a syntax error exits 2, the exit that blocks)" 2 "$?"
broken "a syntax error"; EVENTS="PreToolUse Stop"
has "...and said by the next command that runs the tools" "develop's scripts" "$(cat "$TOOLS/notice" 2>/dev/null)"
STUB_RC=2 hook PreToolUse; is "main's own block is still a block" "main PreToolUse|$IN 2" "$OUT $RC"
{ head -13 "$TMP/whole"; echo 'case x in ('; } > "$D"; broken "cut short"
printf 'exit 0\n' > "$D"; broken "an exit 0 of its own"
printf 'exit 2\n' > "$D"; broken "an exit 2 of its own"
printf 'kill -SEGV $$\n' > "$D"; broken "killed by a signal"
: > "$D"; broken "empty"
cp "$TMP/whole" "$D"; mv "$G/karo-guard" "$TMP/guard"
hook PreToolUse; is "its guard gone: main's copy answers" "main PreToolUse|$IN 0" "$OUT $RC"
mv "$TMP/guard" "$G/karo-guard"
GUARD_RC=101 hook PreToolUse; has "its guard crashes: main's copy answers" "main PreToolUse|$IN" "$OUT"; is "...with main's exit" 0 "$RC"
# Asserts HOOK_AND_GUARD_BRANCH.over_bound_passes.
stub "$M/scripts/hooks/karo-guard.sh" 'main past=${KARO_GUARD_PAST_BOUND:-}'
GUARD_RC=97 hook PreToolUse; has "its guard past its memory bound: main's copy is told so" "main past=1 PreToolUse|$IN" "$OUT"
GUARD_RC=101 hook PreToolUse; has "...and not of a crash" "main past= PreToolUse|$IN" "$OUT"
stub "$M/scripts/hooks/karo-guard.sh" main
printf 'exit 2\n' > "$D"; mv "$M/scripts" "$M/away"
hook PreToolUse; is "main's copy missing too: the tree's own answers" "tree PreToolUse|$IN 0" "$OUT $RC"
mv "$M/away" "$M/scripts"; cp "$TMP/whole" "$D"
echo 'if then' > "$G/scripts/container/setup-dev-env.sh"; hook setup
is "a setup with a syntax error: main's" "main-setup --ensure|$IN" "$OUT"
cp "$C/scripts/container/setup-dev-env.sh" "$G/scripts/container/"

echo "4. where the kept copy is not run"
aside() { hook PreToolUse; is "$1" "main PreToolUse|$IN 0" "$OUT $RC"; }
echo x > "$TOOLS/failed"; hook PreToolUse
is "develop's last tools build failed: the last that passed runs still" "develop PreToolUse|$IN|$M 0" "$OUT $RC"; rm "$TOOLS/failed"
chmod -x "$D"; aside "a dispatcher not executable"; chmod +x "$D"
echo /other > "$G/clone"; aside "another tree's build"; echo "$C" > "$G/clone"
echo /other > "$G/main-checkout"; aside "a build that serves another main checkout"
rm "$G/main-checkout"; aside "no scripts that passed"; echo "$M" > "$G/main-checkout"
echo /gone > "$TOOLS/on"; aside "the tools' tree gone"; echo "$C" > "$TOOLS/on"
hook PreToolUse; is "...and with all of it back, develop's" "develop PreToolUse|$IN|$M 0" "$OUT $RC"

gone_world
}

case_crash() {
echo "4b. a crash goes to the develop build before the live one"
world; kept "$S1"; G="$TOOLS/good.$S1"
# Asserts HOOK_AND_GUARD_BRANCH.crash_falls_back: red where the main checkout's copy is asked while an earlier build stands
older() { # <build> <days ago> <its guard's exit>: a kept build whose guard is another program and says its build's name
  local at="$TOOLS/good.$1"
  rm -rf "$at"; programs "$at"; cp -r "$G/scripts" "$at/"; echo "$M" > "$at/main-checkout"
  printf '#!/usr/bin/env bash\nprintf "%s %%s|%%s" "$*" "$(cat)"; exit %s\n' "$1" "$3" > "$at/karo-guard"
  printf '#!/usr/bin/env bash\necho "$*|$(cat)|$KARO_GUARD_TREE" >> "%s"\n' "$TMP/crash-log" > "$at/karo-gate"
  touch -d "$2 days ago" "$at"
}
crash() { : > "$TMP/crash-log"; GUARD_RC=101 hook PreToolUse; OUT=${OUT#"develop PreToolUse|$IN|$M"}; } # (less what the live stand-in said before it crashed)
older old1 3 0; older old2 2 0
# a validation batch's own build, the newest of all, answers no hook (534 T36)
older batch 1 0; : > "$TOOLS/good.batch/batch"
programs "$TOOLS/good.same"; cp -r "$G/scripts" "$TOOLS/good.same/"; echo "$M" > "$TOOLS/good.same/main-checkout"
crash; is "the newest build with another guard answers, given the whole input" "old2 PreToolUse|$IN 0" "$OUT $RC"
has "...the crash said" "develop's guard exit 101 on PreToolUse; another copy is asked" "$ERR"
has "...and logged with its exit" \
  "develop's guard ($TOOLS/good/karo-guard) exit 101 on PreToolUse; the build before it ($TOOLS/good.old2) answered (S94)" "$(cat "$TMP/crash-log")"
has "...as the event the count reads" "log guard karo-guard develop-crashed " "$(cat "$TMP/crash-log")"
has "...with the hook's input and the main checkout" "|$IN|$M" "$(cat "$TMP/crash-log")"
is "...and nothing left behind" "" "$(ls "$TOOLS" | grep crashed)"
hook PreToolUse; is "no crash: the live build answers" "develop PreToolUse|$IN|$M 0" "$OUT $RC"
older old2 2 2; crash; is "its block is a block" "old2 PreToolUse|$IN 2" "$OUT $RC"
stub "$M/scripts/hooks/karo-guard.sh" 'main past=${KARO_GUARD_PAST_BOUND:-}'
older old2 2 97; crash; has "it passes its memory bound: main's copy is told so" "main past=1 PreToolUse|$IN" "$OUT"
stub "$M/scripts/hooks/karo-guard.sh" main
older old2 2 101; crash; has "it crashes too: main's copy answers, no third guard asked" "main PreToolUse|$IN" "$OUT"
is "...with main's exit, the crash left to main's copy to log" "0|" "$RC|$(cat "$TMP/crash-log")"
older old2 2 0; printf 'exit 2\n' > "$TOOLS/good.old2/scripts/hooks/karo-kept.sh"; crash
has "its dispatcher broken: main's copy answers" "main PreToolUse|$IN" "$OUT"; is "...and nothing is blocked" 0 "$RC"
older old2 2 0; echo /other > "$TOOLS/good.old2/main-checkout"; crash
is "one that serves another main checkout is passed over" "old1 PreToolUse|$IN 0" "$OUT $RC"
rm -rf "$TOOLS/good.old1" "$TOOLS/good.old2" "$TOOLS/good.same"
crash; is "none kept: main's copy answers" "main PreToolUse|$IN 0" "$OUT $RC"

gone_world
}

case_refused() {
echo "5. what tools_shell refuses to keep: the last good build's scripts stand in"
world; kept "$S1"; G="$TOOLS/good.$S1"; cp "$G/scripts/hooks/karo-kept.sh" "$TMP/whole"
cp -r "$ROOT/scripts/hooks/." "$C/scripts/hooks/"; echo 'if then' >> "$C/scripts/hooks/lib/guardlog.sh"
S2=$(commit "a library broken"); programs "$TOOLS/good.$S2"
rm -f "$TOOLS/good"; tools_shell "$C" "$S2" "$TOOLS/good.$S2" > /dev/null 2>&1
is "with no build before it, none is kept" "1|has a syntax error in scripts/hooks/lib/guardlog.sh|no" \
  "$?|$TOOLS_SHELL_WHY|$([ -e "$TOOLS/good.$S2/main-checkout" ] || [ -e "$TOOLS/good.$S2/scripts" ] && echo yes || echo no)"
ln -sfn "good.$S1" "$TOOLS/good"; keep "$S2"
is "with one, its scripts go on" "1|$M|same" "$KEPT|$(cat "$TOOLS/good.$S2/main-checkout" 2>/dev/null)|$(cmp -s "$TMP/whole" "$TOOLS/good.$S2/scripts/hooks/karo-kept.sh" && echo same)"
# Asserts HOOK_AND_GUARD_BRANCH.shell_from_develop: red where the scripts of an older build go on running the refresh, so that a fault in their
# copying refuses every later build's, its cure's too (S3212)
lib() { ( . "$ROOT/scripts/hooks/lib/tool-source.sh"; TOOLS="$TMP/tools"; tools_lib "$C"; echo "${TOOLS_LIB%/scripts/*}" ); }
echo "$S1" > "$TOOLS/good.$S1/commit"; echo "$S2" > "$TOOLS/good.$S2/commit"
is "...but the next refresh runs the switch home's" "$C" "$(git -C "$C" checkout -q "$S1" 2>/dev/null; lib)"
is "...unless that does not parse" "$TOOLS/good.$S2" "$(echo 'if then' >> "$C/scripts/hooks/lib/tool-refresh.sh"; lib; git -C "$C" checkout -q -- scripts)"
is "a build that keeps its own scripts runs its own refresh" "$TOOLS/good.$S1" "$(ln -sfn "good.$S1" "$TOOLS/good"; lib; ln -sfn "good.$S2" "$TOOLS/good")"
rm "$TOOLS/good.$S1/commit" "$TOOLS/good.$S2/commit"
git -C "$C" checkout -q "$S1" 2>/dev/null; sed -i '2i exit 2' "$C/scripts/hooks/karo-kept.sh"
S3=$(commit "a dispatcher that blocks"); rm "$TOOLS/good"; programs "$TOOLS/good.$S3"
tools_shell "$C" "$S3" "$TOOLS/good.$S3" > /dev/null 2>&1
is "a dispatcher that parses and does not answer" "failed a SessionStart call (exit 2)|no" "$TOOLS_SHELL_WHY|$([ -e "$TOOLS/good.$S3/scripts" ] && echo yes || echo no)"
git -C "$C" checkout -q "$S1" 2>/dev/null; git -C "$C" rm -rq scripts; S4=$(commit "no scripts"); programs "$TOOLS/good.$S4"
tools_shell "$C" "$S4" "$TOOLS/good.$S4" > "$TMP/none" 2>&1
is "a commit with no dispatcher keeps none, and says nothing" "0||" "$?|$TOOLS_SHELL_WHY|$(cat "$TMP/none")"

git -C "$C" checkout -q "$S1" 2>/dev/null; programs "$TOOLS/good.probe"
printf '#!/usr/bin/env bash\nfor v in HOME GUARD_LOG_DIR KARO_EVENTS_DIR MEASURE_STATE_DIR BATCH_STATE_DIR KARO_ARCHIVE_FIRST_STATE KARO_TOOLS_DIR KARO_GUARD_TREE PWD; do\n  case ${!v:-} in "$TMPDIR"/*) ;; *) echo "$v=${!v:-}" >> "%s" ;; esac\ndone\n' "$TMP/outside" > "$TOOLS/good.probe/karo-guard"
tools_shell "$C" "$S1" "$TOOLS/good.probe" > /dev/null 2>&1
is "a check's calls keep their state in its own scratch directory" "0|" "$?|$(cat "$TMP/outside" 2>/dev/null)"

echo "6. the refresh: the scripts given to a build kept without them, and a refusal said"
git -C "$C" checkout -q "$S1" 2>/dev/null
echo "$S1" > "$G/commit"; tools_shell_none "$G"; tools_refresh "$C" "$S1" > /dev/null 2>&1
is "a build kept before its scripts were" "$M" "$(cat "$TOOLS/good/main-checkout" 2>/dev/null)"
tools_shell_none "$TOOLS/good.$S2"; echo "$S2" > "$TOOLS/good.$S2/commit"; tools_refresh "$C" "$S2" > /dev/null 2>&1
has "a refusal is the tools' notice" "its hooks' shell has a syntax error in scripts/hooks/lib/guardlog.sh, so every hook runs develop's last good one" "$(cat "$TOOLS/notice" 2>/dev/null)"

gone_world
}

case_running() {
echo "6b. the running build: named by one command, run by every hook and command, moved by nothing else while another project is worked"
world; two_builds
# Asserts HOOK_AND_GUARD_BRANCH.running_build_named: red where a call follows develop's newest once a build is named, where the refresh or
# the pruning takes it away, or where a build that passed no promotion is named
has "none named: said, develop's newest" "${S2:0:10}, develop's newest good build; none is named" "$(running)"
hook PreToolUse; is "...and run" "${S2:0:10} PreToolUse|$M 0" "$OUT $RC"
has "one is named" "running-build: ${S1:0:10} of " "$(running "$S1")"
is "...its commit's Rust code, agents and guides kept beside it, for another project to name" "agent guide rust" \
  "$(cat "$TOOLS/running/source/.claude/agents/a.md" "$TOOLS/running/source/docs/instructions/g.md" "$TOOLS/running/source/rust/r.rs" 2>/dev/null | paste -sd' ')"
# Catches a file that a crate of ours compiles in left out of that source: no program of another project then compiles, its guards too (S2948)
is "...and each file that code compiles in from outside it" "yes " \
  "$([ "${#OUTSIDE[@]}" -gt 1 ] && echo yes) $(for f in "${OUTSIDE[@]}"; do [ -s "$TOOLS/running/source/$f" ] || echo "$f"; done)"
is "...a link among them kept as one" r.rs "$(readlink "$TOOLS/running/source/rust/l.rs")"
is "...and beside no build that is not named" no "$([ -e "$TOOLS/good.$S2/source" ] && echo yes || echo no)"
has "...with the newest beside it" "newest good build: ${S2:0:10}, 1 commits on" "$(running)"
hook PreToolUse; is "a hook runs it, not the newest" "${S1:0:10} PreToolUse|$M 0" "$OUT $RC"
( . "$ROOT/scripts/hooks/lib/tool-source.sh"; tools_good karo-guard; echo "$TOOLS_BIN"; tools_use "$C" karo-gate; echo "$TOOLS_BIN"
  tools_clone_of() { tools_common_of "$1"; TOOLS_CLONE=$C; } # (no registry stands here to name it)
  tools_check() { echo "check ${2:-none}"; }; tools_ahead() { echo waited; }; tools_which "$C" karo-gate tools wait; echo "$TOOLS_BIN" ) > "$TMP/runs"
is "the launchers run it, and wait for no newer build" "$TOOLS/good.$S1/karo-guard $TOOLS/good.$S1/karo-gate check none $TOOLS/good.$S1/karo-gate" "$(paste -sd' ' "$TMP/runs")"
tools_refresh "$C" "$S2" > /dev/null 2>&1; touch -d '9 days ago' "$TOOLS/good.$S1"
for i in 1 2 3 4; do mkdir -p "$TOOLS/good.x$i"; done
KARO_TOOLS_KEEP=2 KARO_TOOLS_TARGETS="$TMP/none.d" tools_prune "$C" "$S2"
is "develop's refresh and the pruning leave it" "good.$S1 yes" "$(at) $([ -e "$TOOLS/running/commit" ] && echo yes)"
git -C "$C" checkout -q --detach "$S2" 2>/dev/null; git -C "$C" commit -q --allow-empty -m "not promoted"; S5=$(git -C "$C" rev-parse HEAD)
programs "$TOOLS/good.$S5"
has "refused: a build not on develop" "is not on develop, so it passed no promotion" "$(running "$S5")"
has "refused: no such commit" "no build is 'nonsense'" "$(running nonsense)"
has "refused: none kept" "has no kept build" "$(running "$(git -C "$C" rev-parse "$S1^")")"
has "refused: one that does not start" "failed karo-guard --self-check" "$(GUARD_RC=1 running newest)"
is "...and nothing moved" "good.$S1" "$(at)"
mv "$TOOLS/running.log" "$TMP/log"; mkdir "$TOOLS/running.log"; running newest > /dev/null
is "a move cut short leaves the build that ran" "good.$S1" "$(at)"; rmdir "$TOOLS/running.log"; mv "$TMP/log" "$TOOLS/running.log"
rm -rf "$TOOLS/good.$S2/source"; mkdir "$TOOLS/good.$S2/source.new"; chmod a-w "$TOOLS/good.$S2/source.new" "$TOOLS/good.$S2"
has "refused: its source could not be kept" "could not be kept beside it" "$(running newest)"; is "...and nothing moved either" "good.$S1" "$(at)"
chmod u+w "$TOOLS/good.$S2/source.new" "$TOOLS/good.$S2"
running newest > /dev/null; is "...and the same command again makes it whole: moved forward" "good.$S2" "$(at)"
running back > /dev/null; is "and back" "good.$S1" "$(at)"
is "each move is a line of the log" 3 "$(wc -l < "$TOOLS/running.log")"
sides; running newest > /dev/null; running back > /dev/null
is "the search program is the one that build holds" "$TOOLS/side/running.l7r-embed/l7r-embed l7r-embed.$S1" \
  "$( . "$ROOT/scripts/hooks/lib/tool-source.sh"; tools_use "$C" l7r-embed; echo "$TOOLS_BIN $(readlink "$TOOLS/side/running.l7r-embed")")"
is "...and the one before it is named, which the pruning spares" "l7r-embed.$S2" "$(readlink "$TOOLS/side/before.l7r-embed")"
is "...so is a program that the project lists" "karo-shop-stock.$S1" "$(readlink "$TOOLS/side/running.karo-shop-stock")"

gone_world
}

case_follows() {
echo "6b2. it follows develop's newest good build while the tools' own project alone is worked, but for a step back"
world; two_builds; running "$S1" > /dev/null
# Asserts HOOK_AND_GUARD_BRANCH.running_build_named: red where a mended tool stands unused once built, where a step back is undone by the next
# refresh, or where the build moves by itself under another project that is worked
was=$(at); git -C "$C" checkout -q -f --detach "$S2"
next() { # <other project worked>: a commit of develop that says so, its build kept, and develop's refresh over it; S6 the commit
  mkdir -p "$C/.settings/project"; printf 'factory = "karo"\nother = "%s"\n# %s\n' "$1" "$RANDOM$RANDOM" > "$C/.settings/project/projects.toml"
  S6=$(commit "worked: $1"); git -C "$C" branch -f develop "$S6"; programs "$TOOLS/good.$S6"; echo "$S6" > "$TOOLS/good.$S6/commit"
  REFRESHED=$(passed tools_refresh "$C" "$S6" 2>&1)
}
rm -f "$TOOLS/running.held"; next beside
is "another project is worked: the refresh leaves the build that runs" "$was" "$(at)"
has "...and it is said" "another project is worked, so it moves by make running-build TO= alone" "$(running)"
next ""; first=$S6
is "Karo alone is worked: the new good build is in use at once" "good.$S6" "$(at)"; has "...said in the refresh's log" "running-build: ${S6:0:10} is in use" "$REFRESHED"
has "...and by the command" "it follows develop's newest good build by itself" "$(running)"
hook PreToolUse; is "...a hook runs it" 0 "$RC"; is "...the one it was moved from is kept for the step back" "$was" "$(readlink "$TOOLS/running.before")"
next ""; second=$S6; is "...so the next" "good.$S6" "$(at)"
is "the source is kept beside those two alone" "$(printf '%s\n' "good.$first" "good.$second" | sort | paste -sd' ')" \
  "$(for d in "$TOOLS"/good.*/source; do d=${d%/source}; echo "${d##*/}"; done | sort | paste -sd' ')"
has "a step back is said to hold" "HELD there since 20" "$(running back)"; next ""
is "...and the next good build leaves it" "good.$first" "$(at)"
running "$second" > /dev/null; next ""; is "...as it does a build named by its commit" "good.$second" "$(at)"
running newest > /dev/null; is "newest ends the hold" "good.$S6 no" "$(at) $([ -e "$TOOLS/running.held" ] && echo yes || echo no)"
next ""; is "...and it follows again" "good.$S6" "$(at)"
git init -q "$TMP/copy"; git -C "$TMP/copy" commit -q --allow-empty -m old; git -C "$TMP/copy" branch -f develop; echo "$TMP/copy" > "$TOOLS/on"; next ""
is "...asking the develop it was built from, where 'on' names a copy that lacks it (S3042)" "good.$S6" "$(at)"; echo "$C" > "$TOOLS/on"; last=$S6
export GUARD_RC=1; next ""; unset GUARD_RC
is "a build that does not start is not moved to" "good.$last" "$(at)"; has "...and that is said" "is not in use: make running-build says which build runs" "$REFRESHED"
# Asserts DEAD_RUNNER_RESTARTS_ITSELF.refused_batch_is_no_work: red where a move leaves another project's lane unasked, where it asks the tools'
# own or a project with no lane, or where what it starts keeps the move's lock
# Asserts POOL_TREES_KEPT_BUSY.runner_dispatches: red where a move leaves another project without the agent files the tools gained
L="$TMP/lane"; for d in "$L" "$TMP/bare"; do git init -q "$d"; git -C "$d" commit -q --allow-empty -m base; done
mkdir -p "$L/.git/karo-lane" "$M/.git/karo-lane"; touch "$L/.git/karo-lane/lane.jsonl" "$M/.git/karo-lane/lane.jsonl"; LANES=$TOOLS/running-lanes.log
asked() { for _ in $(seq 200); do [ "$(cat "$LANES" 2>/dev/null | grep -c '^gate lane')" -ge "$1" ] && break; sleep 0.05; done; sleep 0.3; cat "$LANES"; }
git -C "$C" checkout -q --detach develop -- 2>/dev/null; printf 'factory = "karo"\nother = ""\npath = "%s"\npath = "%s"\npath = "%s"\n' "$M" "$L" "$TMP/bare" > "$C/.settings/project/projects.toml"
S6=$(commit "a lane listed"); git -C "$C" branch -f develop "$S6"; programs "$TOOLS/good.$S6"; echo "$S6" > "$TOOLS/good.$S6/commit"; passed tools_refresh "$C" "$S6" > /dev/null 2>&1
has "a move asks the lane of each other project that has one" "gate lane start --mended tree=$L " "$(asked 1)"
is "...after the links of the agents it lacks, asked of each, lane or none (S3421)" "$TMP/bare $L" "$(sed -n 's/^gate project-links tree=\([^ ]*\).*/\1/p' "$LANES" | sort | paste -sd' ')"
is "...and no other" 1 "$(grep -c '^gate lane' "$LANES")"
running newest > /dev/null; is "...nor again where nothing moved" 1 "$(grep -c '^gate lane' "$LANES")"
printf '#!/usr/bin/env bash\n[ "$1" = lane ] || exit 0; echo "gate $*"; echo $$ > "%s"; exec sleep 20\n' "$TMP/runner" > "$TOOLS/good.$last/karo-gate"; running "$last" > /dev/null; asked 2 > /dev/null
is "...a move by the command too, and a runner it starts keeps no lock of it" "2 free" "$(grep -c '^gate lane' "$LANES") $(flock -n "$TOOLS/running.lock" echo free)"
kill "$(cat "$TMP/runner")"

gone_world
}

case_other_project() {
echo "6c. another project, with no scripts of its own: its hook settings and its small Makefile start the running build"
world; two_builds; sides; engine=hamlet; running "$S1" > /dev/null
P="$TMP/other"; git init -q "$P"; git -C "$P" commit -q --allow-empty -m base; git -C "$P" worktree add -q --detach "$P/w"
printf 'export KARO_PROJECT_TREE := $(CURDIR)\ncheck:\n\t@%s/running/scripts/gates/karo-gate.sh check x\n' "$TOOLS" > "$P/Makefile"
other() { OUT=$(printf '%s' "$IN" | KARO_TOOLS_DIR="$TOOLS" CLAUDE_PROJECT_DIR="$1" "$TOOLS/running/scripts/hooks/karo-hook" PreToolUse 2>/dev/null); RC=$?; }
other "$P"; is "its hook: the running guard, told the project" "${S1:0:10} PreToolUse|$P 0" "$OUT $RC"
other "$P/w"; is "...from a work tree of it, its main checkout" "${S1:0:10} PreToolUse|$P 0" "$OUT $RC"
is "...and the guard's launcher, asked by our own code for a tree of it" "${S1:0:10} --only x|$P/w" "$(KARO_PROJECT_TREE="$P/w" "$TOOLS/running/scripts/hooks/karo-guard.sh" --only x < /dev/null)"
is "...or told of no project, for the tools' own" "${S1:0:10} --only x|$M" "$("$TOOLS/running/scripts/hooks/karo-guard.sh" --only x < /dev/null)"
is "...or asked which binary runs, as make hooks-test asks: named, not run" "$TOOLS/running/karo-guard" "$(KARO_GUARD_PRINT_FRESH=1 KARO_PROJECT_TREE="$P/w" "$TOOLS/running/scripts/hooks/karo-guard.sh" < /dev/null)"
GUARD_RC=2 other "$P"; is "...a block is a block" 2 "$RC"
other "$C"; is "the tools' own project is served as before" "${S1:0:10} PreToolUse|$M 0" "$OUT $RC"
is "its make: the running gate, answering for the project" "gate check x tree=$P build=id" "$(make -s -C "$P" check)"
own() { KARO_PROJECT_TREE="$P" "$TOOLS/running/scripts/gates/karo-gate.sh" "$@" 2>&1; }
is "its record search: the kept program, with no launcher in the project" "rust x" "$(own embed x)"
is "...and a listed program, the same" "rust x" "$(own project rust/shop/stock x)"
has "...one that is not kept, refused in words" "no karo-shop-till is kept" "$(own project rust/shop/till x)"
has "a program that is not kept is refused in words" "no l7r-browser is kept" "$(own browser x)"
has "an engine that the project does not hold is refused in words" "so there is no engine '$engine' to build" "$(own "$engine" x)"
# the scripts the recipes start, run from the running build in that project: each asks the kept gate, never a `scripts/` of the project's (S2838)
git -C "$P" worktree add -q --detach "$P/.worktrees/t"; touch "$P/.worktrees/t/dirty"
cp "$TOOLS/running/karo-gate" "$TMP/gate.was"
printf '#!/usr/bin/env bash\ncase "$1 $2" in "layout main-checkout") echo "%s" ;; *) echo "gate $*" ;; esac\n' "$P" > "$TOOLS/running/karo-gate"
OUT=$(cd "$P/.worktrees/t" && KARO_TOOLS_DIR="$TOOLS" KARO_PROJECT_TREE="$PWD" CLONE_GITHUB="$P" GITHUB_TOKEN=x timeout 60 "$TOOLS/running/scripts/sync-with-main.sh" done 2>&1)
has "...its push asks the kept gate for unfinished work" "gate land --unfinished $P/.worktrees/t" "$OUT"
cp "$TMP/gate.was" "$TOOLS/running/karo-gate"
rm -f "$TOOLS/running" "$TOOLS/running.before"

gone_world
}

case_setup() {
echo "7. the setup: provisioned once for each copy of it, whichever copy a session runs"
scratch -p "$SUITE" TMP
SD="$TMP/stamps"; mkdir -p "$SD"
setup() { SETUP_STAMP_DIR="$SD" SETUP_ENSURE_DRY=1 bash "$ROOT/scripts/container/setup-dev-env.sh" --ensure; }
if [ -f /run/.containerenv ] || [ -f /.dockerenv ]; then
  # the key is asked of the setup itself: a list of its files here went stale when S1531 added one, and when S3270 read them from the settings
  key=$(bash "$ROOT/scripts/container/setup-dev-env.sh" --key)
  has "never provisioned" "would provision" "$(setup)"
  echo "$key" > "$SD/karo-dev-env.stamp"; is "its own key in the stamp" "" "$(setup)"
  echo other > "$SD/karo-dev-env.stamp"; has "another copy's key alone" "would provision" "$(setup)"
  echo "$key" > "$SD/karo-dev-env.keys"; is "another copy's key, this one's listed" "" "$(setup)"
  rm "$SD/karo-dev-env.stamp"; has "a stamp removed asks for a new install" "would provision" "$(setup)"
else
  echo "skip  no container: --ensure does nothing here"
fi
gone_world
}

# seconds of each, by `make suite-lines` (2027-01-02, load 20 to 57): the longest is dealt first
declare -A WEIGHT=([case_follows]=7 [case_kept]=7 [case_lockout]=5 [case_refused]=6 [case_running]=5 [case_crash]=4 [case_other_project]=2 [case_setup]=1)
CASES=(case_kept case_lockout case_crash case_refused case_running case_follows case_other_project case_setup)
run_parts 4

printf '%s passed, %s failed\n' "$PASS" "$FAIL"
[ "$FAIL" -eq 0 ]
