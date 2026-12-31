# Implementation Plan: the guard suites run only when they must, are held to a bar, and are made fast, dearest first

**Price**: 4 to 6 points of the week, a rough guess, told 2026-12-31T16:23Z

**Spec**: [spec.md](spec.md) | **Date**: 2026-12-31

**Estimate**: 4 to 6 points of the week (GUESS; how it was reached is at the end)

## Summary

**What the goal can do without**: a new shard for any suite, a store of times beside the one D3 keeps, and a measurement of its own for a change that is
cheap, soon seen and undone in one step; none of these is a task. **What a script does in one task**: timing every suite line by line (T04 makes the script,
T09 runs it over all that are left). **An overhaul or not**: Point 1 is one change made many times over, so its method is settled and reviewed once, on
`sync-with-main` (T04), and then rolled out with the checks alone; nothing in it is a matter of taste for the GM.

First what makes suites run for no reason (T01 to T03), since every promotion pays for it, beside the first two of the six (T04, S3276). Then the bound, the
bar and the check at the hand-in. Then the other suites by cost, several in one task. No map or generator is touched, so there is no single-artifact target
and no performance bookend.

## Rules Check

- **Grounding bookends**: N/A, nothing asserted about the world changes.
- **The GM's setting**: N/A, no setting detail.
- **Placed right, never repaired**: N/A, nothing is placed on a map.

## Decisions

### D1. The reach is narrowed in promotion's pick, by a rule of the derivation (T01, T02; FR-014 to FR-016)

Promotion picks suites in `make hooks-changed`: by `karo-guard deps --own` (`rust/guard/src/suite_tools/deps/own.rs`), and by the list of suites that passed on
older tools (`hookrun.sh --owed`, S2882). T01 says which of the two woke each suite before it changes either. A file leaves the pick by a rule read from code, never by a list of names
(`HOOK_SUITES_RUN_BY_CHANGE.derived_from_code`). The key that validation goes by stays as it is, so what promotion leaves out still runs there once validation is on.

- Followed: a shared module wakes its direct readers alone (467 T38), and `doubt_runs_it`. S2882's second run stays for a suite whose guard's Rust did change.
- Each narrowing is held to a replay: the 20 promotions of that night, and the reds S3317 names (r785 to r801). A suite truly red there that the old pick ran is still picked.
- Turned down: picking by what a suite read when it was last green. That record is what counts a file read in passing.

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
- T07 only names a slow suite; T08 makes it a refusal, once the bar and the step are weighed. Where the step's reader refuses it, the task
  stops and the session asks the GM.
- Turned down: refusing at promotion, which the spec rules out.

### D5. One list holds every suite past the bar (T07, T08, T10 to T15; FR-010)

`tests/hooks/slow-suites.txt`: a line a suite, with its time and either `standing` or its reason answered against the four usual causes. A `standing` time only goes down;
the other is raised only with a new reason. A task that makes a suite fast takes its line out. It follows `git_starts_standing.txt`, which does this for tests that start git.
Whichever task first needs the list makes it; T07 adds the `standing` lines and keeps any reason already there.

### D6. How a suite is made fast, and what goes to Sonnet (T04 to T06, T09 to T15, S3276; FR-003 to FR-006)

1. The script times the suite line by line, and the largest cause goes first.
2. Each case is written into `cases.tsv` in the task's folder under `measurements/`: what it proves, and the Rust test that takes it over, or `stays`.
3. The case goes to Rust as values handed in, with no process started (`TESTS_DECIDE_ON_VALUES.no_process_started`). At least one real run stays in the shell.
4. A fault put into the guard on purpose turns a test red, for each group of cases moved.

The deciding, 1 and 2 with one case of each kind moved as the example, is on Opus. The moving of the other cases is a task of its own, marked mechanical, which the runner gives to
Sonnet (`QUESTIONS_ANSWERED_IN_PROPORTION.mechanical_task_marked`); one that meets a choice its map does not settle stops and says which.

## Tasks

The bar is the spec's 20 seconds (GUESS, FR-007).

| task | requirements | what will be seen when it is done | after | model |
|---|---|---|---|---|
| T01 What woke each suite in the night's 20 promotions, and the widest cause narrowed | FR-014, FR-015, FR-016 | a table of suite and waking file; the replay runs fewer suites and misses no true red | - | Opus |
| T02 The other causes narrowed, widest first | FR-015, FR-016; SC-007, SC-008 | the replay runs 20 suites or fewer on the average (GUESS), or says what truly needs more | T01 | Opus |
| T03 No suite's setup marks the run around it as run on other code | FR-017; SC-009 | `make hooks-test` run twice on one content runs no suite the second time that passed in the first | - | Sonnet |
| T04 `sync-with-main` made fast, the method and the timing script with it | FR-001, FR-003 to FR-006 | the suite within the bar or on D5's list; the script, and `cases.tsv` with no gap | - | Opus |
| S3276 `karo-gate.5` and `.6` made fast | FR-001, FR-003 to FR-006 | the same of both | - | Sonnet, by its kind |
| S3299 A suite's bound from its own green times | FR-012, FR-013; SC-006 | a suite made to hang is ended within two minutes; no green run of the log is lost | - | Sonnet, by its kind |
| T05 `parts.3`, `land-tooling` and `karo-guard` timed and mapped, their largest causes out | FR-001, FR-003 to FR-005 | three maps, an example moved in each | T04 | Opus |
| T06 The mapped cases of those three moved | FR-004 to FR-006; SC-001 | each of the three within the bar or on the list | T05 | Sonnet |
| T07 `make builder-checks` runs a changed guard's suite and names one past its bar | FR-007 to FR-010 | the bar weighed on the event log; the list written; a slow suite named and nothing refused | S3299 | Opus |
| T08 A suite past its bar, or not run, is refused at the hand-in | FR-008, FR-010; SC-004 | a suite slowed on purpose is red in the builder; the same change with no run is not handed in | T06, T07 | Sonnet |
| S2050 `make pace` names a suite whose time doubled in a week | FR-011; SC-005 | a week with one suite doubled names that suite alone | S3299 | Sonnet, by its kind |
| T09 The other suites ordered by cost and timed by the script; what slows many of them mended once | FR-002, FR-003 | the order, and three groups named; the shared causes gone from every suite | T05, S3276 | Opus |
| T10, T12, T14 The first, second and third group timed and mapped, largest causes out | FR-002 to FR-005 | as T05 | T09; T10; T12 | Opus |
| T11, T13, T15 The mapped cases of each group moved | FR-004 to FR-006; SC-002, SC-003 | every suite of the group within the bar or on the list with its reason | T10; T12; T14 | Sonnet |
| T16 Before and after, a week on | SC-001, SC-002, SC-004, SC-007, SC-008 | one page: the suites' times, the suites a promotion runs, refusals judged, misses | T02, T08, T15 | Opus |

- S3299, S2050 and S3276 come in as they stand, with their own text and a note in each that names this feature, its plan and the requirements it answers. S2050 waits on S3299. They run on Sonnet because the runner starts every small tooling task there. S3276 decides as well as moves, so a
  builder that stops on it hands it to one on Opus, by the same setting.
- T01 to T04, S3276 and S3299 can start side by side.
- A group of T09's is about ten suites (GUESS). Where the shared causes leave fewer past the bar, the third group (T14, T15) is withdrawn.
- S3300, S3316 and S3317 stay standalone tasks, as the spec says.

## How the estimate was reached

Read 2026-12-31 from the usage log, for the 24 hours before (`make task-time-turns-and-tokens SINCE=24h`, `make token-spend`); every sum on it is a GUESS.

| tasks | model | tokens, GUESS | by price, GUESS |
|---|---|---|---|
| T01, T02 | Opus | 15 and 8 M | 3.3 M |
| T04, T05, T07 | Opus | 20 M each | 8.7 M |
| T09, T10, T12, T14, T16 | Opus | 12, 15, 15, 15 and 8 M | 9.4 M |
| T03, T06, T08, T11, T13, T15 | Sonnet | 6, 10, 6, 10, 10 and 10 M | 3.8 M |
| S3299, S2050, S3276 | Sonnet | 8, 6 and 15 M | 2.1 M |
| all 19 | 10 on Opus, 9 on Sonnet | 148 M and 81 M | 27.3 M |

- **Tokens a task**: that day's middling and larger tasks took 5 to 17 M each, and the largest of 534's 53 M.
- **By price**: the day's builders used 1,066 M tokens, 202.5 M of them on Sonnet, which weighed 139.6 M by price. With Sonnet at half, a token on Opus weighs 0.145 and one on Sonnet 0.072.
- **With the session and the reviews**: the day's whole spend was 1.44 times its builders', so about 39 M.
- **In points**: a point went with 10.1 M in the middle of ten days, from 6.3 to 12.8 M. So about 4 points, 3 to 6 over that range. Told as 4 to 6, since
  repairs and tasks filed on the way are not in the table and count toward the price.
- **By part** (GUESS): running only what must run (T01 to T03) about 0.5 point; the six suites (T04 to T06, S3276) 1.1; the bound, the bar and the check (T07, T08, S3299, S2050) 0.6; the
  other suites and the last look (T09 to T16) 1.7.
