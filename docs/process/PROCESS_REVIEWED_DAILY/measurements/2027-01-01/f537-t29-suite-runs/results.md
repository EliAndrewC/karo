# Promotion's checks as a whole: crates' tests and hook suites told apart (537 T29, 2027-01-01)

**Decides**: that a run of `check-tier:run` whose command ran or picked hook suites is the step `check-tier:run-of-suites`, and that a command's different suites are counted for an estimate by the suite.

**Counted**: the 14 days of logs to 2026-12-31 read twice from nothing by this task's own build on two scratch repositories. The first has `steps` of `mixed` empty and no amount by the suite. Slow runs are those of 2026-12-28 to 31 whose
load could be taken out.

| | as it was | told apart |
|---|---|---|
| `check-tier:run`: runs, judged, slow | 338, 207, 28 | 264, 171, 0 |
| seconds its slow runs lost | 3,610 | 0 |
| `check-tier:run-of-suites`: runs, judged, slow | none | 74, 36, 1 |
| seconds its slow run lost | none | 1,329 |
| `promotion:hooks-changed`, of 151 runs: slow; seconds | 9; 3,412 | 9; 2,241 |
| slow runs of all steps | 2,784 | 2,757 |
| flags above, below, slower, tail | 75, 6, 15, 129 | 74, 6, 15, 128 |
| `FLIPPED` of `make step-times TEXT=1` | 6 | 6 |
| slow runs of suites held to the wrong time, by `look.py 2026-12-27 <the kept days>` | 6, of 6 named | 0, of 1 |

The parts add up: 264 and 74 runs are the 338 of before. The flags gone are the tail of `check-tier:run` and `promotion:hooks-changed` above its estimate, which was held to one suite whatever it ran. No flag is new. No other step moved.
On the days kept before this change `look.py` finds 5 of 5.

**Three read by hand**: run 3027335, 505 s, 92 suites; runs 2786021 and 2841284, 326 s each, 3 suites, of which `stall-watchdog-hooks.sh` alone took 323 s. The last two were slow in truth, for one suite; the step `check-tier:suite` has that suite's time.

**Which commands do two kinds of work**: of those with a whole run since 2026-12-28 that holds a `suite` line, `check-tier` had 93 runs of suites and none that held crates too; `promotion-fix` 46, all with crates too; `hooks-test` 5 and `hooks-changed` 3, of suites alone.

**What this cannot say**: the new step has no estimate until the daily review's blind reader gives it one (`UNESTIMATED` names it), so until then its runs are held to ten times its usual run alone, and those of 3 suites are not called slow. `make hooks-test SUITE=` writes no suite line
and is of one suite; no call of it in these days that could be counted ran several, so for that step the count is shown by tests alone. Once there is an estimate by the suite, a large run is let take it times its suites, though they go side by side: F537.T30.

**Took**: 316 s of processor time for the 14 days on a loaded machine with the settings as they were; 566 s with the new ones, a build of the tool in it. A day adds one day's lines.

**Again**: in a scratch repository whose `.git/karo-events` is a link to the logs, with a copy of `karo-lane/lane.jsonl` and of both settings files: `KARO_GATE_OWN_BUILD=1 <tree>/scripts/gates/karo-gate.sh measure step-times TEXT=1`; then `look.py`.
