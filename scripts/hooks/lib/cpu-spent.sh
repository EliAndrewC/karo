# sourced: the processor seconds of a shell's step, for the word of its span that `measure event-log phase` reads. No program is started: a span is
# written at each start of a launcher. Any shell may ask, a recipe's too. The seconds are the shell's own and those of each program it has waited for.
# PROCESS: DECISION_REMEASURED_AT_TRIGGER.time_judged_with_load

# cpu_spent [<pid>]: CPU_US, the microseconds that the process <pid>, by default this shell, and its waited children have spent; empty where
# /proc does not say. Its own are told to the nanosecond; its children's in hundredths of a second.
cpu_spent() {
  CPU_AT=/proc/${1:-self}
  CPU_US=
  read -r CPU_LINE < "$CPU_AT/stat" || return 0
  CPU_OWN=
  { read -r CPU_OWN _ < "$CPU_AT/schedstat"; } 2> /dev/null || :
  # the fields after the name, which may hold spaces, in its brackets
  # shellcheck disable=SC2086
  set -- ${CPU_LINE##*) }
  [ $# -ge 15 ] || return 0
  [ -n "$CPU_OWN" ] && CPU_OWN=$((CPU_OWN / 1000)) || CPU_OWN=$(((${12} + ${13}) * 10000))
  CPU_US=$((CPU_OWN + (${14} + ${15}) * 10000))
}

# cpu_said <us>: CPU_SAID, `cpu=<s>` of what this shell has spent past <us>, what `cpu_spent` said at the step's start; empty where that is
cpu_said() {
  CPU_SAID=
  cpu_spent
  [ -n "${1:-}" ] && [ -n "$CPU_US" ] || return 0
  CPU_US=$((CPU_US - $1))
  # the step began in another shell
  [ "$CPU_US" -ge 0 ] || return 0
  # printf -v is no word of a recipe's shell
  CPU_PART=$((CPU_US % 1000000 / 1000 + 1000))
  CPU_SAID=cpu=$((CPU_US / 1000000)).${CPU_PART#1}
}
