# What became of the five notes S3537 left, and how often validation filed several repairs (S3539, 2027-01-01)

<!-- PROCESS: REVIEWER_NOTE_NEVER_LOST.coverage_judged_when_asked -->
| note | what was left | its end | where the reason stands |
|---|---|---|---|
| RN-012 | no list asked for a look at others' practice at other tweaks | adopted for a limit or a size that others pick too, declined for the rest | `DECISION_RECORDED_WHERE_MADE/history.md` |
| RN-078 | validation files several repairs, with no reason given | the reason is written; feature 534's FR-014 and FR-015 end it | `EJECTED_COMMITS_ONE_REPAIR/history.md` |
| RN-158 | no rank for a task that holds a promise | declined | `GM_ESCALATIONS_FILTERED/history.md` |
| RN-207 | nobody keeps the advice on splitting crates current | declined | `CRATE_SPLIT_BY_ITS_USERS/history.md` |
| RN-231 | no standing count of what each question catches and costs | declined | `QUESTIONS_ANSWERED_IN_PROPORTION/history.md` |

Counted for RN-078: the rows of `karo-lane/repairs.jsonl` in the git common directory whose batch is validation's (`lane-`) and which name an ejected change, by
`python3 count.py`, this folder's.

- 119 repairs in 78 batches; 19 batches filed more than one, 60 repairs in all.
- 10 of the 19 were over more than one feature, a row with no feature counted as one of its own. In 3 of the 10 two repairs shared a red check.
- 13 of the 19 filed two or more for the same feature.
- The last was on 2026-12-21. Validation has been held since 2026-12-22, so the figures say nothing of how it does now.
