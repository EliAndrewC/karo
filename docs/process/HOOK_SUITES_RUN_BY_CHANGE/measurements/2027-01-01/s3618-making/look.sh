# The three figures of S3618's look: a making over a copy beside what the rates say, whether the sums still run, and the suite lines that name `repo`.
# A making and a copy are timed in turn in each round, so the load and the processor's speed, which move both, leave the first figure alone.
set -u; R=$(git rev-parse --show-toplevel); H="$R/tests/hooks"; T=$(mktemp -d); cd "$T" || exit 1
export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@t GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@t TIMEFORMAT='%U %S'
rate() { awk -F'\t' -v n="$1" '$1 == n { print $2 }' "$H/expected-rates.tsv"; }
repo() { git init -q "$1"; for i in $(seq 20); do echo "$i" > "$1/f$i"; done; git -C "$1" add .; git -C "$1" commit -qm x; }
making() { for j in $(seq 10); do repo "m$k.$j"; done; }
copy() { for j in $(seq 20); do cp -r s "c$k.$j"; done; }
repo s
for k in $(seq 9); do
  echo "$({ time making > /dev/null 2>&1; } 2>&1) $({ time copy > /dev/null 2>&1; } 2>&1)"
done | awk '{ print (($1 + $2) / 10) / (($3 + $4) / 20) }' | sort -n \
  | awk -v r="$(rate repo)" -v c="$(rate copy)" '{ a[NR] = $1 } END { printf "a making is %.2f copies, by the rates %.2f: read over rated %.2f\n", a[5], r / c, a[5] / (r / c) }'
"$H/expected-suites.sh" sums > /dev/null; echo "sums ended $?"
echo "lines that name repo $(grep -v '^#' "$H/expected-suites.tsv" | grep -cE '(^|[^a-z])repo [0-9]')"
cd /; /usr/bin/rm -rf "$T"
