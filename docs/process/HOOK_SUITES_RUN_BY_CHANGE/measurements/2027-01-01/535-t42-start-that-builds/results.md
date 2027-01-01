# What a start of the gate's launcher costs when it builds, and when it does not (535 T42, 2027-01-01)

At 3a74be08d99, 22 cores. The start is that of `karo-gate.8`'s fixture (`fixture.sh <tree> <folder>`), and for one that stores its build too, `karo-gate.13`'s (`fixture-store.sh`).
The processes were listed by `cpulog.c` of `../535-t43-named/`; the time is `cpu.py`'s of `../../2026-12-31/535-t09-order/`.

## Old and new by turns

15 runs each, 19:40:50Z to 19:41:06Z, load 20 to 28. The power limit stood at 17.5 W for most of it (21.6 W at the mean, speed 1.12 GHz), so the two sides compare and the milliseconds alone do not.

| start | programs, old | new | processes, old | new | middle ms, old | new | least ms, old | new |
|---|---|---|---|---|---|---|---|---|
| builds nothing | 8 | 7 | 6 | 5 | 35 | 31 | 29 | 25 |
| builds | 46 | 24 | 55 | 28 | 169 | 95 | 127 | 75 |
| builds and stores | 104 | 63 | 143 | 89 | 377 | 228 | 326 | 208 |
| the fixture's program alone | | | | | 6 | | 4 | |

The programs counted are two of the fixture's own start and three or four of its stand-in cargo; each `rm` counts twice here, since this container puts a guard before it.

An earlier round at a load near 42, before the store's part was done: 572 to 326 ms for a start that builds, 133 to 118 for one that does not.

## Where it went

No one step was large: some fifty small programs at 4 to 25 ms each. What went:

1. The build's id: ten programs (`git` three times, `sed`, `cut`, `wc`, a `git hash-object` a file) are two asks of `git`.
2. The manifests looked for by two `find`s, twice a build, are one each; the listed sources are compared by the shell.
3. A file edited in the ordinary way was handed to `find`, `stat` and `awk` to see whether it had been put back; its two times, which the walk prints, say so.
4. Two `mktemp`, `env`, `cmp`, `mkdir` of a folder that stood, `cat` of an empty file, `rm` of files not there.
5. `build-slot.sh` and its pool, 76 KB, read twice.
6. The store's key read a second time after each build, some twenty programs over every source, where neither the sources nor what the key reads beside them had been written.
7. `sort`, which here starts a thread a core: 27 ms for 300 names, 14 with one.

## The suites

Processor seconds, one run at a time of each side, three suites beside each other, all green; the new side before the store's part.

| suite | old | new | after the store's part |
|---|---|---|---|
| karo-gate.8 | 23.1, 18.7, 12.7 | 15.8, 6.1, 14.4 | 16.4 |
| karo-gate.13 | 63.6 | 64.7 | 52.4 |
| project-tools | 26.8 | 36.0 | not run |

One run differs from the next by up to three times, so no gain of a suite is shown by these; the counts of programs are what is sure. `karo-gate.8` and `karo-gate.13` hold new cases in the last column. `review-gate` was not run: its starts build nothing, so they gain little.

**Not timed**: the task's ten minutes of trials were spent.

## The rate

`expected-rates.tsv` had 0.05 for a start through a launcher, a GUESS. It is 0.059 now: the least of the three runs (0.0612, 0.0594, 0.0628) that `../s3610-rates/rates.txt` holds, by the same script, minutes and power limit as the other rates.
They are of the guard's launcher in the real tree. The gate's in a fixture reads 25 ms at the least here, at a lower power limit and with a stand-in for its program, so it does not stand for a real start. A try at the gate's in this tree with no build handed to it read 125 to 378 ms: a builder's tree compares its sources.
With 0.059, 71 of 96 suites are past their bars where 73 were: `agent-model-hooks` and `karo-gate.10` come within by the rate alone, and nothing of theirs got faster. The four suites of this task stay past.

`look.py <start>` prints the figures of this task's look.
