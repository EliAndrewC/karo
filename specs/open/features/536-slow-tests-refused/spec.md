# Feature 536 - a new slow unit test is refused where it is written, as a failing test is

**Created**: 2026-12-31

**Status**: Draft

**Affects**: tooling

**Shape**: none (one check, made once)

**Approved**: the GM, 2026-12-31, "If you agree with me, then you can go ahead and file that feature as well"

**Input**: `request.md`, "The GM, 2026-12-31, about 10:35 AM ET (verbatim)"

## Why

The bars for a unit test's time, 10 and 100 ms, are a written rule that nothing enforces, and slow tests keep coming: of 1,333 tests that three days added, 122
outside an `e2e` module take 100 ms or more (S1638's count, 2026-12-31, one reading of each test at a load of 28; its results file,
`docs/process/TESTS_DECIDE_ON_VALUES/measurements/2026-12-31/new-slow-tests/results.md`, lands with S1638). The GM: "we should probably just treat that as if the test is failing."

## Scope

- **In**: Rust unit tests, those in `e2e` modules among them, that a change adds or changes, at the builder's own checks (`make builder-checks`, `make rust-test`).
- **Out**: the shell suites, which are feature 535's.
- **Out**: making today's slow tests fast. S3073 does that for `lane_tier`; the list of Point 4 shows what is left.
- **Out**: a test that turns slow because other code changed. No builder is refused for it; the list of Point 4, timed again, shows it.
- **Out**: S972, whether slow tests run at a later stage, which stays open for the GM's ruling.
- **S1638 and S3073** are with builders now and finish as standalone tasks. S1638 names a slow new test and refuses one only from 500 ms, at `make builder-checks`; this feature
  starts from its code once it lands.

## Point 1: a slow test is refused, as a failing one is

"writing a new test and then having it be slow, we probably need to just prevent from happening in the first place" (2026-12-31).
Changes `TESTS_DECIDE_ON_VALUES.slow_test_rewritten`.

- **FR-001**: A new or changed test that takes 100 ms or more turns the builder's own run red, but for FR-016, unless the checklist of Point 3 stands
  signed beside it, and the test keeps to the time that the checklist's line 7 gives (FR-012). A tagged reason alone does not pass it.
- **FR-002**: One that takes 10 ms or more, and less than 100, turns it red but for FR-016, unless a tagged reason stands beside it: a comment in one
  fixed form, directly above the test, that says why it is slow. A tag with no reason counts as none.
- **FR-003**: The refusal names each such test, its time and its bar, all of them in one run, and prints what would pass it: the form of the tag, or the checklist.
- **FR-004**: A test is changed where the lines of its own function differ. One only moved, its lines the same, is not.
- **FR-005**: Promotion and validation refuse nothing for a test's time.

## Point 2: timed fairly, at little cost

A test timed beside others on a busy machine read up to 8.0 times too long (the 90th percentile at loads of 50 to 100, F491).

- **FR-006**: The first time is taken from the run made anyway. No unchanged test is timed for this check, and a test under its bar there costs nothing more.
- **FR-007**: No test is refused on that first time, however long. One past a bar is run again alone, after the crate's other tests have
  ended, up to three times (GUESS), stopping at the first time under the bar. The least time counts.
  A lone run past ten times (GUESS) the raised upper bar, and for a listed test also past twice its row's raised time, is stopped there and not
  repeated. For a signed test it is ten times its own bar (FR-012), raised too, where that is longer.
- **FR-008**: The machine's load is taken out of the lone time too, since other builders' work goes on beside it. A fixed piece of work, whose time on a calm machine is
  recorded, is timed just before and just after each lone run. Where it runs slower than its calm time, both bars, and a signed test's own bar (FR-012), rise by the same ratio, the larger of the two.
- **FR-009**: Part of that ratio is the processor's own slowness, which draws the loop and the test out alike; the rest is waiting for other work. The **waiting** is the ratio over
  that of the loop's processor time alone, the larger of the two loops'. Where the waiting is over 3 (GUESS), a test is refused only if its lone time is over twice (GUESS) its bar as raised by the ratio. Where
  the ratio cannot be had, only if it is over ten times (GUESS) its bar. Any other is named with its time, recorded, and counted by Point 5.
- **FR-010**: What the check adds to a builder's run is measured and weighed under `BUILDER_STEP_WEIGHED` before it can turn a run red.

## Point 3: the checklist

"a checklist that basically kind of forces us to sign off on the idea that no, we can't do mocking here. No, there's no way to refactor the test to just
make it fast" (2026-12-31).

- **FR-011**: The checklist is these seven lines, each answered in a few words in the comment above the test:
  1. Does it sleep where a clock handed in would do?
  2. Does it start a program where a stand-in would do?
  3. Does it wait out a timeout where a shorter one, or a handed-in clock, would do?
  4. Does it use a number far larger than the case needs?
  5. Why will no stand-in do?
  6. Why will no smaller or simpler form of the test do?
  7. What must it do at the least to show what it proves, and what does that come to? Counted, not taken from its time

  Line 7 is there since the GM said, of a target for a test's time: "That kind of target should come from a first-principles "what is being tested"
  estimate on a per-test basis" (2026-12-31). Its answer opens with a time in ms or s, then a comma and the counts that give it:
  `7. 40 ms, 2,000 rows parsed at 20 us each`. It is estimated from what the test proves, the way of `docs/process/question-lists/expected-times.md`,
  and not from the time the test takes. No check can see whether the writer had already read that time, so the line says it, and whoever reviews the test judges it.
- **FR-012**: The check asks that all seven are answered; one left out or blank is refused, and so is a yes to any of the first four, which is a cause to mend.
  An answer to line 7 with no time or no counts is refused like a blank one.
  Whether an answer is true is for whoever writes or reviews the test.
  - **Line 7's time is a target, not a remark.** A signed test is timed as any other (FR-006 to FR-009), against a bar of its own: 3 times (GUESS, the margin
    of feature 535's plan D7) the time on its line 7, and never under the lower bar of 10 ms. Where it is over by those rules, it is refused.
  - That refusal says both times, the expected and the one it took. What passes it is a faster test, or a count that had left out something the test must
    do; never a count raised because the test is slow.
  - No one number of seconds is set for all tests, and the two bars of 10 and 100 ms stay as they are.
- **FR-013**: The checklist is shown in the refusal and kept in one place. No page that every builder reads grows by it.

## Point 4: today's slow tests are listed, and their number only goes down

- **FR-014**: A task lists every Rust unit test, those in `e2e` modules among them, that takes 10 ms or more, timed alone as in Point 2, by crate
  and name, with its time and the bar it is past. Those of 10 ms or more and less than 100 whose reason already stands in feature 491's lists
  (`specs/closed/features/491-fast-tests/kept-slow`) are listed too, marked as having a reason, and are left out of the counts.
- **FR-015**: The list has a count for each bar. A change that adds a row or raises a count is refused; a test made fast, removed, or passed by its tag or
  checklist loses its row. The list is timed again by the same command on FR-018's day. A test found slow then, with no tag or signed
  checklist that passes it, is added with that date, the one way a row is added, and the growth is reported with FR-018's figure.
- **FR-016**: A listed test that is changed is named, not refused, unless the change made it slower: it passes a bar it was not past before, or its lone
  time is over twice (GUESS) the time its row holds, that time raised by FR-008's ratio as the bars are. Where the waiting (FR-009) is over 3 or the ratio cannot be had, a
  listed test is named only. Otherwise Point 1 holds a listed test that the change made slower.

## Point 5: when the heavier step would be needed

The GM named an adversarial review by an agent as a later step, "if it turns out that our other procedures continue to fail". None of it is built here.

- **FR-018**: Thirty days (GUESS) after the refusal lands, the tests added since are counted once, outside `e2e` modules as S1638 counted: how many take 100 ms or more, signed or let
  through by FR-009. The count is made by S1638's script at a like load. More than 2 in 100 (GUESS; 9 in 100 before, one reading of each test at a load of 28) shows that this was not enough, and the review is then put to the GM with the figure.

## Success Criteria

- **SC-001** (FR-001 to FR-005, FR-011 to FR-013): tried at the builder's checks, a new test whose work cannot be made smaller, and takes half again the upper bar, is refused, still refused with a tag alone, and passes with the
  checklist signed, its line 7 giving a time that the test keeps to; one signed with a yes to line 1, or with no time or no counts on line 7, is refused. So is
  one signed that takes clearly over 3 times the time on its line 7, and the refusal says both times. One whose work takes three times the lower bar is refused, and passes with a tag. The same tests unchanged, or only moved, pass.
- **SC-002** (FR-006 to FR-009): a set of tests that take at most half the lower bar on a calm machine is run as new at a load of 50 or more, 20 times (GUESS): none is refused. On a calm machine the
  two slow tests of SC-001 are refused every time. A new test, not signed, that runs past ten times the raised upper bar is stopped there, is not run again, and is refused.
- **SC-003** (FR-010): the step's row holds the measured time that the check adds to a run, and its reader's verdict.
- **SC-004** (FR-014 to FR-016): the list stands with its two counts, the tests marked as having a reason in it and in neither count; a change that adds a row is
  refused; a listed test changed but no slower is named and passes, on a loaded machine too; and one that the change made slower is refused, unless
  its tag or signed checklist passes it, or is named only where the waiting is over 3 or the ratio cannot be had.
- **SC-005** (FR-015, FR-018): the count and the list's second timing are a filed task with its date, and their results are recorded; the second timing adds no
  test that its tag or signed checklist passes.

## Choices

- A test that a change makes slow is held as a new one is; one that was slow before is not.
- The signed checklist and the tag stand in a comment above the test, not in a separate list, so that whoever changes the test sees them.
- `e2e` tests are not exempt: one that needs the real program says so on lines 2 and 5, and "no stand-in would do" is a no to line 2.
- A loaded machine errs toward letting a slow test through (FR-008, FR-009), never toward refusing a fast one; a test not on the
  list that is far past its bar is refused there too.
- S1638 and S3073 stay outside, though the GM said "possibly move those tasks you mentioned into it": both are already being built.

## Review history

- 2026-12-31, round 1: CHANGES REQUIRED, 6 items (listed tests named not refused; two checklist lines reworded; loaded machine still refuses; list timed
  again later; kept rows past 100 listed; S972 left to the GM), and 2 mended, applied.
- 2026-12-31, round 2: CHANGES REQUIRED, 2 items (row's time raised by load; feature 491's reasoned tests listed), and 2 mended, applied.
- 2026-12-31, round 3: FAITHFUL, 2 mended (whom Point 1 holds said; load choice spares listed tests).
- 2026-12-31, the plan, round 1: CHANGES REQUIRED, 4 items (S1638's standing refusal kept; rows added by T05 alone; listed test's rule in D1; FR-014's "first" dropped), applied.
- 2026-12-31, the plan, round 2: FAITHFUL.
- 2027-01-01, the checklist's seventh line, round 1: FAITHFUL, 4 mended (T08's row in the task table; T08 in the Summary; T08 outside the price; a signed
  test's bar rises too).
