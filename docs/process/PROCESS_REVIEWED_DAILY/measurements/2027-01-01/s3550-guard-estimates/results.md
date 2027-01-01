# S3550: the guards with no expected time (2027-01-01)

Counted before the change's landing, from `~/.claude/guard-log/guard-times/`, the step rows of `step-times.jsonl` and `.settings/step-estimates.json`.

- 48 guards had run (readme-hooks left out, which S3446 removed); 28 of them had no `hook:` row. The task, reading `stop-timing.tsv`, said 33.
- `count.py` gives the standing figure again from the tool calls' and prompts' counts: `GUARDS WITHOUT` 27 that day, also `ESTIMATES` and `GUARDS GIVEN` since the day named. The 28th is `pair-hooks`, seen in the step rows alone and no longer a guard of this repository (532 T77), so 27 of 47 that still run.
- The task's 33 read `stop-timing.tsv`, which also names guards that have since left this repository and lacks two with no slow row.
- No estimate is written by S3550: the daily review asks for them.
