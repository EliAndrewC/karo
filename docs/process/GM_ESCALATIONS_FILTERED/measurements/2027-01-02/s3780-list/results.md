# Kinds at high that the list of map kinds alone set apart (S3780)

Got on 2027-01-02 by the changed `karo-gate measure high-effort`, an unoptimized scratch build, over the real `staging` and transcripts.

| stretch | before: `NUMBER`, `WORK` | after | set apart by runs, by the move | doubtful |
|---|---|---|---|---|
| 2026-12-28T16:15:51Z to 2026-12-29T16:15:51Z | 3, 1406 | 3, 1406 | 0, 9 | 0 |
| 2026-12-29T17:00:00Z to 23:36:00Z | 0, 435 | 0, 435 | 0, 0 | 0 |
| 2027-01-01T05:10:00Z to 2027-01-02T04:50:00Z | 0, 3805 | 0, 3805 | 0, 0 | 0 |
| the last, `escalation-check` at high, not on the list | 1, 3805 | 1, 1355 | 0, 0 | 0 |
| the last, `escalation-check` at high and on the list | 0, 3805 | 1, 1355 | 0, 0 | 1 |

- **The three** of the first stretch are as before: `fix-check`, `spec-fidelity` and `spec-fidelity-verify`. No kind was added.
- **Before**: the first two stretches by `make high-effort` of the kept tools the same day, the others from the task's own text.
- **The doctored rows** were read in a clone whose `branches.staging` is `HEAD`, where a commit dated 2027-01-02T04:00:00Z sets `escalation-check` at high in its
  file and its row. Its `WORK` is less than 3805 since the clone holds neither the log of short reads nor the record of other configuration folders.
- **The move**: each of the 21 kinds on the list has its deletion by d96f2db62bb as the last change of its file on `staging`, and a file of its name in
  `/diagram/.claude/agents/`.
- **Time**: 40.6 s for the first stretch, which reads the move, and 38.6 and 36.9 s for the two that do not, at a load of some 40.
