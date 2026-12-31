# What builders spent on lint before they were told that it is the landing tier's (S2929, 2026-12-31)

Load this file when: you weigh the row of `docs/instructions/builder/common.md`.

**Answer.** On 2026-11-29, 57 tasks turned lint back on in a builder's tree, 67.2 minutes in all, about 1.18 minutes a task.

- **From**: `specs/closed/features/462-efficiency-backlog/measurements/2026-11-29/t582-lint-slot-waits/results.md`: the 212 lint lines of
  `make builder-checks` in the pool trees took 67.2 minutes, and 57 of the 111 tasks that ran it had set `BUILDER_LINT=1`. Nothing was timed anew.
- **Without the rule**: it was first told to builders that evening by 462 T613 (933557eae60), which also stopped the check's own offer of the knob.
  So the rule is not alone in what ended it, and the brief's `CHECKS` line says it beside the page.
- **Limits**: one day, with 111 such tasks; 545 briefs were written on 2026-12-28, so a day now would hold more. 1.18 is a mean, waits for a build slot in it.
