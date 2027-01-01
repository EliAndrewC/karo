The flat time limits of our tooling, whose each is, and which should come from each thing's own estimate (S3459), read on 2026-12-31.

- **How read**: every `const` of Rust under `rust/` whose name or type is a time, outside tests, by `git grep` (`_S`, `_MS`, `LIMIT`, `BOUND`, `CEILING`, `from_secs` and
  the like); the seconds in `.settings/` and its knobs; `ratchets.json`; the hook entries of `.claude/settings.json`; `hookrun.sh`; the cards of `docs/process/`. Names and
  comments were read for all, the code around some 40. A limit written as a bare number inside a function may be missed.
- **Listed**: one figure laid over MANY things that do different work. Left out: how often something looks, how old a record may be, a wait for one lock, and a limit on one
  named command, for there one figure is that one thing's own.
- **Three kinds**: a **bar** says something is too slow, and is the kind that needs each thing's own estimate. A **hang bound** ends what will never end: one figure far above
  them all does, though a tighter one of each thing's own tells a hang sooner. A **budget** limits what somebody waits, and is the same whatever they wait on.

## Bars

| Limit | Over what | Whose | Should it be per thing? |
|---|---|---|---|
| 20 s, then 5 s, a guard suite (`HOOK_SUITES_RUN_BY_CHANGE.long_suite_split`; F535) | some 96 suites | ours both times: the GM named 5 only beside 20 | **Yes**, and decided: F535 FR-007 makes it 3 times each suite's own expected time; S3407 and F535.T08 build it |
| 3 s, a slow hook (`SLOW_S`, `LANE_WATCHDOG_HOOK_S`) | every hook | ours, from the task that asked | **Yes**: S3470. Each hook's own time stands in `.settings/step-estimates.json`, most under 0.1 s |
| 10 s, one prompt (`PROMPT_S`) | every prompt's hooks | ours, made of the GM's complaint that one "took like 10 seconds", a reaction and no limit | **Yes**: S3470 |
| 100 ms and 10 ms, a unit test (`TESTS_DECIDE_ON_VALUES.slow_test_rewritten`) | every Rust unit test | the GM's, 2026-12-21: "any test over 100ms probably needs to be rewritten and TBH any test above 10ms probably does too" | No: theirs, and all do the same work, code handed values |
| 500 ms, a new unit test refused (`new_slow.rs`) | every new unit test | ours, set over the GM's two so that load refuses no sound test | No: the same work, and a row with its reason lets one by |
| 15 s `make quick`; 45 s `make done` once it takes 35 (`ratchets.json`) | one figure for each target | the GM's both | No: each is one target's own already |
| 1 s, a Stop's guards together (`STOP_BUDGET_SECS`) | all guards of a Stop, summed | the GM's, 2026-12-16: "in total, being under a second" | No: theirs, and a budget for the whole |
| 30 minutes, and 3 times the median (`progress.rs`) | promotion checks and validation batches | ours | Not now: the median is of the runs' own, and the 30 minutes only keep back a word nobody could act on |
| The minutes of `.settings/pace.json` | finished tasks | ours, from what the work should take; `turns-an-hour` is the GM's | No: work minutes go by the size of the change already, and for the rest the need is none or the same for all |
| 10 times its `should` (`walk.rs`), a builder's step | every step | ours | It is per thing already |

## Hang bounds

| Limit | Over what | Whose | Should it be per thing? |
|---|---|---|---|
| 1200 s, a guard suite (`hookrun.sh`) | every suite | ours | Done: 5 times its own slowest green run, at least 150 s (S3299). The 1200 s holds only a suite never green |
| 15 minutes, a test program; 30 s, recorded as slow (`alive.rs`) | every crate's tests | ours | No: the one ends a hang, the other only keeps a record. Whether a crate's tests are slow is asked against their own expected times |
| 30 minutes, a long `make` told of (`STALL_LONG_RUN`) | every make of a session | ours, from 1,052 gate runs | No: it asks whether something hangs |
| 20 minutes, a command standing still (`STILL_S`) | every command | ours | No: it is of silence, not of work |
| 60, 600, 900 and 86,400 s, a hook's entry in `.claude/settings.json` | the hooks of each entry | ours | No: each entry has its own, and it ends a hang |
| 30 minutes, a helper or a reviewer; 25, a step's reader; 45, a fix-up or a spec's agent silent | agents whose asks differ | ours | No: what an agent needs is not known beforehand |
| 15 and 30 minutes, the waits for a build place and a target directory; 90 minutes, any wait | whatever is waited for | ours | No: they end a wait on a holder that hangs |

## Budgets

| Limit | Over what | Whose | Should it be per thing? |
|---|---|---|---|
| 5 s, a call of the coordinating session before it leaves the turn (`coordinator-foreground-s`) | every command | the GM's, tentative, 2026-12-21: "even longer than, like, five seconds probably"; kept as a setting and called a GUESS | No: it is what the GM waits for an answer, whatever runs |
| 10 minutes, all trials of a task (`MOST_MIN`) | every speed-up's trials | ours | No: it is the builder's waiting, whatever is tried |
| 90 minutes of red attempts (`repeat.rs`) | every batch | ours | No: it says when to ask the arbiter |

## What came of it

None was changed, the GM's or ours. Of ours, three should go by each thing's own time: the suites' bar, decided in F535, and the two of hooks, filed as S3470.
