# Feature 536 - a new slow unit test is refused where it is written, as a failing test is

**Created**: 2026-12-31

**Status**: Draft

**Affects**: tooling

**Shape**: none (one check, made once)

**Approved**: the GM, 2026-12-31, "If you agree with me, then you can go ahead and file that feature as well"

**Input**: `request.md`, "The GM, 2026-12-31, about 10:35 AM ET (verbatim)"

## Why

The bars for a unit test's time, 10 and 100 ms, are a written rule that nothing enforces, and slow tests keep coming: of 1,333 tests that three days added, 122
outside an `e2e` module take 100 ms or more (S1638's count, 2026-12-31, not landed yet). The GM: "we should probably just treat that as if the test is failing."

## Scope

- **In**: Rust unit tests that a change adds or changes, at the builder's own checks (`make builder-checks`, `make rust-test`).
- **Out**: the shell suites, which are feature 535's.
- **Out**: making today's slow tests fast. S3073 does that for `lane_tier`; the list of Point 4 shows what is left.
- **Out**: a test that turns slow because other code changed. No builder is refused for it; the count of Point 4 shows it.
- **S1638 and S3073** are with builders now and finish as standalone tasks. S1638 names a slow new test and turns nothing red; this feature
  starts from its code once it lands.

## Point 1: a slow test is refused, as a failing one is

"writing a new test and then having it be slow, we probably need to just prevent from happening in the first place" (2026-12-31).
Changes `TESTS_DECIDE_ON_VALUES.slow_test_rewritten`.

- **FR-001**: A new or changed test that takes 100 ms or more turns the builder's own run red, unless the checklist of Point 3 stands signed beside
  it. A tagged reason alone does not pass it.
- **FR-002**: One that takes 10 ms or more, and less than 100, turns it red unless a tagged reason stands beside it: a comment in one
  fixed form, directly above the test, that says why it is slow. A tag with no reason counts as none.
- **FR-003**: The refusal names each such test, its time and its bar, all of them in one run, and prints what would pass it: the form of the tag, or the checklist.
- **FR-004**: A test is changed where the lines of its own function differ. One only moved, its lines the same, is not.
- **FR-005**: Promotion and validation refuse nothing for a test's time.

## Point 2: timed fairly, at little cost

A test timed beside others on a busy machine read up to 8.0 times too long (the 90th percentile at loads of 50 to 100, F491).

- **FR-006**: The first time is taken from the run made anyway. No unchanged test is timed for this check, and a test under its bar there costs nothing more.
- **FR-007**: No test is refused on that first time, however long. One past a bar is run again alone, after the crate's other tests have
  ended, up to three times (GUESS), stopping at the first time under the bar. The least time counts.
- **FR-008**: The machine's load is taken out of the lone time too, since other builders' work goes on beside it. A fixed piece of work, whose time on a calm machine is
  recorded, is timed just before and just after each lone run. Where it runs slower than its calm time, both bars rise by the same ratio, the larger of the two.
- **FR-009**: Where that ratio is over 3 (GUESS), or cannot be had, nobody is refused: the test is named with its time, and the run stays green if
  nothing else is wrong. Such tests are recorded, and Point 5 counts them.
- **FR-010**: What the check adds to a builder's run is measured and weighed under `BUILDER_STEP_WEIGHED` before it can turn a run red.

## Point 3: the checklist

"a checklist that basically kind of forces us to sign off on the idea that no, we can't do mocking here. No, there's no way to refactor the test to just
make it fast" (2026-12-31).

- **FR-011**: The checklist is these six lines, each answered in a few words in the comment above the test:
  1. Does it sleep?
  2. Does it start a program where a stand-in would do?
  3. Does it wait out a timeout?
  4. Does it use a number far larger than the case needs?
  5. Why will no stand-in do?
  6. Why will no smaller or simpler form of the test do?
- **FR-012**: The check asks that all six are answered; one left out or blank is refused, and so is a yes to any of the first four, which is a cause to mend.
  Whether an answer is true is for whoever writes or reviews the test.
- **FR-013**: The checklist is shown in the refusal and kept in one place. No page that every builder reads grows by it.

## Point 4: today's slow tests are listed, and their number only goes down

- **FR-014**: The first task lists every Rust unit test that takes 10 ms or more, timed alone as in Point 2, by crate and name, with the bar it is
  past. Those whose reason already stands in feature 491's lists (`specs/closed/features/491-fast-tests/kept-slow`) are left out.
- **FR-015**: The list has a count for each bar. A change that adds a row or raises a count is refused; a test made fast, removed, or passed by its tag or checklist loses its row.
- **FR-016**: The list excuses no change: a listed test that is changed is held to Point 1 as any other.
- **FR-017**: S972, which would move slow tests to a later stage, is closed as answered by this feature: the rule forbids the move, and a slow test is now stopped where it is written.

## Point 5: when the heavier step would be needed

The GM named an adversarial review by an agent as a later step, "if it turns out that our other procedures continue to fail". None of it is built here.

- **FR-018**: Thirty days (GUESS) after the refusal lands, the tests added since are counted once, outside `e2e` modules as S1638 counted: how many take 100 ms or more, signed or let
  through by FR-009. More than 2 in 100 (GUESS; 9 in 100 before) shows that this was not enough, and the review is then put to the GM with the figure.

## Success Criteria

- **SC-001** (FR-001 to FR-005, FR-011 to FR-013): tried at the builder's checks, a new test that sleeps for half again the upper bar is refused, still refused with a tag alone, and passes with the
  checklist signed; one that sleeps for three times the lower bar is refused, and passes with a tag. The same tests unchanged, or only moved, pass.
- **SC-002** (FR-006 to FR-009): a set of tests that take at most half the lower bar on a calm machine is run as new at a load of 50 or more, 20 times (GUESS): none is refused. On a calm machine the
  two sleeping tests of SC-001 are refused every time.
- **SC-003** (FR-010): the step's row holds the measured time that the check adds to a run, and its reader's verdict.
- **SC-004** (FR-014 to FR-017): the list stands with its two counts, a change that adds a row is refused, and S972 is closed.
- **SC-005** (FR-018): the count is a filed task with its date, and its result is recorded.

## Choices

- "Changed" tests are held as new ones are: the GM spoke of "writing a new test".
- The signed checklist and the tag stand in a comment above the test, not in a separate list, so that whoever changes the test sees them.
- `e2e` tests are not exempt: one that needs the real program says so on lines 2 and 5, and "no stand-in would do" is a no to line 2.
- A loaded machine errs toward letting a slow test through (FR-008, FR-009), never toward refusing a fast one.
- A listed test that is changed must be mended, tagged or signed (FR-016), though the builder did not make it slow.
- S1638 and S3073 stay outside, though the GM said "possibly move those tasks you mentioned into it": both are already being built.

## Review history
