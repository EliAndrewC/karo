# Times the making of a scratch repository of 20 files (S3618), in processor seconds: the least and the middle of 7 rounds of 10, with the load.
set -u; T=$(mktemp -d); cd "$T" || exit 1
export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@t GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@t TIMEFORMAT='%U %S'
repo() { git init -q "$1"; for i in $(seq 20); do echo "$i" > "$1/f$i"; done; git -C "$1" add .; git -C "$1" commit -qm x; }
making() { local n=m$RANDOM$RANDOM; mkdir "$n"; for i in $(seq 10); do repo "$n/$i"; done; }
echo "$(date -u +%FT%TZ) load $(cut -d' ' -f1-3 /proc/loadavg) on $(nproc) cores"
for k in 1 2 3 4 5 6 7; do { time making > /dev/null 2>&1; } 2>&1 | awk '{ printf "%.4f\n", ($1 + $2) / 10 }'; done | sort -n | awk '{ a[NR] = $1 } END { printf "making\tleast %s\tmiddle %s\n", a[1], a[4] }'
echo "load $(cut -d' ' -f1-3 /proc/loadavg)"; /usr/bin/rm -rf "$T"
