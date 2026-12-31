#!/usr/bin/env bash
# Counts, in the file every bash of this container reads as it starts, whether a caller's own makefile is kept (534 T07). It writes nothing.
file=${BASH_ENV:-/etc/sandbox-persistent.sh}
asked() { BASH_ENV="$file" bash -c 'printf %s "${MAKEFILES:-}"'; }
[ "$(MAKEFILES=/own.mk asked)" = /own.mk ] && replaced=0 || replaced=1
case "$(unset MAKEFILES; asked)" in */scripts/gates/any-tree.mk) unnamed=0 ;; *) unnamed=1 ;; esac
echo "REPLACED $replaced"
echo "UNNAMED $unnamed"
echo "LINES $(grep -cF 'export MAKEFILES="${MAKEFILES:-' "$file")"
