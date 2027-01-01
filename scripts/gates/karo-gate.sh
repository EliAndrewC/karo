#!/usr/bin/env bash
if [ "$1" = layout ]; then
  rc=$(cat "/rc" 2>/dev/null || echo 0); [ "$rc" = 0 ] || exit "$rc"
  case $2 in main-checkout) echo "/karo" ;; switch-home | coordinator) echo "/karo/.worktrees/coordinator" ;; *) exit 2 ;; esac
  exit 0
fi
[ "$1 ${2:-}" = "measure gatecost" ] || case $1 in log | measure) exit 0 ;; esac
echo "$0${KARO_GATE_TOOLS:+ TOOLS=$KARO_GATE_TOOLS} STALE_OK=${KARO_GATE_STALE_OK:-}${KARO_GATE_OWN_BUILD:+ OWN=$KARO_GATE_OWN_BUILD} $*" >> "/calls"
