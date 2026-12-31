# What the session proposed to the GM, 2026-12-30

The spec is written from this and from request.md; where they differ, request.md holds.

**Goal:** validation (the full check that moves `develop` to `main`) is back on, does no work it doesn't need to, and fixes a failed batch the way 533 does for promotion.

**Where it stands:** `main` last moved on December 21 and is about 16,600 commits behind. The last batch before you turned validation off, 118 changes, had run about 13.5 hours without finishing. Your outline is what I've followed; anything marked **(my pick)** is mine for you to change.

## How it should work
1. Validation takes everything on `develop` once, as one batch. Whatever lands later waits for the next one.
2. **Cheap automatic fixes run first, always, before any check.** They're scripts: no model, no builder. An expensive fixer runs only when a check shows it's needed. If a script can decide that, it does. A builder decides only when it takes judgment.
3. Then validation builds every tool and runs every crate's tests, plus lint, coverage and the other full checks. You decided the first two on December 23.
4. So a failure here is something no cheap fixer could mend. Nobody searches for the change that caused it. Simple problems, like splitting a long file, go to a low-effort Sonnet builder with a checklist. The rest go to one regular builder.
5. After a fix, only the checks it could have affected run again, and only on the parts it affected (one crate's tests, not all 88) wherever that saves a significant amount.
6. Once everything passes, the batch goes straight to `main`, and the fixes are merged back into `develop`.

## Reviews by a model: none at validation

- The whole-batch review is taken out, its code with it (the GM, 2026-12-30: "should simply eliminate"): the builders' own reviews replace it.
- The rule checks (`process-drift`) and the guard message review (`message-check`) leave validation: it neither runs them nor stops for
  them. What stands owed, 5,907 places and 154 messages, is written off as the starting point. The script that holds a guard message to
  its length stays.
- What they found before, read from the ledger and the transcripts kept, 2026-12-30: 218 rule checks ruled on 2,963 places, 555 of
  them (19%) DRIFTED; of 615 findings read, 465 asked for a fix of code and 150 of a document, and 70 named no effect. The places were not
  drawn at random (decisions being rewritten, guards among them) and some were checked twice, and nobody sorted them by how serious
  they were. Cost: about 5,800 weighted tokens a place, so about 34 M for all that is owed. Of 528 message reviews, 232 failed the message.
- After the switch of accounts, an audit by a random sample (S3160; the GM, 2026-12-30): 10 places, and if any is wrong 20 more. Its
  findings go to the GM, who decides whether an overhaul is filed as a feature of its own. It is no part of this one.

## The work, in order

This order was agreed on 2026-12-30, about 6 PM ET. Nothing of it starts before the GM's go-ahead, given after 10 PM that night at the earliest.

1. **The spec is written and reviewed**, and the price told: 4 to 8 points of the week, a rough guess.
2. **The lint fixer's wrapper is mended, and the model checks are taken out.** Clippy judges one build setup at a time, so it takes out an
   import that another setup's tests use. An import goes only where every setup says it is unused, so nothing is taken out and put back.
   S1108, the checks beginning again because the fixer changed a file, belongs here. The model checks: the section above.
3. **A practice run** of validation's scripted checks on a copy of `develop`, `main` not moved and no model review started, every step timed.
   It looks for tools rebuilt with nothing in them changed; slow steps a proper cache would make fast, and caches that miss when they
   should hit; checks repeated with nothing changed, or run whole where a part would do; steps that wait on each other for no reason;
   and what no longer works since the split, the drive's move or 533.
4. **The GM is shown what it found, and the rest is talked over with them then.** This is a stop: the steps below wait for it.
5. **What it found is mended, biggest first,** and the run repeated until it is clean.
6. **The new way of handling a failure is built** from 533's parts, which had fixed one real failure when this was written.
7. **It is turned on for one real batch**, watched, once the GM says so. It stays off until they do.
8. **The old search is removed and the documents updated.**

## What was done by hand on 2026-12-30, around the old process

At the GM's word `main` is moved once by hand, validation staying off: the automatic lint fixes, a promotion, then every tool built and every
crate's tests and hook suite run on that one `develop` commit. It moves only if those pass. Lint the fixer cannot mend, lines no test reaches and
the red scans do not hold it. Each step's time is kept for step 3. It says nothing of whether the old code of validation works, since it goes around it.

**How it went.** `main` was moved to 9a5a8ca1fa2 at 7:21 PM ET, 2026-12-30, and the lane then showed no hand-in waiting. On that commit the
tests of all 88 crates passed, and every hook suite; the step `guard-messages` was red for 194 wordings with no review, the review dropped above.

- Times: the lint fixer 51 min, one crate after another; the static steps 8 min, side by side; the hook suites 4 min; a second test run
  over kept results 13 s.
- Left, by `make static` on 676d2035fde (its output: karo-handoffs/static-2026-12-30.txt): about 660 lint findings in 421 files, 54 of them
  functions too long; 2,714 lines no test reaches; ten kinds of tree scan; one file past 1,000 lines (`.claude/workflows/close-out.js`); one page
  past 20,000 bytes (PLAN_REVIEWED_BEFORE_TICK/why.md); and the guard deps of claims-gate.sh, which leave out guardlog.sh.
- The lint fixer makes fixes that change what code does (`.last()` to `.next_back()`) or bring new findings (`must_use`): 3 tests were red, 2 by
  its fixes. S3163 took the good ones in, S3167 holds back two kinds. Step 2 asks which others can.
- Two tests were red once and green when run again, each under load or in a helper's environment: lane_tier's
  `a_failure_whose_cause_is_gone_charges_nobody_and_the_batch_is_promoted` and test-discard-hooks.sh's two on /tmp/desk-look.
- `make hooks-test` has no way yet to run without the message review: step 2 takes it out.

## Existing tasks
- About a dozen open standalone tasks look like they belong here, such as S1033, S1075, S1108, S1663, S1664, S1820 and S2253. I'd check each one first: some fix parts that step 7 removes, so they'd be closed instead.
- A few leftovers from the December 22 batch also need closing before the first real run.

## How we'll know it works
- **Time:** the full test and coverage run took about 6 minutes on the scratch copy this evening, so a clean batch should take well under an hour (a guess until the practice run).
- **Failures:** older whole-batch fixes took 24 minutes in the middle case, and all 278 landed. The new process should do no worse.
- **Waste:** the practice run shows no tool rebuilt and no check repeated without a reason.

## Cost

- 4 to 8 points of the week, a rough guess with no model reviews in it; the practice run gives a better number, told to the GM.
- The 2,800 or so lines that no test reaches are not in that price. The first batch goes through with them listed as known, new code still
  needs full coverage, and the list is worked down apart from this feature.
