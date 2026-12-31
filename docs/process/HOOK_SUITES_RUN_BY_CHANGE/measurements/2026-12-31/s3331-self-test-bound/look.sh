#!/usr/bin/env bash
# Prints the bound of the user-level self-test now, its green times kept, and the runs its bound killed since <start>.
start=${1:?start}; g=$(git rev-parse --path-format=absolute --git-common-dir)
printf 'bound_s %s\n' "$(env -u HOOKS_SUITE_TIMEOUT_S -u HOOKS_SUITE_FLOOR_S bash tests/hooks/hookrun.sh --bound "$g" missing-program-hook)"
printf 'greens %s\n' "$(cat "$g/hooks-test/missing-program-hook.green" 2>/dev/null | wc -l)"
printf 'killed %s\n' "$(find "$g/karo-hooks-failed" -type f -name '*missing-program-hook*' -newermt "$start" -exec grep -l 'timed out after' {} + 2>/dev/null | wc -l)"
