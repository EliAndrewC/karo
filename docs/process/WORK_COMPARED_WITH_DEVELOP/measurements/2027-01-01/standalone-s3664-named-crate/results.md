# Which crates a task's text is said to name (S3664)

2027-01-01. S3640 found that most of the conflicts a start at `staging` would spare are met by tasks whose text names a crate `staging` is
ahead in. Its reading was made for the count: it took every folder for a crate, `src` and `guide` too, and the names of the header's fields for
words of the task, so that each task with a `questions:` line named the crate `questions`. This asks which reading to build.

| a start moves to `staging` where the text names | later window: moved, of 585 | spared, of 35 | earlier: of 543 | of 18 |
|---|---|---|---|---|
| any folder (S3640's) | 309 | 28 | 308 | 15 |
| a crate, in the whole file | 301 | 28 | 293 | 15 |
| **a crate, in the title, description, `touches` or text (built)** | 264 | 26 | 270 | 14 |
| a crate's folder by its path | 101 | 14 | 137 | 9 |
| a crate, a one-word name only after `/` or a backquote | 172 | 20 | 184 | 11 |

The reading built moves 534 of the 1,128 starts, where S3640's moves 617, and spares 40 of the 53 conflicts, where S3640's spares 43. The 83 starts it
leaves held 3 of the conflicts, 4 in 100, fewer than the 5 in 100 of all starts: those names said nothing about the task. The two stricter readings
leave 30 and 22 of the 53 standing.

**What is left**: 13 conflicts in the 594 starts still at `develop`, 2.2 in 100 (2.8 in the later window), just under the 3 at which the case is judged.

**The price**: a start at `staging` compiled 0.45 minutes more than one at `develop` (136 starts since 2026-12-29T19:00Z, `look.py` with `''` for every
reason; S3640 had 0.51, 95% from 0.26 less to 1.33 more).

## How it was got

`starts.py` of S3640 was run again over its two windows, to 585 and 543 starts as it had; `readings.py <.git> <its rows.json>` then reads each start's task
as `staging` held it. `look.py <since>`, by `make look-script`, counts the starts the case makes and what they compiled.

**Not sure**: a word may be meant otherwise. `plan`, `lane` and `checks` are crates and common words, and are most often the one crate named.
