# Promotion's compiling a change, without a problem and with one (S3806)

Question: are the changes with Rust in them too few a look to part the minutes of compiling, and what did the one limit misjudge? Taken on 2027-01-02
by `kinds.py` from the lane's log, the build lines and `staging`, apart from the code of `pace/promotion.rs`, over the 41 looks from
2026-12-27T18:19Z to 2027-01-02T06:24Z that `looks.tsv` lists. A promotion has a problem as `make promotion-report` tells it.

- **Enough changes.** In the kind without a problem 1 look had 1 to 4 changes and 4 had none; in the kind with one 5 had 1 to 4 and 6 had none. Where the first had
  none, nothing was compiled for it either; where the second had none, 1.4 minutes in all.
- **Over all the looks**, 1.5 minutes a change without a problem and 1.1 with one. The second also counts changes that landed while the red
  run was under way and were not in it. No limit was set from these.
- **The one limit of 1.4** had a figure in 38 of the looks and misjudged 17: in 7 it was passed while both kinds were within their own limits, 1.4 and 2, in 8 while one
  of the two was, and in 2 it was kept while a kind was past its own. In the 21 left both readings agree. Past a limit by the old reading 23 looks; by
  the new the first kind 17, the second 5.
- **Problems that carry nothing**: 43 of the 115 promotions with a problem never reached `develop`.

**The new code on real hours.** Run by a trial over the look of 2026-12-31T06:24Z alone (a debug build takes minutes a look): 12.0 minutes without a problem and 31.5 with one, as
here; 49 changes that waited through a problem, as here; 17 that the others carried, where `kinds.py` has 13. The cause of those 4 was not traced; the code also knows
the moves of `develop` made by hand, which the script does not read. `compiles.py` finds nothing wrong in that row.

**Conclusion**: two figures, each with its own limit.
