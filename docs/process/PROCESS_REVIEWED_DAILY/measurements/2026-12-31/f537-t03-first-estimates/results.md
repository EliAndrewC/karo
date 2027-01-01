# The first estimates, made blind (537 T03, 2026-12-31)

**Decides**: what `.settings/step-estimates.json` holds, which `make step-times` (537 T02) sets the logged times beside.

**Counted**: the seven days to 2026-12-31T20:00Z, from the event logs (`Phase` lines, and each call of a make target), the guards' own rows and the lane's log.
1,266 steps and the tests of 121 crates, 1,732 hours. A command's hours hold those of its steps, and many ran side by side, so this is no time anybody waited.

| | |
|---|---|
| steps estimated | 261, 49 of them a crate's tests |
| share of the step time that they hold | 93.2 in 100 |
| the rest | 4.6 in 100, set beside the standing steps' time, is of 528 steps that no longer stand (most left with the map project on 2026-12-29); the others are small and rare |
| under 0.1 s, some tenths, about 1 s, some seconds, tens of seconds, minutes | 141, 67, 13, 24, 16, 0 |

A step was taken where it is among those that hold 97 in 100 of the standing steps' time, or ran 100 times a day (both GUESSES).

**How blind it was.** `step-estimate` has no tools: asked to list them, it answered NONE, and that it had been told no time, commit or git status. The program that starts it tells it one: how fast it writes itself, which it used for the length of a review. Its prompts are in
`estimate-prompts/`: the checklist, the project's counts, the sentences, in alphabetical order. The only times in them are the ends of the six sizes. The names tell it that these steps were
worth asking about, and no more. One link in each was repointed afterwards, so that it opens from there (S3435). The builder who mended sentences had seen the times; so each mend is in `mends.tsv`, to be read for a hint.

**The sentences.** `step-sentence` wrote 320, all read by hand. Of the 261 used, 14 were mended or written by hand: one it did not know, seven that `prompts.py` sent back for a word on speed
or method, five that the estimator called unclear, and one that was wrong (`figures:suite`). In the sentences on crates' tests, `sentences.py` says that the program was compiled in a step before, the build
being a step of its own; before that the estimator added a build to each.

The plan review refused five more, on a tool's build: written by hand, they said that two or three crates had changed, and the log shows one at most in 1,885 of 2,014 builds. `step-sentence` wrote them again, with that one
crate (`sentence-replies/page-11.md`), and they went from tens of seconds to some seconds.

**Is it steady?** The last two askings had the same words for the 212 steps that are no crate's tests: 192 got the same size, 20 the next one, none further. Of those 20, 12 have sums near an end of a size; for the other 8 the estimator pictured another amount of work
(`builder-checks:reach-pick`: 0.7 to 1 s, then 0.1 s). The answers of the asking before are in `estimate-replies-before/`. The checklist used to
round such a sum up, which gave 245 of 256 the same size but hid more; the plan review refused that. In place of guessing it called eight steps unclear over all askings.

**Read before setting times beside them** (537 T02, T05):

- **Seven steps are above three times their size or not by the asking alone**: `builder-checks:reach-pick`, `builder-done:keep:release`, `hook:clone-sync-hooks`, `lint-fix:lint-fix`, `process-looks:run` and `queue:run` are above it only
  by the asking that was kept, `promotion:rust-changed` only by the one before. A flag on one of them is no finding until somebody has read what the step does.
- A guard leaves a row only in a call that took a second or more, but at `Stop`, `SubagentStop` and `UserPromptSubmit`. So the median of most `hook:` steps is that of slow calls and stands far too high.
- A `make:` time is that of the whole Bash call, with whatever else it ran. The 600 s median of `make:lint-fix` looks like the end of a call's time limit and not a time it took.
- `watchdog:task-add:start` is logged from the start of the watchdog, hours before: 46 of the 1,732 hours are no work.
- `<command>:slot-wait` and `lock-wait` are estimated with the place free. Their whole time is a wait, so they will stand far above.
- `per` is `own work, the wait left out` where a step waits for something to happen (`watchdog:run`): its logged time is not to be set beside its size.
- `test:<crate>` is a run of all the crate's tests; most logged runs are of those that reach a change, and one run over several crates was divided evenly.

- `static:static` is some fifteen different checks under one name, from a size check to the test coverage, so no size fits it: it was called unclear twice and has no estimate (F537.T16).
- 48 of the 49 `test:` steps stand at three times their size or more: a suite whose program is built is expected to take tenths of a second, side by side on 22 cores. Whether that is asked too much is for
  F537.T05's reading by hand.

With these taken as they are, 147 steps of five runs or more have a median of three times the top of their size or more. That is no list of flags: load is not taken out.

**Would it have caught past cases?** `past_cases.py`: caught 12 of 13, stopped 2 of 41, where a step is flagged at 3 times the top of its size or more (D2's line, a GUESS).

- **The fault**: closed tasks, filed from 2026-12-25 to 31, whose title says that one step takes far too long and tells its time: from the last 60 hits, in the order of their paths, of a search of titles and
  descriptions for "takes", "took", "costs" or "spends" with a number of seconds, those whose step has an estimate, one a step. Each stands in the script with its seconds; those of S1790 and S3073 are of processor.
  Missed: S2501, the start of `builder-checks:format`, 2.0 s where some tenths are expected, 2.9 times. Whoever picked them had seen the sizes.
- **The sound ones**: the rows of `builder-steps.json` that say what a run should take, each judged by a second reader, taken as if the step took just that. Stopped: `builder-checks:run-keep`, 0.35 s, and
  `make plan-delta`, 0.55 s, both expected under 0.1 s; most of each is one git status of 44,767 files, and the project has 20,200 now.

**Cost**: the sentences 4.0 million tokens, of which most is cache reads ($2.56), one asking of the estimates 61,000 ($0.61 to $0.69). It was asked six times whole and once by half, as the checklist and sentences were mended.

**Again**: `steps.py`, `material.py`, `ask.sh step-sentence low sonnet`, `sentences.py`, `prompts.py`, `ask.sh step-estimate low opus`, `fill.py`, each file's head saying its words. `look.py` gives the look's figures, `past_cases.py` the past cases.
