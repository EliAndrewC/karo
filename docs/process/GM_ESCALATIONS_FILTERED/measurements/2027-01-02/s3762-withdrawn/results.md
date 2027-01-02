# The YAML error on task pages, with those marked withdrawn counted (S3762)

Got on 2027-01-02 by the changed `make yaml-errors SINCE= UNTIL=`, built from the task's tree and run over the real `develop`. Every task of each
stretch is counted and none sampled.

| 24 hours to | before: `NUMBER`, `WORK` | after | with the error, before and after | marked withdrawn, with the error | all closed pages then, with the error |
|---|---|---|---|---|---|
| 2026-12-30T19:21:51Z | 94.3, 122 | 95.4, 153 | 115, 146 | 31 of 31 | 1706 of 1780 (95.8%) |
| 2027-01-02T01:26:00Z | 52.7, 410 | 56.5, 469 | 216, 265 | 49 of 59 | 2413 of 2747 (87.8%) |

- **The parts add up**: 122 and 31 are 153, 115 and 31 are 146; 410 and 59 are 469, 216 and 49 are 265.
- **By another reader**: `measurements/2027-01-01/s3119-yaml/look.py`, which judges the headers with PyYAML, now takes the withdrawn in. It differs on
  0 pages in both stretches; run on the old counter, it differed on 49 in the second. PyYAML over all the closed pages gives the same 1706 and 2413.
- **Not explained**: the reader who tried the number had 2399 of 2733 closed pages for 2027-01-02, 14 fewer of each. The moment they read at is not on record here.
- **Time**: 2.0 s for the second stretch, an unoptimized build.
