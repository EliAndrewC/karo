# adds up the tokens of each agent of the daily review's first run, by kind, one count a message
for s in "$@"; do f=~/.claude/projects/-karo--worktrees-coordinator/$s*.jsonl
jq -s -r --arg s $s '[.[]|select(.type=="assistant")|{id:.message.id,m:.message.model,u:.message.usage}]|group_by(.id)|map(.[-1])|[$s,(.[0].m//"-"),length,(map(.u.input_tokens)|add),(map(.u.cache_creation_input_tokens)|add),(map(.u.cache_read_input_tokens)|add),(map(.u.output_tokens)|add)]|@tsv' $f; done
