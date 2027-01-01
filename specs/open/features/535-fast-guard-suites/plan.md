# Implementation Plan: the guard suites run only when they must, are held to a bar, and are made fast, dearest first

**Price**: 4 to 6 points of the week, a rough guess, told 2026-12-31T16:23Z

**Spec**: [spec.md](spec.md) | **Date**: 2026-12-31

**Ceiling**: 9 points of the week for the whole feature, counted from its start, given by the GM on 2026-12-31: "pre-authorized to go as high as 9 points". Nothing of it is handed out past 9 before they have spoken.

**Estimate**: about 6.4 points, 5 to 9, of which 1.7 are spent (GUESS; how it was reached is at the end)

The price line stays as first told: the runner stops a feature at one and a half times its price, and for 6 that is 9. A second price line would move the stop past the ceiling. `make work-price` does not count
the standalone tasks (S3276, S3299, S3407, S3399, S2050, S3437), so the session adds theirs by hand.

## Summary

**What the goal can do without**: a new shard for any suite, a store of times beside the one D3 keeps, and a measurement of its own for a change that is
cheap, soon seen and undone in one step; none of these is a task. **What a script does in one task**: timing every suite line by line (T04 makes the script,
T09 runs it over all that are left), and adding up each suite's expected time (T21). **An overhaul or not**: Point 1 is one change made many times over, so its method is settled and reviewed once, on
`sync-with-main` (T04), and then rolled out with the checks alone; nothing in it is a matter of taste for the GM.

First what makes suites run for no reason (T01 to T03), since every promotion pays for it, beside the first two of the six (T04, S3276). Then the bound, the
bar and the check at the hand-in. Then the other suites by cost, several in one task. No map or generator is touched, so there is no single-artifact target
and no performance bookend.

## Rules Check

- **Grounding bookends**: N/A, nothing asserted about the world changes.
- **The GM's setting**: N/A, no setting detail.
- **Placed right, never repaired**: N/A, nothing is placed on a map.

## Decisions

<!-- plan-archive: T01 to T02 moved to plan-done.md, 2026-12-31 (feature 375 FR-044) -->
### D2. Over the bar, a suite is judged by a run alone, with the machine's load taken out (T07, T08; FR-009)

The run beside others comes first, and one within the bar ends there. A suite past it runs again alone, up to twice (GUESS), and its least time counts. A fixed piece of
work is timed just before and after; where it runs slower than on a calm machine, the bar rises by that ratio. 536 needs the same piece of work (its FR-008): whichever feature
lands first puts it in a shared crate, and the other calls it.

- Turned down: processor seconds. Load moves them little, but they do not see a sleep or a wait that runs out, two of FR-008's four usual causes.

### D3. One record of green times, written by `hookrun.sh` (S3299, S2050, T07; FR-010 to FR-012)

`<suite>.s` holds the last time alone, a killed run's too. S3299 adds beside it the green runs of the last eight days (GUESS), and always the last ten green runs (GUESS) however old, each with its time of
day, a wait for a compiler place left out. Only a suite with no green run kept has the 1200 seconds of today (FR-012). The bound reads the record, and so does `make pace` (S2050). T07 reads it for the times of the suites already past the bar. The event log stays the source for what is weighed once: FR-007, FR-013 and the
success criteria.

- Turned down: `hookrun.sh` reading the event log at each suite's start, a search of large files for one number.

### D4. The builder's run of a suite comes back, for three kinds of change (T07, T08; FR-008)

S2462 took that run out of builders on 2026-12-30: it had cost them 496 minutes over 354 runs on 2026-12-28 (measured 2026-12-30 (`make builder-steps-cost DAY=`, S2462's entry in `docs/process/GUARD_MESSAGE_TERSE/history.md`)). FR-008 changes that
decision, and T08 enters it in that history. What is different now:

- **When it is owed**: only where the change touches the suite's own files (its `test-` file or shard, and any file of cases that this suite alone sources, as `sync-with-main-cases.*.sh`), the
  guard's script or the guard's own Rust module. A helper that several suites share, a shared module or the harness owes nothing; promotion runs those suites, and S2050 sees them grow.
- **How**: `make builder-checks` runs it, on the guard built from the tree where its Rust changed and on the kept one where not, and writes its green and its time beside the
  crates' greens. The hand-in runs nothing and refuses where that green is missing (`CHECK_RUN_AT_LATEST_STAGE.green_confirmed_at_hand_in`).
- **Its row**: both commands are marked `out` in `builder-steps.json`, and a step that is out returns only with the GM's words, dated
  (`BUILDER_STEP_WEIGHED.taken_out_stays_out`). They are, for its `returned`: `the GM 2026-12-31: "..."`, with these words whole: "making it so that our mechanical checks kind of detect when these kinds of things get really long and stop
  that from happening". T07 puts the row back with S2462's figures,
  and T08 puts in what T07's days as a note have shown.
- **Since then**: the step's reader refused T07's run and S3368 took it out. The GM brought it back on 2026-12-31, and S3407 holds that work and their words. It judges each suite
  by D7, in place of the flat `suite-bar-s` that a revert brings back, and puts that in the rule `long_suite_split`. T08 weighs what the lone runs
  add to a builder's wait before it refuses anything.
- T07 only names a slow suite; T08 makes it a refusal, once the bar and the step are weighed. Where the step's reader refuses it, the task
  stops and the session asks the GM.
- Turned down: refusing at promotion, which the spec rules out.

### D5. One list holds every suite past the bar (T07, T08, T10 to T15; FR-010)

`tests/hooks/slow-suites.txt`: a line a suite, with its time and either `standing` or its reason answered against the four usual causes. A `standing` time only goes down;
the other is raised only with a new reason. A task that makes a suite fast takes its line out. It follows `git_starts_standing.txt`, which does this for tests that start git.
Whichever task first needs the list makes it; T07 added the `standing` lines it has, by the flat bar of that day.

T21 makes the lines again from the expected times: a suite past its bar gets a `standing` line at its least green time, and a suite on it that is within its bar loses its line. S3407 adds no line.

### D6. How a suite is made fast, and what goes to Sonnet (T04 to T06, T09 to T15, S3276; FR-003 to FR-006)

1. The script times the suite line by line, and the largest cause goes first. What is asked of each case is what it must do to test what it tests (FR-007).
2. Each case is written into `cases.tsv` in the task's folder under `measurements/`: what it proves, and the Rust test that takes it over, or `stays`.
3. The case goes to Rust as values handed in, with no process started (`TESTS_DECIDE_ON_VALUES.no_process_started`). At least one real run stays in the shell.
4. A fault put into the guard on purpose turns a test red, for each group of cases moved.

The deciding, 1 and 2 with one case of each kind moved as the example, is on Opus. The moving of the other cases is a task of its own, marked mechanical, which the runner gives to
Sonnet (`QUESTIONS_ANSWERED_IN_PROPORTION.mechanical_task_marked`); one that meets a choice its map does not settle stops and says which.

### D7. A suite's expected time is a table of its cases, filled in blind and added up by a program (T21, S3407, T08, T09; FR-007, FR-018, FR-019)

1. **What the cases test.** An agent on Sonnet reads a suite's cases, about ten suites to a call (GUESS), and writes a line for each group of cases that test the same kind of thing: how many, and what they test. It leaves out how, how long, and
   every program started today unless that program is what is tested. `step-sentence` does this for steps.
2. **What each must do.** An agent on Opus with no tools, as `step-estimate`, gets those lines and the names of the kinds below. It answers for each group which things, and how many, one case needs, and what is set up once. It sees no suite's time and
   no code. No builder or session fills this in: they have seen the times.
3. **The sum** is a program's: counts multiplied by the rates, cases divided by the parts a suite runs side by side, set-up once. It goes into `tests/hooks/expected-suites.tsv`, a line for each group of cases, so that the sum can be read.

| kind | rate, s | where from |
|---|---|---|
| a decision asked in-process | 0.001 | GUESS |
| a start of a shell script | 0.01 | measured 2026-12-31 (50 starts of `bash -c :`) |
| a git call on a scratch repository | 0.01 | measured 2026-12-31 (100 each of `git status` and `git rev-parse`: 12 and 9 ms) |
| a copy of a scratch repository of 20 files | 0.03 | measured 2026-12-31 (50 of `cp -r`) |
| a start of the built gate or guard | 0.03 | measured 2026-12-31 (535 T04: 0.02 to 0.03, by the clock) |
| a start of it through its launcher | 0.05 | GUESS: shell and program, and a few files read |
| a run of `make` | 0.05 | measured 2026-12-31 (5 of `make -n help` on the real Makefile) |
| a wait that is what the case tests | 0.1 | GUESS |

The rates measured for this table are processor seconds by bash's `time`, at a load of 56 on 22 cores, which if anything reads high. T21 measures them again at a quiet hour. A launcher's start takes 0.27 to 0.31 today (measured 2026-12-31 (535 T05)); that is the fault T20
mends, so it is no rate.

- **The check stays cheap**: it reads one number for a suite and compares. No agent runs in a builder's checks.
- **A new case** of a kind the suite has: its author raises that line's count by one, in the same change. **A new suite, or a new kind of case**: one command asks the two agents for that suite alone, before the hand-in.
- **T09 and T21 stand side by side.** T09 is with a builder and its file is left alone: it mends the shared causes and times the suites as filed, and holds no suite to the flat bar its file names. The order of the suites, how many are past their bar, and the groups for T10 to T15 are made from the expected
  times by whichever of the two lands second, which also files what T09's file asks it to file. The session tells T09's builder this when the amendment lands. Groups that T09 hands in by the flat bar are made again from the expected times before T10 starts.
- Turned down: an estimate by the builder who speeds a suite up. It is the cheapest, but the builder has just seen the time.
- Turned down: one of the six sizes of `expected-times.md` for a whole suite. Each size is several times as long at its upper end as at its lower one, too wide to hold a suite to.

## Tasks

"Its bar" is each suite's own: it is past it at over 3 times (GUESS) its own expected time and at least 1 s (GUESS) more (FR-007, D7): a suite run alone, with the machine's load taken out (D2).

| task | requirements | what will be seen when it is done | after | model |
|---|---|---|---|---|
| T01 What woke each suite in the night's 20 promotions, and the widest cause narrowed | FR-014, FR-015, FR-016 | a table of suite and waking file; the replay runs fewer suites and misses no true red | - | Opus |
| T02 The other causes narrowed, widest first | FR-015, FR-016; SC-007, SC-008 | the replay runs 20 suites or fewer on the average (GUESS), or says what truly needs more | T01 | Opus |
| T03 No suite's setup marks the run around it as run on other code | FR-017; SC-009 | `make hooks-test` run twice on one content runs no suite the second time that passed in the first | - | Sonnet |
| T04 `sync-with-main` made fast, the method and the timing script with it | FR-001, FR-003 to FR-006 | the suite within its bar or on D5's list; the script, and `cases.tsv` with no gap | - | Opus |
| S3276 `karo-gate.5` and `.6` made fast | FR-001, FR-003 to FR-006 | the same of both | - | Sonnet, by its kind |
| S3299 A suite's bound from its own green times | FR-012, FR-013; SC-006 | a suite made to hang is ended within two minutes; no green run of the log is lost | - | Sonnet, by its kind |
| T05 `parts.3`, `land-tooling` and `karo-guard` timed and mapped, their largest causes out | FR-001, FR-003 to FR-005 | three maps, an example moved in each | T04 | Opus |
| T06 The mapped cases of those three moved | FR-004 to FR-006; SC-001 | each of the three within its bar or on the list; no case does more than it must for what it tests | T05 | Sonnet |
| T07 `make builder-checks` runs a changed guard's suite and names one past its bar | FR-007 to FR-010 | the bar weighed on the event log; the list written; a slow suite named and nothing refused | S3299 | Opus |
| S3407 The builder's run of a changed guard's suite brought back (D4) | FR-007 to FR-010 | the run is a step again and names a suite past its own bar (D7); one with no expected time yet is said to have none | T07 | Sonnet, by its kind |
| T08 A suite past its bar, or not run, is refused at the hand-in | FR-008, FR-010; SC-004 | a suite slowed on purpose is red in the builder; the same change with no run is not handed in | T06, T07, T21, S3407 | Sonnet |
| S2050 `make pace` names a suite whose time doubled in a week | FR-011; SC-005 | a week with one suite doubled names that suite alone | S3299 | Sonnet, by its kind |
| T21 The expected time of each guard suite, summed over its cases by a blind reader | FR-007, FR-018, FR-019; SC-010 | `expected-suites.tsv`, a sum for each suite; how many stand past their bar; the list's lines made from it | - | Opus |
| T20 Each start of the gate's launcher made cheap | FR-003 | a start takes near what its program does | - | Opus |
| T09 The other suites ordered by cost and timed by the script; what slows many of them mended once | FR-002, FR-003 | the shared causes gone from every suite; the order and three groups named, by D7 | T05, S3276 | Opus |
| T10, T12, T14 The first, second and third group timed and mapped, largest causes out | FR-002 to FR-005 | as T05 | T09, T21; T10; T12 | Opus |
| T11, T13, T15 The mapped cases of each group moved | FR-004 to FR-006; SC-002, SC-003 | every suite of the group within its bar or on the list with its reason | T10; T12; T14 | Sonnet |
| T18 A push asks the gate all it asks in a few launches | FR-003; SC-001 | `sync-with-main` timed again, and its line lowered or taken out | T04 | Opus |
| S3437 What the push script decides moved to Rust | FR-004 to FR-006; SC-001 | `sync-with-main` within its bar or on the list; closed as not needed where T18 is enough | T18 | by its kind |
| S3458 (was T16) Before and after, a week on | SC-001, SC-002, SC-004, SC-007, SC-008 | one page: the suites' times, the suites a promotion runs, refusals judged, misses | T02, T08, T15 | Opus |

- S3299, S2050 and S3276 come in as they stand, with their own text and a note in each that names this feature, its plan and the requirements it answers. S2050 waits on S3299. They run on Sonnet because the runner starts every small tooling task there. S3276 decides as well as moves, so a
  builder that stops on it hands it to one on Opus, by the same setting.
- T01 to T04, S3276 and S3299 could start side by side; so can T06, T09, T18, T20 and T21 now.
- A group of T09's is about ten suites (GUESS). Where the shared causes leave fewer past the bar, the last groups are withdrawn.
- S3300, S3316 and S3317 stay standalone tasks, as the spec says.

## The suites past the bar, and the order of the work

**Figures.** measured 2026-12-31 (the event log's suite runs since 2026-12-28, each suite's least green time; what a task saves and costs is a GUESS)

**This is a first count, against a flat 5 s that no suite is held to any more.** It stands until T09 and T21 make it again from the expected times (D7).

**Method** (2026-12-31, about 9 PM ET): each suite's least green time in the event log since 2026-12-28, 93 suites and some 8,000 green runs. No suite was run for it. The machine was never calm, so a least time is an upper bound: 47 suites are past 5 s by it.

"Saved" is the hours of suite time in the 24 hours to that look that go if each suite comes down to 5 s at the same load. It ranks the work and promises nothing.

**Fewer suites or more?** Not known before T21. Three rough sums, **not blind**, made by someone who had seen the times, and GUESSES:

| suite | what its cases must do | should, processor s | takes now, processor s | times above |
|---|---|---|---|---|
| `sync-with-main` | 535 T04's sum: 68 pushes and sync-ins of some 15 git calls and two answers, 35 copies | 12, in 8 parts some 2 s waited | 137 to 146 | 12 |
| `karo-gate.5` | one real launch for each of some 28 sections (1.4), 8 refreshes (0.8), 276 answers in one shell (0.3), 10 short waits (1.0) | 3.5 | 59 | 17 |
| `karo-gate.6` | one real launch for each of some 17 sections (0.9), 10 git calls and a copy for each (2.2), 270 answers in one shell (0.3) | 3.4 | 104 | 30 |

What they take now: measured 2026-12-31 (one run each of the two `karo-gate` shards, three of `sync-with-main`, 535 T04's and S3276's `results.md`). So all three still need work, and nothing yet shows a suite falling out. A small suite of a few seconds whose cases only ask decisions may come in, so more is likelier than fewer.

| order | tasks | suites | saved, h a day (GUESS) | points (GUESS) | h a point (GUESS) |
|---|---|---|---|---|---|
| 1 | T05, T06 | `parts.3` 29, `land-tooling` 34, `karo-guard` 53 | 9.1 | 0.7 | 14 |
| 2 | T09, T10, T11 | `project-tools` 39, `karo-gate.13` 25, `karo-gate.20` 15, `make-only-hooks` 22, `escalation-hooks` 11, `review-gate` 14, `finished-run-hooks` 17, `context-cap-hooks` 12, `makefile-layout` 23, `project-suites` 8 | 16.8 | 0.9 | 18 |
| 3 | T12, T13 | `karo-gate.8` 21, `coordinator-hooks` 12, `guard-file-hooks` 11, `clone-sync-hooks` 9, `guard-log` 9, `readme-hooks` 12, `parts.2` 22, `karo-gate.17` 10, `state-sync` 9, `karo-gate.1` 9 | 8.5 | 0.6 | 15 |
| 4 | new A | `karo-gate.5` 96, `karo-gate.6` 65, a second time | 5.7 | 0.4 | 13 |
| 5 | T14, T15 | `no-poll-hooks` 12, `karo-hook` 11, `review-round-hooks` 11, `karo-gate.16` 11, `main-tree-hooks` 8, `karo-gate.21` 11, `karo-gate.18` 23, `karo-gate.4` 7, `karo-gate.23` 8, `measure-hooks` 11 | 5.5 | 0.6 | 10 |
| 6 | T18 | `sync-with-main` 26, its pushes | 1.9 | 0.3 | 7 |
| 7 | new B, new C | `builder-brief-hooks` 6, `discard-hooks` 6, `builder-confine-hooks` 6, `idle-tests-hooks` 16, `set-down-hooks` 8, `pool-idle-hooks` 5, `gate-write-hooks` 6, `feature-approval-hooks` 7, `karo-gate.14` 5, `batching-hooks` 7, `no-branch-hooks` 6 | 3.0 | 0.5 | 6 |
| 8 | S3437 | `sync-with-main`, what T18 leaves | 1.9 | 0.4 | 4 |

- The first row comes first though the second saves more a point: the GM asked to start "with those six". T05 is done: it cut the three suites to what their cases need where that was quick, and T06 takes the rest.
- T20 and T21 go before the rows from 2 on: the first makes every launch in every suite cheaper, the second says which suites need work.
- S3407, T08, S2050, S3399 and S3458, some 0.4 point together (GUESS), save no seconds and stand outside the order: they are Point 2, the pick and the last look.
- **New tasks, proposed and not yet filed**: A, `karo-gate.5` and `.6` timed again and brought within their bars, on Opus, after T09 (S3276 is closed and left both past it); B, the fourth group timed and mapped, on
  Opus, after T14; C, its mapped cases moved, on Sonnet, after B. B and C are needed only for the suites still past their bar once T09 has mended the shared causes.

## How the estimate was reached

**Figures.** measured 2026-12-31 (`make work-price` and `make task-time-turns-and-tokens SINCE=24h`; every sum made from them is a GUESS)

First told 2026-12-31 as 4 to 6 points, by a sum of 19 tasks at a bar of 20 s: 148 M tokens on Opus and 81 M on Sonnet. Worked out again twice the same evening, the second time for the expected times; every sum here is a GUESS.

- **Spent**: 1.5 points by `make work-price` (measured 2026-12-31 (about 10 PM ET)), for T01 to T05, T07 and T17, at about 0.018 point a million tokens on Opus. S3276 and S3299, on Sonnet at half the price, are about 0.2 more. So 1.7.
- **To come**: 4.7 points. 4.2 of them are what was to come before, T05 taken off. T21 is 0.3: 15 M tokens to build the program, and 3 M for the agents that read some 20,000 lines of suites and estimate them. T20 is 0.2, and was in no earlier sum.
  A timing and mapping task is put at 25 M on Opus, a moving task at 15 M on Sonnet.
- **If the estimates name more suites**, each further group of about ten costs some 0.6 point. The 9 points leave room for about four at the middle figure and none at the upper one; what is left over stays on the list and is named to the GM. If they name fewer, the last groups are withdrawn.
- **In all**: about 6.4 points, 5 to 9 over the range of what a point went with in ten days (6.3 to 12.8 M by price, 10.1 in the middle). Repairs and tasks filed on the way are not in it.
