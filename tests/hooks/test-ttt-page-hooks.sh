#!/usr/bin/env bash
# test-ttt-page-hooks.sh - prove ttt-page-hooks.sh refuses a model's read of a report's page with the command that prints the same report as
# text, and leaves a listing, a mention and the text files alone (S3116).
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
HOOK="$HERE/ttt-page-hooks.sh"
source "$(dirname "${BASH_SOURCE[0]}")/seen.sh"  # guard_named
PASS=0; FAIL=0
. "$(dirname "${BASH_SOURCE[0]}")/scratch.sh"  # its folders, and the repository read-only to it (S3724)
scratch T
trap 'rm -rf "$T"' EXIT
export GUARD_LOG_DIR="$T/guard-log"
N=ttt.2026-12-30T072000Z-to-2026-12-30T075000Z
D=/karo/.git/karo-ttt-pages

js() { jq -nc '$ARGS.positional[0]' --args -- "$1"; }
bash_call() { # bash_call <command>
  OUT=$(printf '{"session_id":"t","cwd":"/tmp","tool_name":"Bash","tool_input":{"command":%s}}' "$(js "$1")" | "$HOOK" pretool 2>&1); RC=$?
}
file_call() { # file_call <path>
  OUT=$(printf '{"session_id":"t","cwd":"/tmp","tool_name":"Read","tool_input":{"file_path":%s}}' "$(js "$1")" | "$HOOK" pretool 2>&1); RC=$?
}
check() { if [ "$2" = "$3" ]; then printf 'ok    %s (rc=%s)\n' "$1" "$3"; PASS=$((PASS+1));
          else printf 'FAIL  %s (expected rc=%s, got rc=%s)\n      out: %s\n' "$1" "$2" "$3" "$OUT"; FAIL=$((FAIL+1)); fi; }
says() { case "$OUT" in *"$2"*) printf 'ok    %s\n' "$1"; PASS=$((PASS+1));; *) printf 'FAIL  %s - text lacks: %s\n      out: %s\n' "$1" "$2" "$OUT"; FAIL=$((FAIL+1));; esac; }

# --- A page's text on its way to a model.
# Asserts REPORT_TO_GM_READS_ALONE.text_form_for_models.
bash_call "cat $D/$N.html";                           check "a cat of a page is refused" 2 "$RC"
says "the refusal names the text of that very page" "make ttt TEXT=$N"
guard_named  # the cases above started the launcher; those below ask the guard alone (535 T24)
file_call "$D/$N.html";                               check "a Read of a page is refused" 2 "$RC"
says "the Read's refusal names it too" "make ttt TEXT=$N"
# --- What shows none of it.
# Asserts REPORT_TO_GM_READS_ALONE.text_form_for_models.
bash_call "ls -la $D";                                check "a listing of the folder passes" 0 "$RC"
bash_call "cat $D/$N.txt";                            check "the text form passes" 0 "$RC"
file_call "$D/$N.txt";                                check "a Read of the text form passes" 0 "$RC"
# --- The escape.
# Asserts REPORT_TO_GM_READS_ALONE.text_form_for_models.
bash_call "TTT_PAGE_OK=\"checking the colors of the page\" cat $D/$N.html"
check "TTT_PAGE_OK with a reason passes" 0 "$RC"
[ -n "$(ls "$GUARD_LOG_DIR" 2>/dev/null)" ] && { echo "ok    firings are recorded"; PASS=$((PASS+1)); } || { echo "FAIL  no guard-log entry"; FAIL=$((FAIL+1)); }

printf '\n%d passed, %d failed\n' "$PASS" "$FAIL"
[ "$FAIL" -eq 0 ]
