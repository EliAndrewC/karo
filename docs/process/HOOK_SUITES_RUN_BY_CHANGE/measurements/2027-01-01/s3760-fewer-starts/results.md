# S3760: fewer programs in one run of builder-checks and of its suite (2027-01-01)

Counted by the logger of 535 T43 (`cpulog.c`, preloaded, so a program named by its whole path is seen too; the shims of S3748 saw 3,123 of the same run), one run each.

| `tests/hooks/test-makefile-layout.sh` | programs | forks | git | cat | rm | mktemp | env |
|---|---|---|---|---|---|---|---|
| before | 4,385 | 4,174 | 800 | 400 | 299 | 218 | 565 |
| the recipe and its two scripts mended | 3,612 | 3,391 | 508 | 261 | 231 | 97 | 564 |
| the suite's worlds and stubs too | 2,448 | 2,534 | 383 | 94 | 146 | 97 | 137 |
| with two checks added (`look.sh`) | 2,478 | not counted | 392 | 95 | 149 | 97 | 140 |

The recipe's part is 773 programs over 24 runs of it, some 30 a run, each of which a builder's own run is spared too. Of the 800 git calls 358 were `git rev-parse --show-toplevel`: `$(TOOLS_AT)` is a question to git, written in the recipe wherever it starts a script.

Processor seconds, old and new by turns in two copies of the tree, load 23 to 25 on 22 cores:

| turn | old | new | old, by the clock | new, by the clock |
|---|---|---|---|---|
| 1 | 23.0 | 13.5 | 4.5 | 2.5 |
| 2 | 21.0 | 10.3 | 3.2 | 1.8 |
| 3 | 17.4 | 9.1 | 2.8 | 1.8 |

The suite's work is expected to take 4.7 processor seconds. What is left above it: 98 runs of make, each with a shell for the log of its goal, and the real `builder-green.sh` and `meets-staging.sh`, which the cases are about.

What `make builder-checks` judged of the suite, load taken out, is no lower: 1.6 s in one reading, where S3748 read 1.4 and 1.5. That correction is rough, and the bar of 2.55 s is held either way; the gain is claimed by the count and by the turns above alone.
