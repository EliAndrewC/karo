#!/bin/bash
# the child a main session would start, as the lane starts a builder: its own --settings, none on the window
timeout 80 claude -p --model 'opus[1m]' --effort low --strict-mcp-config --disable-slash-commands --settings '{"claudeMdExcludes":["/karo/CLAUDE.md"]}' --debug-file /tmp/standalone-s3238-child-$1.log "Reply with: ok" </dev/null
