# Implementation Plan: a new slow unit test is refused in its builder's own test run

**Spec**: [spec.md](spec.md) | **Date**: 2026-12-31

**Estimate**: about 1 point of the week (GUESS; the sum is at the end)

**Price**: 1 to 1.5 points, told 2026-12-31T19:01Z (a GUESS; the sum is at the end)

## Summary

Five tasks, one after another, each of use by itself. S1638 names a slow new test after a green run of its crate, and refuses one from 500 ms at
`make builder-checks` (observed 2026-12-31, method: its code read in its builder's tree, not yet handed in). T01 makes its timing fair, and T02 makes it refuse from the GM's two bars. T03 lists today's slow tests, and T04 holds a changed test and the list to that list. T05 counts, thirty
days on. T07, added the same day, comes before T02: it mends how T01's loop learns its least time. T08, added 2027-01-01, comes after T02: it adds the checklist's seventh line and holds a signed test to it. Today's slow tests are made fast elsewhere: `lane_tier`'s by S3073, and those of the last three days by a task that S1638 files.

No map or generator is touched, so there is no single-artifact target and no performance bookend.

## Rules Check

- **Grounding bookends**: N/A, nothing asserted about the world changes.
- **The GM's setting**: N/A, no setting detail.
- **Placed right, never repaired**: N/A, nothing is placed on a map.

## Decisions

### D1 The load is divided out of each lone time (T01 to T05; FR-006 to FR-009, FR-016)

**Figures.** measured 2026-12-31 (S1638's results page); the two bars are the GM's ruling, the sizes chosen here are GUESSES.

Only a test past a bar in the run made anyway, and new or changed (D2), is timed again: alone, in a process of its own, once the crate's tests are green. A fixed loop of
some 20 ms (GUESS) is timed in the gate's own process just before and just after. Its time over its calm time, the larger of the two and never under 1, is the **ratio**.

The test's time divided by the ratio is its **calm time**. Holding that against 10 and 100 ms is the same as raising both bars by the ratio, and it is the one figure
that the check, the list and the count all use.

| the waiting: the ratio over the loop's own processor ratio, the larger of the two loops' | a run is over where its calm time is |
|---|---|
| up to 3 | at its bar or more |
| over 3 | over twice its bar |
| no ratio can be had: no calm time is recorded for this machine and build | over ten times its bar, nothing divided |

A listed test is over only where its calm time passes a bar that its row was not past, or is over twice its row's time. Where the waiting is over 3 or the ratio cannot be had, it
is named only (FR-016).

- Up to three runs, ending at the first that is not over; a test is refused only where every run was. One let through by the lower two rows is named, and written
  on the run's `test` line in the event log, which T05 reads.
- A run is stopped at ten times the upper bar as raised (for a listed test, at twice its row's raised time where that is longer; for a signed
  one, at ten times its own bar as raised where that is longer, D3), counts as over, and is the last.
- S1638's refusal from 500 ms at `make builder-checks` stays until T02, now held against the calm time and never on a first time; all else is only named. T01 confirms this against S1638 as it landed.
- S1638's `SURE`, a first time of 1 s taken as it stands, goes: FR-007 refuses nothing on a first time. So does its passing over of `e2e` modules.
- The loop shows a busy processor, not a slow start of a program. So the tests that T01 tries at a load of 50 or more include some that read files and start
  programs; if one of them would be refused, the fixed work is given a program's start too.
- `make test-times` times a test alone already, best of three, with no regard to load. It takes this timer, so that there is one.
- The loop's least time is learned from four batches of loops, each 6 hours (GUESS) or more after the last, so that they do not all meet one load (T07). Until the
  fourth, the table's last row holds.
- Turned down: the machine's load average as the ratio, which says nothing of the moment the test ran.

### D2 New or changed is read from the test's own lines (T01, T02, T04; FR-004)

**Figures.** measured 2026-12-31 (S1638's results page); the two bars are the GM's ruling, the sizes chosen here are GUESSES.

S1638 reads the names of the functions that a change adds. T01 compares the function's own lines, indentation aside, with those the crate had where the change began:
the same lines anywhere, and the test is only moved; the name with other lines, and it is changed; no such name, and it is new. A test is also only moved, not new, where the
same lines of its function are among the tests that the change takes out of any crate, so that splitting a crate refuses none of its old tests. Git is asked only where a test is past a bar.

- Left out, as S1638 leaves it out: a test that a macro writes, which has no lines of its own. T01 counts those of 10 ms or more; past 1 in 100 of such tests
  (GUESS), a task is filed for them.
- Until T04, a changed test is named and not refused: with no list, nothing tells whether the change made it slow. New tests are refused at the two bars from T02 on.

### D3 The tag and the checklist are two forms of one comment (T02, T04, T08; FR-001 to FR-003, FR-011 to FR-013)

**Figures.** measured 2026-12-31 (S1638's results page); the two bars are the GM's ruling, the sizes chosen here are GUESSES.

Directly above the test and its attributes. The tag passes a test under 100 ms; the checklist passes any that keeps to the time on its line 7.

```
// SLOW: <why>
```
```
// SLOW, SIGNED:
// 1. no, <a few words>
// ... to 4, each `no, `; then 5 and 6, each in a few words
// 7. 40 ms, 2,000 rows parsed at 20 us each
```

- Lines 1 to 4 open with `no` or `yes`; a yes is refused, and so is a line with neither, as not answered (our choice).
- Line 7 (T08) opens with a number and `ms` or `s`, then a comma and the counts, which hold at least one number (our choice); any other answer is refused as not
  answered. The check does not add the counts up. The question as printed says that the time is counted from what the test proves and not taken from its time; the reviewer judges
  whether it was, since a check cannot see it.
- A signed test's bar in D1's table is its own: 3 times (GUESS, the margin of 535 plan D7) the time on its line 7, or 10 ms where that is more. A first time under
  it costs nothing more; one past it is timed alone as D1 says. The refusal gives the expected time and the calm time, and says what passes it: a faster test, or a count
  that had left out something the test must do, never a count raised because the test is slow.
- The seven questions stand in one text file beside the check, printed by the refusal. The card of `TESTS_DECIDE_ON_VALUES` names the file and does not repeat it.
- S1638 lets a test pass, whatever its time, by a row in `F491/kept-slow/`. For a new test the tag or the checklist replaces that, since the spec wants the reason beside the test; those
  lists take no new rows.

### D4 It is red from the GM's two bars, where S1638 is red from 500 ms alone (T02, T04; FR-001, FR-005, FR-010)

**Figures.** measured 2026-12-31 (S1638's results page); the two bars are the GM's ruling, the sizes chosen here are GUESSES.

It answers red under `make builder-checks` and `make rust-test` alone, by the list S1638 uses (`git_starts::BUILDERS`), and names every such test of a crate at
once. Promotion and validation never ask. A refused run is not kept as green.

- **An earlier decision changed.** S1638 turned down a refusal at 100 ms, since at a load of 60 to 80 the least of three lone runs still put 142 of 507 sound tests past it, and
  refuses from 500 ms. The GM has since asked for one ("treat that as if the test is failing"), and D1 takes out the load that was the ground. T02 replaces `slow_new_test_named` with the refusal, in `slow_test_rewritten`,
  and says so in the history.
- **`BUILDER_STEP_WEIGHED` followed.** T01 measures what the timing adds to a run while it refuses only from 500 ms. T02 writes that in the step's row and has the
  `builder-step-check` verdict in its own tree before it is handed in. If the step is refused, T02 stops, and the session is told.

### D5 The list is one file, its counts reckoned from its rows (T03, T04, T05; FR-014 to FR-016)

**Figures.** measured 2026-12-31 (S1638's results page); the two bars are the GM's ruling, the sizes chosen here are GUESSES.

`docs/process/TESTS_DECIDE_ON_VALUES/slow-tests.tsv`: crate, test, calm time, bar, whether feature 491 holds its reason, and the date it was found. It stands outside the
crates, so that a row taken out makes no crate's tests run again. `make test-times LIST=1` writes it, for T03 and again for T05: each crate's tests one at a time once, then
those of 10 ms or more as in D1. A test whose waiting is over 3 in each run is taken again later, never written from such a reading.

- The counts are of rows with no reason marked: those of 10 ms or more, and of these those of 100 ms or more. They are reckoned when asked, not stored: a stored
  number would conflict between any two changes that each take a row out. Counted so, a test brought from 300 to 50 ms raises neither.
- A change that adds a row or raises a count is refused in `make builder-checks`, whether or not it touches Rust. The one exception is T05's timing on
  FR-018's day, whose new rows bear its date; the check lets no other change add a row.
- A row follows a test that is only moved. A builder's run names each row that its change has made needless (the test fast by its calm time, removed, or
  passed by its comment) with the one command that takes them all out. T05's timing takes out any left.
- Two changes to the list are merged by crate and test, as `git_starts_standing.txt` is (`UNFINISHED_CARRY_LANDS_NOTHING.keyed_files_by_key`).
- Turned down: using S1638's `slow.tsv`, which holds three days' tests by one reading at a load of 28.

## Tasks

**Figures.** measured 2026-12-31 (S1638's results page); the two bars are the GM's ruling, the sizes chosen here are GUESSES.

| task | requirements | what will be seen when it is done | after |
|---|---|---|---|
| T01 A slow new or changed test is timed fairly; red from 500 ms alone, as S1638 left it | FR-004, FR-006 to FR-009; the measuring of FR-010 | 20 runs at a load of 50 or more name no test that takes half the lower bar or less; the time added to a run is on a results page | S1638 |
| T07 The loop's least time is learned from moments apart | FR-008, FR-009 | a least learned while builders work, within 1.1 times (GUESS) of the lowest known | T01 |
| T02 A slow new test is refused, unless tagged or signed | FR-001 to FR-003, FR-005, FR-010 to FR-013; SC-001 to SC-003 for new tests | SC-001's new tests, tried at `make builder-checks`: refused, refused with a tag alone at the upper bar, passed when signed; the step's row with its verdict | T01, T07 |
| T08 The checklist's seventh line says what the test should take, and a signed test is held to it | FR-001, FR-007, FR-011 and FR-012 for line 7; SC-001's cases of line 7 | a signed test with no time or no counts on line 7 is refused; one clearly over 3 times its line 7 is refused, and both times are told; one that keeps to it passes | T02 |
| T03 Today's slow tests are listed | FR-014; SC-004's list | the file, and its two counts printed by one command | T01 |
| T04 A changed test is held too, and the list only shrinks | FR-001, FR-002 and FR-004 for changed tests; FR-015, FR-016; the rest of SC-001 and SC-004 | a listed test made slower is refused, and one no slower is named; a row added is refused | T02, T03 |
| T05 Thirty days on: the count, and the list timed again | FR-015, FR-018; SC-005 | the share of tests added since that take 100 ms or more, beside the 9 in 100 before, told to the GM where it is over 2 in 100; the list's growth | T02, T04; not before its date |

Moved out 2026-12-31 on the GM's word: T05 is now standalone S3453, and SC-005 rests on it.

- T02 and T03 can be built side by side.
- T05 is filed for 2027-02-03, on the GUESS that T02 lands by 2027-01-04. T02's hand-in sets it to thirty days after the landing if that is another day.
- T05 counts with S1638's `new-tests.sh` at a load near 28, one reading of each test. The heavier review is not built, whatever it finds: it is put to the GM.

## The price

All GUESSES, reckoned from the usage log (`make task-time-turns-and-tokens SINCE=48h`, read 2026-12-31) and the rates in feature 534's plan.

| task | builder's model | tokens, millions |
|---|---|---|
| T01 | the session's (Opus) | 16 |
| T02 | the session's (Opus) | 16 |
| T03 | the session's (Opus) | 12 |
| T04 | the session's (Opus) | 14 |
| T05 | Sonnet, as a plain measurement | 8 |

- Tooling tasks of the same kind (`mechanism`) took mostly 11 to 17 M each in those two days, a few 24 to 41 M. T01 and T02 are put at the upper end, T05 below it.
- T07 was added later and is not in the sums here: some 8 M (GUESS), the session's model. T08 was added later too and is not in the sums here.
- Together 66 M. By price, tokens weigh 0.143 of their count: 9.4 M. The session's part and the subagents' bring that to 1.64 times: 15.5 M. T05 on Sonnet costs
  about half as much a token, which takes off under 1 M.
- **About 1 point of the week** (GUESS): 15 repairs of 2026-12-31 took 27.6 M tokens and about 0.4 points, by the coordinating session's figures, not measured again here,
  so 66 M is 66 / 27.6 x 0.4 = 0.96; the usage-log rates above, at 10.3 M by price a point, give 1.5.
- T03's timing costs machine time and few tokens: about 13,400 tests (observed 2026-12-31, method: `git grep` of `#[test]`), an hour or two (GUESS).
