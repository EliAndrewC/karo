# What `make messages-held` gives with every wake counted but the listed ones, 2027-01-01 (S3079)

Load this file when: you change what `make messages-held` counts, or judge its figure.

**Answer.** The figures of the true hours stand, and the doctored copy no longer passes.

| hours | messages | before | after | added |
|---|---|---|---|---|
| 2026-12-29T12:55:40Z to 18:55:40Z | 184 | 3.50 | 3.50 | none |
| 2026-12-29T14:37:04Z to 20:37:04Z | 253 | 4.33 | 4.33 | none |
| 2026-12-30T01:44:00Z to 07:44:00Z | 91 | 0.50 | 0.50 | none |
| 2026-12-25T00:00:00Z to 2027-01-01T15:40:00Z | 3,075 | 1.15 (211 firings) | 1.15 (212) | A WAITER IS SPINNING ON A DEAD PRODUCER, 2026-12-25T09:09:12 |
| the second row, doctored | 253 | 0.00 | 4.33 | the 26 firings that the old tool lost |

- **The doctored copy**: the session's transcripts of 2026-12-29, each Stop held turned into a later wake that opens "the text just sent", and the wakes about a message
  reworded so: 73 and 12 over the whole day, 26 of them firings in the six hours.
- **The other way round**: `look.py` in this folder reads the wakes from the transcripts by itself. Since 2026-12-25 it finds 472. The old tool counted or printed 30
  of them each in a line of its own, the new one all 472, and none that should count is left out.
- **Quiet words** that name no message, with one written again after them, over the week: finished-run 20, A WAITER IS SPINNING ON A DEAD PRODUCER 3, WAKE NOTICE 1,
  job done 1. They are named, not counted.
- **What it cannot see**: a check that opens `watchdog:` and names no message in either known phrase. Its `NOT COUNTED` line shows it to a reader.
- One reader, the builder. A window of 6 hours takes 7 s.
