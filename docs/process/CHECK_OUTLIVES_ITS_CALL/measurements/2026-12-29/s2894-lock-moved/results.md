# The checks ended after a new dependency (2026-12-29, S2894)

`python3 -I ended.py 2026-12-28T20:00 2026-12-29T12:00 <the clone's git directory>/karo-events` (the events of those hours stand in the
clone before its move, `/diagram/.git/l7r-events`). It reads the event log and the builders' transcripts, and writes nothing.

| what lies between a run ended early and the next ask of it | runs |
|---|---|
| no edit of the code, a manifest edited before the run | 11 |
| `rust/Cargo.lock` seen modified, a manifest edited before the run | 2 |
| `rust/Cargo.lock` seen modified, an edit too | 1 |
| an edit, a manifest edited before the run | 30 |
| an edit, no manifest edited | 15 |

Of 1160 runs, 13 are the fault's: the first two rows. The one that was filed, 3490117 of tree `b3` (its worker 3490075), is in the second: the
builder's `git reset --hard` at 01:31:29Z left no lock file modified, it gave the crate a dependency at 01:32:21Z, the check began at 01:32:39Z, and
its `git status` at 01:35:12Z showed the lock file modified. The call was cut at about 01:35:30Z and the next ask, at 01:36:28Z, began a new run.
Its edit of `rust/gate/crates/rustc/CLAUDE.md` at 01:35:08Z is of a file that stood beside the code already.

Sound cases: of the 129 commits of `develop` from 2026-12-22 to 12-29 that change `rust/Cargo.lock`, each changes a `Cargo.toml` too, which stays code
(`git log --since=2026-12-22 --format=%h develop -- rust/Cargo.lock`, then the names each holds).

Bounds: only the runs whose lock file a `git status` showed are proved; the 11 are told by their circumstances. A shell command that may write counts
as an edit, so some of the 30 may be the fault's too. A run ended with its session asking no more is not counted.
