# Times lint of the same N crates one at a time (width 0) and three at once (width 3), interleaved, every pass re-checking.
# usage: bash 534-t21-trial.sh OUTDIR "N:ARM ..."   (ARM is a width: 0 or 3)
set -u
cd /karo/.worktrees/b3
out=$1; mkdir -p "$out"
mapfile -t all < <(ls -d rust/gate/crates/{lane,task,land,rustc,measure,plan,reviews,checks,author,tree,lane_base,lane_batch,lane_watch,lane_runner,land_run,land_base,task_add,task_base,task_brief,task_tree,measure_time,measure_usage,places,arbiter})
for run in $2; do
  n=${run%:*}; w=${run#*:}
  crates=("${all[@]:0:$n}")
  args=(); for c in "${crates[@]}"; do args+=(--crate "$c"); touch "$c"/src/*.rs; done
  load0=$(cut -d' ' -f1 /proc/loadavg); start=$(date +%s.%N)
  log="$out/n$n-w$w-$(date +%H%M%S).log"
  KARO_RUST_FRESH=1 FRESH=1 KARO_LINT_WIDE=$w /usr/bin/time -o "$log.cpu" -f '%U %S' make -s t21-lint-trial CRATE="${crates[*]}" >"$log" 2>&1
  rc=$?
  end=$(date +%s.%N)
  printf '%s\t%s\t%s\t%.1f\t%s\t%s\t%s\t%s\n' "$n" "$w" "$rc" "$(echo "$end - $start" | bc)" "$(tail -1 "$log.cpu")" "$load0" "$(cut -d' ' -f1 /proc/loadavg)" "$(date -u +%FT%TZ)" >>"$out/rows.tsv"
done
