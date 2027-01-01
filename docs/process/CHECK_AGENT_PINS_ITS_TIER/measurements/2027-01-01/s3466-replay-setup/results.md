# What a replayed plan review finds in its copy, before and after S3466 (2027-01-01)

<!-- PROCESS: CHECK_AGENT_PINS_ITS_TIER.downgrade_after_trial -->

**A replay can now record its verdict: 14 of 14 past reviews, where it was 0 of 14.** The cases are all the plan reviews of S3426's trial, prepared anew by each tool.
An empty verdict was then sent in each copy by the command its own bundle gives. No reviewer was started, so this says nothing of what one would find.

| | the tool as it stood | the tool mended |
|---|---|---|
| verdict recorded | 0 of 14 | 14 of 14 |
| of these, under the hash the first review was asked for | - | 14 |
| files `check file-scale .` names in S3068's copy | 25, `rust/Cargo.lock` wrongly among them | 24 |

- **In real replays** ([replays.py](replays.py)): of 111 begun from 2026-12-31 on (S3426 and S3462), 105 had a verdict refused on the section's hash, and 4 were told that a settings file is missing.
- **The specs/ edits**: in 532 T48's copy ten files of the change were left out before; now one is, the judged task's own.
- **S2888's change** is still not found by `prepare` and has to be named with `--change`, as in S3426: its tree's reflog gives none for that run. It is said on the case's second line.
- **Again**: [cases.sh](cases.sh) prepares the 14 and sends the verdicts; for the tool as it stood, take `KARO_GATE_OWN_BUILD=1` out of it.
