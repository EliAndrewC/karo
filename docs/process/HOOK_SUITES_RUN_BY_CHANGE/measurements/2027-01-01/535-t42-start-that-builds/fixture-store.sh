# lists the processes of one karo-gate.13 start that builds and stores: store.sh <tree> <folder>, and writes <folder>/go that makes one such start
ROOT=$1 TMP=$2; rm -rf "$TMP"; mkdir -p "$TMP"; export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@t GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@t
for v in $(compgen -e | grep -E '^KARO_|^CARGO_|^RUST|^MAKE|^MFLAGS$'); do unset "$v"; done
sed -n '/^cd "\$TMP"/,/^run() /p' "$ROOT/tests/hooks/test-karo-gate.13.sh" > "$TMP/part"; . "$TMP/part"
{ export -p | grep KARO_; echo "export CALLS=$CALLS"; echo "echo \$RANDOM\$\$ > $A/rust/gate/src/main.rs; KARO_GATE_TARGET=$TMP/t-a exec $A/scripts/gates/karo-gate.sh x"; } > "$TMP/go"
bash "$TMP/go"; bash "$TMP/go"
