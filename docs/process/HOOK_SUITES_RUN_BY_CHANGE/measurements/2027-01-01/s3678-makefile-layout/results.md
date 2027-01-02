# S3678: the make files' suite run in parallel parts (2027-01-01)

`/usr/bin/time` around `tests/hooks/test-makefile-layout.sh`, on 22 cores. One reading of the old suite, two of the new.

| suite | wall s | processor s | load average (1 min) | checks |
|---|---|---|---|---|
| old, one after another | 109.49 | 128.40 | 25.6 | 184 passed |
| new, 8 parts | 13.20 | 79.57 | 18.4 | 184 passed |
| new, 8 parts | 17.77 | 86.46 | 22.5 | 184 passed |

The loads differ, so the wall times are not a like-for-like ratio. What each check saw (its exit and output) was written out for old and
new and compared: one case had come to pass nothing it was for ("code that moved" wrote into a folder an earlier case used to make); it
makes the folder now. `look.sh` counts cases the suite's list leaves out.

`make builder-checks` then judged the suite at 9.7 s alone on a calm machine. Its expected time is 0.57 s by today's rates (bar 1.7 s),
so a line in `tests/hooks/slow-suites.txt` holds it at 9.7 s; S3748 is to bring it within the expected time.
