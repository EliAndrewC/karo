# The daily checklist for promotions

Load this file when: you are the `process-review` agent and your prompt names the checklist `promotion`, or you change one of its questions.

Written on 2026-12-31 (F537.T04) from the GM's words of that day; he has not gone through it. No task carries it. Every bar here is a GUESS, but for the two hours, which are his.

<!-- PROCESS: PROCESS_REVIEWED_DAILY.checklist_read_cheaply -->

A promotion moves finished work onto `develop`. The report is the whole text of `make promotion-report`, by its `TEXT=`, then THE FIGURES WITH A LIMIT, by `make pace JUDGE=review-promotion`. How an answer is written: `.claude/agents/process-review.md`. First answer
each numbered line that the page has under `promotion`. Then answer these six, each with the number it rests on, or the step.

- **P1. Did the longest promotion need its time for what it carried?** Always asked. Take the longest without a problem and the longest with one: minutes, changes carried, crates
  compiled, and the largest part of each.
  - `WRONG` where one took two hours or more, whatever it carried. Else where it took over three times the middle one of its kind and neither its changes nor what it compiled
    explains that: name the part that held the time.
- **P2. Did a part take far longer than it does by its own middle?** The list of suites, test programs and compiles that stand far above their own middle.
  - `WRONG` where one did so in three runs or more, or one run lost over five minutes: name it, both times and how many runs. A single short one is `FINE`.
- **P3. Was work done twice?** The lines on compiles with nothing to do and on crates compiled again of the same code, those marked needless.
  - `WRONG` where they come to over a minute in all. What the report calls needed is `FINE`.
- **P4. Did one thing run alone while others could have run?** What the report says would be saved with the checks side by side, and in the longest promotion each step of a minute or
  more that stands under no `together` line.
  - `WRONG` where over 10 in 100 of the promotions' whole time would be saved, or one check or part of a check ran alone for over five minutes. A repair builder's
    time is its own work and no such step.
- **P5. Is there time that no step covers?** The lines `UNCOVERED`.
  - `WRONG` where one is over 30 seconds, or they come to over 5 in 100 of a promotion.
- **P6. Is a figure a change past its limit?** The report's last part: the minutes of compiling a change with Rust in it, `compile-no-problem-min-a-change` in promotions without a
  problem and `compile-problem-min-a-change` in those with one, and how long a change waits for `develop`, the median of each
  kind: `wait-to-develop-no-problem-min` where no promotion that it waited through had a problem, `wait-to-develop-problem-min` where one had. Each is held to its own limit; `none` means its kind had no change, and is `FINE`.
  - `WRONG` where one is past its limit. Few changes with Rust in them make each dear: where the minutes of compiling themselves did not rise beside the looks before, it is `FINE`.

**Not asked here**, since the four-hourly look judges it (`.claude/agents/pace-look.md`): how long `develop` took no code while a change waited.
