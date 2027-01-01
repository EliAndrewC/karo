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
   - **DEEPER WHEN**: the time is for many things that do different work, as the suites or the tests do. Then each has its own estimate, a test's from
     what it tests and a suite's from its tests, and none is made for an average one. One figure serves them all only where they do the same work, or
     where the GM gave it as a limit. A number they named in a comparison or as a reaction is not one: it is quoted with its sentence, and ours.
3. **What does the sum come to?**
   - **SETTLED BY**: the sum that question 12 of [speed-ups.md](speed-ups.md) asks for, in one line: each thing with its count and its rate. Here it is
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

## A guard suite, case by case

A suite has no size of the six: each is several times as long at its upper end as at its lower, too wide to hold a suite to (535 plan D7). One agent writes the suite's cases in groups that
test the same kind of thing; another, shown those lines and the names of the kinds alone, answers the three questions below for each group; a program multiplies by
`tests/hooks/expected-rates.tsv` and adds. The command is `make expected-suites SUITE=<suite>`, the session's; `READ=<suite>` only reads the sum. Whoever has seen how long a suite takes writes none of it.

1. **What must one case do, at the least, to test what it tests?**
   - **SETTLED BY**: counts of the kinds, and of nothing else. A question with an answer is a decision, asked in the program that decides, with no start of it. A launcher, the built program, `make`
     or a shell script is started only where the start itself is what the cases test, or where nothing smaller could show it. Git is called only where what is tested is in a repository.
     The gate and the guard stand built before any suite starts.
   - **DEEPER WHEN**: a case needs something that is none of the kinds, and is no small file or piece of text, which count as nothing. Then it is `UNCLEAR`, with what it is.
2. **What is set up once for all of the group's cases?**
   - **SETTLED BY**: counts of the kinds again. Cases that only read a thing share it; one that changes it needs its own, and that stands under question 1. What several groups of a suite share stands with the
     first of them alone.
3. **Does one real run stand somewhere?**
   - **SETTLED BY**: each suite starts what it is the suite of at least once for real, as it is started in use, so that the decisions asked inside are known to be the ones used. That one start stands under "once" of its
     first group, unless a case of the suite starts it already.

## A unit test, by whoever writes it

<!-- PROCESS: TESTS_DECIDE_ON_VALUES.slow_test_rewritten -->
Line 7 of the checklist over a slow test (`// SLOW, SIGNED:`) is its own expected time: `7. 40 ms, 2,000 rows parsed at 20 us each`. No other agent is started for it, so its writer makes it,
best before the test first runs; where they have read its time already, they leave that out of the sum.

1. **What does the test prove, and what must be done at the least to show it?**
   - **SETTLED BY**: counts of what has to be read, computed, started or waited for, for the one fault it is to catch. What the code or the test does beyond that is not counted: it is what makes the test slow.
2. **What does that come to?**
   - **SETTLED BY**: each count with its rate, added up. Under 10 ms, and the test is not to be signed but made smaller.

The test is refused over 3 times that time (a GUESS). The time is raised only as the last section here says.

## The processor speed that each rate holds at

<!-- PROCESS: DECISION_REMEASURED_AT_TRIGGER.time_judged_with_load -->
A rate of processor work holds at one speed and power cap. Seconds for the disk or the network, a model's answer and a wait that somebody set do not move with it.

| rates | cap and speed they hold at |
|---|---|
| the upper ends of the six sizes (GUESSES), each row of `.settings/step-estimates.json` and the rates inside its `reason` | 25 W, about 1.35 GHz. No row was timed: an agent reasoned each, and this is the speed it is held to |
| `shell`, `git`, `copy`, `program`, `make`, `build`, `stored-build` of `tests/hooks/expected-rates.tsv`, so the part of a suite's sum made of them | 25 W, about 1.35 GHz: timed at 1.40 GHz, load 35 on 22 cores, 2027-01-01T14:57Z |
| `decision` (a GUESS) and `launcher` of that table | 25 W, about 1.35 GHz |
| `repo` of that table | 25 W, about 1.35 GHz: timed at a 25 W cap, load 41 on 22 cores, 2027-01-01T16:06Z |
| `wait` of that table (a GUESS) | any: it does not move |

`bar-times` and `bar-over` are no rates.

## When a logged time is set beside an estimate

<!-- PROCESS: DECISION_REMEASURED_AT_TRIGGER.time_judged_with_load -->
Whoever does it names the processor's power cap while it ran (`make sampler-report`): at 17.5 W the processor is half as fast as at 25 W. A time taken at 20 W or less says nothing against an estimate that 2.1 times as fast
would have kept. `make step-times` marks such a flag `low_cap` itself.

## When an estimate may be raised

Only for something the step was found to accomplish that its sentence left out. Never because the step is slow, was always slow, or is hard to make faster,
and never because of how it is built.

What more it accomplishes goes into the sentence, the step is estimated again by someone as blind as the first, and the row's `raised` gets the date and what was
added. Whoever looked into the slow step says only what more it accomplishes, never a size.
