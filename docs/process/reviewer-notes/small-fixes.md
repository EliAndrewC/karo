# Small fixes kept for the process reviewer (RN-245)
<!-- PROCESS: DEFECTS_FIXED_WHERE_FOUND.cost_is_no_reason_to_leave -->

Load this file when: you ask what became of the twelve small faults the GM had kept here to be fixed.

**None is left** (2027-01-01, S3428). Twelve real faults, each filed as a task and closed on 2026-12-23, were kept here whole by the GM's word
(`part-20.md`, RN-245): all were to be fixed, in a way that shows a small fix need not be shied away from. Their full words are in the git
history of this file, and each under its task id in its feature's archived tasks. How long a fix of a line or two takes:
`specs/open/standalone-tasks/measurements/S3428-small-fix-times.md`.

**Mended by S3428**: 502 T97 (an abbreviated git option read as the whole one), 511 T43 (a comparison binds nothing, an annotated
assignment and a rebound wrapper are seen), 511 T44 (a writer imported by name is a computed write), 511 T51 (the audit's label), 511 T52
(the push's total counts each check once), 511 T53 (a failed put-back is a failure), 511 T54 (the copied prompt reader gone), 511 T57
(the usage line names `request-split`), 511 T59 (all three report figures).

**Struck, their code gone**:
- 502 T82 (`archive inbox`'s report) and 511 T65 with T66 (two image readings, an unused constant): that code left with the map project
  (`d96f2db62bb`, F532.T40).
- 511 T46 (a promoted snapshot's empty `reported` list): `snapshot/red/stray.rs` was deleted with promotion's search (`8a8c7c645e6`,
  533 T06), and the route that promotes a red snapshot now passes the run's `reported` (`red.rs`, `moves`).
