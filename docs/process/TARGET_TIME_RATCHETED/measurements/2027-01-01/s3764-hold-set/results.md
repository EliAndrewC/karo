# The pool's holds and their settings in its log (S3764)

Taken by `holds.py 2027-01-01T00:00:00Z` on the pool's log, before the change landed: no setting line told any standing hold.

```
STANDING-UNLOGGED 55
SETS 0
```

The two tasks of the finding, by the same log: S3654 was released at 2027-01-01T20:06:16Z and briefed at 01:34:05Z the next day, its holds lifted at 22:16:46Z and
01:33:58Z; S3678 was released at 22:33:27Z and briefed at 00:05:53Z, its hold lifted at 00:05:43Z. Their settings (20:09:17Z, 22:18:53Z, 22:20:07Z) come from
the session's calls, as the task records them.
