# What validation should cost, worked out from scratch (2027-01-02)

"Validation" is the full check that a batch of finished work passes before it reaches the main copy of the code. It is switched off. A practice run on 2027-01-01 timed its steps. This page works out what
each step should take if built well, then sets the practice run beside it. Nothing was run or changed for this page.

## Short form

| waiting time, start to push | should take | practice run took | main reason for the gap |
|---|---|---|---|
| first real batch: nearly everything changed | about 13 min | about 4 h 12 min | the automatic lint fixer, one package at a time: 2 h 9 min |
| ordinary batch (worked out for 10 packages) | about 4 min | 14 min 27 s, with only 1 package changed | test suites run again: 10 min; test build and coverage beside them: 9 min |
| second try, nothing changed | under 30 s | 8 min 54 s, and one check did not run | the fixer again: 6 min |

- A "package" is one compiled unit of our Rust code. We have 89. "Coverage" means running the tests and checking that they reach every line. A "suite" is a group of tests of our scripts. We have 96.
- Measured now (git, `main` against `develop`): 4,354 commits, 7,357 files, 2,919 of them Rust, 154,000 lines added and 61,000 removed, 86 of the 89 packages. All our Rust is 1.07 million lines.
- Every "should take" is a GUESS: counts times rates, and the rates are reasoned, not timed.
- The practice run's 4 h 12 min was spread over two copies of the code, so it is not exactly what one validation would take.
- **The practice machine was slower than the sums assume.** The sums assume 25 W (about 1.35 GHz) and an idle machine. The run averaged 0.84 GHz with 19 to 110 programs wanting the 22 processors. So expect 2 to 3 times a sum on such a day. A larger gap than that comes from how the step is built.

## What each step must do and should cost

The rates, all GUESSES: lint one package, 5 s. Build one package with its tests for coverage, 25 s. Build one package of our own tools, 15 s. About 6 to 8 of these fit side by side.

| step, in order | what must be true afterwards | the sum, for the first batch | first | ordinary | nothing changed |
|---|---|---|---|---|---|
| 1. form the batch | the work is fixed and joined with `main` | a few git commands | 5 s | 5 s | 5 s |
| 2. cheap fixes: code layout | the files are laid out in the standard way | 2,919 files, a few ms each, side by side | 5 s | 1 s | 1 s |
| 3. build our own tools, once | the programs that run the checks match the code | 89 packages x 15 s / 6 = 4 min; ordinary: about 20 packages | 4 min | 1 min | 1 s |
| 4. quick text checks | spelling and small rules hold on changed lines | read 7,357 files once, a few git commands | 5 s | 2 s | 2 s |
| 5a. lint (strict code review by the compiler) | every package passes, or its faults are listed | 86 x 5 s / 6 | 1.5 min | 10 s | 2 s |
| 5b. coverage with every test | every test passes and every line is reached | build 89 x 25 s / 8 = 5 min; run tests 30 s; compare 30 s. Ordinary: about 25 packages rebuilt | 6 min | 2 min | 5 s |
| 5c. script suites | the scripts and guards behave | 96 suites x 3 s / 8, plus the longest | 1 min | 1 min | 2 s |
| 5d. about 18 text and structure checks | file sizes, documents, unused code and so on | each reads the tree once | 20 s | 10 s | 5 s |
| 6. fix what lint found, then check those again | mechanical faults are gone | about 20 red packages x 10 s / 6, then a second lint | 1.5 min | 20 s | 0 |
| 7. push gates (five) and push | reviews recorded, remote checks green, `main` moved | 5 short checks and 2 network calls | 15 s | 15 s | 15 s |
| **total** (5a to 5d run side by side, so only the longest counts) | | | **about 13 min** | **about 4 min** | **under 30 s** |

Not counted: the time a person or a model takes to mend a fault that no script can mend.

## The practice run beside it, biggest gap first

Minutes gained are waiting time, and are GUESSES. Some causes overlap, so the columns do not add up. "Ordinary" was measured with one package changed, not 10.

| cause, as checked in the run's logs | took | should | change that closes it | gain: first | ordinary | again |
|---|---|---|---|---|---|---|
| The fixer lints every changed package, then goes through them again one by one. Fixing the 58 packages of one tool together took 36 min and worked. Fixing the other tool's packages together failed twice (cause not known), so 19 were done alone | 129 min; 2 min; 6 min | 1.5 min | Run it after lint, only on the packages lint found red. Do three or more at once. Find why the joint fix fails. The agreed requirements already say an expensive fixer runs only where a check shows it is needed | 125 | 2 | 6 |
| Coverage's first build ran beside lint and two tool builds, all competing | 34 min (9 min 19 s of coverage for 1 package) | 5 min | Build tools first. Let coverage and lint share compiled results. Find why one changed package costs 4 min of building | 25 | 6 | 0 |
| The fixer edited code our tools are built from, so they were rebuilt in the middle of the checks: 9 min before the quick checks could run, and 31 min before the suites could start | 28 min (the report's tool stage) | 4 min | Order: all edits, then one tool build, then the checks | 24 | 0 | 0 |
| Suites are slow in themselves: half of them took over 18 s, several 2 to 6 min | 10 min (1 package changed) | 1 min | Time each suite against what it should take and mend the worst. Rerun only the suites that use what changed (90 of 96 ran for one 6-line edit) | 10 | 8 | 0 |
| Four suites each waited behind one build of the same test program | about 11 min | 1 min | Build that program once before any suite starts | 10 | 0 | 0 |
| A check that failed on coverage is run again until two runs agree | 3.5 min (measured on the third try) | 0 | Keep the answer after one run when the code has not changed | 0 | 0 | 4 |
| One push gate waited for a build that another step had started | 12 min | 5 s | Goes away with one tool build first. Partly caused by running the practice in two places | 0 to 12 | 0 | 0 |
| Quick text checks | 12 min first, mostly a tool rebuild (counted above); 2 min for 1 package | 5 s | Find where the 105 s of the ordinary case goes. Cause not looked into | 0 | 1.5 | 0.5 |

## What must change first, and what can wait

**Before validation can be switched on:**

1. The checks must be able to pass. At the practice run they could not: spelling in 11 places, 15 packages failing lint, 2,626 lines in 60 packages reached by no test (work under way), oversized files, one unrecorded exception, one over-long message, and one test that fails now and then (it stopped the whole coverage check once).
2. The fixer moved after lint, on failing packages only.
3. The order: every edit, then one tool build, then the checks.
4. One real batch watched. The part that forms a batch, reacts to a failure and pushes has not been run since it was switched off.

**Can wait:** sharing compiled results between lint and coverage, the slow suites, the four suites' wait, keeping a coverage failure after one run, the slow quick check. Together they are what separates about half an hour from the sums above on a first batch (GUESS).

With changes 2 and 3 alone, the first batch should take about 1 hour on a machine like the practice run's (GUESS: 4 h 12 min less about 2.5 h of fixer and 25 min of rebuilding). An ordinary one should take about 12 min.

## One question for you

Is this enough to switch on with: changes 1 to 4, a first catch-up batch of about an hour and ordinary batches of 10 to 15 min, with the rest mended afterwards from the real batches' times? The other choice is to do the speed-ups first. The existing target, a clean batch under an hour, is itself a guess that you can change. Recommendation: switch on with changes 1 to 4.
