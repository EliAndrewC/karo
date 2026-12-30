# 533: a red promotion is fixed whole, and nothing searches for the commit

**Approved**: the GM, 2026-12-30, "I would indeed like this filed as a feature"

**Status**: Started. The GM, 2026-12-30: "I think it is worth working now, so please start it." At 94% they are to be told how close it is to done, and whether
it can be completed in the time there is.

**Created**: 2026-12-30

**Affects**: tooling

**Input**: `request.md`, every section, which rule; `agreed.md`, the process as agreed and the measurements.

## Why

When promotion (`staging` to `develop`) goes red today, it runs parts of the set to find the change at fault, takes that change off `staging` and files a repair of it.
The GM: "we spend an awful lot of time just searching for the bad commit. Would it not be easier to just always, after the first failure, assign a
fix-up task for just the whole batch and then let it through after it passes?" Since 2026-12-16, 254 of 2,196 promotions were red. 75 of those took
two or more further runs, and 140 ended with nothing ejected (`agreed.md`).

## Scope

In: what promotion does from its first red until `develop` and `staging` agree again.

Out:

- A green promotion, which goes as today.
- Validation (`develop` to `main`), its fix-up and its own search, off since 2026-12-22: the GM's words are about promotion.
- Which checks promotion runs.

## Point 1: a red takes the whole of `staging`, once

The GM: "the fixer should always pull in the latest staging as the first thing it does"; and, against pulling as it goes, "more tasks arrive faster than we
can compile and iterate on fixing them, which would starve our promotion". On the red of 2026-12-30: better "if we had failed fast, spun up a fix-it task, and then
just had a builder get it working".

- **FR-001**: When a promotion is red, no part of its set is run to find which change caused it, and no change is ejected by the runner.
- **FR-002**: One fix-up builder starts at the red. It first takes the whole of `staging` as it then stands, commits never tested among it, into one tree, and
  runs promotion's checks on it itself. No run of the whole that nobody works beside comes before it.
- **FR-003**: `staging` is taken once for each red. What lands on it later waits for the next promotion, a merge conflict included, and no other promotion
  starts until this one ends. Hand-ins to `staging` go on meanwhile.
- FR-004: Withdrawn 2026-12-30 (a green rerun with no builder, the session's guess).

## Point 2: one builder gets the whole of it working

The GM: the fix-up "should, as part of its work, just run whatever checks in an efficient way where we're not rerunning things that already passed, unless the
underlying code changed that is relevant to that check".

- **FR-005**: The builder works in that tree and mends every red, whichever change brought it.
- **FR-006**: The builder runs promotion's own checks there. One that has passed runs again only where the code it rests on has changed since, by the memory of
  greens promotion already keeps. None is skipped for any other reason.

## Point 3: straight onto `develop`, then back into `staging`

The GM: "after running all of those checks, just merge directly onto develop without having to redo promotion"; "merge develop into staging, and then resolve
merge conflicts there, and then those resolved merge conflicts will get tested in the follow-up promotion".

- **FR-007**: Nothing reaches `develop` until every check promotion asks is green on the tree. It is then merged onto `develop` with no second promotion.
- **FR-008**: A conflict in that merge, which the GM expects never to see ("should always be a clean merge"), is resolved there by the builder.
- **FR-009**: `develop` is then merged into `staging`, and the builder resolves the conflicts there.
- **FR-010**: Where `staging` then holds anything `develop` lacks, new work or a resolved conflict, the next promotion begins.

## Point 4: a commit that is wrong is taken out by the builder

The GM: "we definitely don't want to simply m- have the unit tests pass for the broken thing. We want to eject the broken thing"; "it would be done as part of the
fix-up builder's checklist".

- **FR-011**: Where a commit is wrong in itself, and not merely red, the builder takes it out in its tree, files the task that does its work again, and names both,
  with its reason, in its hand-in. The checks then pass without it, and Point 3's merges carry the removal to both branches.
- **FR-012**: No other mechanism ejects a change from promotion.

## Point 5: the builder's checklist

The GM: "probably assembled from maybe a combination of other checklists", and "some of it is probably specific to what it is doing".

- **FR-013**: This builder has a checklist of its own. It points to what already stands (`docs/instructions/builder/common.md`, `fix.md`, and what fits of
  validation's `fixup.md`) and writes out only what is its own: FR-002, FR-005 to FR-009 and FR-011.

## Success Criteria

- **SC-001** (FR-001, FR-007, FR-012): Over the first 20 red promotions (GUESS), the lane's log shows no run of a part of a set, no change
  ejected by the runner, and no second promotion of a fixed tree.
- **SC-002** (FR-005, FR-006, FR-008, FR-013): Over the same 20, the middle time from a red to the whole failed batch on `develop` is at
  most half an hour (GUESS, a target). The "before", measured 2026-12-30 from the lane's log (`research.md` R1): over 258 red promotions
  since 2026-12-16 the middle time was 40.4 minutes and the 90th percentile 196.8, none still short of `develop` (observed 2026-12-30, method: `whole.py` over the lane's log). The first 20 after the switch are
  measured by the same command (`whole.py`), and both figures go to the GM either way.
- **SC-003** (FR-002, FR-003, FR-005, FR-009, FR-010, FR-011): Tests show each of: a builder started at the red, on the newest `staging`; its fix;
  a commit taken out; a conflict on the way back into `staging`; a hand-in during a fix-up, left for the next promotion.

## Choices

Ours, not the GM's words, each the simpler route:

- **A fix that does not come**: at 45 minutes (GUESS) the coordinating session is told. A builder that has ended without handing in is replaced by a new one in the
  same tree, its work kept. Nothing is ejected for lateness, no newer `staging` is taken, and `develop` waits.
- **`develop` moved during a fix-up**: filings of specs and records still go straight to `develop`, and the merge takes them with no check run again. Where
  code moved there, or a conflict was resolved in the merge, the checks resting on that code run again before `develop` moves.
- **A red `develop` has too** is mended in the same tree like any other (FR-005), with no separate repair of `develop`.
- **A test that fails once and passes when run again alone** still counts as passed, as today: that is no search.
- **Review**: none is added before `develop`, since the GM named none; validation judges the fix with the rest.
- **The code that goes**: promotion's search, its ejection and the repairs filed for its ejections, once the new path stands. What validation or an ejection asked
  for by hand also uses stays. The process decisions this changes are amended with it, in what they say of promotion: `RED_BATCH_SEARCH`,
  `EJECTED_COMMITS_ONE_REPAIR`, `RED_CHANGE_TAKEN_OFF_STAGING`, `RED_CHARGED_TO_ITS_CAUSE`, `LANE_CARRIED_PAST_A_STICK` and `DEPENDENT_WAITS_FOR_REPAIR`, with
  `DEVELOP_KEEPS_TICKED_WORK` to be weighed. This is a first list, from `grep -niE "eject" docs/process/*/CLAUDE.md`; the plan makes the full census, outward
  from promotion's red path in the code.

## Review history

- 2026-12-30, round 1: FAITHFUL, 2 mended (today's middle over all reds, since replaced in SC-002 by a "before" to be measured from the red to the whole batch on
  `develop`; the list of process decisions).
- 2026-12-30, the amendment at the work's start, round 1: FAITHFUL, 2 mended (`agreed.md`'s withdrawn guess; round 1's replaced mend).
- 2026-12-30, amendment by T05: SC-002 records the measured "before"; the target stays half an hour, a GUESS, below it.
