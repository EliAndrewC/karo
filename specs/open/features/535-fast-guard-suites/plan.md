# Implementation Plan: the guard suites run only when they must, are held to a bar, and are made fast, dearest first

**Price**: 4 to 6 points of the week, a rough guess, told 2026-12-31T16:23Z
**Price**: 6.7 points of the week, the figure whose one and a half times is the GM's ceiling of 10, told 2027-01-01T16:04Z

**Spec**: [spec.md](spec.md) | **Date**: 2026-12-31

**Ceiling**: 10 points of the week for the whole feature, counted from its start, given by the GM: "maybe we should set the limit to 10 or something just to be safe" (the GM, 2027-01-01), raising the 9 of 2026-12-31. Nothing of it is handed out past 10 before they have spoken.

**Estimate**: about 7.9 points, 7 to 10, of which 3.5 are spent (GUESS, 2027-01-01; how it was reached, and what is dropped first at the ceiling, is at the end)

The runner stops a feature at one and a half times its last price line, so the second line stands at 6.7 to put the stop at 10; it is the stop's figure, not a new estimate. `make work-price` does not count
the standalone tasks (S3276, S3299, S3407, S3399, S2050, S3437, S3458, S3535), so the session adds theirs by hand.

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
<!-- plan's decisions split into plan/ (477 T384): the oldest decisions that stood here are in the parts listed below, in order - read one by `make plan-section T=D<n>`, amend it in its part -->
- `plan/decisions-01-d2-to-d6.md`
<!-- the decisions' parts end here: a decision below it was added since the last split -->

<!-- PROCESS: HOOK_SUITES_RUN_BY_CHANGE.long_suite_split -->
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

The rates measured for this table are processor seconds by bash's `time`, at a load of 56 on 22 cores, which if anything reads high. T21 measures them again at a quiet hour. A launcher's start took 0.27 to 0.31 before T09 (measured 2026-12-31 (535 T05)); that is the fault T20
names, so it is no rate. T09 cut the gate's to 0.224 (measured 2026-12-31 (535 T09)); what is left is T32's for the gate's launcher and S3535's for the guard's.

- **The check stays cheap**: it reads one number for a suite and compares. No agent runs in a builder's checks.
- **A new case** of a kind the suite has: its author raises that line's count by one, in the same change. **A new suite, or a new kind of case**: one command, `make expected-suites SUITE=<suite>`, asks the two agents for that suite alone, before the hand-in. The coordinating session runs it, in the builder's tree, since a builder starts no agent: the builder's report says `NOT met` and asks for it.
- **A case taken out** of a suite, or turned into an ask of a function: whoever takes it out lowers that line's count by as many, in the same change, or has the suite counted again (`make expected-suites SUITE=<suite>`, by a session, since a builder starts no agent). A count left
  too high loosens the suite's bar. T11 and T13 left theirs; T28 counts the four of T13 again and T38 the six of T11. It holds for T14, T15, T22 to T25 and T30 too.
- **T09 landed first, then T21.** T09 mended the shared causes and timed the suites. T21, the second of the two, made the order of the suites, how many are past their bar, and the groups for T10 to T15 from the expected times. T10 to T14 have since closed.
- Turned down: an estimate by the builder who speeds a suite up. It is the cheapest, but the builder has just seen the time.
- Turned down: one of the six sizes of `expected-times.md` for a whole suite. Each size is several times as long at its upper end as at its lower one, too wide to hold a suite to.

## Tasks

**Figures.** observed 2027-01-01, method: each figure and count of the tables below was read from the row of the task that it names and from that task's record; the times of a start of the launcher are T09's own timing.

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
| T08 A suite past its bar, or not run, is refused at the hand-in | FR-008, FR-010; SC-004 | a suite slowed on purpose is red in the builder; the same change with no run is not handed in | T06, T07, T21, T28, T38, S3407 | Sonnet |
| S2050 `make pace` names a suite whose time doubled in a week | FR-011; SC-005 | a week with one suite doubled names that suite alone | S3299 | Sonnet, by its kind |
| T21 The expected time of each guard suite, summed over its cases by a blind reader | FR-007, FR-018, FR-019; SC-010 | `expected-suites.tsv`, a sum for each suite; how many stand past their bar; the list's lines made from it | - | Opus |
| T20 Each start of the gate's launcher made cheap | FR-003 | built by T09, 402 to 224 ms a start; the rest of it is T32's | - | Opus |
| T09 The other suites ordered by cost and timed by the script; what slows many of them mended once | FR-002, FR-003 | the shared causes gone from every suite; the order and three groups named, by D7 | T05, S3276 | Opus |
| T10, T12, T14 The first, second and third group timed and mapped, largest causes out | FR-002 to FR-005 | as T05 | T09, T21; T10; T12 | Opus |
| T11, T13, T15 The mapped cases of each group moved | FR-004 to FR-006; SC-002, SC-003 | every suite of the group within its bar or on the list with its reason | T10; T12; T14 | Sonnet |
| T18 A push asks the gate all it asks in a few launches | FR-003; SC-001 | `sync-with-main` timed again, and its line lowered or taken out | T04 | Opus |
| S3437 What the push script decides moved to Rust | FR-004 to FR-006; SC-001 | `sync-with-main` within its bar or on the list; closed as not needed where T18 is enough | T18 | by its kind |
| T22 `karo-gate.5`, `.6` and `.25` timed again and brought to their bars (the "new A" of the first order) | FR-001, FR-003 to FR-006; SC-001 | each of the three within its bar or on the list with its reason | T09 | Opus |
| T23 `parts.3`, `land-tooling` and `karo-guard` brought within their own bars | FR-001, FR-003 to FR-006; SC-001 | the same of these three | - | Opus |
| T24 The other 40 guard suites ask the guard itself after their first cases | FR-003; SC-002 | every suite that drives a guard calls `guard_named`, or tests the launcher | - | Opus |
| T25 What the first group's five dearest suites still spend beside their starts of the launcher | FR-003 to FR-006; SC-002 | the five timed again, each within its bar or on the list with its reason | T18, T20, T30, T32 | Opus |
| T26 One run of `hookrun.sh` made cheap | FR-003; SC-002 | its starts of a launcher counted, an empty suite timed again, then under 0.39 processor seconds | - | Opus |
| T27 Why `no-poll-hooks` went red while the guard was rebuilt | FR-005 | the red seen again and its cause mended | - | Sonnet, by its kind |
| T28 The suites that T13 cut counted again | FR-007; SC-010 | the counts of four suites as they stand | - | a session, which may start agents |
| T38 The suites that T11 cut counted again | FR-007; SC-010 | the counts of six suites as they stand | - | a session, which may start agents |
| T39 `guard-file-hooks` within its bar, or its reason | FR-002; SC-002 | its line out of the slow list, or a reason in it | - | Sonnet, by its kind |
| T29 An expected time for `commit-msg` | FR-019; SC-010 | no suite without a sum | - | a session, which may start agents |
| T30 The sections that T10's map does not name mapped and moved | FR-004 to FR-006; SC-002 | no section of `escalation-hooks` or `make-only-hooks` without a row | - | Opus |
| T31 This plan's tables brought up to date | - | every open task in a table, with its place and its points | - | Sonnet, by its kind |
| T32 The rest of a start of the gate's launcher traced and cut | FR-003 | 224 ms a start brought toward the 65 reckoned enough (GUESS) | - | Opus |
| S3535 The same for the guard's launcher | FR-003 | its start traced, its largest part cut | - | Opus |
| S3458 (was T16) Before and after, a week on | SC-001, SC-002, SC-004, SC-007, SC-008 | one page: the suites' times, the suites a promotion runs, refusals judged, misses, and the suites left on the list, named to the GM | T02, T08, T15, T22 to T26 | Opus |

- S3299, S2050 and S3276 come in as they stand, with their own text and a note in each that names this feature, its plan and the requirements it answers. S2050 waits on S3299. They run on Sonnet because the runner starts every small tooling task there. S3276 decides as well as moves, so a
  builder that stops on it hands it to one on Opus, by the same setting.
- On 2027-01-01 these are open and wait on nothing: T08, T15, T18, S3399 and S3535. T25 and S3437 wait on T18, and S3458 on T08, T15 and T25. Every other task of the table is closed, T28, T29, T38 and T39 among them. The speed-ups (T15, T18, T25, S3437, S3535) serve the same rule, so the runner hands them out one at a time.
- T09a is a look's reading folded into T09 after that was handed out. T33, filed by T20's builder, mends how a built task is closed. It is this feature's by its filing alone and touches no suite.
- S3300, S3316 and S3317 stay standalone tasks, as the spec says.

## The suites past the bar, and the order of the work

**Figures.** measured 2026-12-31 (535 T21, `docs/process/HOOK_SUITES_RUN_BY_CHANGE/measurements/2026-12-31/535-t21-expected/order.tsv`; the points are GUESSES)

**Method**: each suite's least green time in the event log since 2026-12-28, 94 suites, held against its own expected time (D7). 64 are past their own bars. The machine was never calm, so a least time is an upper bound, and so is 64.

"To be had" is the hours of suite time a day that go at promotion if each suite takes what it should, at the load it meets. It ranks the work and promises nothing. It was read before T10 to T13 cut their suites.

**Three sums made by hand before T21**, **not blind**, and GUESSES; T21's stand in their place (`sync-with-main` 4.2, `karo-gate.5` 5.2, `karo-gate.6` 4.8):

| suite | what its cases must do | should, processor s | takes now, processor s | times above |
|---|---|---|---|---|
| `sync-with-main` | 535 T04's sum: 68 pushes and sync-ins of some 15 git calls and two answers, 35 copies | 12, in 8 parts some 2 s waited | 137 to 146 | 12 |
| `karo-gate.5` | one real launch for each of some 28 sections (1.4), 8 refreshes (0.8), 276 answers in one shell (0.3), 10 short waits (1.0) | 3.5 | 59 | 17 |
| `karo-gate.6` | one real launch for each of some 17 sections (0.9), 10 git calls and a copy for each (2.2), 270 answers in one shell (0.3) | 3.4 | 104 | 30 |

What they take now: measured 2026-12-31 (one run each of the two `karo-gate` shards, three of `sync-with-main`, 535 T04's and S3276's `results.md`). All three still need work: T18 and T22.

**Done**: T05 and T06 (the three of T23, cut once); T09 (the shared causes); T10 and T11 (the first group, 4.1 h a day to be had before them); T12 and T13 (the second, 2.1).
Of the first group `finished-run-hooks`, `make-only-hooks`, `escalation-hooks`, `karo-gate.20` and `context-cap-hooks`, and of the second `guard-log`, `coordinator-hooks`, `guard-file-hooks`, `karo-gate.18`, `no-poll-hooks`, `karo-gate.16`, `karo-gate.17` and `main-tree-hooks`, have had their turn;
`readme-hooks` went with its guard. What they left past its bar is T25's, T26's and T30's, or stands on the list with its reason.

| order | tasks | suites | to be had, h a day | points (GUESS) | h a point (GUESS) |
|---|---|---|---|---|---|
| 1 | T32, S3535 | every suite that starts a launcher; counted in the rows below | - | 0.4 | - |
| 2 | T22 | `karo-gate.5` 1.26, `karo-gate.6` 1.18, `karo-gate.25` 0.01 (new, three runs only; some 0.5 at its shard's usual count) | 2.5 | 0.35 | 7 |
| 3 | T23 | `parts.3` 0.87, `land-tooling` 0.72, `karo-guard` 0.55 | 2.1 | 0.35 | 6 |
| 4 | T18 | `sync-with-main` 1.18, its pushes; `review-gate` asks less too | 1.2 | 0.3 | 4 |
| 5 | S3437 | `sync-with-main`, what T18 leaves | a part of row 4 | 0.4 | under 3 |
| 6 | T30, T25 | `karo-gate.13` 0.62, `project-tools` 0.47, `review-gate` 0.36, `karo-gate.8` 0.31, `project-suites` 0.31; the unmapped sections of `escalation-hooks` and `make-only-hooks` | 1.6 of the five's 2.1 after T10 (GUESS: it took a quarter of their processor time) | 0.55 | 3 |
| 7 | T14, T15 | `karo-gate.4` 0.15, `karo-hook` 0.14, `karo-gate.23` 0.14, `review-round-hooks` 0.13, `idle-tests-hooks` 0.11, `builder-brief-hooks` 0.11, `discard-hooks` 0.11, `karo-gate.21` 0.11, `measure-hooks` 0.11, `builder-confine-hooks` 0.10 | 1.2 | 0.55 | 2 |
| 8 | T24 | the needless starts of 40 guard suites, 23 of the 27 below and 6 of the third group among them | a part of row 7 and the 27 | 0.2 | not known |
| 9 | T26 | `parts.2` 0.26, and a little of every suite | 0.3 | 0.2 | 1 |
| 10 | T39 (closed) | `guard-file-hooks`, what T13 left | 0.02 (GUESS, its task's 1 min a day) | 0.1 | 0.2 |

- T32 and S3535 go first because every later timing is of a suite that starts a launcher. T25 waits on T32. T22, T23 and T18 need not.
- S3437 stands straight after T18 and ahead of every other suite, whatever its hours a point: `sync-with-main` is one of the six, which come first (FR-001). It is closed as not needed where T18 is enough.
- T27, T28, T29, T38, T08, S3407, S2050, S3399 and S3458 save no seconds and stand outside the order. T28 and T38 go before T08, which refuses by the counts.
- **The 27 suites past their bars that no task takes whole**, 1.3 h a day together and none over 0.1: `pool-idle-hooks`, `gate-write-hooks`, `static-runs-hooks`, `set-down-hooks`, `karo-gate.14`, `batching-hooks`, `no-branch-hooks`, `feature-approval-hooks`, `conflict-marker-hooks`, `workflow-hooks`,
  `last-run-hooks`, `spec-commit-hooks`, `builder-pool-hooks`, `event-log-hooks`, `stall-watchdog-hooks`, `agent-prefix-hooks`, `checks-hooks`, `ledger-hooks`, `gate-hooks`, `karo-gate.15`, `gm-tree-hooks`, `agent-model-hooks`, `plan-gate`, `wakeup-hooks`, `layout-world`, `foreground-hooks`, `agent-stall-hooks`.
  The groups B and C once proposed for them are not filed: three groups at some 0.55 point each would cost some 1.65 points for the least time a point. T24 takes the needless starts out of 23 of them (not `karo-gate.14`, `karo-gate.15`, `plan-gate` and `layout-world`).
  What is still past its bar then stays in `tests/hooks/slow-suites.txt` at its own time, and S3458 names it to the GM (SC-002).

## How the estimate was reached

**Figures.** measured 2027-01-01 (`make work-price` and `make task-time-turns-and-tokens SINCE=36h`, about 08:30Z; every sum made from them is a GUESS)

First told 2026-12-31 as 4 to 6 points, by a sum of 19 tasks at a bar of 20 s, and worked out again twice that evening, last as 6.4 points, 5 to 9. That sum held none of T23 to T26, T30 and T32.

- **Spent**: 3.3 points by `make work-price`, and some 0.2 for S3276 and S3299, which it does not count. So 3.5.
- **The rate**: about 0.018 point a million tokens on Opus and half that on Sonnet, as before. The thirteen finished tasks with a count took 167 M, 142 of them on Opus, some 2.8 points by it; T11, with no count, and the reviews make up the rest.
- **What a task takes**: one that times and maps a group took 18 M (T10, T12), not the 25 M first put, so 0.35 point with its share of the rest; one that moves the cases 18 M on Sonnet (T13), so 0.2. The others are put beside the finished task most like them.

| still to come | points (GUESS) |
|---|---|
| T22, T23, T25, T14, each as T10 | 1.4 |
| T18 | 0.3 |
| T24, T26, T30, T32, T15, at 0.2 each | 1.0 |
| T08 0.15; T27, T31, T33 at 0.1; T39 at 0.1; T28, T29, T38 at 0.05 | 0.7 |
| S3437 0.4; S3535 0.2; S3407, S2050, S3399, S3458 at 0.1 | 1.0 |
| together | 4.4 |

- **In all**: about 7.9 points, 7 to 10 over the range of what a point went with in ten days (6.3 to 12.8 M by price, 10.1 in the middle). Repairs and tasks filed on the way are not in it.
- **Against the 10 points** (9 until 2027-01-01): the middle figure leaves 2.1; the upper one reaches the ceiling. So the work is handed out in the order above, and what the ceiling leaves undone is the end of it: T26 first, then T24, then T14 and T15, then T30 and T25, and S3437 last, since its suite is one of the six. Of these T15, T25 and S3437 are still open. Their suites stay on the list and are named to the GM.
