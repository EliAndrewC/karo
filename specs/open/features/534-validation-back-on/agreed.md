# What the session proposed to the GM, 2026-12-30

The spec is written from this and from request.md; where they differ, request.md holds. The reviews by a model are not agreed:
they are settled with the GM before the first real run.

**Goal:** validation (the full check that moves `develop` to `main`) is back on, does no work it doesn't need to, and fixes a failed batch the way 533 does for promotion.

**Where it stands:** `main` last moved on December 21 and is about 16,600 commits behind. The last batch before you turned validation off, 118 changes, had run about 13.5 hours without finishing. Your outline is what I've followed; anything marked **(my pick)** is mine for you to change.

## How it should work
1. Validation takes everything on `develop` once, as one batch. Whatever lands later waits for the next one.
2. **Cheap automatic fixes run first, always, before any check.** They're scripts: no model, no builder. An expensive fixer runs only when a check shows it's needed. If a script can decide that, it does. A builder decides only when it takes judgment.
3. Then validation builds every tool and runs every crate's tests, plus lint, coverage and the other full checks. You decided the first two on December 23.
4. So a failure here is something no cheap fixer could mend. Nobody searches for the change that caused it. Simple problems, like splitting a long file, go to a low-effort Sonnet builder with a checklist. The rest go to one regular builder.
5. After a fix, only the checks it could have affected run again, and only on the parts it affected (one crate's tests, not all 88) wherever that saves a significant amount.
6. Once everything passes, the batch goes straight to `main`, and the fixes are merged back into `develop`.

## Reviews by a model: none until we've agreed on them
- **Neither the practice run nor the first real run starts a review.** Today validation stays on hold, so nothing can start one by accident.
- **As built, the old process would stop on a large backlog:** 5,907 places where our code or documents cite a rule and need a check that they still match it, and 154 guard messages nobody has reviewed. My rough guess for the first is 3 to 5 points of the week.
- **A third kind reads a whole batch's changes.** Each builder's own review replaces it now, and the practice run has to confirm it can't start. About 2,480 finished pieces of work are waiting for validation.
- **What I'd do (my pick):** write the backlog off as a starting point instead of reviewing it, then check only what changes afterward, and only if a small trial meets your bars (something serious in 5% of reviews, or edge cases in 20%).
- **We settle this together before the first real run.**

## The work, in order
1. **Clear the easy problems from `develop`.** This has started: a full check on a scratch copy, and five Sonnet tasks for the long files. Automatic lint fixes come next.
2. **Fix the lint fixer.** Clippy checks one build setup at a time, so it can remove an import that tests need in another. Today we undo the whole fix when that breaks the build. Instead, an import should be removed only when *every* setup says it's unused, so nothing is taken out and put back. S1108, where the fixer's own edits made the checks start over, belongs here too.
3. **Do a practice run.** Run validation's scripted checks on a copy of `develop`, with moving `main` and every model review switched off, and time every step. This is where we look for what you expect to find:
   - tools rebuilt when nothing in them changed
   - slow steps that a proper cache would make fast, and caches that miss when they should hit
   - tests or checks repeated with nothing changed
   - steps that wait on each other for no reason
   - anything built for validation that no longer works after the split, the drive move or 533
4. **Fix what the practice run shows, biggest first,** then repeat it until it's clean.
5. **Build the new way of handling a failure,** reusing 533's parts. This waits until 533 has fixed a few real failures.
6. **Turn it on** for one real batch, with me watching, once we've settled the reviews and you say so. Then leave it on.
7. **Remove the old search and update the documents.**

## Existing tasks
- About a dozen open standalone tasks look like they belong here, such as S1033, S1075, S1108, S1663, S1664, S1820 and S2253. I'd check each one first: some fix parts that step 7 removes, so they'd be closed instead.
- A few leftovers from the December 22 batch also need closing before the first real run.

## How we'll know it works
- **Time:** the full test and coverage run took about 6 minutes on the scratch copy this evening, so a clean batch should take well under an hour (a guess until the practice run).
- **Failures:** older whole-batch fixes took 24 minutes in the middle case, and all 278 landed. The new process should do no worse.
- **Waste:** the practice run shows no tool rebuilt and no check repeated without a reason.

## Cost and timing
- My rough guess is 4 to 8 points of the week. The practice run will give a better number, and I'll tell you before going past it.
- Steps 1 and 2 are cheap enough for tonight. The rest starts after you switch accounts at 10 PM.
- That price has no model reviews in it.
- Covering the 2,800 or so lines that no test reaches isn't in that price. It's the one token-heavy part. **(My pick:)** the first batch goes through with those lines listed as known, new code still needs full coverage, and we work the list down separately.

