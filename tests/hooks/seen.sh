# seen.sh - sourced by the guard suites (451 T253): `seen VAR <grep args>` greps the text of the variable named VAR from a here-string.
# GUARD_EDIT_OK: feature 451 T253 - the one definition of the suites' text grep.
#
# NEVER A PIPE (451 T252, T253): under pipefail, `printf '%s' "$OUT" | grep -q X` failed when grep matched early and exited while the
# writer still had text to write - the writer died of SIGPIPE, the pipeline returned 141, a line the printed output showed was reported
# absent, and a negated check passed on a line that is there (1 in 3,000 at real size pinned to one CPU; 50 of 50 on a line followed by
# 1.3 MB, measured 2026-11-25). A here-string has no writer process to kill. A command's text is captured first: `o=$(cmd) && seen o -q X`
# keeps what pipefail asked of the writer, its success. `karo-gate check pipe-race`, run by every `make hooks-test`, refuses the pipe form.
seen() { local __seen_var=$1; shift; grep "$@" <<< "${!__seen_var}"; }

# PROCESS: HOOK_SUITES_RUN_BY_CHANGE.long_suite_split
# guard_named: from here on the suite's guard is asked as the program the launcher would run, the launcher asked for its name once (535 T10;
# `start` in guard-shim.sh). A suite calls it after its first cases, which so stay real starts of the launcher, and show the guard is wired in.
# Where the launcher names none, every call goes on through it.
# Every suite that drives a guard through its link calls it (535 T24), but for those of guard-cases.sh, which start the launcher once or never, and
# test-scratch-sweep-hooks.sh, which tries the launcher itself.
guard_named() {
  KARO_SHIM_PROGRAM=$(KARO_GUARD_PRINT_FRESH=1 "$HOOK" PreToolUse 2>/dev/null </dev/null)
  if [ -x "$KARO_SHIM_PROGRAM" ]; then export KARO_SHIM_PROGRAM; else unset KARO_SHIM_PROGRAM; fi
}
