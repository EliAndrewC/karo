# The question list for an expected time

Load this file when: you say how long a step of our tooling should take before you know what it does take, or you want to change such an estimate.

Written on 2026-12-31 (537 T03) from the GM's words of that day: "look at what a step or stage or task or make target or whatever it is what does it
accomplish? And then kind of just think through what an efficient way to accomplish that would be". They have not read this page. No task carries it:
the agent `step-estimate` answers it, and `.settings/step-estimates.json` holds the answers.

<!-- PROCESS: PROCESS_REVIEWED_DAILY.expected_time_blind -->

Whoever estimates knows what the step accomplishes and how large the project is. They have not seen its code, its present time, or its place in any list
of slow steps. Whoever has seen one of these does not estimate that step.

1. **What must be so once it has run, and what is the least work that makes it so?**
   - **SETTLED BY**: the sentence on what it accomplishes. Take the least that has to be read, started, computed or written on an ordinary run: what has
     changed since the last one, not the whole project, wherever the outcome allows it.
   - **DEEPER WHEN**: the sentence can be read as two different amounts of work. Then it is `UNCLEAR`, with what is missing.
2. **For what amount?**
   - **SETTLED BY**: where the work grows with the change, one stated amount: a crate, a hundred changed lines, a suite, a task. Else `run`.
3. **What does the sum come to?**
   - **SETTLED BY**: the sum that question 12 of [speed-ups.md](../../../../../question-lists/speed-ups.md) asks for, in one line: each thing with its count and its rate. Here it is
     the time somebody would wait, so work that can go side by side on this machine counts once.
4. **Is part of it a wait?**
   - **SETTLED BY**: a wait for an answer is as long as the work of giving that answer. A wait for a turn, a lock or a free place accomplishes nothing: the
     estimate is for finding the place free, and the reason says so.
     A wait for something that only happens now and then, which nobody's work brings about, is left out: `per` is then `own work, the wait left out`, which
     tells whoever sets the logged time beside it that the two are not the same thing.
5. **Which of the six sizes is it?** The upper ends are GUESSES.

   | size | up to |
   |---|---|
   | under 0.1 s | 0.1 s |
   | some tenths | 0.7 s |
   | about 1 s | 2 s |
   | some seconds | 10 s |
   | tens of seconds | 60 s |
   | minutes | 600 s |

   - **SETTLED BY**: the size that the sum falls in, also where it is close to an end. It is never rounded up: a step is flagged only far above its size, so a larger one hides more.

## When an estimate may be raised

Only for something the step was found to accomplish that its sentence left out. Never because the step is slow, was always slow, or is hard to make faster,
and never because of how it is built.

What more it accomplishes goes into the sentence, the step is estimated again by someone as blind as the first, and the row's `raised` gets the date and what was
added. Whoever looked into the slow step says only what more it accomplishes, never a size.

# The project's counts

- 20219 files kept in git, 172 MB; 51696 commits.
- 90 Rust crates, 4506 Rust files, 989868 lines, 13638 tests. An ordinary task changes one or two crates and some hundred lines.
- 3068 task files, 218 process decisions with a folder each, 74 files of scripts.
- The event log: 1421 MB in 123 files. The lane's log: 25 MB, 66622 lines. Both only grow at their end.
- The machine: 22 processor cores, 16 GB of memory, a solid-state drive. Up to some twenty tasks are worked on side by side in trees of their own.

The crates whose tests are asked about, their tests counted with their other lines:

- `rust/gate/crates/core`: 10882 lines, 166 tests
- `rust/gate/crates/land_carry`: 24850 lines, 414 tests
- `rust/gate/crates/land_filing`: 18633 lines, 267 tests
- `rust/gate/crates/land_hand_in`: 20703 lines, 355 tests
- `rust/gate/crates/land_run`: 13024 lines, 218 tests
- `rust/gate/crates/lane`: 12953 lines, 189 tests
- `rust/gate/crates/lane_batch`: 23731 lines, 410 tests
- `rust/gate/crates/lane_dispatch`: 33990 lines, 479 tests
- `rust/gate/crates/lane_flow`: 12601 lines, 221 tests
- `rust/gate/crates/lane_runner`: 7830 lines, 128 tests
- `rust/gate/crates/lane_snapshot`: 16185 lines, 270 tests
- `rust/gate/crates/lane_tier`: 15732 lines, 216 tests
- `rust/gate/crates/lane_watch`: 31961 lines, 376 tests
- `rust/gate/crates/measure`: 9577 lines, 93 tests
- `rust/gate/crates/measure_lane`: 14360 lines, 120 tests
- `rust/gate/crates/measure_time`: 19141 lines, 166 tests
- `rust/gate/crates/measure_usage`: 25560 lines, 202 tests
- `rust/gate/crates/measure_where`: 16982 lines, 160 tests
- `rust/gate/crates/pace`: 8642 lines, 83 tests
- `rust/gate/crates/plan`: 41063 lines, 601 tests
- `rust/gate/crates/process_checks`: 33222 lines, 467 tests
- `rust/gate/crates/review_ledger`: 12212 lines, 143 tests
- `rust/gate/crates/rustc`: 47454 lines, 752 tests
- `rust/gate/crates/task_add`: 20237 lines, 276 tests
- `rust/gate/crates/task_brief`: 23585 lines, 334 tests
- `rust/gate/crates/task_tick`: 8980 lines, 130 tests
- `rust/gate/crates/task_tree`: 24402 lines, 292 tests
- `rust/gate/crates/trials`: 10549 lines, 114 tests
- `rust/gate/crates/wait_reply`: 4065 lines, 99 tests
- `rust/guard`: 8493 lines, 103 tests
- `rust/guard/builders`: 13868 lines, 217 tests
- `rust/guard/command_rules`: 25653 lines, 337 tests
- `rust/guard/questions`: 15870 lines, 221 tests
- `rust/guard/run_state`: 11526 lines, 166 tests
- `rust/guard/session`: 13836 lines, 198 tests
- `rust/guard/shared/base`: 9527 lines, 148 tests
- `rust/guard/shared/check_rounds`: 13405 lines, 169 tests
- `rust/guard/shared/held_git`: 11713 lines, 68 tests
- `rust/guard/shared/hooks`: 8242 lines, 155 tests
- `rust/guard/shared/lane`: 22872 lines, 341 tests
- `rust/guard/shared/os`: 10586 lines, 184 tests
- `rust/guard/shared/queue`: 32283 lines, 426 tests
- `rust/guard/shared/records`: 24249 lines, 341 tests
- `rust/guard/shared/tree_walk`: 19600 lines, 200 tests
- `rust/guard/tree_rules`: 13460 lines, 208 tests
- `rust/guard/upkeep`: 15417 lines, 216 tests

# The steps

- `test:rust/gate/crates/core`: The gate's shared core crate, which every other gate crate reads,: whether its unit tests pass is known, their program having been compiled in a step before this one, with each failure told.
- `test:rust/gate/crates/land_carry`: It is known whether the one crate's unit tests pass, and so whether a builder's commit is carried onto a tree, main is taken into `staging` and a landed change is taken back out as they require.
- `test:rust/gate/crates/land_filing`: It is known whether the one crate's unit tests pass, and so whether filings onto `staging` and `develop` behave as they require.
- `test:rust/gate/crates/land_hand_in`: It is known whether the one crate's unit tests pass, and so whether a builder's finished work is handed in, or refused, as they require.
- `test:rust/gate/crates/land_run`: It is known whether the one crate's unit tests pass, and so whether one task or several are landed, or refused with every reason said together, as they require.
- `test:rust/gate/crates/lane`: It is known whether the one crate's unit tests pass, and so whether the landing lane's commands, status, holds and reports of open work behave as they require.
- `test:rust/gate/crates/lane_batch`: It is known whether the one crate's unit tests pass, and so whether a batch of changes is formed, checked, blamed for a failure, halved, ejected from and landed as they require.
- `test:rust/gate/crates/lane_dispatch`: It is known whether the one crate's unit tests pass, and so whether the lane starts, offers, settles and files its work as they require.
- `test:rust/gate/crates/lane_flow`: It is known whether the one crate's flow test passes, and so whether the landing lane's real steps work together from its command line as it requires.
- `test:rust/gate/crates/lane_runner`: It is known whether the one crate's unit tests pass, and so whether the landing lane's runner, the correctness tier's runner and their supervision behave as they require.
- `test:rust/gate/crates/lane_snapshot`: It is known whether the one crate's unit tests pass, and so whether batches are formed and resumed, and `develop` is carried to main, as they require.
- `test:rust/gate/crates/lane_tier`: It is known whether the one crate's unit tests pass, and so whether `develop` is moved to a checked snapshot of `staging`, mended and switched between the branch settings as they require.
- `test:rust/gate/crates/lane_watch`: It is known whether the one crate's unit tests pass, and so whether the coordinating session is woken and watched, and the GM's complaints are counted against, as they require.
- `test:rust/gate/crates/measure`: It is known whether the one crate's unit tests pass, and so whether the measurement reports, and the check that the tree was held still, say what they require.
- `test:rust/gate/crates/measure_lane`: It is known whether the one crate's unit tests pass, and so whether the reports on what the lane, the builders and their builds did over a stretch of work say what they require.
- `test:rust/gate/crates/measure_time`: It is known whether the one crate's unit tests pass, and so whether the reports on what tasks' time and spending went to say what they require.
- `test:rust/gate/crates/measure_usage`: It is known whether the one crate's unit tests pass, and so whether what each finished task cost in tokens and share of the week's allowance is logged and reported as they require.
- `test:rust/gate/crates/measure_where`: It is known whether the one crate's unit tests pass, and so whether the reports on where a feature's time went, with its phases and regressions, say what they require.
- `test:rust/gate/crates/pace`: It is known whether the one crate's unit tests pass, and so whether finished tasks are looked over, reported and answered as they require.
- `test:rust/gate/crates/plan`: It is known whether the one crate's unit tests pass, and so whether a plan's sections, obligations, verdicts, review bundle and approach gate are judged as they require.
- `test:rust/gate/crates/process_checks`: It is known whether the one crate's unit tests pass, and so whether process identifiers, reviewer coverage and decisions' self-assessments and quizzes are checked as they require.
- `test:rust/gate/crates/review_ledger`: It is known whether the one crate's unit tests pass, and so whether the review ledger records and tells of each check and reviewer as they require.
- `test:rust/gate/crates/rustc`: It is known whether the one crate's unit tests pass, and so whether the checks of the Rust crates pass and fail code as they require.
- `test:rust/gate/crates/task_add`: It is known whether the one crate's unit tests pass, and so whether tasks are filed, moved, tagged and withdrawn as they require.
- `test:rust/gate/crates/task_brief`: It is known whether the one crate's unit tests pass, and so whether a builder's brief, queue, run list and hand-in are produced as they require.
- `test:rust/gate/crates/task_tick`: It is known whether the one crate's unit tests pass, and so whether tasks are started and ticked, and wording-only changes recognized, as they require.
- `test:rust/gate/crates/task_tree`: It is known whether the one crate's unit tests pass, and so whether the builders' trees are taken, kept, released and listed as they require.
- `test:rust/gate/crates/trials`: It is known whether the one crate's unit tests pass, and so whether the costs of review checks and subagents, the work budgets and the trials of settings are measured and judged as they require.
- `test:rust/gate/crates/wait_reply`: It is known whether each unit test of the one crate that waits for an agent's reply passes or fails as that crate now stands.
- `test:rust/guard`: It is known whether each unit test of the one crate that runs every guard on a tool call's hook event and merges their answers passes or fails.
- `test:rust/guard/builders`: It is known whether each unit test of the one crate holding the guards on builders and their pool passes or fails.
- `test:rust/guard/command_rules`: It is known whether each unit test of the one crate holding the guards that judge a call itself (the command's shape, make-only, waits, guard files, writes under a running gate, a builder past its context) passes or fails.
- `test:rust/guard/questions`: It is known whether each unit test of the one crate holding the guards on the session's questions, promises, owed list and coordinator calls passes or fails.
- `test:rust/guard/run_state`: It is known whether each unit test of the one crate holding the guards that read what is running or was run passes or fails.
- `test:rust/guard/session`: It is known whether each unit test of the one crate holding the guards on the session's conduct, its coordinator, dispatches and reviews passes or fails.
- `test:rust/guard/shared/base`: It is known whether each unit test of the one shared crate of rules and helpers that the guards' hooks and the gate read (escape rule, make targets, waits, kept files, diffs, settings, usage) passes or fails.
- `test:rust/guard/shared/check_rounds`: It is known whether each unit test of the one crate keeping the record checks in flight, their rounds, replies and owed triggers passes or fails.
- `test:rust/guard/shared/held_git`: It is known whether each unit test of the one crate that stands in for git in other tests passes or fails.
- `test:rust/guard/shared/hooks`: It is known whether each unit test of the one crate holding the hook protocol and the guards the gate's crates call passes or fails.
- `test:rust/guard/shared/lane`: It is known whether each unit test of the one crate holding the lane's log, wakes, holds and tier settings and the pool's hold passes or fails.
- `test:rust/guard/shared/os`: It is known whether each unit test of the one crate that reaches outside the program (other programs, temporary directories, locks, the session and its transcript, the guard log, dates) passes or fails.
- `test:rust/guard/shared/queue`: It is known whether each unit test of the one crate holding the builders' queue, its policy, the handout of pool trees and the record of passed-over picks passes or fails.
- `test:rust/guard/shared/records`: It is known whether each unit test of the one crate that reads the project's specs, their archive, the ledger and the records beside them passes or fails.
- `test:rust/guard/shared/tree_walk`: It is known whether each unit test of the one crate that judges where a shell command's writes land passes or fails.
- `test:rust/guard/tree_rules`: It is known whether each unit test of the one crate holding the guards on what a call writes or reads in the tree passes or fails.
- `test:rust/guard/upkeep`: It is known whether each unit test of the one crate holding the guards that keep the machine and the trees in order passes or fails.
- `ttt:run`: A page reports where the builders' time went and what the time, turns and tokens of the tasks finished between two given times were, with a line told for each task and the page's link, and no earlier page is overwritten.
- `under-load:under-load`: It is known how many of a hundred runs of one crate's one test, twenty at a time beside a full machine, failed or were cut off, with the machine's load told, the run logged and none of its processes left running.
- `wait-reply:run`: The reply of the agent that reviews one task's plan section, some two pages with the files they name, has arrived and is saved whole; it waits while that reviewer reads and answers.
- `watchdog:run`: The session has been told which condition needing its action holds, such as an overdue owed item or a stalled main branch; it ends only when one comes to hold, now and then through the day, and waits for that.
- `watchdog:task-add:start`: The filing of one follow-up task has begun: the program that files it is running and has the request, with nothing yet checked or filed.
