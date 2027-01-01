# The speed-up list tried on five past cases

Load this file when: you change a question of [speed-ups.md](speed-ups.md), or ask what the list has been seen to catch. Whoever
answers the list need not read it. It was moved here from that page on 2026-12-28 (S2307), its words unchanged.

Done on paper on 2026-12-25, from the records of five speed-ups that went wrong or fell short. Questions 4 and 8 were partly
written from the first, which proves little. The other four were chosen because no collected question names them.

| Case | What went wrong | Caught by |
|---|---|---|
| **The limit on compilers** (477 T628) | Each build was given a fixed share of three compilers. Builds of changed code at promotion then took 3 to 5 times as long. | **4**, then **8** |
| **The slow stop** (477 T249) | The hook that ran when the session stopped took 10 to 33 seconds, and was to come under 2. After the work it still took 6.4 in the middle case, and a second task was filed the same day. | **8** |
| **Building ahead** (451 T316) | A builder's tree was to be built before the builder needed it. On a quiet machine that cut a build from 7.7 seconds to 0.1. On 2026-12-23, 155 were started and 14 built anything. | **5**, if a busy day is counted |
| **Building with less optimizing** (477 T691) | The code built sooner and ran slower. One package's tests took about three times the processor time, and a test with a time limit failed. | **6** |
| **The seven-hour-old pass** (501 T60) | A test's earlier pass was used again because its files had not changed. The test also read the state of the machine. Run afresh it failed, and the wrong change was blamed. | **7** |

What the trial shows:

- **All five were caught, but that says less than it seems**: the line in question 7 about kept results was written with the last case
  in mind.
- **The trial does not show** whether someone in a hurry would answer honestly, or how long nine answers take. That needs real use.

# The three times, tried on five more

Done on paper on 2026-12-28 (S2557), before question 5 asked for them: the closed speed-ups whose question 8 says that less time came than was
expected, read from their own files in `specs/closed/standalone-tasks/`. S1763 and S1796 are left out: what fell short there was memory.

| Case | Expected, and what came | Would the three times have caught it? |
|---|---|---|
| **S1768** | 3 s of 7.0. It read 7.0 s at a load of 48 and 2.2 at 20 | **Yes**: the old build alone fell by a third between those loads |
| **S1606** | 2 s of 23 to 43 for 500 files, not shown | **In part**: the quiet time would show most of the step elsewhere, one rustfmt a file; the spread was the load's |
| **S1757** | 0.09 s of a call's 0.122; 0.06 came, for the old build took 0.078 two hours later | **In part**: the old time was not the step's own. Both were read at a load of 27, so load alone does not explain it |
| **S2345** | 20 s of 55; 7.5 came | **Yes**, read of the part changed: half of 3.64 million calls at its own 6 microseconds, and the 8% of regexes, are about 15 s. **No**, read of the whole step |
| **S2237** | 51% and 47% by lines; 38% and 31% came | **In part**: the part changed is the compiling of the lines, and the linking and reading beside it, which do not shrink, had no time on record |

Two are caught outright. Read of the whole step it was one, so question 5 asks for the times of the part changed. An estimate wrong about how a step
is made still passes; for that there are questions 3 and 8.
None of the five had a quiet time on record.

Seen since (2026-12-28, S2449), and why question 8 now turns down a program built at another `opt-level` for a trial: S2373's builder set `opt-level = 3` on
four crates, before its change and after, and waited 35 minutes on the builds, at a load of 38 to 93 on 22 cores, for parts of 0.02 to 1.4 processor seconds.

# Cases of questions 6, 7, 8, 9 and 12, moved here to make room (2026-12-29, S2907)

- With the shared compile cache (S1527) each builder was to recompile only what it changed. It served 1.1%, by a bug, then about a third. It
  was asked only whether that beat the 19% where it pays, never why it was not near all: nothing put the current libraries in, and only a
  task's first build read it. Question 8 would have caught the two missing parts.
- Two builders waited 34 and 37 minutes on their own trials at a load of 45 to 98 on 22 cores (S2237, S2265); a replay had decided the first
  already. Question 8 would have caught both trials.
- A change of nine lines (S1728) was done in about 25 minutes, its test having counted 12 listings and 12 reads fall to 1 and 6. An hour more
  went to running the whole program old and new, which changed nothing (S1831). Question 8 would have caught the hour.
- Two speed-ups to save 3 minutes a day (S2314, S2346) edited a crate that 95 of 97 are built on, about 28 minutes a landing. Question 6 would
  have caught them.
- A cheaper model took 2.7 times as long and cut a question the GM had answered. Question 7 would have caught it; it was measured and not taken up.
- On 2026-11-26, 254 of the 267 things in force had no record of whether they worked: question 9.
- S2202 wrote "about 1 s" with no size, and its reviewer passed it; the sum gives 0.4. Question 12 would have caught it.

# Cases of questions 8, 12 and 13, moved here to make room (2026-12-30, S3085)

- After several fixes a batch still took 48 minutes. The repair builder was the slow part; the fixes were to the re-run. Question 8 would have
  caught the first of those fixes, and so the choice of the next.
- A check whose git command takes 0.012 seconds was to come under 2 (RN-258). And a report's memory was to come under 300 MB, a guess, where
  about 40 should do (S128, S1543). Question 12 would have caught the two aims, before the work.
- A report of a task of 5 minutes 20 listed the document size check, the cited rules and the formatting one after another, and `make decide`
  asked four times. It did not say what could go together; the GM asked. Question 13 would have caught both.

# Cases of questions 2 and 7, moved here to make room (2026-12-30, S2680)

- Plan reviews were said to cost 10 to 14 hours a day, in one figure that did not say what waited. Most of it was two commands and not the
  reviews. A builder sat waiting for a review about a minute each time. And until the GM asked, on 2026-11-25, builders waited out each plan
  review before they began. Question 2 would have caught that figure, before a change was proposed on it; and that wait.
- Building before a review came back was worth it, as 5 of 69 blocked reviews undid any work. Starting a fix before the fault was shown was
  not: the first idea of the fault was wrong in 8 of 42. Question 7 would have caught the second, which was measured and not taken up.

# Question 13, tried on one run

On paper, 2026-12-29 (S2907), on the run it came from: the first tier's steps as `scripts/make/builder-checks.mk` starts them.

| Step | What it must wait for |
|---|---|
| **The formatting** | the conflict check, whose answer decides whether anything runs |
| **The document size check** | nothing the formatting writes, as that rewrites Rust files alone: could run beside it, 0.3 s |
| **The cited rules** | the formatting, whose files it reads |
| **The tests** | the formatting, whose files are compiled, and the red of a check before them, which ends the run |

So formatting and tests, which the GM's message names as a pair, cannot start together, and the size check can. S2905 has the rest of these steps.
**Turns**: the four asks of `make decide` were two refusals, a repeat and a pass. The repeat waited for nothing. One run proves little.

Question 9's case, moved here on 2026-12-30 (S2758): the GM says that a report ranked by size drops savings of 3%. The question would have caught
little of that by itself; question 4 needs it.

# Cases of questions 1, 5 and 12, two of them moved here to make room (2026-12-30, S2759)

- The session named the fixed cost of a task as the main problem. It was 11 to 16% of the time. Question 1 would have caught that claim, when it was made.
- One idea would have helped 3 more of 258 cases. Five others saved under a second a run. Question 5 would have caught all six.
- On 2026-12-26 the session called 10 minutes reasonable for a 4-line change, having trimmed each of today's steps and added them up. Worked out
  from what the change needs it came to about 3. On 2026-12-28 it filed a check's goal as under a second, which was the GM's own expectation
  (rows 3 and 24 of `make question-misses`). Question 12 forbade the first already, but was asked only in a task's file, after the goal was named.
  It is now asked where the goal is first set.

# Cases of questions 3, 4, 6 and 12, three of them moved here to make room (2026-12-31, S3459)

- Tests were blamed for being slow. Alone they took one to three seconds. The rest was mostly a build waiting up to 57 seconds for its turn.
  Question 3 would have caught the wrong cause, with one run.
- The full check compiled everything three times and ran the tests twice. And a limit on compilers was made by hand, when the build tool has a shared
  one of its own. Question 4 would have caught both, if the search was made.
- A stage of the map engine made 38 to 44% fewer calls, and took 0 to 6% less time. Much of the work had only been written out in place. Question 6
  would have caught it, had anyone tried to name the work that was gone.
- A limit of 5 s was set over some 90 guard suites from a sum for one invented suite, and written down as if the GM had asked for it. The GM,
  2026-12-31: "I did not suggest a 5 second limit, I only suggested that 5 seconds was a lot more reasonable than 20 seconds.  That kind of target should
  come from a first-principles "what is being tested" estimate on a per-test basis." Question 12 asked for a sum of one step and let it pass (row 96 of
  `make question-misses`); it now asks for each one's own.
