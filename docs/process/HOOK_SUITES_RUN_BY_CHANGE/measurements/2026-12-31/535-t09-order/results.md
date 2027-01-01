# The other suites ordered, and a launcher's start made cheaper (535 T09, 2026-12-31)

Every time here was taken on 22 cores at a load of 54 to 90; none is a calm machine's.

## The order

`order.py 2026-12-31T00:00:00Z 5` over the event log, 1.10 days: 48 of 93 suites are past 5 s by their least green run (`order.tsv`, dearest first). "Saved" is the hours
a day that go if the suite comes down to 5 s at the same load: its middle time, by the share of its least time past the bar, by its runs. It ranks; it promises nothing.

| group | tasks | suites | saved, h a day (GUESS) |
|---|---|---|---|
| first | T10, T11 | project-tools, karo-gate.13, make-only-hooks, finished-run-hooks, escalation-hooks, makefile-layout, karo-gate.20, review-gate, karo-gate.8, context-cap-hooks | 10.5 |
| second | T12, T13 | parts.2, clone-sync-hooks, coordinator-hooks, readme-hooks, guard-file-hooks, karo-gate.18, project-suites, guard-log, no-poll-hooks, karo-gate.17 | 4.9 |
| third | T14, T15 | state-sync, karo-gate.16, karo-hook, karo-gate.1, review-round-hooks, karo-gate.21, idle-tests-hooks, measure-hooks, main-tree-hooks, karo-gate.4 | 3.1 |
| again | its own task | karo-gate.5, karo-gate.6 | 7.0, before what S3276 cut |
| left | none | karo-gate.23, karo-gate.14, builder-confine-hooks, batching-hooks, set-down-hooks, feature-approval-hooks, builder-brief-hooks, gate-write-hooks, discard-hooks, no-branch-hooks, static-runs-hooks, pool-idle-hooks | 1.0 |

The last row is worth least for its points and is left on `slow-suites.txt`'s account (S3407 lists them); the plan's tasks B and C are not filed.

## What many share

**Not all were traced.** `make suite-lines` was started over the 44 suites past the bar that no earlier task had cut, three at a time; 21 had ended when this was written (`traced.txt`),
at 53 to 408 s each. In the first 15 of them, of 3,501 s: `jq` 415 s in 1,186 starts, more than any other program; the calls of each suite's own guard are most of the rest, each about 2 s with
the trace on. context-cap-hooks, coordinator-hooks and guard-log were red by a syntax error: `karo-guard.sh` was being edited as they ran it. Those that began after the last edit, seven shards of karo-gate among them, ran on the new launchers and were green.
So `jq` in the suites is the next shared cause to look at, and the groups' tasks trace their own suites again.

**The launcher's start** was taken apart beside them, one call traced five or seven times, the least of each line. Its four needless parts, now gone:

1. `names.toml` walked line by line five times a call, three files among them; now once a file, a `[` at a time.
2. Four `bash -n` and a detached refresh at each call while develop is ahead of its build; now one look at the refresh's lock.
3. Every gate crate's manifest read though a kept build runs; now only where a step reads the sources.
4. In a suites' run, the same sources written to the recorder and compared with git at every start; now once.

Processor milliseconds of one start (`cpu.py`, old and new by turns, 10 runs, each from a scratch copy read as promotion's tree is, the program itself some 30 of it):

| start | old: middle, least | new: middle, least | a second round: old, new, middle |
|---|---|---|---|
| gate | 402, 281 | 224, 142 | 295, 216 |
| gate, sources recorded | 404, 299 | 232, 147 | 305, 220 |
| guard | 332, 213 | 228, 144 | 216, 202 |

The rounds differ by the load more than by the code in the guard's row, so only the gate's gain, a quarter to a half, is taken as shown. The gain of whole suites is not timed.
Part 4 is not in these figures: the copies were no run's own tree.
