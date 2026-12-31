# reads each message named by index with a prompt, and prints the questions it lists with no reason
# MESSAGES=<file> bash trial.sh <prompt file> <a name for the run> x "<indices, one a line>"; the file: grep end_turn of the transcript, jq {t, m}
one(){ m=$(sed -n "$(($2+1))p" ${MESSAGES:?the final messages, one JSON a line} | jq -r .m | command grep -vE '^[^A-Za-z0-9]*[A-Z_]+_OK'); cd /tmp
r=$(claude -p "THE MESSAGE:
$m" --model sonnet --effort low --tools "" --setting-sources "" --settings '{"disableAllHooks":true}' --no-session-persistence --strict-mcp-config --output-format json --system-prompt "$(cat $1)" </dev/null 2>/dev/null | jq -r '.result')
q=$(echo "$r" | tr -d '\n' | command grep -o '{.*}' | jq -c '[.questions[]?|select((.why|ascii_downcase|rtrimstr("."))=="none" or .why=="")|.sentence]' 2>/dev/null)
echo "$3	$2	${q:-FAILED}"; }
export -f one
printf '%s\n' $4 | xargs -P 10 -I{} bash -c "one $1 {} $2"
