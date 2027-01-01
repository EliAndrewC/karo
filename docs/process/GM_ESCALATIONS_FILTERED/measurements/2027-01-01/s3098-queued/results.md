# The queued count before the GM's two messages of 2026-12-30 (S3098)

Got on 2027-01-01 by the code of `make queued-unstartable`, run from a test on the real logs. Every minute is from before the log of the line, so
the count is worked out again from the records and was not read.

| hours before | 1 | 6 | 24 |
|---|---|---|---|
| 2026-12-30T16:17:51Z | `NUMBER 60.0 WORK 5` | `NUMBER 60.0 WORK 5` | `NUMBER 59.8 WORK 190` |
| 2026-12-30T06:52:15Z | `NUMBER 60.0 WORK 9` | `NUMBER 60.0 WORK 37` | `NUMBER 36.2 WORK 259` |

- **At both moments one task stood in the count**, S2630: in the designated work, and held off until 2027-01-05T16:00:00Z since 2026-12-29T16:16:20Z by
  its builder's stop. That is the one task the GM's line showed each time.
- From 05:35:22Z to 05:52:14Z on 2026-12-30 a second stood there, S2462, held off until 2026-12-31T02:00:00Z.
- No minute of these stretches is laid to the pool's pause: whether it was paused is in the log of the line alone, from its first row on.
- **Not known**: whether a hold stood on S2630 and left it out. One was lifted at 2026-12-31T03:08:21Z, and when a hold began is in no log.
- **Not worked out**: a count kept up to five minutes after its task started. S3088, designated at 16:12:57Z and taken at 16:13:02Z, and S3083, let go at
  16:13:34Z and taken at 16:13:57Z (`builder-pool.log`), could each have stood on the line until 16:18Z. S2630 was there without them.
