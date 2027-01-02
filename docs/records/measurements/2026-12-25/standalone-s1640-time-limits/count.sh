# The stops each limit's own words tell of, one a tool call, from the transcripts Claude Code keeps (standalone S1640): bash count.sh <out dir>
# words.txt picks the lines, count.jq reads them as tool results; the same words quoted from a source file or a report are counted too,
# so a figure in results.md is read by hand from what this prints.
here=$(cd "${BASH_SOURCE[0]%/*}" && pwd); out=${1:?out dir}; mkdir -p "$out"
export here out
find ~/.claude/projects -name '*.jsonl' -mtime -30 -print0 | LC_ALL=C xargs -0 -P 8 -n 200 sh -c \
  'grep -haE -f "$here/words.txt" -- "$@" | jq -Rrf "$here/count.jq" > "$out/$$.tsv"' _
cat "$out"/*.tsv | sort -u -t"$(printf '\t')" -k2,3 | cut -f3 | sort | uniq -c | sort -rn
