# How long a slot of the guards' counted times may be, and what counting costs a hook (F537.T14, 2026-12-31)

**How long a slot.** `bash slots.sh > slots.txt`, from the sampler's lines of 2026-12-24 to 2027-01-01 00:55 UTC. The load is taken out of a slot as a whole, so a
slot is judged where its mean slowdown is at most 2.24 (`trusted` in `.settings/step-times.json`). A minute strays where its own slowdown is more than 1.5 times
the slot's, or less than that share of it. Counted are the sampled minutes.

| day | sampled | judged by the minute | in slots of ten minutes | of these stray | in slots of an hour | of these stray |
|---|---|---|---|---|---|---|
| 2026-12-26 | 1,421 | 303 | 199 | 6 | 0 | 0 |
| 2026-12-28 | 1,430 | 583 | 560 | 19 | 540 | 92 |
| 2026-12-29 | 1,396 | 714 | 630 | 40 | 536 | 147 |
| 2026-12-30 | 1,405 | 1,323 | 1,351 | 33 | 1,405 | 157 |
| 2026-12-31 | 1,440 | 621 | 560 | 37 | 420 | 48 |

So ten minutes: by the hour one day in this table could not be judged at all, and from 11 to 27 minutes in a hundred stray, where by ten minutes it is 2 to 7.

**What counting costs.** A throwaway test called the writer 1,600 times in one slot, 30 guards a call on two events, their times spread from 0.1 to 10 ms, in a debug
build with the machine's load average at 52 to 73. The median of the last 200 calls:

| form of the file | a call |
|---|---|
| text, a line a guard, read and written whole | 70.3 ms |
| counts at fixed places, nothing parsed (taken) | 0.37 ms |

The guard that runs is a release build, which was not timed. The slot's file is 32,640 bytes at 60 records of 544.

**Which slow tails to flag.** `python3 tails.py > tails.txt`, over the days 2026-12-24 to 31 of `karo-lane/step-times.jsonl`: the guards of a Stop, which keep every run, on days with 50 judged
runs or more, their slow runs (ten times the usual one) laid out to 25,000 runs a day. That guards on tool calls have tails like these is an assumption: none of their quick runs was on record.

| a flag from | guard days of 71 | guards of 11 |
|---|---|---|
| three slow runs | 30 | 8 |
| slow runs that lose 10 s (taken) | 25 | 7 |
| slow runs of 1 in 100 | 24 | 7 |
| slow runs of 1 in 20 | 10 | 5 |
| slow runs of 1 in 10 | 2 | 2 |
