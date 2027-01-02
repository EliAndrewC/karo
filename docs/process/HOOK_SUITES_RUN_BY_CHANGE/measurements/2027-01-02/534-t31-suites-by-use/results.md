# 534 T31: which guard suites an edit runs again, and the longest of them, 2027-01-02

## In short

1. **A six-line edit of `land_filing` would run 18 of the 95 suites and shards again, where 90 of 96 suites ran in 534 T25.** Six use it, and twelve keep no record of what they read.
2. **The record existed and was thrown away**: the tools' launchers run git on the repository themselves, which the recorder took for the suite reading it.
3. **Keeping it alone would have skipped suites wrongly.** Two holes stood behind it, both closed.
4. **The launcher's own suite, the longest, ran in 50 s with its cases in four parts, where it took 138 s in one**, at loads near 50 and about 60, one run each and not by turns.

No whole `make hooks-test` was run: the minute it should take on an ordinary batch is not shown here. 534 T34's practice run reads it.

## How it was counted

Each suite and shard was run once under the read recorder by `tests/hooks/hookrun.sh`, seven at a time, into a directory of its own (2027-01-02, 01:55 to 02:05 ET, load 42 to 75 on 22
processors). `look.sh` reads the traces that were kept: `TRACES=<directory> bash look.sh`; with no `TRACES` it reads the repository's own. An edit was also made for real and taken back
with 53 of the suites traced, and `karo-guard trace fresh` asked: of 52 that it held before, 3 were let go for six lines added to a file of `land_filing`.
It took 1.6 s over the 95 names.

| | suites and shards |
|---|---|
| use `land_filing`: `check-tool-signals`, `karo-gate.4`, `.6`, `.13`, `land-tooling`, `project-suites` | 6 |
| no record: 11 that read the repository through git, and `parts.3`, red then | 12 |
| held | 77 |

`parts.3` was red for 534 T28's change, mended on `develop` by fe31424c960.

## The two holes

- **A suite that started the guard by its path, or in a builder's tree, was tied to no source of it.** The launchers said what they ran on two of their ways to a build only. The recorder
  now notes each `karo-*` program as it starts, and `tests/hooks/suite-ties.sh` works out its sources.
  The files that work the ties out are in every record (added after this run), so mending one runs every suite again.
- **A suite that clears every `KARO_` variable switched the recorder off.** Eleven shards of `karo-gate` (`.12`, `.13`, `.14`, `.16` to `.19`, `.21` to `.23`, `.26`) were traced to 8 to
  10 files each: an edit of the launcher they test would have skipped them. Each now holds the launcher.

## Where the time goes

All 95 took 936 processor seconds. At eight at a time that is about 2 minutes of an unloaded machine if every one runs, and the longest suite is the floor of any run.

| suite | wall s, this run | processor s | should take, by `make expected-suites` |
|---|---|---|---|
| `karo-gate.6` | 182 | 76 | 8 |
| `karo-guard` | 138 | 43 | 65, in one part |
| `karo-gate.5` | 104 | 36 | 9 |
| `parts.3` | 77 | 57 | 0.4 |
| `karo-hook` | 76 | 30 | 6 |
| `karo-gate.20` | 66 | 28 | 13 |
| `sync-with-main` | 23 | 65 | - |
