# The launcher's suite, shards 5 and 6, timed line by line and made shorter (S3276, 2026-12-31)

All of it on 2026-12-31, on 22 cores that other work kept busy; no figure is a calm machine's. "Old" is the two files as `develop` held them at 3a6486f47b.

## Where the time went

`make suite-lines`, each shard alone, all green.

| | `.5`, 184.9 s, load 46 at the end | `.6`, 212.3 s, load 65 at the end |
|---|---|---|
| launches of the launcher | 73 with no variable before them, 59.7 s; 26 through `env`, 15.9 s | 234 by `lgate`, 107 s; 39 by `said`, 5 s |
| refreshes of the tools | 33, 33.9 s | 36, 59 s |
| fixed sleeps of 3 s | 6, 6 s seen; the builds that waited on others 3 s each in their own lines | none |
| `sleep 0.05` loops | 233, 13.9 s | `sleep 0.02`, 100, 3 s |
| git: trees and commits of the fixture | little | 705, 18.4 s |

One launch with a build is some 40 processes, 0.5 to 0.7 s at a load of 60, and no line of it holds more than a sixth: there is no one thing in the launcher to mend.

## Before and after

One run of each, its processor seconds by bash's `time`; the wall seconds move with the load and are not to be compared by themselves.

| | old, wall s | old, processor s | new, wall s | new, processor s | checks |
|---|---|---|---|---|---|
| `.5` | 184.1 | 112.2 | 107.4 (65.4 in an earlier run with reds, so not a green one) | 58.7 | 275, and 275 |
| `.6` | 212.3, under trace | not read: the run was ended at its bound | 151.8 | 104.2 | 278, and 278 |

The new `.6` read here had its launches read once and its trees moved by one git process; the tables of section 12 and 13, asked of their functions, came after and were not timed.
Ten minutes is the most a task may spend on timing, and it was up. As handed in `.5` has 276 checks; `.6` has 270, its rows of two tables asked once each and not by three launches. Neither shard is within 20 s: both stay on `tests/hooks/slow-suites.txt`.

## Faults put in on purpose

Seven, in `build-slot-pool.sh`, `tool-command.sh` and `tool-source.sh`, all in at once, both shards run, and taken out again.

| fault | what went red |
|---|---|
| a build grows past a critical one that is short of a token | `critical grows first: an ordinary build starts, and does not grow` |
| a long build's first token does not give way | `short first: a long build takes no first token while a short one waits`, `gate first: ...` |
| a lowered memory limit takes no slot away | `limit 8: one wide slot, held: none taken` and two more |
| a manifest on no list counts for nothing | `tools refresh: rust/gate/Cargo.toml, on no list: built` |
| a task's command runs no lane code | `task-add runs lane code` and four more; `a lane edit, task-add, ...` through the launcher |
| a paperwork command left out of its table | `plan record-blocks 1 f lives in` |
| the word `off` for a lent place not heard | none: the word then reads as 10 s, longer than the case looks, before this change too; a check of the word itself was added after |

`cases.tsv` is the map: a row for each group of cases asked in another way, and the real launch that stays for it. `look.py <start>` prints the figures of this task's look.
