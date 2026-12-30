**Price**: 2 to 4 points of the week, a rough guess, told 2026-12-30T20:27Z

# Implementation Plan: a red promotion is fixed whole by one builder

**Spec**: [spec.md](spec.md) | **Date**: 2026-12-30

## Summary

A red snapshot files one repair and promotion holds. The runner starts that repair's builder at `staging`'s tip, as it does today for a red of `develop`'s own. The
builder has one command, `make promotion-fix`: it runs promotion's checks in the builder's tree, and once all are green moves `develop` onto that tree and
merges `develop` into `staging`. The new path is in use after four small tasks. The search is deleted after that, and the documents follow.

No map or generator is touched, so there is no single-artifact target and no performance bookend.

## What is there today

**Reused**

- The snapshot, its checks, and the green path to `develop` (`lane_tier/src/snapshot.rs`, `early.rs`).
- A failed test run again alone and passed (`snapshot/asked.rs`, `left`).
- The repair entry of kind `integrate`, whose tree is handed out at `staging`'s tip; the runner's start, hold for memory and wake of its builder
  (`lane_dispatch/src/dispatch/builder/tier.rs`).
- The checks run in a tree by a command, and again where `develop` took code (`lane_tier/src/develop_fix.rs`, the nearest model).
- The merge into `staging` that leaves a conflict in the builder's tree and goes on when the command is run again
  (`land_hand_in/src/hand_in/fixup/merge.rs`, validation's fix-up; `take_main::merge_as`).

**New**: the entry's `why`, its brief and checklist, `make promotion-fix`, the hold on promotion while the entry is open, and the line at 45 minutes (GUESS).

**Goes**: `snapshot/red.rs` and `snapshot/red/` but for what the reused parts read; the waits, cuts and mends that serve ejected changes; and the
promotion of a red that `develop` has too (`red/shared.rs`), since such a red is now mended in the tree.

## Decisions

- **D1. The entry**: kind `integrate`, `why` `promotion`, `batch` `check-<n>`, no task and nothing ejected. It is read by the rule of
  `develop`'s own red (`repairs/staged.rs`, `is_main`), so no new kind of repair is made.
- **D2. One command**: `make promotion-fix MSG="<what was mended>"` is both the builder's check run and its hand-in. It commits the tree and runs each of
  `check-tier-checks`, and asks again what a snapshot is asked before its checks: whether a task id is doubled, and whether a feature is closed without
  what closing owes. Both are asked of the tree as it goes onto `develop`, D3's merge in it. A red, or a hold that stands, ends it, nothing moved;
  the builder mends and runs it again. What passed on unchanged code is answered by the greens
  already kept. `make builder-done` refuses this entry and names the command.
- **D3. The merge onto `develop` is made in the builder's tree**: `develop`'s tip is merged in there, then `develop` is moved to the result. A
  conflict is left for the builder. Where the merge brought code or was resolved by hand, the checks run again first. `fast_track::promote` is not
  used: it can put its merge on `staging` before `develop` moves, the wrong way round for FR-009.
- **D4. The entry is open until `staging` holds `develop`**, a conflict there included, and while it is open promotion's runner takes no snapshot. So the
  command stops no runner, and the next promotion starts by itself where `staging` holds more.
- **D5. The switch is a setting**, `red-promotion`, `builder` (the default) or `search`: `snapshot.rs` files D1's entry, or calls `red::red` as today. The old
  code would otherwise be refused as unused until T6, and going back needs no build. T6 deletes the setting with the search.
- **D6. The interface between T2 and T3**: T3 gives `staging::merged(fix, tree, develop) -> Result<Reply, String>`, which merges, answers the entry and frees
  the tree. The later of the two to be handed in adds the call.

## Rules Check

- Tests: each task brings its own; T4 extends the lane's flow test (`FLOW_TEST_EXTENDED_WITH_LANE`), and SC-003's cases are named by task below.
- A task that changes what a process rule says answers its hand-in's question with that rule's own line. T7 does the rest.
- T1 to T5 are each held under 100 lines of code, tests apart, so that a `**Small change.**` line can stand for the plan review. The sizes are GUESSES. T6
  deletes far more and has one review.

## Tasks

T5, the measurement SC-002 asks for first, starts at once, and T1, T2 and T3 are built side by side with it. T4 waits on T1, T2 and T3, and the new path is in use when it is on `develop`. T6 waits on T4, and T7 on T6.

### T1 - A red promotion's one repair has its entry, its brief and its checklist

- **Description**: Add the repair `why` `promotion` (D1), read as develop's own red is: open until answered, its tree handed out at staging's tip. Its brief says
  what is red, that the tree is the whole of staging, and that make promotion-fix checks and lands it. make builder-done refuses the entry and names that
  command. Write the builder's checklist, docs/instructions/builder/promotion-fix.md: it points to common.md, fix.md and what fits of fixup.md, and writes
  out only its own steps, FR-002, FR-003 (staging is taken once, over anything common.md or fix.md says of taking it), FR-005 to FR-009 and FR-011 (a
  wrong commit is reverted in the tree, its work filed again with make task-add, both named with the reason in MSG).
- **Files**: `rust/guard/shared/queue/src/builder_queue/repairs/staged.rs`; `rust/gate/crates/task_brief/src/builder_brief.rs`, `builder_brief/repair_lines.rs`;
  `rust/gate/crates/land_hand_in/src/hand_in/integrate.rs`; `docs/instructions/builder/promotion-fix.md`
- **Waits on**: nothing. **KIND**: mechanism/tooling
- **Proved by**: the entry open, then answered; the brief's text; the refusal of `make builder-done`.

**Mended.** T1: FR-003 is among the checklist's own steps, and overrides what `common.md` or `fix.md` says of taking `staging`.

### T2 - make promotion-fix runs promotion's checks and moves develop

- **Description**: Add the command make promotion-fix MSG= (D2, D3), modeled on develop_fix.rs. In the tree of a builder briefed for a promotion repair it commits
  the work and runs each of check-tier-checks, and asks again the holds on a doubled task id and a closing feature. A red, or a hold that stands, ends
  it, nothing moved, the output's place named. All green, it merges develop's tip in: a conflict is
  left in the tree, and the checks run again where the merge brought code or was resolved by hand. Then develop is moved by the swap, tried again where it was
  lost, with the lines a green promotion writes (moved, promoted), the direct route for blocking work and the tools' refresh. Refused in any other tree.
- **Files**: `rust/gate/crates/lane_tier/src/promotion_fix.rs`, `lib.rs`, `snapshot/questions.rs`, `snapshot/closes.rs` (to be asked from there);
  `rust/gate/crates/lane/src/lane/promotion_fix.rs`, `lane.rs`; `scripts/make/tiers.mk`;
  `rust/gate/crates/core/src/via_make.rs`
- **Waits on**: nothing. **KIND**: mechanism/tooling
- **Proved by**: a red moves nothing; a doubled task id, and a closing feature, each refused with every check green;
  a green moves `develop` with no snapshot run; a passed check is not run again on unchanged code; documents
  on `develop` taken with no check; code on `develop`, and a resolved conflict, checked again; a lost swap.

### T3 - A fixed promotion is merged from develop back into staging by its builder

- **Description**: Add the last step of make promotion-fix (D4, D6): develop is merged into staging by merge_as, as a fix-up's builder merges its batch. Clean, or
  staging holding it already, the repair is answered by its done line and the tree freed. In conflict, the files stay in the builder's tree, the repair stays
  open and the exit is 4; the builder resolves them, runs the same command again, and the resolution is committed as the merge with no check run. What landed on
  staging meanwhile stays there for the next promotion.
- **Files**: `rust/gate/crates/lane_tier/src/promotion_fix/staging.rs`; `rust/gate/crates/task_brief/src/builder_done/answered.rs`
- **Waits on**: nothing (D6). **KIND**: mechanism/tooling
- **Proved by**: a clean merge; a conflict, then its resolution by the second run; a hand-in made during the fix-up left on `staging`; the entry answered
  only once `staging` holds `develop`.

### T4 - A red snapshot starts the one builder in place of the search

- **Description**: The switch (D5). Where a snapshot's checks end red, or it is held for a doubled task id or a closing feature, one promotion repair is filed
  and its builder started through the runner's own dispatch; nothing is searched, probed or ejected. A test that failed once and passed when run again alone still counts
  as passed. While the repair is open no snapshot is taken, whatever lands on staging. At 45 minutes (GUESS) one line tells the coordinating session; a builder
  that ended without handing in is told as today, its tree kept for the next. A repair open from before the switch goes on by its own rules.
- **Files**: `rust/gate/crates/lane_tier/src/snapshot.rs`, `snapshot/whole.rs` (new); `rust/gate/crates/lane_flow/src/flow/tests/red_whole.rs` (new);
  `.settings/knobs.json`
- **Waits on**: T1, T2, T3. **KIND**: mechanism/tooling
- **Proved by**: the flow test, a red to `develop` and back into `staging`: the builder started on the newest `staging`; its fix; a commit taken out; a conflict on
  the way back; a hand-in left for the next promotion. The log shows no part run and no `eject` line. The 45-minute line is said once.

### T5 - Measure the time from a red promotion to its whole batch on develop

- **Description**: SC-002's before. From the lane's log since 2026-12-16, for each red promotion: the minutes from its first red run to the time develop held every
  change of the batch, a change taken out counted when its repair reached develop. Give the median, the 90th percentile, and how many are still not whole. The
  script stays beside prom.py and reads the new path's lines too, so that the first 20 red promotions after the switch are measured by the same command. Then
  set SC-002's target below the median, still a GUESS, by an amendment of the spec.
- **Files**: `specs/open/features/533-red-promotion-fixed-whole/whole.py` and `measurements/`
- **Waits on**: nothing. **KIND**: docs/tooling; compiles nothing
- **Proved by**: three red promotions followed by hand through the log, check-5045 among them, agreeing with the script.

### T6 - Take out promotion's search, its ejections and the repairs of them

- **Description**: Delete the setting red-promotion and what only its search value calls: the placing, probing, bisection and ejection under
  lane_tier's snapshot/red, the promotion of a
  red develop has too, and the waits, cuts and mends that serve changes ejected from promotion, with their tests. Follow the callers outward from
  promotion's red path and list in the plan section what is kept and who uses it: validation's own search, make develop-fix, the review's own path, and make
  lane-eject, which serves validation's open batch alone. None of it takes anything out of a promotion. An open repair of the old kinds is closed only where
  its change is already back or filed again; any other goes to the session, open. The compiler's unused-code
  warnings are the check that nothing is left.
- **Files**: `rust/gate/crates/lane_tier/src/snapshot/red.rs`, `snapshot/red/`, `snapshot/` (waits, unreverted, mended, carry, first, reverts, with their tests);
  `rust/gate/crates/lane_flow/src/flow/tests/` (the cases of promotion's search)
- **Waits on**: T4, on `develop`, and one red promotion mended by it. **KIND**: structural/tooling
- **Proved by**: the crates' suites and the flow tests green; no `attribute`, `probe` or `eject` line has a writer left on promotion's path.

**Mended.** T6, ejection by hand: `make lane-eject` serves validation's open batch alone, and nothing kept takes a change out of a promotion.

**Mended.** T6, old repairs: one is closed only where its change is already back or filed again, and any other goes to the session, open.

### T7 - The process decisions say that a red promotion is fixed whole

- **Description**: Amend what the process decisions say of promotion: RED_BATCH_SEARCH, EJECTED_COMMITS_ONE_REPAIR, RED_CHANGE_TAKEN_OFF_STAGING,
  RED_CHARGED_TO_ITS_CAUSE, LANE_CARRIED_PAST_A_STICK, DEPENDENT_WAITS_FOR_REPAIR, and weigh DEVELOP_KEEPS_TICKED_WORK. What they say of validation
  stays. State the new rule once, in the one that fits best or an ident of its own, with the GM's words. Then the crate guides, the question list
  promotion-red.md, and what a grep of docs for the removed names turns up.
- **Files**: `docs/process/<each decision named>/`; `docs/process/question-lists/promotion-red.md`; `rust/gate/crates/lane_tier/CLAUDE.md`,
  `rust/gate/crates/lane/CLAUDE.md`
- **Waits on**: T6. **KIND**: docs/tooling; compiles nothing
- **Proved by**: the decision format check, and `make stale-terms F=533`.

## After the tasks

At the twentieth red promotion after T4 the session runs T5's script and gives the GM both figures (SC-001, SC-002).

"Once we reach 94%, then we can talk about how close it is to being done" (observed 2026-12-30, method: the GM's words in `request.md`). The session then tells
the GM what is left and whether it can be finished in the time there is, and the GM decides what goes on. For that talk: with T4 on `develop` the new path is
in use, the old search switched off, and T6 and T7 are what is left.

**Mended.** After the tasks: the plan no longer decides that T6 and T7 can wait; the GM does, in that talk.
