# scratch.sh - a guard suite's folders, and its hold on the repository. Sourced first by every suite that makes a folder, never run (S3724).
#
# On 2027-01-01 a half-edited suite wrote `local T; T=$(mktemp -d -p "$T")`: `local` unset the T it read, `set -u` ended the substitution, T came out
# empty and the case went on, with `$T/karo` the real /karo. It committed four fixture commits there.
#
#   scratch [-p <folder>] <name>...    each name a new, empty folder, in <folder> or the run's TMPDIR, by its real path. Where one cannot be had the
#                                      case ends there, before it has written anything: the suite, or the subshell that the case runs in
# It sets the caller's own variable, a `local` one too: `local L; scratch L`. `karo-gate check pipe-race` refuses a suite's own `X=$(mktemp -d)`.
scratch() {
  local __at=${TMPDIR:-/tmp} __run __in __dir __name
  __run=$(cd "$__at" && pwd -P) || __run=
  if [ "${1:-}" = -p ]; then __at=${2:-}; shift 2; fi
  # `cd ""` stays where it is in a bash before 5.3, so an empty name is told from a folder first
  __in=; [ -z "$__at" ] || __in=$(cd "$__at" && pwd -P) || __in=
  for __name in "$@"; do
    __dir=
    case $__in/ in /) ;; "${__run:-none}"/*) __dir=$(mktemp -d "$__in/tmp.XXXXXXXXXX") || __dir= ;; esac
    [ -n "$__dir" ] && [ -d "$__dir" ] || { echo "FAIL  scratch: no new folder for $__name in '$__at', under the run's '${__run:-}': the case ends here" >&2; exit 1; }
    printf -v "$__name" %s "$__dir"
  done
}

# A SUITE STARTED BY ITS PATH is started again with the repository read-only to it, as hookrun.sh runs it. A tree that is so already, or is no
# repository, is passed over
__tree="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
if [ -e "$__tree/.git" ] && [ -w "$__tree/.git" ]; then exec "$__tree/tests/hooks/hookrun.sh" --held bash "$0" "$@"; fi
unset __tree
