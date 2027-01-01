# `task_brief`: a builder briefed, picked and handed in

A file's head comment says how it works and why. The rules both sides share - the scheduling policy, the hold and the run
list on disk - are the guard's: `rust/guard/shared/queue/` and `rust/guard/shared/lane/src/pool_hold/`. Under `src/`:

| open | for |
|---|---|
| `builder_brief.rs` | `make builder-brief`: what refuses a brief, the tree taken, the block printed |
| `builder_queue.rs` | `make queue`, `builder-next` |
| `builder_queue/waits_by_kind.rs` | `make queue`'s waits by the kind the number gives a task |
| `pool_hold.rs` | `make pool-hold`, `pool-pause`, `pool-resume` |
| `pool_hold/run.rs` | `make pool-run`, the run list; `run/carried.rs`, a refused task kept on the next list |
| `pool_hold/designate.rs` | `make designate`, the only work handed out while usage is short |
| `pool_hold/goals.rs` | `make goals`, the goals the GM set and the check of them when the work runs out |
| `pool_hold/run/prioritize.rs` | `make prioritize` |
| `pool_hold/run/order.rs` | the order of the priority's list: the GM's own, the removals of refused steps, the rest by number |
| `builder_done.rs` | `make builder-done`'s commit, its task branch and the tree's release; the rest of the hand-in is `land_hand_in` |

In `src/builder_brief/`:

- What refuses a brief: `departure.rs` (not the policy's pick), `built.rs` (its line names evidence it is built), `waits.rs` (ticked, unlined or
  not yet on `develop`), `alive.rs` (its tree's builder still at work).
- `offered.rs`: which of the ranking a brief would take. The brief, `make builder-next` and the lane's watchdog share it.
- The block's lines: `coverage_list.rs` (a coverage task's unreached lines, carried to today), `checks_line.rs`, `tools.rs` (a measurement's), `procedure.rs` (a task's `[procedure: ...]`, its three
  parts), `handoffs.rs`, `arbiter.rs` (a ruling's tooling fix).
- A lane repair: `repair_of.rs`, `by_repair.rs`, `repair_lines.rs`, `traced.rs`.

In `src/builder_queue/`: `waits_on.rs` (a builder's `WAITS=`, written in its task's own file), `waits.rs`, `in_flight.rs` (the
count of builders at work). In `src/pool_hold/`: `in_tree.rs`, a task held while its builder works.

In `src/builder_done/`:

- `found.rs`: the arguments, and the tree the tasks hold; `repair_held.rs` where a repair's tree is held as its task.
- `delta.rs`: what the hand-in reads for in its own diff.
- `also.rs`: `ALSO=`. `withdrawn.rs`: `ALREADY_BUILT=`. `waiting.rs`: `WAITS=`. `answered.rs`: a repair's or a fix-up's end.
- `trailer.rs`, `agents.rs`, `parts.rs`: the co-author line, the notice of a new agent type, the timing lines.
- `doors.rs`: each question put to git or the pool, which a test answers with plain values.

A new test of the hand-in starts no git: write it as `builder_done/tests/bare.rs` does. `builder_done/tests/e2e.rs` holds those on real git.
`src/tree_tests/` tests the pool's trees as a brief and a hand-in move them.
