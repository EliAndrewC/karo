# Times one of each thing that a guard suite's case may need (535 T21), in processor seconds: the least and the middle of 7 rounds, with the load.
# ARGS: the directory of a kept build of the tools, which holds karo-gate and karo-guard. Run from the tree.
set -u; R=$(git rev-parse --show-toplevel); K=${1:?the directory of a kept build}; T=$(mktemp -d); cd "$T" || exit 1
export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@t GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@t TIMEFORMAT='%U %S'
CALL='{"tool_name":"Bash","tool_input":{"command":"ls"}}'
repo() { git init -q "$1"; for i in $(seq 20); do echo "$i" > "$1/f$i"; done; git -C "$1" add .; git -C "$1" commit -qm x; }
repo r; repo s
shell() { for i in $(seq 50); do bash -c :; done; }
jq_() { for i in $(seq 50); do jq -n 1; done; }
read_() { for i in $(seq 25); do git -C r status; git -C r rev-parse HEAD; done; }
commit() { for i in $(seq 12); do echo "$RANDOM$i" > r/f1; git -C r add f1; git -C r commit -qm y; done; }
copy() { local n=c$RANDOM$RANDOM; mkdir "$n"; for i in $(seq 20); do cp -r s "$n/$i"; done; }
guard() { for i in $(seq 20); do "$K/karo-guard" --discard-hooks pretool <<< "$CALL"; done; }
gate() { for i in $(seq 20); do "$K/karo-gate" --help; done; }
by_launcher() { for i in $(seq 5); do "$R/tests/hooks/discard-hooks.sh" pretool <<< "$CALL"; done; }
make_() { for i in $(seq 5); do make -C "$R" -n help; done; }
one() { # name, its calls in a round
  local k; for k in 1 2 3 4 5 6 7; do { time "$1" > /dev/null 2>&1 < /dev/null; } 2>&1 | awk -v n="$2" '{ printf "%.4f\n", ($1 + $2) / n }'; done | sort -n \
    | awk -v n="$1" '{ a[NR] = $1 } END { printf "%s\tleast %s\tmiddle %s\n", n, a[1], a[4] }'
}
echo "$(date -u +%FT%TZ) load $(cut -d' ' -f1-3 /proc/loadavg) on $(nproc) cores"
one shell 50; one jq_ 50; one read_ 50; one commit 24; one copy 20; one guard 20; one gate 20; one by_launcher 5; one make_ 5
echo "load $(cut -d' ' -f1-3 /proc/loadavg)"; /usr/bin/rm -rf "$T"
