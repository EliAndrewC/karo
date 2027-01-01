# makes the karo-gate.8 fixture from tree $1 in folder $2 and writes the commands that start it with and without a build
ROOT=$1 TMP=$2; rm -rf "$TMP"; mkdir -p "$TMP"; sed -n '/^C="\$TMP\/tree"/,/^chmod +x "\$TMP\/cargo"/p' "$ROOT/tests/hooks/test-karo-gate.8.sh" > "$TMP/part"
export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@t GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@t
. "$TMP/part"
cat > "$TMP/env" <<X
unset \${!KARO_@}; export CALLS=$TMP/calls LISTED=$C KARO_GATE_TARGET=$TMP/target KARO_GATE_CARGO=$TMP/cargo
X
printf '. %s/env; exec %s/scripts/gates/karo-gate.sh x\n' $TMP $C > "$TMP/none"
printf '. %s/env; echo b >> %s/rust/gate/src/main.rs; exec %s/scripts/gates/karo-gate.sh x\n' $TMP $C $C > "$TMP/builds"
bash "$TMP/none"
