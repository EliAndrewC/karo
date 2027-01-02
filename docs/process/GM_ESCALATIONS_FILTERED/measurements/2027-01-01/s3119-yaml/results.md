# Finished tasks whose page shows a YAML error, before the GM's message of 2026-12-30 (S3119)

Got on 2027-01-01 by `make yaml-errors SINCE= UNTIL=`, every task of each stretch counted and none sampled.

| stretch | `NUMBER` | `WORK` | with the error | in the title alone | withdrawn, apart | filed in it and open, with the error |
|---|---|---|---|---|---|---|
| 6 hours to 2026-12-30T19:21:51Z | 78.6 | 14 | 11 | 7 | 3 | 20 of 20 |
| 24 hours to it | 94.3 | 122 | 115 | 82 | 31 | 117 of 118 |
| 2027-01-01T00:00:00Z to 2027-01-02T00:00:00Z, read at about 00:20Z | 55.8 | 405 | 226 | 28 | 58 | 4 of 89 |

- **Beside the task's own table, 6 hours**: it has 17 finished and 14 with the error. 14 and 11 here, and the 3 withdrawn, make the same.
- **24 hours**: it has 151 and 144, and 82 in the title alone. Here 122 and 31 withdrawn are 153, 115 and 31 with the error 146, and 82. The two
  more are F532.T40 and F532.T48, a feature's tasks, which the table left out.
- **Filed and still open, in no `NUMBER`**: the table has 19 and 98, this 20 and 118. `git log --diff-filter=A` over the open folder gives 20 and 118 too.
  The 6 hours' one is S3110, closed 10 s after the message, before the table was filed. The 24 hours' 20 could NOT be explained: S3110 is one
  of them; the other 19 were open when the table was filed too, and no date of the commits that added them (written or committed, merges in or out) puts one outside the stretch.
- **By another reader**: `look.py` judges the same headers with PyYAML: 0 differ in each of the three stretches.
- **Today's errors** are in `description` (137), `rule` (52) and `purpose` (42) more than in `title` (35); of the titles filed today none has it alone.
- **Time**: 2.0 to 2.4 s, of which 1.1 s is the start of `make` and the tool, at a load of 32. It was 9 s while it read the usage log, which it does
  not need.
