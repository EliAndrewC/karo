#!/bin/bash
# has a model write the next summary from the real one, by the compact instructions in the given file
cat > /tmp/standalone-s3396-t/prompt-$1.txt <<P
You are the summarizer of a long coding conversation. The whole conversation so far is one earlier summary, below, and nothing has happened since. Write the summary that replaces it, with Claude Code's usual sections: 1. Primary Request and Intent, 2. Key Technical Concepts, 3. Files and Code Sections, 4. Errors and fixes, 5. Problem Solving, 6. All user messages, 7. Pending Tasks, 8. Current Work, 9. Optional Next Step. Follow these additional instructions of the project. Use no tool; reply with the summary alone.

$(sed -n '/^# Compact/,$p' "$2")

=== THE EARLIER SUMMARY ===
$(cat /tmp/standalone-s3396-t/summary.md)
P
cd /tmp/standalone-s3396-t; timeout 170 claude -p --model 'opus[1m]' --effort medium --strict-mcp-config --disable-slash-commands --tools "" < prompt-$1.txt > sum-$1.md; wc -c sum-$1.md
