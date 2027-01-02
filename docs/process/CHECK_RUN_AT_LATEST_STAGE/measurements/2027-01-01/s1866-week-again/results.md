# The small changes of a week again, and the largest step left (S1866, 2027-01-01)

**Answer**: a change under ten code lines took 11.3 minutes at the median from the take of its tree to its hand-in, against 21.6 before S1831's
follow-ups: about half, and nearly four times the GM's aim of about three. The largest step is `make builder-checks`, 26% of all the time, and within it the
compile; of that, the largest part is the test program of the crate the change is in. In 48 of 112 cases its first compile starts from nothing.

Counted: every hand-in of the pool's log with a commit, 2026-12-26T06:00Z (S1836, the last of the five, landed at 05:40Z) to 2027-01-02T04:15Z: 1,919, of
which 186 changed 1 to 9 lines of Rust or shell outside tests, all timed. Lines as S1831 counted them: the larger of added and taken out.
S1831's count is `hand_ins.py` beside this, rewritten to ask git once; over S1831's own hours it gives the same 30 changes, 29 timed, 21.6 minutes.

## How long they took

| hand-ins of (UTC day) | under 10 lines | median, min | ninth tenth | under 50 lines | median, min |
|---|---:|---:|---:|---:|---:|
| S1831's hours, 12-25 | 29 | 21.6 | 41.3 | 98 | 22.7 |
| **the week** | **186** | **11.3** | **29.3** | **708** | **13.6** |
| 12-26, from 06Z | 40 | 15.1 | 49.4 | 151 | 18.7 |
| 12-27 | 10 | 21.3 | 31.2 | 35 | 20.1 |
| 12-28 | 43 | 11.2 | 28.6 | 182 | 13.7 |
| 12-29 | 16 | 9.2 | 26.2 | 72 | 10.8 |
| 12-30 | 10 | 2.4 | 5.8 | 31 | 4.3 |
| 12-31 | 21 | 9.2 | 21.3 | 63 | 10.0 |
| 01-01 | 39 | 11.0 | 31.2 | 149 | 12.8 |
| 01-02, to 04:15Z | 7 | 5.5 | 11.4 | 25 | 9.1 |

- The aim was met for one day, 12-30, by ten changes. Against the 67 after it, their `make builder-checks` took 28 s at the median and not 104, and reading and other calls 6 s and not 64. Why was not settled: ten are few.
- `make how-sure` on the 29 and the 186, 10% mattering: BETTER, by 3.1 to 14.1 minutes, 19 times in 20. Without the longest of each side (86 and 190 minutes) the picture is the same: they are 12% and 6% of their sums.
- Three read by hand, commit and times: S3484 (3 lines, 3.2 min), S3509 (2, 3.6) and S3251 (the log's 5.0 min, `make standard-change` 298 s).
- What the five follow-ups each took off is not told apart: much else landed in the same week.

## Where the time goes

`model.py` over the builders' transcripts, all 186 found. Each second is counted once, and the parts add up to the log's own 964 s a change.

| step | median, s | mean, s | share |
|---|---:|---:|---:|
| `make builder-checks` | 172 | 246 | 26% |
| reading and other calls | 73 | 204 | 21% |
| the model, after its first edit | 75 | 132 | 14% |
| waiting on a run sent to the background | 0 | 58 | 6% |
| `make rust-test` | 0 | 58 | 6% |
| the model, before its first edit | 46 | 53 | 5% |
| `make guard-messages` | 0 | 51 | 5% |
| `make decide` and the wait for a review | 11 | 62 | 6% |
| `make builder-done` | 14 | 25 | 3% |
| the tree taken, to the first line | 16 | 18 | 2% |
| the rest, each under 3% | | 57 | 6% |

- From 2026-12-30 (77 changes, 776 s at the mean) reading and other calls are more at the mean, 201 s against 151, but not at the median, 37 against 67. One task,
  S3462, took 190 minutes of waits and its own scripts and lifts that mean alone. In the middle half of those changes by their whole time the checks lead: 140 s against 110.
- `make standard-change TASKS=` over 163 of the standalone ones agrees: checks 198 s at the middle run, the next step 69.
- The first edit is found by pattern, so the model's two rows may trade a little.

## Inside the checks

`steps.py`, the event log, mean seconds a task of the 165 standalone ones: in `make builder-checks`, compiling 84.7 of 190, `check process-idents` 24.1 (1.5 since 12-30),
no step named 22.6, the wait for a compiler place 21.8, the tests themselves 7.9; `make rust-test` compiles 42.8 more. So compiling is 127 s a task, half of the two.

Which crates, 50 standalone tasks from 2026-12-30 whose builds list their parts (`due.py`; seconds of single compiles, which overlap):

| compiled | seconds | compiles | tasks |
|---|---:|---:|---:|
| **the changed crate's test program** | **4,373** | 164 | 50 |
| a library built on the changed crate | 2,172 | 246 | 9 |
| a library the change does not reach, compiled here | 1,429 | 140 | 16 |
| the same, fetched from the shared cache | 1,051 | 663 | 41 |
| the changed crate's library | 709 | 50 | 15 to 17 |
| other test programs | 151 | 6 | 3 |

The test program is the one part that every task pays, 51 s at the median. Its compiles by what stood before (`own.py`):

| | compiles | seconds | median, s |
|---|---:|---:|---:|
| first in the task, nothing kept in the tree, or not used | 48 | 2,248 | 31 to 36 by kind |
| first in the task, after an earlier build, a crate below or a file having moved | 64 | 1,099 | 12 |
| again in the same task | 58 | 1,177 | 9 |

The medians are of different crates; the means are some 47 s from nothing against 17 after an earlier build. The cases are compiles and not changes:
12 of the 48 are S3503's alone, and 30 of the 50 tasks had at least one.

Over every change of those hours, large ones too (453 tasks), 899 of 1,615 first compiles began from nothing. 191 of them say that the profile had changed, nearly all on
12-31 and 01-01 to 15:30Z, so they look like one setting that moved and not like a standing cost. The other 708 took 19,333 s, 27.3 s each at the mean (18.6 at the median),
against 23.2 s (14.6) for the 687 that came after an earlier build. So starting from nothing cost some 2,900 s in 3.18 days, **15 minutes a day**; set against
the same crates' other compiles it is 4,600 s, 24 a day (`read-by-another.md`). Both are seconds of single compiles, which overlap.

## What was filed

S3776: a builder's first test build of a crate starts from what was built of it before. Not filed again: the pre-warm of idle trees, which the GM
had taken out (`POOL_TREE_PREWARMED`), and a cut of the two dearest crates, `karo_gate_plan` and `karo_gate_rustc`, which S2237 found no cut helps. `check process-idents` has been mended (S2391).

## Limits

- The machine was shared, its load not taken out: S2572's test program took 326 s by the clock in a build of 177 processor seconds.
- A median of steps is no step of the median change, so the medians do not add up.
- The builds of the 11 feature and repair tasks since 12-30 are in the first two tables and not in the compile tables, which read `standalone-tasks.jsonl` alone.
- Transcripts are kept 10 days, so `model.py` gives these figures until about 2027-01-05.

Again: `python3 hand_ins.py /karo 2026-12-26T06:00:00Z 2027-01-02T04:15:00Z rows.json`, then `model.py rows.json [<from>]`, `steps.py /karo/.git/karo-events rows.json
[<from>]`, `own.py` and `due.py` with `/karo/.git/karo-events/standalone-tasks.jsonl rows.json`, the first then `<from>`, the second `<tree> <from>`.
