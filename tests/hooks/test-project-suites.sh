#!/usr/bin/env bash
# test-project-suites.sh - `make hooks-test` in a project that holds no tools runs that project's own guard suites
# (scripts/gates/project-suites.sh, S2839). The project is a fixture: its suites say what they find in the world laid out for them.
# Asserts HOOK_AND_GUARD_BRANCH.running_build_named.
# Run: tests/hooks/test-project-suites.sh   (exit 0 = all green)
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
source "$HERE/seen.sh"
TOOLS=$(cd "$HERE/../.." && pwd) RUN="$TOOLS/scripts/gates/project-suites.sh"
PASS=0; FAIL=0
ok() { echo "  ok      $1"; PASS=$((PASS+1)); }
no() { echo "  FAIL    $1 ${2:-}"; FAIL=$((FAIL+1)); }
. "$(dirname "${BASH_SOURCE[0]}")/scratch.sh"  # its folders, and the repository read-only to it (S3724)
scratch T; trap 'rm -rf "$T"' EXIT
P="$T/project"; mkdir -p "$P/tests/hooks" "$P/tests/data" "$P/scripts/gates" "$P/.settings"
git init -q "$P"
echo data > "$P/tests/data/one"; echo "$P" > "$P/tests/data/tree"
echo 'echo the project gate' > "$P/scripts/gates/own-gate.sh"
ln -s guard-shim.sh "$P/tests/hooks/mine-hooks.sh"
# the suite asserts from inside the world, a helper of the tools' beside it
cat > "$P/tests/hooks/test-mine-hooks.sh" <<'EOS'
#!/usr/bin/env bash
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
source "$HERE/seen.sh" || exit 1
. "$HERE/under-make.sh" || exit 1
[ -e "$HERE/mine-hooks.sh" ] || { echo "no shim behind the guard's link"; exit 1; }
[ -e "$HERE/no-branch-hooks.sh" ] || { echo "no other guard of the tools'"; exit 1; }
[ "$(bash "$HERE/../../scripts/gates/own-gate.sh")" = 'the project gate' ] || { echo "not the project's own script"; exit 1; }
grep -q scripts/gates/karo-gate.sh "$HERE/../../scripts/gates/karo-gate.sh" || { echo "no tools' launcher"; exit 1; }
[ -e "$HERE/../data/one" ] || { echo "no data of the project's"; exit 1; }
under_make true || { echo "under_make failed"; exit 1; }
[ -z "${PLANTED_OK:-}" ] || { echo "a session's escape reached the suite"; exit 1; }
# a kept build answers for the tree this names, and asks the project's programs of the build that KARO_GATE_STARTED stands in
[ "${KARO_PROJECT_TREE:-}" = "$(cat "$HERE/../data/tree")" ] || { echo "the tools answer for ${KARO_PROJECT_TREE:-no project}"; exit 1; }
[ -z "${KARO_GATE_STARTED:-}" ] || { echo "a session's build reached the suite"; exit 1; }
EOS
chmod +x "$P/tests/hooks/test-mine-hooks.sh"
git -C "$P" add -A; git -C "$P" -c user.email=a@b -c user.name=a commit -qm project
run() { OUT=$(PLANTED_OK=1 KARO_GATE_STARTED=/planted/karo-gate "$RUN" "$P" "$@" 2>&1); RC=$?; }

echo "1. the project's suite runs with the tools beside it, and nothing is written in the project"
run
[ "$RC" = 0 ] && seen OUT -q "1 of 1 of this project's guard suites green" && ok "its one suite is green" || no "the suite did not run green" "(rc=$RC) $OUT"
[ -z "$(git -C "$P" status --porcelain)" ] && ok "the project's tree is untouched" || no "the run wrote in the project's tree"

echo "2. a red suite, a guard with no test, and SUITE="
printf '#!/usr/bin/env bash\necho the red suite spoke; exit 1\n' > "$P/tests/hooks/test-other.sh"; chmod +x "$P/tests/hooks/test-other.sh"
run
[ "$RC" != 0 ] && seen OUT -q "HOOK TESTS FAILED: test-other.sh" && seen OUT -q "the red suite spoke" && ok "a red suite fails the run, its log shown" || no "a red suite passed" "(rc=$RC) $OUT"
run mine-hooks
[ "$RC" = 0 ] && seen OUT -q "1 of 1" && ok "SUITE= runs that suite alone" || no "SUITE= did not run one suite" "(rc=$RC) $OUT"
run absent-hooks
[ "$RC" != 0 ] && seen OUT -q "no tests/hooks/test-absent-hooks.sh" && ok "an unknown SUITE= is refused" || no "an unknown SUITE= passed" "(rc=$RC) $OUT"
rm "$P/tests/hooks/test-other.sh"; ln -s guard-shim.sh "$P/tests/hooks/bare-hooks.sh"
run
[ "$RC" != 0 ] && seen OUT -q "GUARD WITHOUT A TEST: bare-hooks.sh" && ok "a guard's link with no suite fails the run" || no "a guard with no test passed" "(rc=$RC) $OUT"

echo "3. make hooks-test of a project whose Makefile includes the tools'"
rm "$P/tests/hooks/bare-hooks.sh"; mkdir -p "$P/scripts/make"; : > "$P/scripts/make/project.mk"
printf 'TOOLS_AT := %s\ninclude $(TOOLS_AT)/Makefile\n' "$TOOLS" > "$P/Makefile"
OUT=$(env -u MAKEFLAGS -u MFLAGS -u MAKELEVEL make -C "$P" --no-print-directory hooks-test 2>&1); RC=$?
[ "$RC" = 0 ] && seen OUT -q "1 of 1 of this project's guard suites green" && ok "the recipe hands the run on" || no "the recipe did not run the project's suite" "(rc=$RC) $OUT"
# Would catch: two names handed on as two words, the second dropped and the run green (535 T37).
OUT=$(env -u MAKEFLAGS -u MFLAGS -u MAKELEVEL make -C "$P" --no-print-directory hooks-test SUITE="mine-hooks absent-hooks" 2>&1); RC=$?
[ "$RC" != 0 ] && seen OUT -q "no tests/hooks/test-mine-hooks absent-hooks.sh" && ok "two names in SUITE= are refused" || no "two names in SUITE= passed" "(rc=$RC) $OUT"

echo "4. make guard-messages SUITE= renders and judges a project's suite, the tools' runner laid beside it"
# the suite fires a guard of the tools' through its link in the world, so the message is the guard's own
cat > "$P/tests/hooks/test-no-branch-hooks.sh" <<'EOS'
#!/usr/bin/env bash
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
printf '{"tool_name":"Bash","tool_input":{"command":"git checkout -b planted"},"cwd":"%s"}' "$HERE" | "$HERE/no-branch-hooks.sh" pretool >/dev/null 2>&1
[ "$?" = 2 ] || { echo "the guard refused nothing"; exit 1; }
EOS
chmod +x "$P/tests/hooks/test-no-branch-hooks.sh"
OUT=$(env -u MAKEFLAGS -u MFLAGS -u MAKELEVEL make -C "$P" --no-print-directory guard-messages SUITE=no-branch-hooks 2>&1); RC=$?
# develop's kept guard, where it is older than this tree (promotion's check tree compiles none), may ask a review of the wording too (534 T03)
judged() { if [ "$RC" = 0 ]; then seen OUT -q "1 wordings, each within"; else seen OUT -q "kept build of older code" && seen OUT -q "1 of 1 wordings owe"; fi; }
seen OUT -q "test-no-branch-hooks.sh green" && judged && ok "its wording is rendered and judged" || no "the project's wordings were not judged" "(rc=$RC) $OUT"
store=$("$TOOLS/scripts/hooks/karo-guard.sh" messages store "$P" 2>/dev/null)
[ -s "$store/no-branch-hooks.sh.jsonl" ] && ok "the rendering is in the project tree's store" || no "no rendering was stored" "at $store"
# Would catch: a whole run that keeps no rendering, or judges none (S3198).
rm -f "$store"/*.jsonl; : > "$store/gone-hooks.sh.jsonl"
hooks() { OUT=$(env -u MAKEFLAGS -u MFLAGS -u MAKELEVEL make -C "$P" --no-print-directory hooks-test 2>&1); RC=$?; }
hooks
[ "$RC" = 0 ] && [ -s "$store/no-branch-hooks.sh.jsonl" ] && seen OUT -q "within its budget" && ok "make hooks-test renders and judges them" || no "the whole run judged no wording" "(rc=$RC) $OUT"
[ ! -e "$store/gone-hooks.sh.jsonl" ] && ok "a gone suite's rendering is dropped" || no "a gone suite's rendering stayed"
# the same message made far too long, as a suite's guard would render it
long=$(head -n 1 "$store/no-branch-hooks.sh.jsonl" | jq -c '.text = ("word " * 2000)')
printf '#!/usr/bin/env bash\nmkdir -p "$KARO_MESSAGE_CORPUS" && printf "%%s\\n" %q >> "$KARO_MESSAGE_CORPUS/messages.jsonl"\n' "$long" > "$P/tests/hooks/test-long.sh"; chmod +x "$P/tests/hooks/test-long.sh"
hooks
[ "$RC" != 0 ] && seen OUT -q "FAILED: guard-messages" && ok "a wording past its budget fails the run" || no "a long wording passed" "(rc=$RC) $OUT"
rm "$P/tests/hooks/test-long.sh"
rm "$P/tests/hooks/test-no-branch-hooks.sh"

echo "5. a project with no suite of its own"
rm -rf "$P/tests"
run
[ "$RC" = 0 ] && seen OUT -q "no guard suite of its own" && ok "passes, saying so" || no "a project with no suite was not passed" "(rc=$RC) $OUT"

# Would catch: a run that leaves by one of its early exits, or red, and is recorded nowhere or as passed.
echo "6. each run is recorded, passed or refused"
USED=$(cat "$P/.git/tool-usage.jsonl" 2>/dev/null)
seen USED -q "project-suites.*passed" && ok "a green run is recorded passed" || no "no green run recorded" "$USED"
seen USED -q "project-suites.*refused" && ok "a red run is recorded refused" || no "no red run recorded" "$USED"
[ "$(grep -c project-suites <<< "$USED")" = 10 ] && ok "every run, once" || no "not one record a run" "$USED"

echo
echo "$PASS passed, $FAIL failed"
[ "$FAIL" = 0 ]
