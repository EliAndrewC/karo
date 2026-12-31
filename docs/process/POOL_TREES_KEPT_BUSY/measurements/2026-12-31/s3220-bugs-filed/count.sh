#!/bin/bash
# The bugs filed and finished on staging in each of the three 24-hour spans before END (UTC), by severity word.
set -eu
END=${1:-$(date -u +%Y-%m-%dT%H:%M:%SZ)}
REF=${2:-staging}
end=$(date -ud "$END" +%s)
t=$(mktemp -d /tmp/standalone-s3220-XXXX)
since=$(date -ud "@$((end - 5 * 86400))" +%Y-%m-%dT%H:%M:%SZ)
git grep -E '^severity: ' "$REF" -- specs | awk -F: '{split($4,w," "); n=split($2,p,"/"); k=p[n]; if (k !~ /^F/) {for(i=1;i<=n;i++) if (p[i]=="features") k=p[i+1] "/" p[n]}; print k, w[1]}' > "$t/sev"
dates() { git log "$REF" --reverse --since="$since" --diff-filter=A --no-renames --format='C %ct' --name-only -- specs | awk -v want="$1" '/^C /{at=$2;next} /\.md$/{n=split($0,p,"/"); c=($0 ~ /\/closed\//); if ((want=="closed")!=c) next; print p[n], at}'; }
dates closed > "$t/closed"
git log "$REF" --reverse --since="$since" --diff-filter=A --no-renames --format='C %ct' --name-only -- specs | awk '/^C /{at=$2;next} /\.md$/{n=split($0,p,"/"); if (!(p[n] in s)) {s[p[n]]=1; print p[n], at}}' > "$t/filed"
for what in filed closed; do
  awk -v end="$end" -v what="$what" 'NR==FNR{sub(/.*\//,"",$1); sev[$1]=$2; next} ($1 in sev) && !($1 in s) {s[$1]=1; d=int((end-$2)/86400); if (d>=0 && d<3 && $2<=end) c[d" "sev[$1]]++} END{for(k in c) print what, "days ago", k, c[k]}' "$t/sev" "$t/$what" | sort
  awk -v end="$end" -v what="$what" '($1 ~ /^(S|T|F[0-9]+\.T)[0-9]+[a-z]?\.md$/) && !($1 in s){s[$1]=1; d=int((end-$2)/86400); if ($2<=end&&d<3) c[d]++} END{for(d=0;d<3;d++) print what, "every task, days ago", d, c[d]+0}' "$t/$what"
done
rm -r "$t"
