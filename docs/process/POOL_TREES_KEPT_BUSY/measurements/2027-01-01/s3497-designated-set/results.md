# S3497: the designated work's set taken from the kept ranking, against one walked whole

## How often the live runner asks it: `stood.py`, read 2027-01-01T08:50Z over the 24 h before

| | |
|---|---|
| builders ended | 326 |
| left a tree held for a task, no repair | 52 |
| how long one stood | median 0.2 min, longest 424 min; any of them, 11.9 h in all |
| moves of `staging` | 1,268, of them 654 while such a tree stood |

Since the designation of 2026-12-29T19:00Z (61.8 h): 110 such trees, 19.6 h, 960 of 3,050 moves. A tree on hold is counted too, which the runner does not ask the
set of: the 654 is the most it can have been.

## What one costs

Read 2027-01-01 at a load of 11 to 36, in processor milliseconds of one thread and its ended children, never clock time. The probe ranked the live records whole in an UNOPTIMIZED
test build, dated the ranking as made 1 to 8 commits of `staging` ago, and asked the set both ways. 15 whole walks; 15 corrections.

| | median | range |
|---|---|---|
| the whole walk | 6,468 | 4,193 to 16,839 |
| the kept ranking's set, corrected | 491 | 143 to 2,051 |

- Some 13 times less. By S3377's ratio of 3 to 1 a whole walk is about 2 s in the runner and a correction 0.2: a GUESS, no optimized build was timed.
- THE ANSWERS: 112 members, compared with the whole walk after each. The same in the run where `staging` stood still meanwhile; where the two differed, `staging` had moved between
  the two readings (the members went from 112 to 109 in that run). The suite's test compares them over a branch that stands still, at each kind of move.
- In one run four of five corrections gave none, and the set was walked whole. Which record had moved was not found: the probe did not print it, and the run after it gave all four. The
  coordinator's `HEAD` moved 629 times in those 24 h, each of which ended the ranking, so a move of it is now taken in as a branch's is. These figures are from before that.
- The last 149 moves of `staging` were replayed through `sweep::changes`: each could be read, and 103 only closed tasks.

## NOT measured

- The live runner after the change: the `looks` trigger of S3497 reads it.
- How often a thread with no sweep of its own (the one that ends the builders) asks first after a move, and so still walks whole.
