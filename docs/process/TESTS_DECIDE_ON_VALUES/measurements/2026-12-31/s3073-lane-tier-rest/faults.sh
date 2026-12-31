# faults.sh: puts one fault at a time into the code under the rewritten tests and prints which tests go red, each fault taken out again.
f(){ n=$1 crate=$2 file=$3 a=$4 b=$5; cp "$file" /tmp/kept; A="$a" B="$b" python3 -c 'import os,sys; p=sys.argv[1]; s=open(p).read(); a=os.environ["A"]; assert a in s,a; open(p,"w").write(s.replace(a,os.environ["B"],1))' "$file"
 timeout 170 make rust-test CRATE=$crate > /tmp/f.log 2>&1; echo "== $n: $(grep -E '^answer: test (failed|passed|broke)' /tmp/f.log | tr '\t' ' ')"; grep -E '^error' -m1 /tmp/f.log; cp /tmp/kept "$file"; }
L=rust/gate/crates/lane_tier H=rust/guard/shared/held_git
f "the lines of a merge mixed" $H $H/src/walk.rs 'while let Some(c) = next.pop() {' 'while let Some(c) = (!next.is_empty()).then(|| next.remove(0)) {'
f "the tips turned about" $H $H/src/walk.rs '    next.reverse();
' ''
f "a change built on a refused one not named" $L $L/src/snapshot/direct.rs 'Err("built on a refused change".to_owned())' 'Ok(())'
f "a test the package lacks taken for passed" $L $L/src/snapshot/listed.rs '!lacked(name)' '(lacked(name) || true)'
f "coverage off read as on" $L scripts/make/builder-checks.mk 'for step in $(if $(filter 1,$(BUILDER_COVER)),"test --cover-next"' 'for step in $(if $(BUILDER_COVER),"test --cover-next"'
f "the whole run left by default" $L scripts/make/builder-checks.mk '"test --cover-next","test --reaching")' '"test --cover-next","test --cover-next")'
f "a prefix lacking the mend run" $L $L/src/snapshot/first.rs 'if promotable(tree, end, d)? {' 'if promotable(tree, end, d)? || true {'
