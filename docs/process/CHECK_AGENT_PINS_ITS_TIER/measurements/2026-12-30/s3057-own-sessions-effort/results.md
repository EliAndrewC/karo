# The effort that agents run as sessions of their own really had (S3057, 2026-12-30)

`runs.py all 2026-12-30T05:45`, from the root of a tree, measured 2026-12-30: each transcript's `effort`, beside its row. S2783's builder wrote the script.

| agent, row at low | runs in sessions of their own | at low | at medium |
|---|---|---|---|
| `session-desk` | 118 | 0 | 118 |
| `measure-reader` | 70 | 0 | 70 |
| `complaint-count` | 30 | 0 | 30 |
| `rule-check` | 7 | 0 | 7 |
| `spec-fidelity` | 5 | 0 | 5 |
| `plan-review` | 6 | 3 | 3 |
| `complaint-read`, `pace-look`, `question-miss`, `builder-step-check` | 8 | 0 | 8 |
| all | 244 | 3 | 241 |

Builders are left out: their row is `session` and they are given `--effort` by their settings. Runs by the Agent tool take their file's effort.

**Which recorded readings of low compared medium with medium.** S2782 and S3050 (`session-desk`): both sides, all 120 runs of the low window and 99 of
the medium window at medium (2026-12-30, the transcripts' `effort`). S2778 set low, which no run had. S2644 (`measure-reader`) is sound: its 10 runs at
low and 10 at medium in the pool tree each say so; its live runs since ran at medium.
