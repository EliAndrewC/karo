# 534 T25: the second practice run of validation, 2027-01-01

The same scripted steps as the first run (534 T04, `../../2026-12-31/t04-practice-run/results.md`), after its cheap findings were mended (T19 to T24). Nothing here is mended and nothing
is decided. `main` did not move, nothing was pushed, and no model review started.

## In short

1. **A second attempt with nothing changed is far cheaper: under 2 minutes as it ran, but with coverage refused.** With coverage it was not measured; about 5 to 7 minutes (GUESS),
   where the first run's took 18. Lint fell from 1,046 seconds to 34 and the hook suites from 470 to 26, as reds and finished suites are kept now.
2. **The lint fixer is the largest cost: 2 hours 9 minutes over 85 crates**, the first time it was run to its end. It takes each crate in turn, and its joined pass over the guard's
   crates failed, so those were each fixed alone.
3. **Every check after the fixer took about 76 minutes the first time through**, where the first run's took 33. This batch is much larger and the machine was busier, so
   this does not say that the checks got slower.
4. **One edited crate still costs about 12 minutes** (13 before): the tool every suite uses is built from it, so 90 of the 96 suites ran again.
5. **`make done` still cannot pass.** Preflight stops it after 50 seconds, and lint, coverage, two file checks, one tree scan and the hook suites are red behind it.

## How it was run

- **Commit**: `develop` ea3c8a3ea09, 3,425 commits ahead of `main` (9a5a8ca1fa), by `git rev-list --count`. The first run's was 421 ahead by the same count. Files changed: 5,884 against 1,260.
- **Two places**, as before: the fixer, preflight, the hook suites and the push's checks in a private clone, `make static` in the pool tree b6 on the same code. The legs' totals are put together
  from the two, not timed as one.
- **Load** on 22 processors: leg 1 19 to 110 (middle 44), leg 2 28 to 67 (37), leg 3 33 to 99 (62). The first run had 9 to 45 over all its legs.
- **Legs**: 1, as it stands; 2, again with nothing changed; 3, after the same new six-line function in `land_filing`. Then `make static` twice more with the edit taken out, called 4 and 5 here.
- **The fixer's one call was cut twice** by the limits of the sessions that ran it, and carried on over the crates left: 62, 18 and 5 crates.
- **Leg 1's hook suites ran in a second call**, as the first ended before any suite began (below).
- **The runner's own code was not run**, as before.

## Each step beside the first run, in seconds

| step | leg 1: first run | leg 1: now | leg 2: first run | leg 2: now | leg 3: first run | leg 3: now |
|---|---|---|---|---|---|---|
| crates changed | 52 | 85 | 5 given to the fixer | 5 | 1 | 1 |
| lint fixer, one call | 2,699, stopped at 10 of 52 | 7,724, all 85, in three calls | 633 | 381 | 181 | 133 |
| preflight | 361 | 743 | 26 | 47 | 9 | 114 |
| static checks, whole | 1,619 | 2,556 | 1,048 | 35, coverage refused | 738 | 565 |
| - lint | 1,618 | 1,953 (89 crates) | 1,046 | 34 | 738 | 355 |
| - coverage, with every crate's tests | 530 | 2,555 | 289 | 16, refused | 233 | 559 |
| hook suites, beside static | 604 | 605, none ran; then 3,206 | 470 | 26 | 791 | 590 |
| counters-inert | 4 | 4 | 5 | 1 | 14 | 1 |
| the push's checks, five | 7 | 744, nearly all a wait | 18 | 19 | 7 | 25 |
| `make done` | - | - | 17, red | 50, red | - | - |

**What validation would wait for**, the fixer left out: preflight, then the longer of static and the suites, then the push's checks.

- Leg 1: 743 + (605 + 3,206) + about 20 = 76 minutes. The 744 seconds of the push's checks are left out: they waited for a build that the suites' second call had begun beside them.
- Leg 2: 47 + 35 + 19 = 101 seconds, with coverage refused. A coverage gap is kept only once two runs agree on it, so a real second attempt tests each of the 59 crates with a gap
  again. Leg 3 did that for 62 crates: 212 seconds of tests, or 333 for all its coverage but the build. That in place of the 35 gives 5 to 7 minutes (GUESS).
- From the third attempt on, with the gaps settled: 47 + 90 (leg 5) + 19 = 2 and a half minutes.
- Leg 3: 114 + 590 + 25 = 12 minutes.

**Not alike**: the batch holds over four times the changed files, the load was higher, and both move the first leg most. So leg 1 is called neither better nor worse. Leg 2's lint
and hook suites can be compared: nothing had changed in either run, and the load was alike (31 to 34 during its static checks, 27 to 43 in the first run). Its coverage cannot.

Five crates fixed one call each, as the lane does: 311, 70, 128, 261 and 250 seconds, 1,021 in all against 554, at a load of 55 to 88 against 17 to 39.

## What the mends did

- **The fixer works each crate once now (T19).** 70 of the 85 crates came out green; in the first run all ten judged were red. It changed 9 files, 14 lines taken out or put in, and no fix of its own was seen taken
  back in what is left of its output (that of the two stopped calls is lost). In 8 of the 9 it was an unused import.
- **Reds are kept (T20).** In leg 2 all 19 red crates of lint were answered from the last run, and lint took 34 seconds for 1,046. Coverage keeps a gap only once two runs have left the
  same lines: in leg 3, 62 crates ran their tests again, in leg 4 thirteen, in leg 5 nine.
- **Lint ran three crates at once (T21)**: 1,953 seconds for 89 crates, 22 a crate, against 31 before.
- **Hook suites are kept (T22, by 535 T03)**: leg 2 ran 4 of 96, where all 93 ran before.
- **`counters-inert` (T23)**: 1 to 4 seconds.

## What is still wasted, biggest first

1. **The fixer, 129 minutes.** One call would take about 2 hours 2 minutes, by the same sums. Its parts:
   - **The joined fix pass over the gate's 58 crates: 36 minutes**, and it held.
   - **The guard's joined pass failed, exit 101**, both times it was asked over the whole family (24 crates, then 23), within 21 and 39 seconds. So 19 guard crates were each fixed, formatted and
     linted alone: 37 minutes, 118 seconds a crate. Why it failed is not known: the fixer's output was lost with the stopped calls. Its first pass begun again by hand, without the fixer's own list of
     lints held back, had met no error when it was stopped after some minutes. Over the last 5 crates alone it held.
   - **The strict lint of the other 66 crates, one after another: at most 48 minutes**, 44 seconds a crate, with `rustc` (544) and `lane_watch` (415) the longest.

   Three things bear on it:
   - The static lint does three crates at once and did 89 crates in 33 minutes. The fixer's strict lint does not.
   - The two keep their greens under one name, by the code (`lint/fix.rs`, `lint/joined.rs`). So in one tree the static lint should find the fixer's greens and not lint those crates
     again. GUESS: read in the code, not seen, since the two ran in two trees here. The sum of the two is then too high for a real validation.
   - It mended 4 of 19 red crates. The other 15 need a builder whatever it does.
2. **The tools built again after the fixer's edits.** They touched `rustc.rs` and three shared crates of the guard, so nearly everything was compiled afresh:
   - preflight: 565 of its 743 seconds were the build of `karo-gate-measure`.
   - the suites' first call: the guard's build passed the 600 seconds that the step waits for it, and the step ended red with no suite run.
   - the suites' second call: 397 seconds for the guard, then 1,390 for `karo-gate`, beside the coverage build. The suites themselves began 31 minutes in.
   - Last time this was wasted cause 5: fixer first, then the tools, then the checks. That is still not so for the guard and `karo-gate`.
3. **Four suites waited 11 minutes for one another's build.** 92 of the 96 had ended 12 minutes after the first began. `house-style-hooks`, `repo-safety-hooks`, `source-block-hooks` and
   `shell-check-hooks` then ended together at 23 minutes, having stood in line for the same build folder.
4. **Coverage's first build took 34 minutes** of its 43, beside lint and the suites' builds.
5. **One edit in a crate of the gate's tool runs nearly every suite again**: 90 of 96 in leg 3, 590 seconds.
6. **A red is kept for a crate's last content only.** With leg 3's edit taken out again, two red crates were linted anew in leg 4, 287 and 81 seconds. Greens were kept.

## What is red on this commit

- **Preflight**: 11 British spellings in lines changed since `main`, in seven records and two Rust test files.
- **Lint**: 19 of 89 crates before the fixer, 15 after it (the first run: 49 of 52). Most are faults a builder must mend: 16 comparisons of floating numbers, 3 functions too long, 6 casts.
- **Coverage**: 2,626 lines in 60 crates, from leg 4, where every test passed. The first run had 2,737 in 74.
- **One test that fails now and then**: `runs_are_counted_in_their_place_and_read_back` (`shared/os`), red in legs 1 and 5, green in 3 and 4, and held by S3547. In leg 2 coverage refused to run at
  all because of it, so one such test costs a whole attempt's coverage.
- **File sizes**: 6 Rust files over 1,000 lines, held by 534 T26, and 2 closed task files over 20,000 bytes (S2510, S3439).
- **Tree scans**: 1 of 21, the escape `COVER_OK` has no record (`cover/tries.rs`).
- **Hook suites**: one message over its length, `escalation-hooks`, 1,020 characters where 900 are allowed.

Mended since the first run: the other two tree scans, `measure-hooks`' message, preflight's six lines on the measuring page, and the two tests named there.

## Which coverage was not yet filled

Of the 13 pieces of 538, T01 and T02 were on this commit. T03 to T13 were not, nor T16, the last run over all of them. T08 and T09 have since reached `staging`. The most lines: `lane_dispatch`
200, `shared/queue` 149, `lane_watch` 127, `lane_facts` 103, `land_hand_in` 100, `shared/records` 100.

## Reds that came from the clone, not from `develop`

- `shell-check-hooks`: its expected answers hold the path `/karo`, and the clone stands elsewhere.
- The plan gate: the clone has no review records. `push-checks` and `gated-check` are red as no `make done` was green.

## What was not learned

- One attempt's whole time in one tree, and so whether a clean batch takes under an hour (SC-005). By these figures it does not while the fixer runs over every changed crate.
- Any time on a quiet machine, and what the larger batch and the load each added to leg 1.
- Whether the runner's own code still works.
- SC-001 over every crate: the 70 green ones compile, as they lint clean, and no fix was seen to break one of the 15 red; those were not built by themselves, and the output of the two stopped calls is lost.

## Counted how

`steps.tsv` holds each step: leg, step, start and end (UTC), seconds, exit, load, tree. Steps of `make static` are its own lines. Crates, suites, builds and waits are from the event logs' `Phase` lines. The
fixer's 7,724 is the sum of its three rows, the two stopped ones by the clock: 5,182, 2,318 and 224. In the last two, the joined pass was begun again, 5 minutes or so. Three of the 85 crates were already green from the single calls before. One run a leg, so no figure
has a spread. Again: `make lint-fix CRATE="<crates>"`, `make preflight`, `LINT_OWN=origin/main make static`, `make hooks-test`, `make counters-inert`.
