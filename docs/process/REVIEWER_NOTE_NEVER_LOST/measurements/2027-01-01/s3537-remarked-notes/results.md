# The second reading of the 14 notes S2661 marked again (S3537, 2027-01-01)

<!-- PROCESS: REVIEWER_NOTE_NEVER_LOST.coverage_judged_when_asked -->
Counted: the `note-mark-check` agent's ruling on each of the 14 notes the task names, against the mark S2661 wrote on 2027-01-01. Command:
`make coverage-bundle IDS="RN-012,RN-030,RN-033,RN-034,RN-057,RN-078,RN-114,RN-126,RN-134,RN-158,RN-162,RN-186,RN-207,RN-231"`, two bundles, one agent each,
then `make coverage-checked` on each reply. `make note-marks NOTE=<id>` prints each ruling whole.

| ruling | notes |
|---|---|
| CAPTURED, 9 | RN-030, RN-033, RN-034, RN-057, RN-114, RN-126, RN-134, RN-162, RN-186 |
| PARTIAL, 5 | RN-012, RN-078, RN-158, RN-207, RN-231 |
| MISSED, 0 | none |

Each PARTIAL note was then marked `partly` with `ON=S3539`, filed here, which holds the rest of all five. RN-126 and RN-134 were judged on their
anchor alone, as the bundle found no words for either. The two agents took about 40 s each and used 151,549 and 230,928 subagent tokens. RN-159 is S3429's.
