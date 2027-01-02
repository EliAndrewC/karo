# Do 4 compiler places hold under builds already running? (S2244, 2027-01-02T04:30Z to 05:03Z)

**No before this task: 8 ran on for 28 s after the limit fell. Now yes: 4 within 2 s.**

`load.sh` keeps five cargo builds going on a private pool of 10 places (8 of them an ordinary build's), lowers the limit from 10 GiB to 8 under
them for 45 s, and raises it again. `read.py` reads its looks, two a second. The compiles are a stub that sleeps a second and then
compiles a crate of one function, so the run weighs nothing; it says how many places are used and nothing of memory.

| compiles at once | before (`before.txt`, commit 1ba16f323e5) | after (`after.txt`) |
|---|---|---|
| limit 10 GiB | 8 | 8 |
| 0 to 10 s after it fell to 8 | 8, at most 8 | 4, at most 8 |
| 10 to 20 s | 8, at most 8 | 4, at most 4 |
| 20 to 45 s | 4, at most 8 | 3, at most 4 |
| last look with over 4 | 28 s | 1 s |
| limit 10 GiB again | 8 | 8, at most 8 in the first 10 s |

The figures are middles of the looks. Before, the count fell only as whole builds ended. Each line is one run.

A first form, kept in no file, gave back only the places numbered past the count: 7 ran for 20 s, since builds kept what they had grown by
within the count while other builds' first places stood past it. So a build now gives back all it grew by while any place past the count is held.
The bound is 4, or one for each build under way where those are more: a build's first place is never taken.

## The Rust broker, which the crates' builds use

The same five workspaces, stub and limits, by a test written for it and not kept: five threads, each taking a first place, joining the pool and running cargo
with the wrapper that gives way (`after-rust.txt`, 2027-01-02; the limit lowered for 35 s).

| compiles at once | the Rust broker, after |
|---|---|
| limit 10 GiB | 8 |
| 0 to 10 s after it fell to 8 | 5, at most 8 |
| 10 to 35 s | 5, at most 5 |
| limit 10 GiB again | 8 |

It held at 5, not 4: all five builds were under way the whole time, and each keeps its first place. Its old code was not run under this load.

## Why 10 to 14 compilers ran on 2026-12-22, 00:46Z to 03:09Z

The count was raised by an exported variable then, and a count set by hand stands whatever the limit. Seen: the coordinator's dispatch script
with `export L7R_BUILD_TOKENS=12` at 03:11:54Z, and a wait line of 23:54Z naming "all 8 of the 12". INFERRED: that each build of the window had
it. Since commit 0c081e57d24 (2026-12-23) the count is a recorded setting, which the limit scales.
