# Builds the plan and rustc crates' tests at one commit in each variant's own target directory, marking the move in each log.
S=/ext/builds/scratch/standalone-s3776-t
git -C $S/repo checkout -q $1 || exit 1
for v in $2; do echo "== $1" >> $S/log$v
RUSTC_WRAPPER=$S/w$v make -s scratch-build DIR=$S/repo/rust TARGET=$S/target$v CARGO="test --no-run -p karo_gate_plan -p karo_gate_rustc" > $S/out$v-$1 2>&1; echo "$v $?"; tail -2 $S/out$v-$1; done
