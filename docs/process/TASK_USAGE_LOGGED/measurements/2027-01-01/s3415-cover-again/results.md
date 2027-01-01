# What S3324 compiled again, its coverage compiles counted too (2027-01-01, S3415)

`make ttt SINCE=2026-12-31T22:05:00Z UNTIL=2026-12-31T22:12:00Z`, by the kept tool and then by the one this change builds. No other row moved.

| row, for S3324 | before | after |
|---|---|---|
| NEEDED AGAIN: crates | 48 | 150 |
| NEEDED AGAIN: time, each crate's own added up | 9 min 32 s | 27 min 8 s |
| NEEDLESS: crates, in the same tree | 0 | 11 |
| NEEDLESS: time | 0 s | 1 min 33 s |

The rows rose by 113 crates. `cover.py`, a count apart that reads each crate's own text alone, finds 116 of the 403 crates its coverage compiles
made with the text they had before. One of the other three, `karo_text`'s tests, was made for a file it includes, which is a new text to
the report; the other two were not traced.

Of the coverage compiles logged since 2026-12-29 none had a crate from the shared cache. S3324 had two groups of crates that were stopped, each with two
lines of one beginning, 21:07:54 and 21:10:41: looked up by line, what they compiled again would count twice.
