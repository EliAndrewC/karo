# One joined fix pass by hand, as the fixer runs it, in a build folder kept between passes; V=-v has cargo say why it builds each crate, NAME="--cfg=karo_fix_1" gives the pass a name of its own.
# words: <name> <gate or guard> <pass words...>
T=/ext/builds/scratch/534-t27-tree
export CARGO_TARGET_DIR=/ext/builds/scratch/534-t27-target
held="${NAME:-} -A clippy::cmp_owned -A clippy::double_comparisons -A clippy::double_ended_iterator_last -A clippy::filter_map_bool_then -A clippy::let_and_return -A clippy::must_use_candidate -A clippy::wildcard_imports -A unused_imports"
of() { for c in $(grep "^rust/$1" /ext/builds/scratch/534-t25-run/changed.txt); do printf -- '-p %s ' "$(sed -n 's/^name = "\(.*\)"/\1/p' "$T/$c/Cargo.toml" | head -1)"; done; }
n=$1 k=$2; shift 2
(cd $T && cargo clippy "$@" ${V:-} --fix --allow-dirty --allow-staged $(of $k) --manifest-path $T/rust/$k/Cargo.toml -- $held) > /tmp/534-t27-again-$n.txt 2>&1
rc=$?; echo "$n exit $rc" >> /tmp/534-t27-again.txt; ls -la --time-style=full-iso $CARGO_TARGET_DIR/debug/deps/libkaro_{lane_facts,hooks,base,event_log}-* > /tmp/534-t27-again-$n.ls
