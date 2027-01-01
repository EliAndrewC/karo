# The cut calls of `make scratch-build` (2027-01-01, S3616)

`python3 -I cuts.py 2026-12-28T00:00:00Z x`, on 2027-01-01 before the change landed. It reads the builders' transcripts and the event log,
and writes nothing.

| what | count |
|---|---|
| calls since 2026-12-28 | 67 |
| cut by a time limit | 9 |
| cut and their run lost | 9 |
| run ended under a call that followed it | 0 |

8 of the 9 were `timeout 170` or `172` calls cut at 2.8 to 2.9 min, 7 of them S3574's; one was stopped at 10.2 min.

Bounds: a call whose exit the command prints in another form than a word before 124 or 143 is not counted.
