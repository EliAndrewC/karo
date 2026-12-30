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

Each task's section stands in its own file, `tasks/F533.T01.md` to `tasks/F533.T07.md`.

## After the tasks

At the twentieth red promotion after T4 the session runs T5's script and gives the GM both figures (SC-001, SC-002).

"Once we reach 94%, then we can talk about how close it is to being done" (observed 2026-12-30, method: the GM's words in `request.md`). The session then tells
the GM what is left and whether it can be finished in the time there is, and the GM decides what goes on. For that talk: with T4 on `develop` the new path is
in use, the old search switched off, and T6 and T7 are what is left.

**Mended.** After the tasks: the plan no longer decides that T6 and T7 can wait; the GM does, in that talk.
