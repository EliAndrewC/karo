Work that broke something is not done and does not land until the break is mended, taken out or waived

- `regression_blocks`: anything that passed before a change and fails after it - a test, a map, a seed, a rate - keeps the work from
  being called done and from landing, however small and though the change mends more than it breaks.
- `baseline_measured`: what passed before is measured on the unchanged code, in a detached worktree. It is not remembered, and not
  found by stashing.
- `older_failure_apart`: a failure that stood before the change does not block it. It is still mended or filed
  (`DEFECTS_FIXED_WHERE_FOUND`).
- `three_exits`: mend it; take the change out, with a written account of why it cannot be mended; or ask the round arbiter for a waiver
  of that one regression (`make arbiter-ask`), after a real attempt. Until then the work stays committed in its tree, unpushed.

**Refused** on a gated push, in a project that has a `scripts/gates/cohort-gate.sh` of its own: `scripts/sync-with-main.sh` asks it. This
project has none, so nothing here is refused by these four; they are the map project's:

- `cohort_required`: engine work lands only with a cohort of maps rolled on it, no seed newly failing, failing worse, or failing with no baseline.
- `fresh_rate_printed`: the failure rate of seeds not rolled before is printed, never refused.
- `off_at_rust_only`: with the port switch at `rust-only`, no landing owes a cohort.
- `cohort_escape`: `COHORT_OK="<reason>"` passes that gate; it waives no regression (`three_exits`).

**Asked, not refused**, with no escape:

- `regression_asked`: item 10 of `docs/process/work-habits.md`. A red test is refused by `PUSH_NEEDS_GREEN_GATE`.
