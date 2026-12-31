BLOCKED
**Figure.** Share of the step time with an estimate: the record 93.2 in 100 of 1,732 hours, made again 93.2 of 1,732 hours over 1,266 steps, by `/tmp/own.py`, a count of my own over the event logs, `stop-timing*.tsv` and `lane.jsonl`.
Also made again: the six sizes' counts, 147 steps at three times their size (48 of them `test:`), 12 of 13 and 2 of 41, and 192 the same and 20 the next of 212 (from the raw replies in `/tmp/537-t03-again/f-out` and `g-out`).
The tool builds came to 1,894 of 2,023 with at most one crate's file changed, against 1,885 of 2,014: no difference that matters.

**Cases.** The first, seventh and last of the 13 past cases in `past_cases.py`, opened under `specs/closed/standalone-tasks/`:
- S166, `make:builder-done`, 62 s: is what it is called; the title gives a median of 62 s.
- S2366, `builder-checks:reach-pick`, 9.9 s: the step is right, the seconds are not the title's. The title gives 3.1 processor seconds at the median and 8.6 in one task; 9.9 is the top of a range by the clock in the body.
  S1790 is alike: 4.9 in the script, 4.2 in the title. Both are caught at the title's figure too, so 12 of 13 stands.
- S3109, `make:task-time`, 17 s: is what it is called; the title blames 5 of the 17 s on a double reading.

**Conclusion.** One does not follow, in "Is it steady?": "Those 20 have sums close to an end."
- The two replies do not bear it out. In 8 of the 20, one of the two sums lies more than twice away from the end between the sizes: `builder-checks:reach-pick` (0.7-1 s, then 0.1), `hook:clone-sync-hooks` (0.15, then 0.02),
  `make:format` (0.1-0.2, then about 1), `rust-test:test` (0.17, then 1), `hooks-test:run` (4, then 12), `make:lane` (0.04, then 0.12), `make:quick` and `quick:quick` (0.7-1, then 0.3). There the estimator pictured another amount of work.
- It matters to the flags. Setting the medians of `steps.tsv` beside three times each size, 7 of the 20 change sides with the asking that was kept: `builder-checks:reach-pick`, `builder-done:keep:release`, `hook:clone-sync-hooks`,
  `lint-fix:lint-fix`, `process-looks:run` and `queue:run` are over the line only by the last asking, `promotion:rust-changed` only by the one before.
- Right would be: 12 of the 20 have sums near an end, 8 do not; name the 7 under "Read before setting times beside them", so that F537.T05 does not take such a flag for a finding without reading the step; and save the replies of the asking before,
  which stand only in `/tmp`, so that 192 of 212 can be made again.

The rest follows. Notes, none of which blocks:
- "The median of a `hook:` step is that of slow calls" is too wide. `Stop`, `SubagentStop` and `UserPromptSubmit` leave a row for the whole at every call, and guards of the two stops at every stop (`timing.rs`, `WHOLE` and `STOPS`); `hook:UserPromptSubmit` has 11,121 of 11,739 rows under 1 s. `.settings/step-times.json` already has this right.
- A `make:` time is that of the whole Bash call, with whatever else it ran. Over calls that name one target alone, no `make:` step changes sides of the line.
- `make:lint-fix` has a median of 600.3 s over 33 runs, which looks like a cut-off at 600 s and not a time it took.
- "Six steps unclear over all askings": the replies still in `/tmp` name eight.
- The past cases are one a step, which the record does not say: the same search also finds S2298, S2391, S2672 and S2895, on steps already in the list.

**Mended.** `results.md` now says that 12 of the 20 sums lie near an end and 8 do not, names the seven steps under "Read before setting times beside them", and points to the replies of the asking before, saved in `estimate-replies-before/`. S1790's seconds are its title's, 4.2, and the 9.9 s stand under S2374, whose title gives them. The notes on hooks, `make:` times, `make:lint-fix`, the eight unclear steps and one case a step are taken in.
