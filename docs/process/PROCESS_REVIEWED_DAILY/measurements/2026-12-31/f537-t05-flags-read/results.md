# Ten flags read by hand before the first run (537 T05, 2026-12-31)

**Decides**: which lines `make step-times` leaves out, and that its slow tails need a mend (F537.T18). It judges no run of the review: none had been made (F537.T19).

**Counted**: the days to 2026-12-30, by `make step-times` on develop's build. The log lines are those of 2026-12-28 to 30, by `steps.py`.

**Does a flag flip?** `make step-times DAYS=7` ends in `FLIPPED 0`, before and after the change below. It is the week that the limits were chosen on (F537.T02), so it proves nothing for another.

## Two lines that are no work

Both are now in `leave-out` of `.settings/step-times.json`. The days from 2026-12-24 were read anew: six rows went, no other changed, and 226 flags became 224.

- `watchdog:task-add:start` is logged from the start of the watchdog, hours before: 99,905 s on 2026-12-30, over a third of all step time that day (279,774 s). A second such day would have made it the flag that loses most.
- `check-tier:shared-fill` is written with the time at which the run's cache was opened (`rust/gate/crates/rustc/src/rustc/fill.rs`, `since`), so it holds every compile of the run, each a line of its own. The run that ended
  2026-12-29T11:38:22Z gave it 659 s with nothing asked of the cache, 453 s of them its first `build` line. It bore two flags.

## The ten flags that lose most

Read after that change. **3 right, 3 wrong, 4 not settled; the plan wanted 8 right.** The builder first said 4, 4 and 2; a second reader counted
the slow runs again by the program's own rule and corrected three verdicts (`read-by-another.md`). The counts below are that reader's.

| step, its flag | usual s | expected | is it far above what the work needs? |
|---|---|---|---|
| `check-tier:build`, tail | 0.083 | tens of seconds | wrong: 744 of 788 slow runs are within that size; the slowest compiled 5 to 64 crates |
| `builder-checks:build`, tail | 0.105 | tens of seconds | wrong: 617 of 674 within it. Of the 57 past it, seven, each of one crate, were at least half a wait for a place: 407 of 446 s in one |
| `rust:tool-build`, tail | 11.6 | some seconds | not settled: 111 of 207 slow runs took three times the size or more, but of the builds of 30 s or more 112 of 126 compiled ten units or more. 171 of the 207 had `no record of a green build`, which may be the slowness |
| `make:builder-checks`, tail | 2.15 | tens of seconds | not settled: 89 of 115 slow runs took over 60 s, but 70 of these were of more than two crates; 24 were at least half a wait for a place |
| `check-tier:run`, tail | 0.242 | tens of seconds | right: 505 s on 2026-12-30, held by one suite that failed after 327 s |
| `check-tier:suite`, tail | 5.65 | some seconds | right: 134 of 134 took three times the size or more; `stall-watchdog-hooks.sh` was red after some 325 s four times from 20:06 to 20:34Z, and has taken 2 to 11 s since |
| `make:quiet-job`, tail | 0.168 | no estimate | wrong: it takes as long as the job it is given |
| `promotion:run`, tail | 37.9 | no estimate | not settled: the slowest held large batches, one of 23 changed crates |
| `promotion:rust-changed`, tail | 28.4 | tens of seconds, for one or two crates | not settled: the same runs |
| `rust:slot-wait`, above | 7.62 | under 0.1 s | right: all of it is a wait for a place |

**The cause of the two wrong builds**: a run counts as slow at ten times the usual one. Where most runs have nothing to do, that line lies inside the time the real work should take. No value of `times` parts the two, so none was
changed: F537.T18. `make:quiet-job` is wrong for another reason: a command that runs what it is given has no time of its own. `leave-out` reaches timed lines alone and not calls, so it is in F537.T18 too.

**The flags against the estimate** are 61 of the 224. The ten of them that lose most stand 7 times the top of their size or more. Only their figures were read, not their logs.

## Ten unflagged steps with the most time, 2026-12-28 to 30

By `unflagged.py`, the two lines above left aside.

| step | usual s, by day | expected | slowness that no flag named? |
|---|---|---|---|
| `builder-done:end` | 7.8, 6.7, 3.0 | about 1 s | no: it was past the line and came down |
| `make:watchdog` | -, 9.8, 11,534 | none | no: it waits for as long as it is asked to |
| `test:rust/gate/crates/lane_flow` | 11.3, 7.4, 3.2 | about 1 s | no: it came down |
| `builder-done:write` | 1.4, 1.9, 0.9 | some tenths | no |
| `make:watchdog-stop` | -, 0.12, 0.09 | none | no: a few calls held a wait |
| `make:ttt` | -, 45.0, 13.7 | some tenths | yes: only one day had enough runs to judge; a second raises it |
| `promotion-fix:suite` | -, -, 25.6 | about 1 s | yes: the same |
| `make:hooks-test` | 22.5, 19.2, 11.7 | some seconds | partly: twice its size, under the line of three times |
| `make:passed-over` | 36.2, 64.1, 36.7 | none | yes: too few runs and no estimate |
| `builder-done:keep` | 1.2, 1.0, 0.3 | some tenths | no |

**What this cannot say**: whether a build of many crates is slow. The estimates are for one or two, and a line's time is not divided by its crates. `share.py`, the builder's own count, also keeps runs that the program leaves out for their load, and
so finds about twice as many slow ones; `own.py`, the second reader's, does not.

**Again**: `steps.py`, then `dist.py` and `share.py`; `make step-times TEXT=1` into the file that `ten.py` and `unflagged.py` name. The first 40 flags are in `flags.txt`.
