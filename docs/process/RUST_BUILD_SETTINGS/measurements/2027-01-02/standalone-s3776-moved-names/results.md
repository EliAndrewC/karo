# Why a builder's first test build found nothing to go on (S3776, 2027-01-02)

**Answer**: cargo's name for the test program had moved, not the state been swept. Cargo makes a crate's name (`-C metadata`) from its dependencies'
names too, so a line added to one `Cargo.toml` renames every crate above it, and the compiler looks for its kept state under the new name.
With a fixed name for test programs such a compile takes 16 to 41% less processor time where a manifest alone changed, 10 and 14% over two real moves of `develop`.

## Why nothing was found

`look.js` over every builder's tree and event log, 2026-12-30 to 2027-01-02T04:15Z, a task's first compile of each test program:

| what stood before | first compiles | seconds |
|---|---:|---:|
| the same program under another name | 787 | 28,490 |
| the same name, and cargo found nothing (a sweep, a heal, a killed build: not told apart) | 36 | 1,708 |
| nothing, in the log since 2026-12-25 | 357 | 6,378 |
| a build cargo knew (a file, a crate below or a profile had changed) | 1,180 | 33,993 |

`Cargo.lock` was changed by 33 commits in those hours. The moved names cost 140 of 100 of what the same crates' other first compiles did: some 8,100 s, in seconds of single compiles,
which overlap. So a longer 6 h in the sweep could save little.

## What a fixed name saves

A clone, the test programs of `karo_gate_plan` and `karo_gate_rustc`, one target directory for each way, `wrap.sh` as the compiler's wrapper and
`move.sh` a commit. Processor seconds (user and system) of the two, the machine shared (load 27 to 44 on 22 places), each once:

| the change | as cargo names them | test programs fixed | every crate of ours fixed |
|---|---:|---:|---:|
| `32217a63491`, a manifest and code far below | 48 and 62 | 43 and 56 | 37 and 48 |
| `707ebdb1847`, the `rustc` crate's own manifest and code | 16 and 63 | 16 and 52 | 16 and 53 |
| a dependency added to the `rustc` crate, nothing else | 55 | 32 | 32 |
| a dependency added to `karo_os`, far below, nothing else | 53 and 68 | 44 and 53 | 28 and 38 |

From nothing they take 55 and 61. Where a crate below is renamed, whatever names a thing of it is compiled again, which only the last column saves; that
one renames libraries in the shared cache for every tree: S3792.

## Limits

- One run of each, under other builders' load. The 10% of the first row is near what such a run differs by; the 41% and 22% are not.
- The day's share moves much: 114, 118 and 140 on the three days from 2026-12-30.
- 191 compiles said `ProfileConfigurationChanged` to 2027-01-01T15:30Z; since then the log has single lines, 3 by 2027-01-02T05:30Z, so they have stopped.

Again: `node look.js 2026-12-30 2027-01-02T04:15`.
