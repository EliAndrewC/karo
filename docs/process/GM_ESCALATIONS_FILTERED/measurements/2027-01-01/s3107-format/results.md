# Formatting beyond the one at the hand-in, before the GM's message of 2026-12-30 (S3107)

Got on 2027-01-01 by `make format-repeats SINCE= UNTIL=`, each stretch run once, every task finished in it counted and none sampled.

| stretch | `NUMBER` | `WORK` | most of one task | not known | no Rust code |
|---|---|---|---|---|---|
| 6 hours to 2026-12-30T18:39:07Z | 3.70 | 10 | 8, S3088 | 0 | 0 |
| 12 hours to it | 3.86 | 14 | 8, S3088 | 0 | 0 |
| 24 hours to it | 3.68 | 97 | 9, S2942 | 1, F532.T40 | 22 |
| the half hour of the page the GM read, 2026-12-30T07:20:00Z to 07:50:24Z | 4.00 | 2 | 5, S2431 | 0 | 0 |
| 2027-01-01T00:00:00Z to 18:50:00Z, today's value | 0.22 | 251 | 12, S3590 | 2, S3477 and S2330 | 60 |

- **The GM's two tasks**: S2431 5 and S2457 3, by the lines of the page and by the runs alike. The task's own text has 9 and 5 lines; no kept copy of
  the page holds them, and what they counted is not known.
- **What started the runs**: in the 24 hours `make builder-checks` 340 of 357 and `make format` 17, none at a hand-in. Today the hand-in 278 of 305
  and `make format` 27.
- **Today's rest** is of two kinds: a builder who runs `make format` by hand (S3590, 12 times), and a hand-in that was run again after a refusal
  (S3519, 3 runs at its hand-in, 2 counted).
- **Read by hand in the log**: S3590's 13 runs, each a `make` of its own, one of them its hand-in, one `make format` over 17 crates counted once; S3479's 7;
  S3519's 3. The ten tasks of the 6 hours are the ten whose commits `git log develop` shows in them.
- **Not known**: the runs of the commit hook, which logs them only from S3107 on. They can only raise these figures.
- **Time**: 29 s for the half hour and for the 6 hours, 31 s for the 12, 95 s for the 24 and 63 s for today, at a load of 25 to 39.
