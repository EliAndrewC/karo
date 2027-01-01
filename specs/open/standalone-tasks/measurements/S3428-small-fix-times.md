# How long a fix of one or two code lines took, start to landing (S3428, 2027-01-01)

Method: `bash specs/open/standalone-tasks/measurements/S3428-small-fix-times.sh` at `develop` 2027-01-01, about 10:25Z. Standalone tasks
since 2026-12-24 whose commits together change 1 or 2 non-test code lines; start is the task's first builder `run-dispatch` line in
`lane.jsonl`, hand-in the author time of its first commit holding code, landed the first `develop` first-parent commit holding that. Tasks
with no dispatch line are left out. A task dispatched twice is timed from the first.

Result, 23 tasks: start to hand-in median 9.9 minutes (2.8 to 107.2); start to `develop` median 15.2 minutes. None was handed in within a
minute. The GM's measure (RN-245) is about ten seconds, a minute at the very most.

```
S1069 lines=1 handin_min=5.3 develop_min=7.3
S1296 lines=1 handin_min=25.6 develop_min=26.1
S1411 lines=2 handin_min=21.0 develop_min=21.9
S1464 lines=2 handin_min=8.9 develop_min=487.4
S1503 lines=2 handin_min=6.0 develop_min=6.6
S1540 lines=1 handin_min=10.8 develop_min=14.1
S1624 lines=1 handin_min=8.4 develop_min=9.3
S1686 lines=2 handin_min=17.5 develop_min=18.0
S1801 lines=1 handin_min=7.3 develop_min=7.7
S1848 lines=2 handin_min=7.7 develop_min=9.1
S1972 lines=1 handin_min=17.1 develop_min=17.9
S2085 lines=1 handin_min=9.9 develop_min=15.7
S2158 lines=1 handin_min=15.5 develop_min=17.8
S2163 lines=1 handin_min=3.9 develop_min=6.5
S2322 lines=1 handin_min=98.4 develop_min=99.8
S2463 lines=2 handin_min=107.2 develop_min=107.5
S2528 lines=2 handin_min=24.3 develop_min=27.5
S2532 lines=1 handin_min=14.4 develop_min=15.2
S2610 lines=2 handin_min=12.1 develop_min=16.5
S2982 lines=2 handin_min=2.8 develop_min=3.3
S3014 lines=2 handin_min=5.5 develop_min=5.8
S3510 lines=2 handin_min=3.5 develop_min=9.4
S3513 lines=2 handin_min=3.2 develop_min=5.0
tasks=23 handin_median=9.9 develop_median=15.2 handin_min_to_max=2.8..107.2 within_a_minute=0
```
