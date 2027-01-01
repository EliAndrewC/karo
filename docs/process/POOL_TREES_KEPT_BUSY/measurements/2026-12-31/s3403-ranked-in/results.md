# S3403: ranking in what a hand-in filed, against ranking everything again

Read 2026-12-31 on 22 cores at a load of about 50 to 60, so in processor seconds (`/proc/self/stat`), never clock time. The probe ran the ranking in an
UNOPTIMIZED test build over a copy of the live records, each time with real moves of `staging` between the kept ranking and the pick.

## The step alone

Each row is one run, the whole ranking made right after the other. Loads differ between rows: compare within a row only.

| version | tasks that moved | ranked in | whole |
|---|---|---|---|
| first, designated set and class walks made anew | 2 filed, 5 closed | 7.7 | 11.8 |
| first | feature 538 whole | 9.1 | 10.5 |
| first, four more moves | not noted | 19.7, 8.8, 7.2, 13.9 | 27.4, 14.8, 14.1, 23.2 |
| designated set carried over | 1 filed, 1 closed | 6.8 | 25.8 |
| designated set carried over | feature 538 whole | 9.9 | 18.3 |
| **final**, class walks narrowed too | 2 filed, 5 closed | **5.7** | **14.1** |

- The final version has ONE reading with tasks to rank in: 0.4 of a whole ranking is a single case, not a distribution.
- Read before the plan review had the tasks that a wait ties to a moved one ranked in too (`tied`): what those add was not timed.
- In one run of the first version the designated set took 6.1 and the class walks 2.0 of 13.9 s, which is why both are carried over.
- By S3377's ratio of 3 to 1 between this build and the runner's, the final is about 2 s there, against 5: a GUESS, no release build was timed.
- What is left, and its parts: S3439.

## The order of work

In all 12 replays (8 first, 2 set carried over, 2 final; 3 of the 12 had nothing to rank in) the names came in the order a whole ranking gave.
The reasons of the tasks passed over were not compared on the live copy; the tests of `policy/sweep/tests.rs` compare whole rankings.

## Before: how long a freed place stood empty, by what its hand-in did (`filed.py <since>`, read 2027-01-01T01:35Z)

Places filled within 5 minutes. Median and 90th percentile, clock seconds, from the place free to the next tree taken.

| since | filed or edited a task | closed its own alone |
|---|---|---|
| 2026-12-30T22:00Z | 93 places: 18, 57 | 109 places: 26, 108 |
| 2026-12-31T14:30Z | 51 places: 28, 64 | 43 places: 36, 91 |
| 2026-12-31T23:24Z, S3377 on `develop` | 16 places: 16, 44 | 14 places: 26, 81 |

**Places freed by a filing hand-in did not stand empty longer than the others, before S3377 or since.** So the whole ranking that this task takes
away is a small part of the wait, and what makes the larger part is not shown here. Nor does the last row show S3377 at work: the closing
hand-ins, whose ranking it keeps, wait as before. Whether the runner had started on that build by then was not looked up.
`briefs refused a hundred starts` (`s3377-kept-ranking/gaps.py`, since 2026-12-31T14:30Z): 0.0.

## NOT measured

The live runner after the change: the `looks` trigger of S3403 reads it.
