# Why builds wait minutes for a first compiler place, and a grown place given back (S2124, 2026-12-31)

**The waits**, by `waits.py <from> <to>`, from the `slot-wait` lines of the event log. "Beside" is half the wait or more beside another tree's
build steps of over 60 CPU seconds in all; tool builds, whose lines hold no CPU, are not seen, so it is a lower bound.

| day (UTC) | waits | seconds | of 60 s or more | of them beside a wide build | over 300 s | promotion's builds, seconds for each CPU second, median |
|---|---|---|---|---|---|---|
| 12-29 | 671 | 30,754 | 154 | 116 | 17 | 0.37 |
| 12-30 | 121 | 2,016 | 9 | 9 | 0 | 0.2 |
| 12-31, to 23:40 | 522 | 15,005 | 68 | 48 | 3 | 0.3 |

**One wait**: S3319's, 15:52:57Z to 16:02:09Z, 13 places. The marks (`holds.jsonl`) name nine first places given meanwhile: eight critical or extra
ones, and a common one only at its end. A refresh of the shared tools had begun at 15:52:00Z.

**The trial**, `trial.sh <tree>`: the shell's broker with a real cargo, a pool of 5 with 3 common places. A build of 16 crates starts, and 4 s later a
build of one of them. Once each, at a load of about 37 to 44 on 22 cores:

| code | the small build waited | then built | the wide one built |
|---|---|---|---|
| before | 39.5 s | 3.3 s | 44.0 s |
| after | 5.9 s | 11.9 s | 40.8 s |

One run each, so the wide build's 3 s are no gain shown. The small one was done at 17.8 s against 42.8.

**Not known**: the effect with the checks' own broker on the live machine, which only its use can give: the `looks` trigger of S2124 reads it.
