BLOCKED

**Figure.** Guards that had run with no `hook:` row: the record 28 of 48, made again 28 of 48, by a parse of every record of `~/.claude/guard-log/guard-times/` (55 files, 2027-01-01 02:40 to 09:20 UTC) joined with the `hook:` steps of `step-times.jsonl`, readme-hooks left out. One of the 28, pair-hooks, is no guard of this repository any more, so 27 of 47 that still run.
The standing figure, `GUARDS WITHOUT`: the record 25, and `count.py` prints 25, but it is the wrong 25. It has readme-hooks in it, and it misses agent-stall-hooks, scratch-sweep-hooks and stall-watchdog-hooks. Counted rightly it is 27.

**Cases.** The record prints no list; these are the first, a middle one and the last of the 28 by name. Each is in the guards' list of `rust/guard/src/lib.rs`, ran in the period and has no row in `.settings/step-estimates.json`.
- agent-model-hooks: `rust/guard/session/src/guards/agent_model_hooks.rs`, 110 runs. What it is called.
- house-style-hooks: `rust/guard/shared/hooks/src/guards/house_style_hooks.rs`, 9,888 runs. What it is called.
- ttt-page-hooks: `rust/guard/tree_rules/src/guards/ttt_page_hooks.rs`, 9,918 runs. What it is called.

**Conclusion.** That most guards have no expected time follows. What is said of `count.py` does not:
1. "3 fewer than the 28, which take in the step rows" is not the cause. The step rows add one guard without a row, pair-hooks. The other three run on `UserPromptSubmit` and stand in `guard-times/` itself; the script's pattern reads only `PreToolUse`, `PostToolUse` and `SessionStart`. So 28 - 3 - pair-hooks + readme-hooks = 25. Right would be: read `UserPromptSubmit` too, and say this. Answer 3 of S3550 ("a read of the step rows (3 more)") has the same mistake.
2. The record leaves readme-hooks out of the 48, and the script does not. Its files are kept 15 days, so it stays in the count to about 2027-01-16 with nothing to be done about it. Right would be to leave it out in the script.
3. The look of `ident.json` rests on this figure ("at most 3"). The three prompt guards could go without an estimate for good and it would say that all is well, which is the very thing S3550 is about. With both mended, `before` is 27 in `ident.json` and in answer 4.

Notes, which do not block:
- pair-hooks left for the map project's own program (532 T77) and last ran here on 2026-12-29. Calling it live, in the task and in `history.md`, is wrong by one.
- The task's 33 is made again from `stop-timing.tsv`: 35 names with no row, less `(all)` and readme-hooks. Eight of them are no longer in this repository's guards, and builder-brief-hooks and set-down-hooks have no slow row there: 33 - 8 + 2 = 27, and pair-hooks makes 28. The record gives both figures and not why they differ.
- workflow-hooks is in the guards' list with no row, and had not run in the period. Neither figure can show it.
- The task asked for the estimates. None is written, which the task file says and the record does not; "28 mended" in answer 3 means asked for, not estimated.

**Mended.** `count.py` reads `UserPromptSubmit` and leaves `readme-hooks` out (27); `results.md`, answers 3 and 4, `ident.json` and `history.md` say so.
