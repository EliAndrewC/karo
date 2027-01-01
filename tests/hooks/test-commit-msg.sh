#!/usr/bin/env bash
# Tests for scripts/git-hooks/commit-msg (S3446): a README in a session's commit is refused, in a scratch repository that runs the hook
# through `core.hooksPath` as the real common config does.
# Run: tests/hooks/test-commit-msg.sh   (exit 0 = all green)
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
HOOK="$HERE/../../scripts/git-hooks/commit-msg"
PASS=0; FAIL=0
. "$(dirname "${BASH_SOURCE[0]}")/scratch.sh"  # its folders, and the repository read-only to it (S3724)
scratch T; trap 'rm -rf "$T"' EXIT
unset GIT_DIR GIT_WORK_TREE GIT_INDEX_FILE
export GIT_CONFIG_NOSYSTEM=1 GIT_CONFIG_GLOBAL=/dev/null CLAUDECODE=1

ok() { if eval "$2"; then echo "  ok      $1"; PASS=$((PASS+1)); else echo "  FAIL    $1"; echo "          err: $(cat "$T/err" 2>/dev/null)"; FAIL=$((FAIL+1)); fi; }
g() { git -C "$R" -c user.name=T -c user.email=t@example.invalid "$@"; }
# a repository with the hook, a README of the GM's in docs/ and a page beside it
setup() {
  R=$T/r; rm -rf "$R"
  git -c init.defaultBranch=main init -q "$R"
  mkdir -p "$R/scripts/git-hooks" "$R/docs"
  cp "$HOOK" "$R/scripts/git-hooks/commit-msg"
  echo "the GM's" > "$R/docs/README.md"; echo a > "$R/docs/a.md"
  g add -A && g commit -q --no-verify -m base
  g config core.hooksPath scripts/git-hooks
}
commit() { g add -A; g commit -q -m "$1" 2>"$T/err"; RC=$?; }

echo "case 1: a README added, changed, renamed away or removed is refused, whatever its case or ending"
# Asserts README_WRITTEN_BY_GM.readme_refused.
# Would catch: a commit that brings a README to the project, or takes the GM's from it, let through.
while IFS='|' read -r what do; do
  setup; (cd "$R" && eval "$do"); commit one
  ok "$what: refused" '[ "$RC" != 0 ] && grep -qi "^  .*readme" "$T/err"'
done <<'C'
added|echo x > README.md
added in a folder, lower case|mkdir n; echo x > "n/readme.rst"
added with no ending|echo x > docs/README
changed|echo x >> docs/README.md
renamed away|mv docs/README.md docs/b.md
removed|rm docs/README.md
C
ok "the refusal names where the words go" 'grep -q "CLAUDE.md" "$T/err" && grep -q "README_OK: <his words>" "$T/err"'
setup; for i in 1 2 3 4 5 6 7; do mkdir "$R/d$i"; echo x > "$R/d$i/README.md"; done; commit many
ok "a long list is cut, and counted" 'grep -q "changes 7:" "$T/err" && grep -q "and 2 more" "$T/err"'

echo "case 2: the GM's words in the message let it through, and a bare token does not"
# Asserts README_WRITTEN_BY_GM.gm_delegated_escape.
setup; echo x > "$R/README.md"
commit $'one\n\nREADME_OK:'; ok "no reason: refused" '[ "$RC" != 0 ]'
commit $'one\n\nREADME_OK: yes'; ok "one word: refused" '[ "$RC" != 0 ]'
commit 'one, README_OK: named in the subject only'; ok "no line of its own: refused" '[ "$RC" != 0 ]'
commit $'one\n\nREADME_OK: "update the link table" (the GM)'; ok "his words: committed" '[ "$RC" = 0 ]'

echo "case 3: what is no README, and no session's commit, passes with nothing said"
# Asserts README_WRITTEN_BY_GM.readme_refused.
setup; mkdir "$R/README_WRITTEN"; echo x > "$R/README_WRITTEN/a.md"; echo x > "$R/readme-hooks.sh"; echo x > "$R/README.md.txt"; commit one
ok "names that only hold the word" '[ "$RC" = 0 ] && [ ! -s "$T/err" ]'
setup; echo x > "$R/README.md"; g add -A
env -u CLAUDECODE git -C "$R" -c user.name=T -c user.email=t@example.invalid commit -q -m gm 2>"$T/err"; RC=$?
ok "the GM's own commit" '[ "$RC" = 0 ] && [ ! -s "$T/err" ]'

echo "case 4: a merge passes the README the merged branch brings, and refuses one written in the merge"
# Asserts README_WRITTEN_BY_GM.readme_refused.
branched() {
  setup; g checkout -q -b side; echo "the GM's new" > "$R/docs/README.md"; echo b > "$R/docs/a.md"; g add -A; g commit -q --no-verify -m side
  g checkout -q main; echo "$1" > "$R/docs/$2"; g add -A; g commit -q --no-verify -m own
}
branched x c.md; g merge -q --no-edit side 2>"$T/err"; RC=$?
ok "a clean merge" '[ "$RC" = 0 ] && [ "$(cat "$R/docs/README.md")" = "the GM'"'"'s new" ]'
branched x a.md; g merge -q side >/dev/null 2>&1; echo ab > "$R/docs/a.md"; commit merged
ok "a conflict resolved elsewhere" '[ "$RC" = 0 ]'
branched x a.md; g merge -q side >/dev/null 2>&1; echo ab > "$R/docs/a.md"; echo mine > "$R/docs/README.md"; commit merged
ok "a README written over in the merge: refused" '[ "$RC" != 0 ] && grep -q "docs/README.md" "$T/err"'

echo; echo "$PASS passed, $FAIL failed"
[ "$FAIL" = 0 ]
