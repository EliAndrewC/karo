# What the 14.6 minutes of no known kind in the second coverage trial were (F538.T23, 2026-12-31)

**Method**: `split.py` (its output `split.txt`) reads the step lines of the builder's tree b2 in `/karo/.git/karo-events/` and its transcript, for the 13 runs that
compiled or tested between 2027-01-01T02:56Z and 04:14Z: 5 `rust-test`, 6 `rust-recheck`, 2 `builder-checks`. Each second is booked once:
a wait first, then compiling, then tests, then the shortest other step that holds it. Three kinds come out as the first count had them: 34.1 minutes
compiling (34.0), 9.6 testing (9.6), 0.6 waiting (0.6).

**Answer: no one thing. 11.6 of the 14.6 minutes are placed: 7.2 are named small steps around each compile and test, and 4.4 lie between or inside steps that
name nothing. The machine was slow and full.**

| what | minutes | does a record name it |
|---|---|---|
| The looks at the tree before and after the work: `times-back` 1.75, `times-kept` 1.14, `kept-read` 0.75, `unwired` 0.23, `slot-tell` 0.29, `reach-pick` 0.14 | 4.3 | a step line, but no kind |
| Starting and ending each `make`: `run-start` 0.69, `tool-start` 0.71, `run-keep` 0.36, `make-start` 0.03 | 1.8 | a step line, but no kind |
| `builder-checks`' own checks: `green-tree`, `process-idents`, `meets-staging`, `md-size` | 1.1 | a step line, but no kind |
| Inside `shared-build`, `shared-began` or `run` alone, steps that hold others | 1.2 | only the step around it |
| Between two steps, on no line at all | 3.25 | no |
| **Inside the runs' records** | **11.6** | |
| Not found | 3.0 | |

The 3.0 are the first count's 58.8 minutes less the 56.0 these runs' own records span, and rounding. They are not traced, and no likely cause is given: the
first count's bounds were not kept. By `split.txt` the calls around these runs hold 164 s before the first lines and 313 s after the last, 7.9 minutes, which is no match.

**The 3.25 on no line.** 1.5 of them come after the coverage tests end and before `times-kept`, in 5 runs. What stands there in the code (read, not timed) is the reading of
each crate's report for its untested lines (`missed` in `rust/gate/crates/rustc/src/rustc/cover.rs`) and the run's closing lines. One gap of 67.5 s,
03:46:36.5 to 03:47:44.0, is most of it; the other four are 3.4 to 9.3 s. The next are `slot-wait` to `build` (26 s in 4) and `times-back` to
`kept-read` (17 s in 5).

**Why small steps took minutes: they mostly waited, on a full machine.** In these runs `times-back` used 8.1 s of processor in 104.8 s, `times-kept` 6.5 in
68.5. The machine ran at a median of 0.55 GHz with a load of 36 to 168 on 22 processors. It did not stand still: from 03:45:50 to 03:48:15, around the 67.5 s gap, the memory sampler
has 21.5 of the 22 processors busy, as in the whole trial (21.7), and some task waited for a processor in 98 of those 145 s, for memory in 14 (`read-by-another.md`). That
these steps waited for a turn on a processor fits this, and is not shown for the steps themselves.

**One of the 13 runs did no work**: run 3071394, `rust-recheck`, 03:48:23 to 03:49:35. It compiled and tested nothing, all 79 s of it being of no kind. The run
before it had just ended green with the same crates; `history.md` was edited between the two starts. That the edit is why it ran again is a GUESS.

**What it does not show**: one trial, one builder, one evening under a power cap. The shares are not those of a machine at rest.

**What the records say now** (the code of F538.T23, 2027-01-01):

1. `make task-time` and `make where-time` have a kind for the steps of the first three rows, `the checks' own steps`: `own_step` in
   `rust/gate/crates/measure_where/src/measure/where_time/columns.rs`. `make ttt` and `make pace` go on telling each by its name.
2. A crate's coverage report read has a line, `cover-read`, where it takes as long as the run says a line from; `make ttt` names the short gaps beside it.
3. `rust-recheck`, 6 of the 13 runs, was in no row of the table of make targets, so its minutes stood under `other`. It is in the tests' row.

`make look-script SCRIPT=<this folder>/unnamed.py ARGS="<from> <to>"` counts it over the lines of every tree. 2027-01-01T02:56Z to 04:15Z, the builders' checks
(78 runs, 227.8 minutes): 19.2% of no kind by the old table, 5.2% by the new. From 00:00Z to 09:50Z (1,006 runs, 1,194 minutes): 13.3% and 3.7%.
What is left is the steps that only hold others, and the gaps between two steps.
