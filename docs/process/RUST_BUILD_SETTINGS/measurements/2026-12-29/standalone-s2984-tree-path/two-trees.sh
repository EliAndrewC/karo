#!/bin/sh
# Two trees of one text, one compiler cache of their own: is what the first compiled served to the second?
# usage: two-trees.sh <tree> <scratch directory> [<ref>]   the tree's files as they stand, or a ref's
set -eu
tree=$1 out=$2 ref=${3:-}
cache=$(ls "$HOME"/.cache/karo-sccache/*/sccache | tail -1)
export SCCACHE_DIR="$out/cache" SCCACHE_SERVER_UDS="$out/socket" SCCACHE_CLIENT_SIDE=1 SCCACHE_ALLOW_INCREMENTAL=cache
export SCCACHE_BASEDIRS_VERBATIM_ENV_DEPS=CARGO_MANIFEST_DIR,CARGO_MANIFEST_PATH,OUT_DIR
rm -rf "$out"; mkdir -p "$out"
for t in one two; do
  mkdir -p "$out/$t"
  if [ -n "$ref" ]; then git -C "$tree" archive "$ref" rust .cargo scripts .settings | tar x -C "$out/$t"
  else git -C "$tree" ls-files -co --exclude-standard rust .cargo scripts .settings | (cd "$tree" && tar c -T -) | tar x -C "$out/$t"; fi
  sed -e "s#/karo/.worktrees/b4#$out/$t#g; s#$HOME/.cache/l7r-cargo-target/b4#$out/$t/target#g" "$HOME/.cache/l7r-cargo-target/b4/one-path.sh" > "$out/$t.sh"
  # the plain compiler: the mark of what was served is the checks' own
  sed -i '/^  made=/,/^  fi$/d' "$out/$t.sh"; chmod +x "$out/$t.sh"
  export SCCACHE_BASEDIRS="$out/$t:$out/$t/target"
  "$cache" --start-server >/dev/null 2>&1
  (cd "$out/$t" && KARO_COMPILE_CACHE=$cache RUSTC_WRAPPER="$out/$t.sh" CARGO_TARGET_DIR="$out/$t/target" \
    cargo build -q --offline -j4 --manifest-path rust/Cargo.toml -p karo_project -p karo_records)
  echo "$t: $("$cache" --show-stats --stats-format json | node -e 'const s=JSON.parse(require("fs").readFileSync(0)).stats;console.log("served",s.cache_hits.counts.Rust||0,"compiled",s.cache_misses.counts.Rust||0)')"
  "$cache" --stop-server >/dev/null 2>&1
  (cd "$out/$t/target/debug/deps" && md5sum libkaro_project-*.rmeta libkaro_records-*.rmeta)
done
