# bar-titles.sh [<date or time>]: what a look at S3772 counts over every task file filed as a bug, whatever the date - splits of a long file whose title make task-origins does not know, and titles it does know that name no file.
known='1,000-line bar.*(split|past the)|(split|past the).*1,000-line bar|bar of 1,000.*(split|past the)|(split|past the).*bar of 1,000|check file-scale.* red| red.*check file-scale'
titles=$(git grep -lE '^bugfix:' -- 'specs/*.md' | tr '\n' '\0' | xargs -0 awk 'FNR <= 30 && /^title:/ {print FILENAME ": " $0; nextfile}')
unknown=$(grep -E '(1,?000[- ]line|bar of 1,?000)' <<< "$titles" | grep -E '\.(rs|sh|mk|js|pl)|check file-scale' | grep -E 'split|past|[ -]bar' | grep -vE "$known")
nameless=$(grep -E "$known" <<< "$titles" | grep -vE 'title: .*(\.(rs|sh|mk|js|pl)|[0-9]+ files|(two|three|four|five) files)')
[ -z "$unknown$nameless" ] || printf '%s\n' "$unknown" "$nameless" | cut -c1-250
echo "SPLITS NOT KNOWN $(grep -c . <<< "$unknown")"
echo "TITLES KNOWN THAT NAME NO FILE $(grep -c . <<< "$nameless")"
