#!/usr/bin/env bash
# Counts the reports' pages made since a time that have no text form for models beside them, and the page templates that have none.
# Usage: both-forms.sh <ISO UTC>, in a tree of the repository.
set -euo pipefail
since="$1"
common="$(git rev-parse --path-format=absolute --git-common-dir)"
root="$(git rev-parse --show-toplevel)"
none=0 named=0
while IFS= read -r page; do
  # before S3231 the text form stood in a file of its own ending
  if [ ! -s "${page%.html}-source.txt" ] && [ ! -s "${page%.html}.txt" ]; then none=$((none + 1)); echo "no text form: $page"; fi
  # a page's name opens with its make, up to the first dot
  case "$(basename "$page" .html)" in *.*) named=$((named + 1)) ;; esac
done < <(find "$common/karo-ttt-pages" -name '*.html' -newermt "$since")
while IFS= read -r template; do
  [ -s "${template%.html.jinja}.txt.jinja" ] || { none=$((none + 1)); echo "no text form: $template"; }
done < <(find "$root/.settings" -name '*.html.jinja')
echo "with no text form: $none"
echo "pages named for their make: $named"
